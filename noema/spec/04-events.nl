module strata.types.

type $MlRequestedPayload :: MlRequestedPayload().
derive $MlRequestedPayload :: [eq, cmp].
note $MlRequestedPayload :: doc("Payload of event ml-requested. The event's specification facts are the typed value $spec_event_ml_requested of 20-spec-sections.nl.").
type $MlMailedPayload :: MlMailedPayload().
derive $MlMailedPayload :: [eq, cmp].
note $MlMailedPayload :: doc("Payload of event ml-mailed. The event's specification facts are the typed value $spec_event_ml_mailed of 20-spec-sections.nl.").
type $MlPresentedPayload :: MlPresentedPayload(token: str, browser: str).
derive $MlPresentedPayload :: [eq, cmp].
note $MlPresentedPayload :: doc("Payload of event ml-presented. The event's specification facts are the typed value $spec_event_ml_presented of 20-spec-sections.nl.").
type $MlSessionIssuedPayload :: MlSessionIssuedPayload().
derive $MlSessionIssuedPayload :: [eq, cmp].
note $MlSessionIssuedPayload :: doc("Payload of event ml-session-issued. The event's specification facts are the typed value $spec_event_ml_session_issued of 20-spec-sections.nl.").
type $PbStepPayload :: PbStepPayload().
derive $PbStepPayload :: [eq, cmp].
note $PbStepPayload :: doc("Payload of event pb-step. The event's specification facts are the typed value $spec_event_pb_step of 20-spec-sections.nl.").
type $PbCrashPayload :: PbCrashPayload().
derive $PbCrashPayload :: [eq, cmp].
note $PbCrashPayload :: doc("Payload of event pb-crash. The event's specification facts are the typed value $spec_event_pb_crash of 20-spec-sections.nl.").
type $PbWritePayload :: PbWritePayload().
derive $PbWritePayload :: [eq, cmp].
note $PbWritePayload :: doc("Payload of event pb-write. The event's specification facts are the typed value $spec_event_pb_write of 20-spec-sections.nl.").
type $PbReadyPayload :: PbReadyPayload().
derive $PbReadyPayload :: [eq, cmp].
note $PbReadyPayload :: doc("Payload of event pb-ready. The event's specification facts are the typed value $spec_event_pb_ready of 20-spec-sections.nl.").
type $RdBuildStepPayload :: RdBuildStepPayload().
derive $RdBuildStepPayload :: [eq, cmp].
note $RdBuildStepPayload :: doc("Payload of event rd-build-step. The event's specification facts are the typed value $spec_event_rd_build_step of 20-spec-sections.nl.").
type $RdReadyCommitPayload :: RdReadyCommitPayload().
derive $RdReadyCommitPayload :: [eq, cmp].
note $RdReadyCommitPayload :: doc("Payload of event rd-ready-commit. The event's specification facts are the typed value $spec_event_rd_ready_commit of 20-spec-sections.nl.").
type $RdReadPayload :: RdReadPayload().
derive $RdReadPayload :: [eq, cmp].
note $RdReadPayload :: doc("Payload of event rd-read. The event's specification facts are the typed value $spec_event_rd_read of 20-spec-sections.nl.").
type $RdOldCursorPayload :: RdOldCursorPayload().
derive $RdOldCursorPayload :: [eq, cmp].
note $RdOldCursorPayload :: doc("Payload of event rd-old-cursor. The event's specification facts are the typed value $spec_event_rd_old_cursor of 20-spec-sections.nl.").
type $RdAnswerPayload :: RdAnswerPayload().
derive $RdAnswerPayload :: [eq, cmp].
note $RdAnswerPayload :: doc("Payload of event rd-answer. The event's specification facts are the typed value $spec_event_rd_answer of 20-spec-sections.nl.").
type $RdCursorRejectedPayload :: RdCursorRejectedPayload().
derive $RdCursorRejectedPayload :: [eq, cmp].
note $RdCursorRejectedPayload :: doc("Payload of event rd-cursor-rejected. The event's specification facts are the typed value $spec_event_rd_cursor_rejected of 20-spec-sections.nl.").
type $RdCursorHonouredPayload :: RdCursorHonouredPayload().
derive $RdCursorHonouredPayload :: [eq, cmp].
note $RdCursorHonouredPayload :: doc("Payload of event rd-cursor-honoured. The event's specification facts are the typed value $spec_event_rd_cursor_honoured of 20-spec-sections.nl.").
type $FpAppliedPayload :: FpAppliedPayload().
derive $FpAppliedPayload :: [eq, cmp].
note $FpAppliedPayload :: doc("Payload of event fp-applied. The event's specification facts are the typed value $spec_event_fp_applied of 20-spec-sections.nl.").
type $FpReadPayload :: FpReadPayload().
derive $FpReadPayload :: [eq, cmp].
note $FpReadPayload :: doc("Payload of event fp-read. The event's specification facts are the typed value $spec_event_fp_read of 20-spec-sections.nl.").
type $FpServedPayload :: FpServedPayload().
derive $FpServedPayload :: [eq, cmp].
note $FpServedPayload :: doc("Payload of event fp-served. The event's specification facts are the typed value $spec_event_fp_served of 20-spec-sections.nl.").
type $FpRefusedPayload :: FpRefusedPayload().
derive $FpRefusedPayload :: [eq, cmp].
note $FpRefusedPayload :: doc("Payload of event fp-refused. The event's specification facts are the typed value $spec_event_fp_refused of 20-spec-sections.nl.").
type $WfRowPayload :: WfRowPayload(seq: u64).
derive $WfRowPayload :: [eq, cmp].
note $WfRowPayload :: doc("Payload of event wf-row. The event's specification facts are the typed value $spec_event_wf_row of 20-spec-sections.nl.").
type $WfTombstonePayload :: WfTombstonePayload(seq: u64).
derive $WfTombstonePayload :: [eq, cmp].
note $WfTombstonePayload :: doc("Payload of event wf-tombstone. The event's specification facts are the typed value $spec_event_wf_tombstone of 20-spec-sections.nl.").
type $WfIgnoredPayload :: WfIgnoredPayload().
derive $WfIgnoredPayload :: [eq, cmp].
note $WfIgnoredPayload :: doc("Payload of event wf-ignored. The event's specification facts are the typed value $spec_event_wf_ignored of 20-spec-sections.nl.").
type $FsValuePayload :: FsValuePayload().
derive $FsValuePayload :: [eq, cmp].
note $FsValuePayload :: doc("Payload of event fs-value. The event's specification facts are the typed value $spec_event_fs_value of 20-spec-sections.nl.").
type $FsErasePayload :: FsErasePayload().
derive $FsErasePayload :: [eq, cmp].
note $FsErasePayload :: doc("Payload of event fs-erase. The event's specification facts are the typed value $spec_event_fs_erase of 20-spec-sections.nl.").
type $FsSnapshotPayload :: FsSnapshotPayload().
derive $FsSnapshotPayload :: [eq, cmp].
note $FsSnapshotPayload :: doc("Payload of event fs-snapshot. The event's specification facts are the typed value $spec_event_fs_snapshot of 20-spec-sections.nl.").
type $FsRestorePayload :: FsRestorePayload().
derive $FsRestorePayload :: [eq, cmp].
note $FsRestorePayload :: doc("Payload of event fs-restore. The event's specification facts are the typed value $spec_event_fs_restore of 20-spec-sections.nl.").
type $FsAgainPayload :: FsAgainPayload().
derive $FsAgainPayload :: [eq, cmp].
note $FsAgainPayload :: doc("Payload of event fs-again. The event's specification facts are the typed value $spec_event_fs_again of 20-spec-sections.nl.").
type $FsPublishPayload :: FsPublishPayload().
derive $FsPublishPayload :: [eq, cmp].
note $FsPublishPayload :: doc("Payload of event fs-publish. The event's specification facts are the typed value $spec_event_fs_publish of 20-spec-sections.nl.").
type $FsWithheldPayload :: FsWithheldPayload().
derive $FsWithheldPayload :: [eq, cmp].
note $FsWithheldPayload :: doc("Payload of event fs-withheld. The event's specification facts are the typed value $spec_event_fs_withheld of 20-spec-sections.nl.").
type $FsPublishedPayload :: FsPublishedPayload().
derive $FsPublishedPayload :: [eq, cmp].
note $FsPublishedPayload :: doc("Payload of event fs-published. The event's specification facts are the typed value $spec_event_fs_published of 20-spec-sections.nl.").
type $WfCommitPayload :: WfCommitPayload().
derive $WfCommitPayload :: [eq, cmp].
note $WfCommitPayload :: doc("Payload of event wf-commit. The event's specification facts are the typed value $spec_event_wf_commit of 20-spec-sections.nl.").
type $WfRestorePayload :: WfRestorePayload(to: u64).
derive $WfRestorePayload :: [eq, cmp].
note $WfRestorePayload :: doc("Payload of event wf-restore. The event's specification facts are the typed value $spec_event_wf_restore of 20-spec-sections.nl.").
type $WfRestoreMarkerPayload :: WfRestoreMarkerPayload().
derive $WfRestoreMarkerPayload :: [eq, cmp].
note $WfRestoreMarkerPayload :: doc("Payload of event wf-restore-marker. The event's specification facts are the typed value $spec_event_wf_restore_marker of 20-spec-sections.nl.").
type $MlRefusedPayload :: MlRefusedPayload().
derive $MlRefusedPayload :: [eq, cmp].
note $MlRefusedPayload :: doc("Payload of event ml-refused. The event's specification facts are the typed value $spec_event_ml_refused of 20-spec-sections.nl.").
type $OidcStartedPayload :: OidcStartedPayload().
derive $OidcStartedPayload :: [eq, cmp].
note $OidcStartedPayload :: doc("Payload of event oidc-started. The event's specification facts are the typed value $spec_event_oidc_started of 20-spec-sections.nl.").
type $OidcRedirectedPayload :: OidcRedirectedPayload().
derive $OidcRedirectedPayload :: [eq, cmp].
note $OidcRedirectedPayload :: doc("Payload of event oidc-redirected. The event's specification facts are the typed value $spec_event_oidc_redirected of 20-spec-sections.nl.").
type $OidcCallbackPayload :: OidcCallbackPayload(state: str).
derive $OidcCallbackPayload :: [eq, cmp].
note $OidcCallbackPayload :: doc("Payload of event oidc-callback. The event's specification facts are the typed value $spec_event_oidc_callback of 20-spec-sections.nl.").
type $OidcSessionIssuedPayload :: OidcSessionIssuedPayload().
derive $OidcSessionIssuedPayload :: [eq, cmp].
note $OidcSessionIssuedPayload :: doc("Payload of event oidc-session-issued. The event's specification facts are the typed value $spec_event_oidc_session_issued of 20-spec-sections.nl.").
type $OidcRefusedPayload :: OidcRefusedPayload().
derive $OidcRefusedPayload :: [eq, cmp].
note $OidcRefusedPayload :: doc("Payload of event oidc-refused. The event's specification facts are the typed value $spec_event_oidc_refused of 20-spec-sections.nl.").
type $SrRevokedPayload :: SrRevokedPayload().
derive $SrRevokedPayload :: [eq, cmp].
note $SrRevokedPayload :: doc("Payload of event sr-revoked. The event's specification facts are the typed value $spec_event_sr_revoked of 20-spec-sections.nl.").
type $SrNoticePayload :: SrNoticePayload().
derive $SrNoticePayload :: [eq, cmp].
note $SrNoticePayload :: doc("Payload of event sr-notice. The event's specification facts are the typed value $spec_event_sr_notice of 20-spec-sections.nl.").
type $SrRequestPayload :: SrRequestPayload(session_id: adt(strata.types.SessionId, [])).
derive $SrRequestPayload :: [eq, cmp].
note $SrRequestPayload :: doc("Payload of event sr-request. The event's specification facts are the typed value $spec_event_sr_request of 20-spec-sections.nl.").
type $SrLookupPayload :: SrLookupPayload().
derive $SrLookupPayload :: [eq, cmp].
note $SrLookupPayload :: doc("Payload of event sr-lookup. The event's specification facts are the typed value $spec_event_sr_lookup of 20-spec-sections.nl.").
type $SrLookupAnswerPayload :: SrLookupAnswerPayload(valid: bool).
derive $SrLookupAnswerPayload :: [eq, cmp].
note $SrLookupAnswerPayload :: doc("Payload of event sr-lookup-answer. The event's specification facts are the typed value $spec_event_sr_lookup_answer of 20-spec-sections.nl.").
type $SrAcceptedPayload :: SrAcceptedPayload().
derive $SrAcceptedPayload :: [eq, cmp].
note $SrAcceptedPayload :: doc("Payload of event sr-accepted. The event's specification facts are the typed value $spec_event_sr_accepted of 20-spec-sections.nl.").
type $SrRefusedPayload :: SrRefusedPayload().
derive $SrRefusedPayload :: [eq, cmp].
note $SrRefusedPayload :: doc("Payload of event sr-refused. The event's specification facts are the typed value $spec_event_sr_refused of 20-spec-sections.nl.").
type $JobDuePayload :: JobDuePayload().
derive $JobDuePayload :: [eq, cmp].
note $JobDuePayload :: doc("Payload of event job-due. The event's specification facts are the typed value $spec_event_job_due of 20-spec-sections.nl.").
type $LeaseGrantedPayload :: LeaseGrantedPayload().
derive $LeaseGrantedPayload :: [eq, cmp].
note $LeaseGrantedPayload :: doc("Payload of event lease-granted. The event's specification facts are the typed value $spec_event_lease_granted of 20-spec-sections.nl.").
type $LeaseExpiredPayload :: LeaseExpiredPayload().
derive $LeaseExpiredPayload :: [eq, cmp].
note $LeaseExpiredPayload :: doc("Payload of event lease-expired. The event's specification facts are the typed value $spec_event_lease_expired of 20-spec-sections.nl.").
type $WorkReportedPayload :: WorkReportedPayload(token: u64).
derive $WorkReportedPayload :: [eq, cmp].
note $WorkReportedPayload :: doc("Payload of event work-reported. The event's specification facts are the typed value $spec_event_work_reported of 20-spec-sections.nl.").
type $JobCompletedPayload :: JobCompletedPayload().
derive $JobCompletedPayload :: [eq, cmp].
note $JobCompletedPayload :: doc("Payload of event job-completed. The event's specification facts are the typed value $spec_event_job_completed of 20-spec-sections.nl.").
type $ResultRefusedPayload :: ResultRefusedPayload().
derive $ResultRefusedPayload :: [eq, cmp].
note $ResultRefusedPayload :: doc("Payload of event result-refused. The event's specification facts are the typed value $spec_event_result_refused of 20-spec-sections.nl.").
type $EcPublishedPayload :: EcPublishedPayload().
derive $EcPublishedPayload :: [eq, cmp].
note $EcPublishedPayload :: doc("Payload of event ec-published. The event's specification facts are the typed value $spec_event_ec_published of 20-spec-sections.nl.").
type $EcPurgePayload :: EcPurgePayload().
derive $EcPurgePayload :: [eq, cmp].
note $EcPurgePayload :: doc("Payload of event ec-purge. The event's specification facts are the typed value $spec_event_ec_purge of 20-spec-sections.nl.").
type $EcRequestPayload :: EcRequestPayload().
derive $EcRequestPayload :: [eq, cmp].
note $EcRequestPayload :: doc("Payload of event ec-request. The event's specification facts are the typed value $spec_event_ec_request of 20-spec-sections.nl.").
type $EcOriginFetchPayload :: EcOriginFetchPayload().
derive $EcOriginFetchPayload :: [eq, cmp].
note $EcOriginFetchPayload :: doc("Payload of event ec-origin-fetch. The event's specification facts are the typed value $spec_event_ec_origin_fetch of 20-spec-sections.nl.").
type $EcOriginAnswerPayload :: EcOriginAnswerPayload(version: u64).
derive $EcOriginAnswerPayload :: [eq, cmp].
note $EcOriginAnswerPayload :: doc("Payload of event ec-origin-answer. The event's specification facts are the typed value $spec_event_ec_origin_answer of 20-spec-sections.nl.").
type $EcServedPayload :: EcServedPayload().
derive $EcServedPayload :: [eq, cmp].
note $EcServedPayload :: doc("Payload of event ec-served. The event's specification facts are the typed value $spec_event_ec_served of 20-spec-sections.nl.").
type $PvRequestedPayload :: PvRequestedPayload().
derive $PvRequestedPayload :: [eq, cmp].
note $PvRequestedPayload :: doc("Payload of event pv-requested. The event's specification facts are the typed value $spec_event_pv_requested of 20-spec-sections.nl.").
type $PvDatabaseCreatedPayload :: PvDatabaseCreatedPayload().
derive $PvDatabaseCreatedPayload :: [eq, cmp].
note $PvDatabaseCreatedPayload :: doc("Payload of event pv-database-created. The event's specification facts are the typed value $spec_event_pv_database_created of 20-spec-sections.nl.").
type $PvLayoutAppliedPayload :: PvLayoutAppliedPayload().
derive $PvLayoutAppliedPayload :: [eq, cmp].
note $PvLayoutAppliedPayload :: doc("Payload of event pv-layout-applied. The event's specification facts are the typed value $spec_event_pv_layout_applied of 20-spec-sections.nl.").
type $PvTemplateInstalledPayload :: PvTemplateInstalledPayload().
derive $PvTemplateInstalledPayload :: [eq, cmp].
note $PvTemplateInstalledPayload :: doc("Payload of event pv-template-installed. The event's specification facts are the typed value $spec_event_pv_template_installed of 20-spec-sections.nl.").
type $PvActivatedPayload :: PvActivatedPayload().
derive $PvActivatedPayload :: [eq, cmp].
note $PvActivatedPayload :: doc("Payload of event pv-activated. The event's specification facts are the typed value $spec_event_pv_activated of 20-spec-sections.nl.").
type $PvStepFailedPayload :: PvStepFailedPayload().
derive $PvStepFailedPayload :: [eq, cmp].
note $PvStepFailedPayload :: doc("Payload of event pv-step-failed. The event's specification facts are the typed value $spec_event_pv_step_failed of 20-spec-sections.nl.").
type $PvRolledBackPayload :: PvRolledBackPayload().
derive $PvRolledBackPayload :: [eq, cmp].
note $PvRolledBackPayload :: doc("Payload of event pv-rolled-back. The event's specification facts are the typed value $spec_event_pv_rolled_back of 20-spec-sections.nl.").
type $CpProposedPayload :: CpProposedPayload(risky: bool).
derive $CpProposedPayload :: [eq, cmp].
note $CpProposedPayload :: doc("Payload of event cp-proposed. The event's specification facts are the typed value $spec_event_cp_proposed of 20-spec-sections.nl.").
type $CpProjectedPayload :: CpProjectedPayload().
derive $CpProjectedPayload :: [eq, cmp].
note $CpProjectedPayload :: doc("Payload of event cp-projected. The event's specification facts are the typed value $spec_event_cp_projected of 20-spec-sections.nl.").
type $CpApprovedPayload :: CpApprovedPayload().
derive $CpApprovedPayload :: [eq, cmp].
note $CpApprovedPayload :: doc("Payload of event cp-approved. The event's specification facts are the typed value $spec_event_cp_approved of 20-spec-sections.nl.").
type $CpRejectedPayload :: CpRejectedPayload().
derive $CpRejectedPayload :: [eq, cmp].
note $CpRejectedPayload :: doc("Payload of event cp-rejected. The event's specification facts are the typed value $spec_event_cp_rejected of 20-spec-sections.nl.").
type $CpApplyRequestedPayload :: CpApplyRequestedPayload().
derive $CpApplyRequestedPayload :: [eq, cmp].
note $CpApplyRequestedPayload :: doc("Payload of event cp-apply-requested. The event's specification facts are the typed value $spec_event_cp_apply_requested of 20-spec-sections.nl.").
type $CpAppliedPayload :: CpAppliedPayload().
derive $CpAppliedPayload :: [eq, cmp].
note $CpAppliedPayload :: doc("Payload of event cp-applied. The event's specification facts are the typed value $spec_event_cp_applied of 20-spec-sections.nl.").
type $CpRefusedPayload :: CpRefusedPayload().
derive $CpRefusedPayload :: [eq, cmp].
note $CpRefusedPayload :: doc("Payload of event cp-refused. The event's specification facts are the typed value $spec_event_cp_refused of 20-spec-sections.nl.").
type $RtIntentPayload :: RtIntentPayload(correlation: adt(strata.types.CorrelationId, [])).
derive $RtIntentPayload :: [eq, cmp].
note $RtIntentPayload :: doc("Payload of event rt-intent. The event's specification facts are the typed value $spec_event_rt_intent of 20-spec-sections.nl.").
type $RtDecidedPayload :: RtDecidedPayload().
derive $RtDecidedPayload :: [eq, cmp].
note $RtDecidedPayload :: doc("Payload of event rt-decided. The event's specification facts are the typed value $spec_event_rt_decided of 20-spec-sections.nl.").
type $RtCommittedPayload :: RtCommittedPayload().
derive $RtCommittedPayload :: [eq, cmp].
note $RtCommittedPayload :: doc("Payload of event rt-committed. The event's specification facts are the typed value $spec_event_rt_committed of 20-spec-sections.nl.").
type $ArcObDeliveredPayload :: ArcObDeliveredPayload(seq: u64).
derive $ArcObDeliveredPayload :: [eq, cmp].
note $ArcObDeliveredPayload :: doc("Payload of event arc-ob-delivered. The event's specification facts are the typed value $spec_event_arc_ob_delivered of 20-spec-sections.nl.").
type $ArcObAcknowledgedPayload :: ArcObAcknowledgedPayload().
derive $ArcObAcknowledgedPayload :: [eq, cmp].
note $ArcObAcknowledgedPayload :: doc("Payload of event arc-ob-acknowledged. The event's specification facts are the typed value $spec_event_arc_ob_acknowledged of 20-spec-sections.nl.").
type $ArcObPublishNowPayload :: ArcObPublishNowPayload().
derive $ArcObPublishNowPayload :: [eq, cmp].
note $ArcObPublishNowPayload :: doc("Payload of event arc-ob-publish-now. The event's specification facts are the typed value $spec_event_arc_ob_publish_now of 20-spec-sections.nl.").
type $ArcObSweepDuePayload :: ArcObSweepDuePayload().
derive $ArcObSweepDuePayload :: [eq, cmp].
note $ArcObSweepDuePayload :: doc("Payload of event arc-ob-sweep-due. The event's specification facts are the typed value $spec_event_arc_ob_sweep_due of 20-spec-sections.nl.").
type $ArcObPublishedPayload :: ArcObPublishedPayload().
derive $ArcObPublishedPayload :: [eq, cmp].
note $ArcObPublishedPayload :: doc("Payload of event arc-ob-published. The event's specification facts are the typed value $spec_event_arc_ob_published of 20-spec-sections.nl.").
type $ArcRlDeployStartedPayload :: ArcRlDeployStartedPayload().
derive $ArcRlDeployStartedPayload :: [eq, cmp].
note $ArcRlDeployStartedPayload :: doc("Payload of event arc-rl-deploy-started. The event's specification facts are the typed value $spec_event_arc_rl_deploy_started of 20-spec-sections.nl.").
type $ArcRlCommitPayload :: ArcRlCommitPayload().
derive $ArcRlCommitPayload :: [eq, cmp].
note $ArcRlCommitPayload :: doc("Payload of event arc-rl-commit. The event's specification facts are the typed value $spec_event_arc_rl_commit of 20-spec-sections.nl.").
type $ArcRlCommittedPayload :: ArcRlCommittedPayload().
derive $ArcRlCommittedPayload :: [eq, cmp].
note $ArcRlCommittedPayload :: doc("Payload of event arc-rl-committed. The event's specification facts are the typed value $spec_event_arc_rl_committed of 20-spec-sections.nl.").
type $ArcRlDeployFinishedPayload :: ArcRlDeployFinishedPayload().
derive $ArcRlDeployFinishedPayload :: [eq, cmp].
note $ArcRlDeployFinishedPayload :: doc("Payload of event arc-rl-deploy-finished. The event's specification facts are the typed value $spec_event_arc_rl_deploy_finished of 20-spec-sections.nl.").
type $PlPresentedPayload :: PlPresentedPayload().
derive $PlPresentedPayload :: [eq, cmp].
note $PlPresentedPayload :: doc("Payload of event pl-presented. The event's specification facts are the typed value $spec_event_pl_presented of 20-spec-sections.nl.").
type $PlShownPayload :: PlShownPayload().
derive $PlShownPayload :: [eq, cmp].
note $PlShownPayload :: doc("Payload of event pl-shown. The event's specification facts are the typed value $spec_event_pl_shown of 20-spec-sections.nl.").
type $PlRefusedPayload :: PlRefusedPayload().
derive $PlRefusedPayload :: [eq, cmp].
note $PlRefusedPayload :: doc("Payload of event pl-refused. The event's specification facts are the typed value $spec_event_pl_refused of 20-spec-sections.nl.").
type $IwReceivedPayload :: IwReceivedPayload(key: str).
derive $IwReceivedPayload :: [eq, cmp].
note $IwReceivedPayload :: doc("Payload of event iw-received. The event's specification facts are the typed value $spec_event_iw_received of 20-spec-sections.nl.").
type $IwRunStartedPayload :: IwRunStartedPayload().
derive $IwRunStartedPayload :: [eq, cmp].
note $IwRunStartedPayload :: doc("Payload of event iw-run-started. The event's specification facts are the typed value $spec_event_iw_run_started of 20-spec-sections.nl.").
type $IwIgnoredPayload :: IwIgnoredPayload().
derive $IwIgnoredPayload :: [eq, cmp].
note $IwIgnoredPayload :: doc("Payload of event iw-ignored. The event's specification facts are the typed value $spec_event_iw_ignored of 20-spec-sections.nl.").
type $CvProposedPayload :: CvProposedPayload().
derive $CvProposedPayload :: [eq, cmp].
note $CvProposedPayload :: doc("Payload of event cv-proposed. The event's specification facts are the typed value $spec_event_cv_proposed of 20-spec-sections.nl.").
type $CvPreviewedPayload :: CvPreviewedPayload().
derive $CvPreviewedPayload :: [eq, cmp].
note $CvPreviewedPayload :: doc("Payload of event cv-previewed. The event's specification facts are the typed value $spec_event_cv_previewed of 20-spec-sections.nl.").
type $CvConfirmedPayload :: CvConfirmedPayload().
derive $CvConfirmedPayload :: [eq, cmp].
note $CvConfirmedPayload :: doc("Payload of event cv-confirmed. The event's specification facts are the typed value $spec_event_cv_confirmed of 20-spec-sections.nl.").
type $CvCancelPayload :: CvCancelPayload().
derive $CvCancelPayload :: [eq, cmp].
note $CvCancelPayload :: doc("Payload of event cv-cancel. The event's specification facts are the typed value $spec_event_cv_cancel of 20-spec-sections.nl.").
type $CvCancelledPayload :: CvCancelledPayload().
derive $CvCancelledPayload :: [eq, cmp].
note $CvCancelledPayload :: doc("Payload of event cv-cancelled. The event's specification facts are the typed value $spec_event_cv_cancelled of 20-spec-sections.nl.").
type $CvApplyRequestedPayload :: CvApplyRequestedPayload().
derive $CvApplyRequestedPayload :: [eq, cmp].
note $CvApplyRequestedPayload :: doc("Payload of event cv-apply-requested. The event's specification facts are the typed value $spec_event_cv_apply_requested of 20-spec-sections.nl.").
type $CvAppliedPayload :: CvAppliedPayload().
derive $CvAppliedPayload :: [eq, cmp].
note $CvAppliedPayload :: doc("Payload of event cv-applied. The event's specification facts are the typed value $spec_event_cv_applied of 20-spec-sections.nl.").
type $CvRefusedPayload :: CvRefusedPayload().
derive $CvRefusedPayload :: [eq, cmp].
note $CvRefusedPayload :: doc("Payload of event cv-refused. The event's specification facts are the typed value $spec_event_cv_refused of 20-spec-sections.nl.").
type $CvPermissionWithdrawnPayload :: CvPermissionWithdrawnPayload().
derive $CvPermissionWithdrawnPayload :: [eq, cmp].
note $CvPermissionWithdrawnPayload :: doc("Payload of event cv-permission-withdrawn. The event's specification facts are the typed value $spec_event_cv_permission_withdrawn of 20-spec-sections.nl.").
type $CvOperationRunPayload :: CvOperationRunPayload().
derive $CvOperationRunPayload :: [eq, cmp].
note $CvOperationRunPayload :: doc("Payload of event cv-operation-run. The event's specification facts are the typed value $spec_event_cv_operation_run of 20-spec-sections.nl.").
type $CvOperationCommittedPayload :: CvOperationCommittedPayload().
derive $CvOperationCommittedPayload :: [eq, cmp].
note $CvOperationCommittedPayload :: doc("Payload of event cv-operation-committed. The event's specification facts are the typed value $spec_event_cv_operation_committed of 20-spec-sections.nl.").
type $CvOperationRefusedPayload :: CvOperationRefusedPayload().
derive $CvOperationRefusedPayload :: [eq, cmp].
note $CvOperationRefusedPayload :: doc("Payload of event cv-operation-refused. The event's specification facts are the typed value $spec_event_cv_operation_refused of 20-spec-sections.nl.").
type $SamlResponsePayload :: SamlResponsePayload().
derive $SamlResponsePayload :: [eq, cmp].
note $SamlResponsePayload :: doc("Payload of event saml-response. The event's specification facts are the typed value $spec_event_saml_response of 20-spec-sections.nl.").
type $SamlSessionIssuedPayload :: SamlSessionIssuedPayload().
derive $SamlSessionIssuedPayload :: [eq, cmp].
note $SamlSessionIssuedPayload :: doc("Payload of event saml-session-issued. The event's specification facts are the typed value $spec_event_saml_session_issued of 20-spec-sections.nl.").
type $SamlRefusedPayload :: SamlRefusedPayload().
derive $SamlRefusedPayload :: [eq, cmp].
note $SamlRefusedPayload :: doc("Payload of event saml-refused. The event's specification facts are the typed value $spec_event_saml_refused of 20-spec-sections.nl.").
type $PwAttemptPayload :: PwAttemptPayload(guess: str, limit_key: str).
derive $PwAttemptPayload :: [eq, cmp].
note $PwAttemptPayload :: doc("Payload of event pw-attempt. The event's specification facts are the typed value $spec_event_pw_attempt of 20-spec-sections.nl.").
type $PwAcceptedPayload :: PwAcceptedPayload().
derive $PwAcceptedPayload :: [eq, cmp].
note $PwAcceptedPayload :: doc("Payload of event pw-accepted. The event's specification facts are the typed value $spec_event_pw_accepted of 20-spec-sections.nl.").
type $PwRefusedPayload :: PwRefusedPayload().
derive $PwRefusedPayload :: [eq, cmp].
note $PwRefusedPayload :: doc("Payload of event pw-refused. The event's specification facts are the typed value $spec_event_pw_refused of 20-spec-sections.nl.").
type $SrUnavailablePayload :: SrUnavailablePayload().
derive $SrUnavailablePayload :: [eq, cmp].
note $SrUnavailablePayload :: doc("Payload of event sr-unavailable. The event's specification facts are the typed value $spec_event_sr_unavailable of 20-spec-sections.nl.").
type $TcChangePayload :: TcChangePayload(hop: u64, correlation: adt(strata.types.CorrelationId, [])).
derive $TcChangePayload :: [eq, cmp].
note $TcChangePayload :: doc("Payload of event tc-change. The event's specification facts are the typed value $spec_event_tc_change of 20-spec-sections.nl.").
type $TcJobCreatedPayload :: TcJobCreatedPayload().
derive $TcJobCreatedPayload :: [eq, cmp].
note $TcJobCreatedPayload :: doc("Payload of event tc-job-created. The event's specification facts are the typed value $spec_event_tc_job_created of 20-spec-sections.nl.").
type $TcCutPayload :: TcCutPayload().
derive $TcCutPayload :: [eq, cmp].
note $TcCutPayload :: doc("Payload of event tc-cut. The event's specification facts are the typed value $spec_event_tc_cut of 20-spec-sections.nl.").
type $ErEraseCommittedPayload :: ErEraseCommittedPayload(copy_ref: adt(strata.types.Reference, [])).
derive $ErEraseCommittedPayload :: [eq, cmp].
note $ErEraseCommittedPayload :: doc("Payload of event er-erase-committed. The event's specification facts are the typed value $spec_event_er_erase_committed of 20-spec-sections.nl.").
type $ErPurgeSentPayload :: ErPurgeSentPayload(copy_ref: adt(strata.types.Reference, [])).
derive $ErPurgeSentPayload :: [eq, cmp].
note $ErPurgeSentPayload :: doc("Payload of event er-purge-sent. The event's specification facts are the typed value $spec_event_er_purge_sent of 20-spec-sections.nl.").
type $ErReadPayload :: ErReadPayload(copy_ref: adt(strata.types.Reference, [])).
derive $ErReadPayload :: [eq, cmp].
note $ErReadPayload :: doc("Payload of event er-read. The event's specification facts are the typed value $spec_event_er_read of 20-spec-sections.nl.").
type $ErServedPayload :: ErServedPayload().
derive $ErServedPayload :: [eq, cmp].
note $ErServedPayload :: doc("Payload of event er-served. The event's specification facts are the typed value $spec_event_er_served of 20-spec-sections.nl.").
type $SkShredPayload :: SkShredPayload(key_id: adt(strata.types.KeyId, [])).
derive $SkShredPayload :: [eq, cmp].
note $SkShredPayload :: doc("Payload of event sk-shred. The event's specification facts are the typed value $spec_event_sk_shred of 20-spec-sections.nl.").
type $SkDestroyedPayload :: SkDestroyedPayload().
derive $SkDestroyedPayload :: [eq, cmp].
note $SkDestroyedPayload :: doc("Payload of event sk-destroyed. The event's specification facts are the typed value $spec_event_sk_destroyed of 20-spec-sections.nl.").
type $SkReadPayload :: SkReadPayload(key_id: adt(strata.types.KeyId, [])).
derive $SkReadPayload :: [eq, cmp].
note $SkReadPayload :: doc("Payload of event sk-read. The event's specification facts are the typed value $spec_event_sk_read of 20-spec-sections.nl.").
type $SkPlainPayload :: SkPlainPayload().
derive $SkPlainPayload :: [eq, cmp].
note $SkPlainPayload :: doc("Payload of event sk-plain. The event's specification facts are the typed value $spec_event_sk_plain of 20-spec-sections.nl.").
type $SkSealedPayload :: SkSealedPayload().
derive $SkSealedPayload :: [eq, cmp].
note $SkSealedPayload :: doc("Payload of event sk-sealed. The event's specification facts are the typed value $spec_event_sk_sealed of 20-spec-sections.nl.").
type $AuAppendPayload :: AuAppendPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $AuAppendPayload :: [eq, cmp].
note $AuAppendPayload :: doc("Payload of event au-append. The event's specification facts are the typed value $spec_event_au_append of 20-spec-sections.nl.").
type $AuAppendedPayload :: AuAppendedPayload().
derive $AuAppendedPayload :: [eq, cmp].
note $AuAppendedPayload :: doc("Payload of event au-appended. The event's specification facts are the typed value $spec_event_au_appended of 20-spec-sections.nl.").
type $AuErasePayload :: AuErasePayload(tenant_id: adt(strata.types.TenantId, [])).
derive $AuErasePayload :: [eq, cmp].
note $AuErasePayload :: doc("Payload of event au-erase. The event's specification facts are the typed value $spec_event_au_erase of 20-spec-sections.nl.").
type $AuSealedPayload :: AuSealedPayload().
derive $AuSealedPayload :: [eq, cmp].
note $AuSealedPayload :: doc("Payload of event au-sealed. The event's specification facts are the typed value $spec_event_au_sealed of 20-spec-sections.nl.").
type $AhAnomalyPayload :: AhAnomalyPayload(principal_id: adt(strata.types.PrincipalId, [])).
derive $AhAnomalyPayload :: [eq, cmp].
note $AhAnomalyPayload :: doc("Payload of event ah-anomaly. The event's specification facts are the typed value $spec_event_ah_anomaly of 20-spec-sections.nl.").
type $AhHaltedPayload :: AhHaltedPayload().
derive $AhHaltedPayload :: [eq, cmp].
note $AhHaltedPayload :: doc("Payload of event ah-halted. The event's specification facts are the typed value $spec_event_ah_halted of 20-spec-sections.nl.").
type $AhOperationPayload :: AhOperationPayload(principal_id: adt(strata.types.PrincipalId, [])).
derive $AhOperationPayload :: [eq, cmp].
note $AhOperationPayload :: doc("Payload of event ah-operation. The event's specification facts are the typed value $spec_event_ah_operation of 20-spec-sections.nl.").
type $AhAppliedPayload :: AhAppliedPayload().
derive $AhAppliedPayload :: [eq, cmp].
note $AhAppliedPayload :: doc("Payload of event ah-applied. The event's specification facts are the typed value $spec_event_ah_applied of 20-spec-sections.nl.").
type $AhRefusedPayload :: AhRefusedPayload().
derive $AhRefusedPayload :: [eq, cmp].
note $AhRefusedPayload :: doc("Payload of event ah-refused. The event's specification facts are the typed value $spec_event_ah_refused of 20-spec-sections.nl.").
type $AhResumePayload :: AhResumePayload(principal_id: adt(strata.types.PrincipalId, [])).
derive $AhResumePayload :: [eq, cmp].
note $AhResumePayload :: doc("Payload of event ah-resume. The event's specification facts are the typed value $spec_event_ah_resume of 20-spec-sections.nl.").
type $SpProposedPayload :: SpProposedPayload(author: adt(strata.types.PrincipalId, []), proposal_id: adt(strata.types.ProposalId, [])).
derive $SpProposedPayload :: [eq, cmp].
note $SpProposedPayload :: doc("Payload of event sp-proposed. The event's specification facts are the typed value $spec_event_sp_proposed of 20-spec-sections.nl.").
type $SpApprovePayload :: SpApprovePayload(by: adt(strata.types.PrincipalId, []), proposal_id: adt(strata.types.ProposalId, [])).
derive $SpApprovePayload :: [eq, cmp].
note $SpApprovePayload :: doc("Payload of event sp-approve. The event's specification facts are the typed value $spec_event_sp_approve of 20-spec-sections.nl.").
type $SpClearedPayload :: SpClearedPayload().
derive $SpClearedPayload :: [eq, cmp].
note $SpClearedPayload :: doc("Payload of event sp-cleared. The event's specification facts are the typed value $spec_event_sp_cleared of 20-spec-sections.nl.").
type $SpRefusedPayload :: SpRefusedPayload().
derive $SpRefusedPayload :: [eq, cmp].
note $SpRefusedPayload :: doc("Payload of event sp-refused. The event's specification facts are the typed value $spec_event_sp_refused of 20-spec-sections.nl.").
type $TkRequestPayload :: TkRequestPayload(reader: str).
derive $TkRequestPayload :: [eq, cmp].
note $TkRequestPayload :: doc("Payload of event tk-request. The event's specification facts are the typed value $spec_event_tk_request of 20-spec-sections.nl.").
type $TkRenderedPayload :: TkRenderedPayload().
derive $TkRenderedPayload :: [eq, cmp].
note $TkRenderedPayload :: doc("Payload of event tk-rendered. The event's specification facts are the typed value $spec_event_tk_rendered of 20-spec-sections.nl.").
type $EmDuePayload :: EmDuePayload(key: str, message_id: adt(strata.types.MessageId, [])).
derive $EmDuePayload :: [eq, cmp].
note $EmDuePayload :: doc("Payload of event em-due. The event's specification facts are the typed value $spec_event_em_due of 20-spec-sections.nl.").
type $EmSubmitPayload :: EmSubmitPayload(key: str).
derive $EmSubmitPayload :: [eq, cmp].
note $EmSubmitPayload :: doc("Payload of event em-submit. The event's specification facts are the typed value $spec_event_em_submit of 20-spec-sections.nl.").
type $EmAckPayload :: EmAckPayload().
derive $EmAckPayload :: [eq, cmp].
note $EmAckPayload :: doc("Payload of event em-ack. The event's specification facts are the typed value $spec_event_em_ack of 20-spec-sections.nl.").
type $EmTimeoutPayload :: EmTimeoutPayload(message_id: adt(strata.types.MessageId, [])).
derive $EmTimeoutPayload :: [eq, cmp].
note $EmTimeoutPayload :: doc("Payload of event em-timeout. The event's specification facts are the typed value $spec_event_em_timeout of 20-spec-sections.nl.").
type $EmRecordedPayload :: EmRecordedPayload().
derive $EmRecordedPayload :: [eq, cmp].
note $EmRecordedPayload :: doc("Payload of event em-recorded. The event's specification facts are the typed value $spec_event_em_recorded of 20-spec-sections.nl.").
type $CsGreenDeployedPayload :: CsGreenDeployedPayload(environment_id: adt(strata.types.EnvironmentId, [])).
derive $CsGreenDeployedPayload :: [eq, cmp].
note $CsGreenDeployedPayload :: doc("Payload of event cs-green-deployed. The event's specification facts are the typed value $spec_event_cs_green_deployed of 20-spec-sections.nl.").
type $CsGreenVerifiedPayload :: CsGreenVerifiedPayload(environment_id: adt(strata.types.EnvironmentId, [])).
derive $CsGreenVerifiedPayload :: [eq, cmp].
note $CsGreenVerifiedPayload :: doc("Payload of event cs-green-verified. The event's specification facts are the typed value $spec_event_cs_green_verified of 20-spec-sections.nl.").
type $CsSwitchRequestedPayload :: CsSwitchRequestedPayload(environment_id: adt(strata.types.EnvironmentId, [])).
derive $CsSwitchRequestedPayload :: [eq, cmp].
note $CsSwitchRequestedPayload :: doc("Payload of event cs-switch-requested. The event's specification facts are the typed value $spec_event_cs_switch_requested of 20-spec-sections.nl.").
type $CsSwitchRefusedPayload :: CsSwitchRefusedPayload().
derive $CsSwitchRefusedPayload :: [eq, cmp].
note $CsSwitchRefusedPayload :: doc("Payload of event cs-switch-refused. The event's specification facts are the typed value $spec_event_cs_switch_refused of 20-spec-sections.nl.").
type $CsTrafficGreenPayload :: CsTrafficGreenPayload().
derive $CsTrafficGreenPayload :: [eq, cmp].
note $CsTrafficGreenPayload :: doc("Payload of event cs-traffic-green. The event's specification facts are the typed value $spec_event_cs_traffic_green of 20-spec-sections.nl.").
type $CsTrafficBluePayload :: CsTrafficBluePayload().
derive $CsTrafficBluePayload :: [eq, cmp].
note $CsTrafficBluePayload :: doc("Payload of event cs-traffic-blue. The event's specification facts are the typed value $spec_event_cs_traffic_blue of 20-spec-sections.nl.").
type $CsRollbackRequestedPayload :: CsRollbackRequestedPayload(environment_id: adt(strata.types.EnvironmentId, [])).
derive $CsRollbackRequestedPayload :: [eq, cmp].
note $CsRollbackRequestedPayload :: doc("Payload of event cs-rollback-requested. The event's specification facts are the typed value $spec_event_cs_rollback_requested of 20-spec-sections.nl.").
type $CsRequestPayload :: CsRequestPayload(environment_id: adt(strata.types.EnvironmentId, [])).
derive $CsRequestPayload :: [eq, cmp].
note $CsRequestPayload :: doc("Payload of event cs-request. The event's specification facts are the typed value $spec_event_cs_request of 20-spec-sections.nl.").
type $CsServedBluePayload :: CsServedBluePayload().
derive $CsServedBluePayload :: [eq, cmp].
note $CsServedBluePayload :: doc("Payload of event cs-served-blue. The event's specification facts are the typed value $spec_event_cs_served_blue of 20-spec-sections.nl.").
type $CsServedGreenPayload :: CsServedGreenPayload().
derive $CsServedGreenPayload :: [eq, cmp].
note $CsServedGreenPayload :: doc("Payload of event cs-served-green. The event's specification facts are the typed value $spec_event_cs_served_green of 20-spec-sections.nl.").
type $RpStageGatedPayload :: RpStageGatedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RpStageGatedPayload :: [eq, cmp].
note $RpStageGatedPayload :: doc("Payload of event rp-stage-gated. The event's specification facts are the typed value $spec_event_rp_stage_gated of 20-spec-sections.nl.").
type $RpApprovedPayload :: RpApprovedPayload(by: adt(strata.types.PrincipalId, []), release_id: adt(strata.types.ReleaseId, [])).
derive $RpApprovedPayload :: [eq, cmp].
note $RpApprovedPayload :: doc("Payload of event rp-approved. The event's specification facts are the typed value $spec_event_rp_approved of 20-spec-sections.nl.").
type $RpPromoteRequestedPayload :: RpPromoteRequestedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RpPromoteRequestedPayload :: [eq, cmp].
note $RpPromoteRequestedPayload :: doc("Payload of event rp-promote-requested. The event's specification facts are the typed value $spec_event_rp_promote_requested of 20-spec-sections.nl.").
type $RpProductionReceivedPayload :: RpProductionReceivedPayload().
derive $RpProductionReceivedPayload :: [eq, cmp].
note $RpProductionReceivedPayload :: doc("Payload of event rp-production-received. The event's specification facts are the typed value $spec_event_rp_production_received of 20-spec-sections.nl.").
type $RpPromotionRefusedPayload :: RpPromotionRefusedPayload().
derive $RpPromotionRefusedPayload :: [eq, cmp].
note $RpPromotionRefusedPayload :: doc("Payload of event rp-promotion-refused. The event's specification facts are the typed value $spec_event_rp_promotion_refused of 20-spec-sections.nl.").
type $MgStartedPayload :: MgStartedPayload(run_id: adt(strata.types.RunId, [])).
derive $MgStartedPayload :: [eq, cmp].
note $MgStartedPayload :: doc("Payload of event mg-started. The event's specification facts are the typed value $spec_event_mg_started of 20-spec-sections.nl.").
type $MgBatchRunPayload :: MgBatchRunPayload(run_id: adt(strata.types.RunId, [])).
derive $MgBatchRunPayload :: [eq, cmp].
note $MgBatchRunPayload :: doc("Payload of event mg-batch-run. The event's specification facts are the typed value $spec_event_mg_batch_run of 20-spec-sections.nl.").
type $MgDonePayload :: MgDonePayload().
derive $MgDonePayload :: [eq, cmp].
note $MgDonePayload :: doc("Payload of event mg-done. The event's specification facts are the typed value $spec_event_mg_done of 20-spec-sections.nl.").
type $MgInterruptedPayload :: MgInterruptedPayload(run_id: adt(strata.types.RunId, [])).
derive $MgInterruptedPayload :: [eq, cmp].
note $MgInterruptedPayload :: doc("Payload of event mg-interrupted. The event's specification facts are the typed value $spec_event_mg_interrupted of 20-spec-sections.nl.").
type $MgResumedPayload :: MgResumedPayload(run_id: adt(strata.types.RunId, [])).
derive $MgResumedPayload :: [eq, cmp].
note $MgResumedPayload :: doc("Payload of event mg-resumed. The event's specification facts are the typed value $spec_event_mg_resumed of 20-spec-sections.nl.").
type $TmMoveRequestedPayload :: TmMoveRequestedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmMoveRequestedPayload :: [eq, cmp].
note $TmMoveRequestedPayload :: doc("Payload of event tm-move-requested. The event's specification facts are the typed value $spec_event_tm_move_requested of 20-spec-sections.nl.").
type $TmWriteRequestedPayload :: TmWriteRequestedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmWriteRequestedPayload :: [eq, cmp].
note $TmWriteRequestedPayload :: doc("Payload of event tm-write-requested. The event's specification facts are the typed value $spec_event_tm_write_requested of 20-spec-sections.nl.").
type $TmWriteAcceptedPayload :: TmWriteAcceptedPayload().
derive $TmWriteAcceptedPayload :: [eq, cmp].
note $TmWriteAcceptedPayload :: doc("Payload of event tm-write-accepted. The event's specification facts are the typed value $spec_event_tm_write_accepted of 20-spec-sections.nl.").
type $TmWriteRefusedPayload :: TmWriteRefusedPayload().
derive $TmWriteRefusedPayload :: [eq, cmp].
note $TmWriteRefusedPayload :: doc("Payload of event tm-write-refused. The event's specification facts are the typed value $spec_event_tm_write_refused of 20-spec-sections.nl.").
type $TmFreezeRequestedPayload :: TmFreezeRequestedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmFreezeRequestedPayload :: [eq, cmp].
note $TmFreezeRequestedPayload :: doc("Payload of event tm-freeze-requested. The event's specification facts are the typed value $spec_event_tm_freeze_requested of 20-spec-sections.nl.").
type $TmHashCheckedPayload :: TmHashCheckedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmHashCheckedPayload :: [eq, cmp].
note $TmHashCheckedPayload :: doc("Payload of event tm-hash-checked. The event's specification facts are the typed value $spec_event_tm_hash_checked of 20-spec-sections.nl.").
type $TmSwitchRequestedPayload :: TmSwitchRequestedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmSwitchRequestedPayload :: [eq, cmp].
note $TmSwitchRequestedPayload :: doc("Payload of event tm-switch-requested. The event's specification facts are the typed value $spec_event_tm_switch_requested of 20-spec-sections.nl.").
type $TmDirectorySwitchedPayload :: TmDirectorySwitchedPayload().
derive $TmDirectorySwitchedPayload :: [eq, cmp].
note $TmDirectorySwitchedPayload :: doc("Payload of event tm-directory-switched. The event's specification facts are the typed value $spec_event_tm_directory_switched of 20-spec-sections.nl.").
type $TmCopyFailedPayload :: TmCopyFailedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmCopyFailedPayload :: [eq, cmp].
note $TmCopyFailedPayload :: doc("Payload of event tm-copy-failed. The event's specification facts are the typed value $spec_event_tm_copy_failed of 20-spec-sections.nl.").
type $TmMoveFailedPayload :: TmMoveFailedPayload().
derive $TmMoveFailedPayload :: [eq, cmp].
note $TmMoveFailedPayload :: doc("Payload of event tm-move-failed. The event's specification facts are the typed value $spec_event_tm_move_failed of 20-spec-sections.nl.").
type $PlIssuePayload :: PlIssuePayload().
derive $PlIssuePayload :: [eq, cmp].
note $PlIssuePayload :: doc("Payload of event pl-issue. The event's specification facts are the typed value $spec_event_pl_issue of 20-spec-sections.nl.").
type $RtPublishedPayload :: RtPublishedPayload().
derive $RtPublishedPayload :: [eq, cmp].
note $RtPublishedPayload :: doc("Payload of event rt-published. The event's specification facts are the typed value $spec_event_rt_published of 20-spec-sections.nl.").
type $TmReconcileRequestedPayload :: TmReconcileRequestedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmReconcileRequestedPayload :: [eq, cmp].
note $TmReconcileRequestedPayload :: doc("Payload of event tm-reconcile-requested. The event's specification facts are the typed value $spec_event_tm_reconcile_requested of 20-spec-sections.nl.").
type $SrcAttemptPayload :: SrcAttemptPayload(source: str, account: str, guess: str).
derive $SrcAttemptPayload :: [eq, cmp].
note $SrcAttemptPayload :: doc("Payload of event src-attempt. The event's specification facts are the typed value $spec_event_src_attempt of 20-spec-sections.nl.").
type $SrcAcceptedPayload :: SrcAcceptedPayload().
derive $SrcAcceptedPayload :: [eq, cmp].
note $SrcAcceptedPayload :: doc("Payload of event src-accepted. The event's specification facts are the typed value $spec_event_src_accepted of 20-spec-sections.nl.").
type $SrcRefusedPayload :: SrcRefusedPayload().
derive $SrcRefusedPayload :: [eq, cmp].
note $SrcRefusedPayload :: doc("Payload of event src-refused. The event's specification facts are the typed value $spec_event_src_refused of 20-spec-sections.nl.").
type $UiSessionReadPayload :: UiSessionReadPayload(authenticated: u8, person: u32).
derive $UiSessionReadPayload :: [eq, cmp].
note $UiSessionReadPayload :: doc("Payload of event ui-session-read. The event's specification facts are the typed value $spec_event_ui_session_read of 20-spec-sections.nl.").
type $UiSignedInPayload :: UiSignedInPayload().
derive $UiSignedInPayload :: [eq, cmp].
note $UiSignedInPayload :: doc("Payload of event ui-signed-in. The event's specification facts are the typed value $spec_event_ui_signed_in of 20-spec-sections.nl.").
type $UiSignedOutPayload :: UiSignedOutPayload().
derive $UiSignedOutPayload :: [eq, cmp].
note $UiSignedOutPayload :: doc("Payload of event ui-signed-out. The event's specification facts are the typed value $spec_event_ui_signed_out of 20-spec-sections.nl.").
type $UiSessionEndedPayload :: UiSessionEndedPayload().
derive $UiSessionEndedPayload :: [eq, cmp].
note $UiSessionEndedPayload :: doc("Payload of event ui-session-ended. The event's specification facts are the typed value $spec_event_ui_session_ended of 20-spec-sections.nl.").
type $UiSessionRequestedPayload :: UiSessionRequestedPayload().
derive $UiSessionRequestedPayload :: [eq, cmp].
note $UiSessionRequestedPayload :: doc("Payload of event ui-session-requested. The event's specification facts are the typed value $spec_event_ui_session_requested of 20-spec-sections.nl.").
type $UiNoticeReceivedPayload :: UiNoticeReceivedPayload(kind: str, object: str).
derive $UiNoticeReceivedPayload :: [eq, cmp].
note $UiNoticeReceivedPayload :: doc("Payload of event ui-notice-received. The event's specification facts are the typed value $spec_event_ui_notice_received of 20-spec-sections.nl.").
type $UiLiveStartPayload :: UiLiveStartPayload().
derive $UiLiveStartPayload :: [eq, cmp].
note $UiLiveStartPayload :: doc("Payload of event ui-live-start. The event's specification facts are the typed value $spec_event_ui_live_start of 20-spec-sections.nl.").
type $UiLiveWelcomePayload :: UiLiveWelcomePayload(head: u64, heartbeat_ms: u32).
derive $UiLiveWelcomePayload :: [eq, cmp].
note $UiLiveWelcomePayload :: doc("Payload of event ui-live-welcome. The event's specification facts are the typed value $spec_event_ui_live_welcome of 20-spec-sections.nl.").
type $UiLiveFramePayload :: UiLiveFramePayload(n: u64, seq: u64).
derive $UiLiveFramePayload :: [eq, cmp].
note $UiLiveFramePayload :: doc("Payload of event ui-live-frame. The event's specification facts are the typed value $spec_event_ui_live_frame of 20-spec-sections.nl.").
type $UiLivePongPayload :: UiLivePongPayload(head: u64).
derive $UiLivePongPayload :: [eq, cmp].
note $UiLivePongPayload :: doc("Payload of event ui-live-pong. The event's specification facts are the typed value $spec_event_ui_live_pong of 20-spec-sections.nl.").
type $UiLiveHeartbeatDuePayload :: UiLiveHeartbeatDuePayload().
derive $UiLiveHeartbeatDuePayload :: [eq, cmp].
note $UiLiveHeartbeatDuePayload :: doc("Payload of event ui-live-heartbeat-due. The event's specification facts are the typed value $spec_event_ui_live_heartbeat_due of 20-spec-sections.nl.").
type $UiLiveClosedPayload :: UiLiveClosedPayload().
derive $UiLiveClosedPayload :: [eq, cmp].
note $UiLiveClosedPayload :: doc("Payload of event ui-live-closed. The event's specification facts are the typed value $spec_event_ui_live_closed of 20-spec-sections.nl.").
type $UiLiveReconnectDuePayload :: UiLiveReconnectDuePayload().
derive $UiLiveReconnectDuePayload :: [eq, cmp].
note $UiLiveReconnectDuePayload :: doc("Payload of event ui-live-reconnect-due. The event's specification facts are the typed value $spec_event_ui_live_reconnect_due of 20-spec-sections.nl.").
type $UiLiveResetPayload :: UiLiveResetPayload().
derive $UiLiveResetPayload :: [eq, cmp].
note $UiLiveResetPayload :: doc("Payload of event ui-live-reset. The event's specification facts are the typed value $spec_event_ui_live_reset of 20-spec-sections.nl.").
type $UiLiveSubscribePayload :: UiLiveSubscribePayload(after: u64).
derive $UiLiveSubscribePayload :: [eq, cmp].
note $UiLiveSubscribePayload :: doc("Payload of event ui-live-subscribe. The event's specification facts are the typed value $spec_event_ui_live_subscribe of 20-spec-sections.nl.").
type $UiLiveAckPayload :: UiLiveAckPayload(n: u64).
derive $UiLiveAckPayload :: [eq, cmp].
note $UiLiveAckPayload :: doc("Payload of event ui-live-ack. The event's specification facts are the typed value $spec_event_ui_live_ack of 20-spec-sections.nl.").
type $UiLivePingPayload :: UiLivePingPayload().
derive $UiLivePingPayload :: [eq, cmp].
note $UiLivePingPayload :: doc("Payload of event ui-live-ping. The event's specification facts are the typed value $spec_event_ui_live_ping of 20-spec-sections.nl.").
type $UiLiveCloseRequestedPayload :: UiLiveCloseRequestedPayload().
derive $UiLiveCloseRequestedPayload :: [eq, cmp].
note $UiLiveCloseRequestedPayload :: doc("Payload of event ui-live-close-requested. The event's specification facts are the typed value $spec_event_ui_live_close_requested of 20-spec-sections.nl.").
type $UiFormSubmittedPayload :: UiFormSubmittedPayload(complete: u8).
derive $UiFormSubmittedPayload :: [eq, cmp].
note $UiFormSubmittedPayload :: doc("Payload of event ui-form-submitted. The event's specification facts are the typed value $spec_event_ui_form_submitted of 20-spec-sections.nl.").
type $UiFormAcceptedPayload :: UiFormAcceptedPayload().
derive $UiFormAcceptedPayload :: [eq, cmp].
note $UiFormAcceptedPayload :: doc("Payload of event ui-form-accepted. The event's specification facts are the typed value $spec_event_ui_form_accepted of 20-spec-sections.nl.").
type $UiFormRefusedPayload :: UiFormRefusedPayload().
derive $UiFormRefusedPayload :: [eq, cmp].
note $UiFormRefusedPayload :: doc("Payload of event ui-form-refused. The event's specification facts are the typed value $spec_event_ui_form_refused of 20-spec-sections.nl.").
type $UiRequestSentPayload :: UiRequestSentPayload().
derive $UiRequestSentPayload :: [eq, cmp].
note $UiRequestSentPayload :: doc("Payload of event ui-request-sent. The event's specification facts are the typed value $spec_event_ui_request_sent of 20-spec-sections.nl.").
type $EvPrincipalErasedPayload :: EvPrincipalErasedPayload(principal_id: adt(strata.types.PrincipalId, [])).
derive $EvPrincipalErasedPayload :: [eq, cmp].
note $EvPrincipalErasedPayload :: doc("Payload of event ev-principal-erased. The event's specification facts are the typed value $spec_event_ev_principal_erased of 20-spec-sections.nl.").
type $EvCredentialEndedPayload :: EvCredentialEndedPayload(credential_id: adt(strata.types.CredentialId, [])).
derive $EvCredentialEndedPayload :: [eq, cmp].
note $EvCredentialEndedPayload :: doc("Payload of event ev-credential-ended. The event's specification facts are the typed value $spec_event_ev_credential_ended of 20-spec-sections.nl.").
type $EvIdentityLinkEndedPayload :: EvIdentityLinkEndedPayload(link_id: adt(strata.types.LinkId, [])).
derive $EvIdentityLinkEndedPayload :: [eq, cmp].
note $EvIdentityLinkEndedPayload :: doc("Payload of event ev-identity-link-ended. The event's specification facts are the typed value $spec_event_ev_identity_link_ended of 20-spec-sections.nl.").
type $EvSessionRetentionElapsedPayload :: EvSessionRetentionElapsedPayload(session_id: adt(strata.types.SessionId, [])).
derive $EvSessionRetentionElapsedPayload :: [eq, cmp].
note $EvSessionRetentionElapsedPayload :: doc("Payload of event ev-session-retention-elapsed. The event's specification facts are the typed value $spec_event_ev_session_retention_elapsed of 20-spec-sections.nl.").
type $EvChallengeClosedPayload :: EvChallengeClosedPayload(challenge_id: adt(strata.types.ChallengeId, [])).
derive $EvChallengeClosedPayload :: [eq, cmp].
note $EvChallengeClosedPayload :: doc("Payload of event ev-challenge-closed. The event's specification facts are the typed value $spec_event_ev_challenge_closed of 20-spec-sections.nl.").
type $EvContentRemovedPayload :: EvContentRemovedPayload(object: adt(strata.types.ObjectTypeId, []), record_id: adt(strata.types.RecordId, [])).
derive $EvContentRemovedPayload :: [eq, cmp].
note $EvContentRemovedPayload :: doc("Payload of event ev-content-removed. The event's specification facts are the typed value $spec_event_ev_content_removed of 20-spec-sections.nl.").
type $EvRestoreWindowClosedPayload :: EvRestoreWindowClosedPayload(upto_seq: u64).
derive $EvRestoreWindowClosedPayload :: [eq, cmp].
note $EvRestoreWindowClosedPayload :: doc("Payload of event ev-restore-window-closed. The event's specification facts are the typed value $spec_event_ev_restore_window_closed of 20-spec-sections.nl.").
type $EvProposalRetentionElapsedPayload :: EvProposalRetentionElapsedPayload(proposal_id: adt(strata.types.ProposalId, [])).
derive $EvProposalRetentionElapsedPayload :: [eq, cmp].
note $EvProposalRetentionElapsedPayload :: doc("Payload of event ev-proposal-retention-elapsed. The event's specification facts are the typed value $spec_event_ev_proposal_retention_elapsed of 20-spec-sections.nl.").
type $EvConversationDeletedPayload :: EvConversationDeletedPayload(turn_id: adt(strata.types.TurnId, [])).
derive $EvConversationDeletedPayload :: [eq, cmp].
note $EvConversationDeletedPayload :: doc("Payload of event ev-conversation-deleted. The event's specification facts are the typed value $spec_event_ev_conversation_deleted of 20-spec-sections.nl.").
type $EvConsentRetentionElapsedPayload :: EvConsentRetentionElapsedPayload(consent_id: adt(strata.types.ConsentId, [])).
derive $EvConsentRetentionElapsedPayload :: [eq, cmp].
note $EvConsentRetentionElapsedPayload :: doc("Payload of event ev-consent-retention-elapsed. The event's specification facts are the typed value $spec_event_ev_consent_retention_elapsed of 20-spec-sections.nl.").
type $EvJobAttemptRetentionElapsedPayload :: EvJobAttemptRetentionElapsedPayload(job_id: adt(strata.types.JobId, [])).
derive $EvJobAttemptRetentionElapsedPayload :: [eq, cmp].
note $EvJobAttemptRetentionElapsedPayload :: doc("Payload of event ev-job-attempt-retention-elapsed. The event's specification facts are the typed value $spec_event_ev_job_attempt_retention_elapsed of 20-spec-sections.nl.").
type $EvEffectRetentionElapsedPayload :: EvEffectRetentionElapsedPayload(idempotency_key: str).
derive $EvEffectRetentionElapsedPayload :: [eq, cmp].
note $EvEffectRetentionElapsedPayload :: doc("Payload of event ev-effect-retention-elapsed. The event's specification facts are the typed value $spec_event_ev_effect_retention_elapsed of 20-spec-sections.nl.").
type $EvFileBytesUnreferencedPayload :: EvFileBytesUnreferencedPayload(content_hash: adt(strata.types.Hash, [])).
derive $EvFileBytesUnreferencedPayload :: [eq, cmp].
note $EvFileBytesUnreferencedPayload :: doc("Payload of event ev-file-bytes-unreferenced. The event's specification facts are the typed value $spec_event_ev_file_bytes_unreferenced of 20-spec-sections.nl.").
type $EvMailRetentionElapsedPayload :: EvMailRetentionElapsedPayload(message_id: adt(strata.types.MessageId, [])).
derive $EvMailRetentionElapsedPayload :: [eq, cmp].
note $EvMailRetentionElapsedPayload :: doc("Payload of event ev-mail-retention-elapsed. The event's specification facts are the typed value $spec_event_ev_mail_retention_elapsed of 20-spec-sections.nl.").
type $EvSuppressionRemovedPayload :: EvSuppressionRemovedPayload(address_hash: adt(strata.types.Hash, [])).
derive $EvSuppressionRemovedPayload :: [eq, cmp].
note $EvSuppressionRemovedPayload :: doc("Payload of event ev-suppression-removed. The event's specification facts are the typed value $spec_event_ev_suppression_removed of 20-spec-sections.nl.").
type $EvInboxItemEndedPayload :: EvInboxItemEndedPayload(item_id: adt(strata.types.Identifier, [])).
derive $EvInboxItemEndedPayload :: [eq, cmp].
note $EvInboxItemEndedPayload :: doc("Payload of event ev-inbox-item-ended. The event's specification facts are the typed value $spec_event_ev_inbox_item_ended of 20-spec-sections.nl.").
type $EvWebhookRemovedPayload :: EvWebhookRemovedPayload(subscription_id: adt(strata.types.Identifier, [])).
derive $EvWebhookRemovedPayload :: [eq, cmp].
note $EvWebhookRemovedPayload :: doc("Payload of event ev-webhook-removed. The event's specification facts are the typed value $spec_event_ev_webhook_removed of 20-spec-sections.nl.").
type $EvConnectorSecretRemovedPayload :: EvConnectorSecretRemovedPayload(secret_id: adt(strata.types.Identifier, [])).
derive $EvConnectorSecretRemovedPayload :: [eq, cmp].
note $EvConnectorSecretRemovedPayload :: doc("Payload of event ev-connector-secret-removed. The event's specification facts are the typed value $spec_event_ev_connector_secret_removed of 20-spec-sections.nl.").
type $EvDeliveryKeyRemovedPayload :: EvDeliveryKeyRemovedPayload(key_id: adt(strata.types.Identifier, [])).
derive $EvDeliveryKeyRemovedPayload :: [eq, cmp].
note $EvDeliveryKeyRemovedPayload :: doc("Payload of event ev-delivery-key-removed. The event's specification facts are the typed value $spec_event_ev_delivery_key_removed of 20-spec-sections.nl.").
type $JrPollPayload :: JrPollPayload().
derive $JrPollPayload :: [eq, cmp].
note $JrPollPayload :: doc("Payload of event jr-poll. The event's specification facts are the typed value $spec_event_jr_poll of 20-spec-sections.nl.").
type $JrAttemptFailedPayload :: JrAttemptFailedPayload(error: str).
derive $JrAttemptFailedPayload :: [eq, cmp].
note $JrAttemptFailedPayload :: doc("Payload of event jr-attempt-failed. The event's specification facts are the typed value $spec_event_jr_attempt_failed of 20-spec-sections.nl.").
type $JrAttemptSucceededPayload :: JrAttemptSucceededPayload().
derive $JrAttemptSucceededPayload :: [eq, cmp].
note $JrAttemptSucceededPayload :: doc("Payload of event jr-attempt-succeeded. The event's specification facts are the typed value $spec_event_jr_attempt_succeeded of 20-spec-sections.nl.").
type $JrCancelPayload :: JrCancelPayload().
derive $JrCancelPayload :: [eq, cmp].
note $JrCancelPayload :: doc("Payload of event jr-cancel. The event's specification facts are the typed value $spec_event_jr_cancel of 20-spec-sections.nl.").
type $JrOfferedPayload :: JrOfferedPayload().
derive $JrOfferedPayload :: [eq, cmp].
note $JrOfferedPayload :: doc("Payload of event jr-offered. The event's specification facts are the typed value $spec_event_jr_offered of 20-spec-sections.nl.").
type $JrJobFailedPayload :: JrJobFailedPayload().
derive $JrJobFailedPayload :: [eq, cmp].
note $JrJobFailedPayload :: doc("Payload of event jr-job-failed. The event's specification facts are the typed value $spec_event_jr_job_failed of 20-spec-sections.nl.").
type $ScJobCompletedPayload :: ScJobCompletedPayload().
derive $ScJobCompletedPayload :: [eq, cmp].
note $ScJobCompletedPayload :: doc("Payload of event sc-job-completed. The event's specification facts are the typed value $spec_event_sc_job_completed of 20-spec-sections.nl.").
type $ScPausePayload :: ScPausePayload().
derive $ScPausePayload :: [eq, cmp].
note $ScPausePayload :: doc("Payload of event sc-pause. The event's specification facts are the typed value $spec_event_sc_pause of 20-spec-sections.nl.").
type $ScResumePayload :: ScResumePayload().
derive $ScResumePayload :: [eq, cmp].
note $ScResumePayload :: doc("Payload of event sc-resume. The event's specification facts are the typed value $spec_event_sc_resume of 20-spec-sections.nl.").
type $ScJobCreatedPayload :: ScJobCreatedPayload().
derive $ScJobCreatedPayload :: [eq, cmp].
note $ScJobCreatedPayload :: doc("Payload of event sc-job-created. The event's specification facts are the typed value $spec_event_sc_job_created of 20-spec-sections.nl.").
type $ScCreateNextPayload :: ScCreateNextPayload().
derive $ScCreateNextPayload :: [eq, cmp].
note $ScCreateNextPayload :: doc("Payload of event sc-create-next. The event's specification facts are the typed value $spec_event_sc_create_next of 20-spec-sections.nl.").
type $TgCommitPayload :: TgCommitPayload().
derive $TgCommitPayload :: [eq, cmp].
note $TgCommitPayload :: doc("Payload of event tg-commit. The event's specification facts are the typed value $spec_event_tg_commit of 20-spec-sections.nl.").
type $TgAbortPayload :: TgAbortPayload().
derive $TgAbortPayload :: [eq, cmp].
note $TgAbortPayload :: doc("Payload of event tg-abort. The event's specification facts are the typed value $spec_event_tg_abort of 20-spec-sections.nl.").
type $TgJobsCreatedPayload :: TgJobsCreatedPayload().
derive $TgJobsCreatedPayload :: [eq, cmp].
note $TgJobsCreatedPayload :: doc("Payload of event tg-jobs-created. The event's specification facts are the typed value $spec_event_tg_jobs_created of 20-spec-sections.nl.").
type $TgCreateJobsPayload :: TgCreateJobsPayload().
derive $TgCreateJobsPayload :: [eq, cmp].
note $TgCreateJobsPayload :: doc("Payload of event tg-create-jobs. The event's specification facts are the typed value $spec_event_tg_create_jobs of 20-spec-sections.nl.").
type $LrJobDuePayload :: LrJobDuePayload().
derive $LrJobDuePayload :: [eq, cmp].
note $LrJobDuePayload :: doc("Payload of event lr-job-due. The event's specification facts are the typed value $spec_event_lr_job_due of 20-spec-sections.nl.").
type $LrUnreachablePayload :: LrUnreachablePayload().
derive $LrUnreachablePayload :: [eq, cmp].
note $LrUnreachablePayload :: doc("Payload of event lr-unreachable. The event's specification facts are the typed value $spec_event_lr_unreachable of 20-spec-sections.nl.").
type $LrReachablePayload :: LrReachablePayload().
derive $LrReachablePayload :: [eq, cmp].
note $LrReachablePayload :: doc("Payload of event lr-reachable. The event's specification facts are the typed value $spec_event_lr_reachable of 20-spec-sections.nl.").
type $LrLeaseGrantedPayload :: LrLeaseGrantedPayload().
derive $LrLeaseGrantedPayload :: [eq, cmp].
note $LrLeaseGrantedPayload :: doc("Payload of event lr-lease-granted. The event's specification facts are the typed value $spec_event_lr_lease_granted of 20-spec-sections.nl.").
type $LrLeaseSkippedPayload :: LrLeaseSkippedPayload().
derive $LrLeaseSkippedPayload :: [eq, cmp].
note $LrLeaseSkippedPayload :: doc("Payload of event lr-lease-skipped. The event's specification facts are the typed value $spec_event_lr_lease_skipped of 20-spec-sections.nl.").
type $AdBurstPayload :: AdBurstPayload(jobs: u64).
derive $AdBurstPayload :: [eq, cmp].
note $AdBurstPayload :: doc("Payload of event ad-burst. The event's specification facts are the typed value $spec_event_ad_burst of 20-spec-sections.nl.").
type $AdTickPayload :: AdTickPayload().
derive $AdTickPayload :: [eq, cmp].
note $AdTickPayload :: doc("Payload of event ad-tick. The event's specification facts are the typed value $spec_event_ad_tick of 20-spec-sections.nl.").
type $AdOtherDuePayload :: AdOtherDuePayload().
derive $AdOtherDuePayload :: [eq, cmp].
note $AdOtherDuePayload :: doc("Payload of event ad-other-due. The event's specification facts are the typed value $spec_event_ad_other_due of 20-spec-sections.nl.").
type $AdOtherStartedPayload :: AdOtherStartedPayload().
derive $AdOtherStartedPayload :: [eq, cmp].
note $AdOtherStartedPayload :: doc("Payload of event ad-other-started. The event's specification facts are the typed value $spec_event_ad_other_started of 20-spec-sections.nl.").
type $WkScanPayload :: WkScanPayload(awake: bool).
derive $WkScanPayload :: [eq, cmp].
note $WkScanPayload :: doc("Payload of event wk-scan. The event's specification facts are the typed value $spec_event_wk_scan of 20-spec-sections.nl.").
type $WkQueryPayload :: WkQueryPayload().
derive $WkQueryPayload :: [eq, cmp].
note $WkQueryPayload :: doc("Payload of event wk-query. The event's specification facts are the typed value $spec_event_wk_query of 20-spec-sections.nl.").
type $BkProcessPayload :: BkProcessPayload(ok: bool).
derive $BkProcessPayload :: [eq, cmp].
note $BkProcessPayload :: doc("Payload of event bk-process. The event's specification facts are the typed value $spec_event_bk_process of 20-spec-sections.nl.").
type $BkInterruptPayload :: BkInterruptPayload().
derive $BkInterruptPayload :: [eq, cmp].
note $BkInterruptPayload :: doc("Payload of event bk-interrupt. The event's specification facts are the typed value $spec_event_bk_interrupt of 20-spec-sections.nl.").
type $BkResumePayload :: BkResumePayload().
derive $BkResumePayload :: [eq, cmp].
note $BkResumePayload :: doc("Payload of event bk-resume. The event's specification facts are the typed value $spec_event_bk_resume of 20-spec-sections.nl.").
type $BkOutcomeRecordedPayload :: BkOutcomeRecordedPayload().
derive $BkOutcomeRecordedPayload :: [eq, cmp].
note $BkOutcomeRecordedPayload :: doc("Payload of event bk-outcome-recorded. The event's specification facts are the typed value $spec_event_bk_outcome_recorded of 20-spec-sections.nl.").
type $WdSavePayload :: WdSavePayload().
derive $WdSavePayload :: [eq, cmp].
note $WdSavePayload :: doc("Payload of event wd-save. The event's specification facts are the typed value $spec_event_wd_save of 20-spec-sections.nl.").
type $WdMigratePayload :: WdMigratePayload(version: u64).
derive $WdMigratePayload :: [eq, cmp].
note $WdMigratePayload :: doc("Payload of event wd-migrate. The event's specification facts are the typed value $spec_event_wd_migrate of 20-spec-sections.nl.").
type $WaProjectPayload :: WaProjectPayload().
derive $WaProjectPayload :: [eq, cmp].
note $WaProjectPayload :: doc("Payload of event wa-project. The event's specification facts are the typed value $spec_event_wa_project of 20-spec-sections.nl.").
type $WaActivatePayload :: WaActivatePayload(inCatalogue: bool).
derive $WaActivatePayload :: [eq, cmp].
note $WaActivatePayload :: doc("Payload of event wa-activate. The event's specification facts are the typed value $spec_event_wa_activate of 20-spec-sections.nl.").
type $WaActivatedPayload :: WaActivatedPayload().
derive $WaActivatedPayload :: [eq, cmp].
note $WaActivatedPayload :: doc("Payload of event wa-activated. The event's specification facts are the typed value $spec_event_wa_activated of 20-spec-sections.nl.").
type $WaRefusedPayload :: WaRefusedPayload().
derive $WaRefusedPayload :: [eq, cmp].
note $WaRefusedPayload :: doc("Payload of event wa-refused. The event's specification facts are the typed value $spec_event_wa_refused of 20-spec-sections.nl.").
type $TiReviewPayload :: TiReviewPayload().
derive $TiReviewPayload :: [eq, cmp].
note $TiReviewPayload :: doc("Payload of event ti-review. The event's specification facts are the typed value $spec_event_ti_review of 20-spec-sections.nl.").
type $TiInstallPayload :: TiInstallPayload().
derive $TiInstallPayload :: [eq, cmp].
note $TiInstallPayload :: doc("Payload of event ti-install. The event's specification facts are the typed value $spec_event_ti_install of 20-spec-sections.nl.").
type $TiTemplateInstalledPayload :: TiTemplateInstalledPayload().
derive $TiTemplateInstalledPayload :: [eq, cmp].
note $TiTemplateInstalledPayload :: doc("Payload of event ti-template-installed. The event's specification facts are the typed value $spec_event_ti_template_installed of 20-spec-sections.nl.").
type $TiRefusedPayload :: TiRefusedPayload().
derive $TiRefusedPayload :: [eq, cmp].
note $TiRefusedPayload :: doc("Payload of event ti-refused. The event's specification facts are the typed value $spec_event_ti_refused of 20-spec-sections.nl.").
type $WrAdvancePayload :: WrAdvancePayload().
derive $WrAdvancePayload :: [eq, cmp].
note $WrAdvancePayload :: doc("Payload of event wr-advance. The event's specification facts are the typed value $spec_event_wr_advance of 20-spec-sections.nl.").
type $WrRestartPayload :: WrRestartPayload().
derive $WrRestartPayload :: [eq, cmp].
note $WrRestartPayload :: doc("Payload of event wr-restart. The event's specification facts are the typed value $spec_event_wr_restart of 20-spec-sections.nl.").
type $WrRunFinishedPayload :: WrRunFinishedPayload().
derive $WrRunFinishedPayload :: [eq, cmp].
note $WrRunFinishedPayload :: doc("Payload of event wr-run-finished. The event's specification facts are the typed value $spec_event_wr_run_finished of 20-spec-sections.nl.").
type $WcStepDonePayload :: WcStepDonePayload().
derive $WcStepDonePayload :: [eq, cmp].
note $WcStepDonePayload :: doc("Payload of event wc-step-done. The event's specification facts are the typed value $spec_event_wc_step_done of 20-spec-sections.nl.").
type $WcStepFailedPayload :: WcStepFailedPayload().
derive $WcStepFailedPayload :: [eq, cmp].
note $WcStepFailedPayload :: doc("Payload of event wc-step-failed. The event's specification facts are the typed value $spec_event_wc_step_failed of 20-spec-sections.nl.").
type $WcCompensatePayload :: WcCompensatePayload(step: u64).
derive $WcCompensatePayload :: [eq, cmp].
note $WcCompensatePayload :: doc("Payload of event wc-compensate. The event's specification facts are the typed value $spec_event_wc_compensate of 20-spec-sections.nl.").
type $WcCompensationFinishedPayload :: WcCompensationFinishedPayload().
derive $WcCompensationFinishedPayload :: [eq, cmp].
note $WcCompensationFinishedPayload :: doc("Payload of event wc-compensation-finished. The event's specification facts are the typed value $spec_event_wc_compensation_finished of 20-spec-sections.nl.").
type $WpApprovePayload :: WpApprovePayload(permitted: bool).
derive $WpApprovePayload :: [eq, cmp].
note $WpApprovePayload :: doc("Payload of event wp-approve. The event's specification facts are the typed value $spec_event_wp_approve of 20-spec-sections.nl.").
type $WpRunContinuedPayload :: WpRunContinuedPayload().
derive $WpRunContinuedPayload :: [eq, cmp].
note $WpRunContinuedPayload :: doc("Payload of event wp-run-continued. The event's specification facts are the typed value $spec_event_wp_run_continued of 20-spec-sections.nl.").
type $WpApprovalRefusedPayload :: WpApprovalRefusedPayload().
derive $WpApprovalRefusedPayload :: [eq, cmp].
note $WpApprovalRefusedPayload :: doc("Payload of event wp-approval-refused. The event's specification facts are the typed value $spec_event_wp_approval_refused of 20-spec-sections.nl.").
type $NiEvaluatePayload :: NiEvaluatePayload(named: bool).
derive $NiEvaluatePayload :: [eq, cmp].
note $NiEvaluatePayload :: doc("Payload of event ni-evaluate. The event's specification facts are the typed value $spec_event_ni_evaluate of 20-spec-sections.nl.").
type $NiItemDeliveredPayload :: NiItemDeliveredPayload().
derive $NiItemDeliveredPayload :: [eq, cmp].
note $NiItemDeliveredPayload :: doc("Payload of event ni-item-delivered. The event's specification facts are the typed value $spec_event_ni_item_delivered of 20-spec-sections.nl.").
type $CsCommitPayload :: CsCommitPayload().
derive $CsCommitPayload :: [eq, cmp].
note $CsCommitPayload :: doc("Payload of event cs-commit. The event's specification facts are the typed value $spec_event_cs_commit of 20-spec-sections.nl.").
type $CsAbortPayload :: CsAbortPayload().
derive $CsAbortPayload :: [eq, cmp].
note $CsAbortPayload :: doc("Payload of event cs-abort. The event's specification facts are the typed value $spec_event_cs_abort of 20-spec-sections.nl.").
type $CsRunnerPollPayload :: CsRunnerPollPayload().
derive $CsRunnerPollPayload :: [eq, cmp].
note $CsRunnerPollPayload :: doc("Payload of event cs-runner-poll. The event's specification facts are the typed value $spec_event_cs_runner_poll of 20-spec-sections.nl.").
type $CsCallMadePayload :: CsCallMadePayload().
derive $CsCallMadePayload :: [eq, cmp].
note $CsCallMadePayload :: doc("Payload of event cs-call-made. The event's specification facts are the typed value $spec_event_cs_call_made of 20-spec-sections.nl.").
type $OcRequestPayload :: OcRequestPayload(net: str).
derive $OcRequestPayload :: [eq, cmp].
note $OcRequestPayload :: doc("Payload of event oc-request. The event's specification facts are the typed value $spec_event_oc_request of 20-spec-sections.nl.").
type $OcRedirectPayload :: OcRedirectPayload(net: str).
derive $OcRedirectPayload :: [eq, cmp].
note $OcRedirectPayload :: doc("Payload of event oc-redirect. The event's specification facts are the typed value $spec_event_oc_redirect of 20-spec-sections.nl.").
type $OcChunkPayload :: OcChunkPayload(bytes: u64).
derive $OcChunkPayload :: [eq, cmp].
note $OcChunkPayload :: doc("Payload of event oc-chunk. The event's specification facts are the typed value $spec_event_oc_chunk of 20-spec-sections.nl.").
type $OcTimeoutPayload :: OcTimeoutPayload().
derive $OcTimeoutPayload :: [eq, cmp].
note $OcTimeoutPayload :: doc("Payload of event oc-timeout. The event's specification facts are the typed value $spec_event_oc_timeout of 20-spec-sections.nl.").
type $OcConnectedPayload :: OcConnectedPayload().
derive $OcConnectedPayload :: [eq, cmp].
note $OcConnectedPayload :: doc("Payload of event oc-connected. The event's specification facts are the typed value $spec_event_oc_connected of 20-spec-sections.nl.").
type $OcRefusedPayload :: OcRefusedPayload().
derive $OcRefusedPayload :: [eq, cmp].
note $OcRefusedPayload :: doc("Payload of event oc-refused. The event's specification facts are the typed value $spec_event_oc_refused of 20-spec-sections.nl.").
type $OcEndedSizePayload :: OcEndedSizePayload().
derive $OcEndedSizePayload :: [eq, cmp].
note $OcEndedSizePayload :: doc("Payload of event oc-ended-size. The event's specification facts are the typed value $spec_event_oc_ended_size of 20-spec-sections.nl.").
type $OcEndedTimePayload :: OcEndedTimePayload().
derive $OcEndedTimePayload :: [eq, cmp].
note $OcEndedTimePayload :: doc("Payload of event oc-ended-time. The event's specification facts are the typed value $spec_event_oc_ended_time of 20-spec-sections.nl.").
type $WhSendPayload :: WhSendPayload(subscription: str).
derive $WhSendPayload :: [eq, cmp].
note $WhSendPayload :: doc("Payload of event wh-send. The event's specification facts are the typed value $spec_event_wh_send of 20-spec-sections.nl.").
type $WhResponsePayload :: WhResponsePayload(status: u32).
derive $WhResponsePayload :: [eq, cmp].
note $WhResponsePayload :: doc("Payload of event wh-response. The event's specification facts are the typed value $spec_event_wh_response of 20-spec-sections.nl.").
type $WhPostedPayload :: WhPostedPayload().
derive $WhPostedPayload :: [eq, cmp].
note $WhPostedPayload :: doc("Payload of event wh-posted. The event's specification facts are the typed value $spec_event_wh_posted of 20-spec-sections.nl.").
type $SpSavePayload :: SpSavePayload().
derive $SpSavePayload :: [eq, cmp].
note $SpSavePayload :: doc("Payload of event sp-save. The event's specification facts are the typed value $spec_event_sp_save of 20-spec-sections.nl.").
type $SpJobRunPayload :: SpJobRunPayload().
derive $SpJobRunPayload :: [eq, cmp].
note $SpJobRunPayload :: doc("Payload of event sp-job-run. The event's specification facts are the typed value $spec_event_sp_job_run of 20-spec-sections.nl.").
type $SpRecordPublishedPayload :: SpRecordPublishedPayload().
derive $SpRecordPublishedPayload :: [eq, cmp].
note $SpRecordPublishedPayload :: doc("Payload of event sp-record-published. The event's specification facts are the typed value $spec_event_sp_record_published of 20-spec-sections.nl.").
type $IsReceivedPayload :: IsReceivedPayload(valid: bool).
derive $IsReceivedPayload :: [eq, cmp].
note $IsReceivedPayload :: doc("Payload of event is-received. The event's specification facts are the typed value $spec_event_is_received of 20-spec-sections.nl.").
type $IsRunStartedPayload :: IsRunStartedPayload().
derive $IsRunStartedPayload :: [eq, cmp].
note $IsRunStartedPayload :: doc("Payload of event is-run-started. The event's specification facts are the typed value $spec_event_is_run_started of 20-spec-sections.nl.").
type $IsRejectedPayload :: IsRejectedPayload().
derive $IsRejectedPayload :: [eq, cmp].
note $IsRejectedPayload :: doc("Payload of event is-rejected. The event's specification facts are the typed value $spec_event_is_rejected of 20-spec-sections.nl.").
type $MeCommitPayload :: MeCommitPayload().
derive $MeCommitPayload :: [eq, cmp].
note $MeCommitPayload :: doc("Payload of event me-commit. The event's specification facts are the typed value $spec_event_me_commit of 20-spec-sections.nl.").
type $MeAbortPayload :: MeAbortPayload().
derive $MeAbortPayload :: [eq, cmp].
note $MeAbortPayload :: doc("Payload of event me-abort. The event's specification facts are the typed value $spec_event_me_abort of 20-spec-sections.nl.").
type $MeJobCreatedPayload :: MeJobCreatedPayload().
derive $MeJobCreatedPayload :: [eq, cmp].
note $MeJobCreatedPayload :: doc("Payload of event me-job-created. The event's specification facts are the typed value $spec_event_me_job_created of 20-spec-sections.nl.").
type $MeCreateJobPayload :: MeCreateJobPayload().
derive $MeCreateJobPayload :: [eq, cmp].
note $MeCreateJobPayload :: doc("Payload of event me-create-job. The event's specification facts are the typed value $spec_event_me_create_job of 20-spec-sections.nl.").
type $MtAttemptPayload :: MtAttemptPayload(result: str, link: bool, expiresAt: adt(strata.types.Timestamp, []), reason: str).
derive $MtAttemptPayload :: [eq, cmp].
note $MtAttemptPayload :: doc("Payload of event mt-attempt. The event's specification facts are the typed value $spec_event_mt_attempt of 20-spec-sections.nl.").
type $MtCredentialReadPayload :: MtCredentialReadPayload().
derive $MtCredentialReadPayload :: [eq, cmp].
note $MtCredentialReadPayload :: doc("Payload of event mt-credential-read. The event's specification facts are the typed value $spec_event_mt_credential_read of 20-spec-sections.nl.").
type $MtMessageSentPayload :: MtMessageSentPayload().
derive $MtMessageSentPayload :: [eq, cmp].
note $MtMessageSentPayload :: doc("Payload of event mt-message-sent. The event's specification facts are the typed value $spec_event_mt_message_sent of 20-spec-sections.nl.").
type $MtMessageFailedPayload :: MtMessageFailedPayload().
derive $MtMessageFailedPayload :: [eq, cmp].
note $MtMessageFailedPayload :: doc("Payload of event mt-message-failed. The event's specification facts are the typed value $spec_event_mt_message_failed of 20-spec-sections.nl.").
type $MtMessageDiscardedPayload :: MtMessageDiscardedPayload().
derive $MtMessageDiscardedPayload :: [eq, cmp].
note $MtMessageDiscardedPayload :: doc("Payload of event mt-message-discarded. The event's specification facts are the typed value $spec_event_mt_message_discarded of 20-spec-sections.nl.").
type $MqReleasePayload :: MqReleasePayload(tenant: str, signin: bool).
derive $MqReleasePayload :: [eq, cmp].
note $MqReleasePayload :: doc("Payload of event mq-release. The event's specification facts are the typed value $spec_event_mq_release of 20-spec-sections.nl.").
type $MqSentPayload :: MqSentPayload().
derive $MqSentPayload :: [eq, cmp].
note $MqSentPayload :: doc("Payload of event mq-sent. The event's specification facts are the typed value $spec_event_mq_sent of 20-spec-sections.nl.").
type $MqHeldPayload :: MqHeldPayload().
derive $MqHeldPayload :: [eq, cmp].
note $MqHeldPayload :: doc("Payload of event mq-held. The event's specification facts are the typed value $spec_event_mq_held of 20-spec-sections.nl.").
type $MpConfigurePayload :: MpConfigurePayload(provider: str).
derive $MpConfigurePayload :: [eq, cmp].
note $MpConfigurePayload :: doc("Payload of event mp-configure. The event's specification facts are the typed value $spec_event_mp_configure of 20-spec-sections.nl.").
type $MpSendPayload :: MpSendPayload().
derive $MpSendPayload :: [eq, cmp].
note $MpSendPayload :: doc("Payload of event mp-send. The event's specification facts are the typed value $spec_event_mp_send of 20-spec-sections.nl.").
type $MpPostedPayload :: MpPostedPayload().
derive $MpPostedPayload :: [eq, cmp].
note $MpPostedPayload :: doc("Payload of event mp-posted. The event's specification facts are the typed value $spec_event_mp_posted of 20-spec-sections.nl.").
type $MrReadPayload :: MrReadPayload(permitted: bool).
derive $MrReadPayload :: [eq, cmp].
note $MrReadPayload :: doc("Payload of event mr-read. The event's specification facts are the typed value $spec_event_mr_read of 20-spec-sections.nl.").
type $MrStateReturnedPayload :: MrStateReturnedPayload().
derive $MrStateReturnedPayload :: [eq, cmp].
note $MrStateReturnedPayload :: doc("Payload of event mr-state-returned. The event's specification facts are the typed value $spec_event_mr_state_returned of 20-spec-sections.nl.").
type $MrDeniedPayload :: MrDeniedPayload().
derive $MrDeniedPayload :: [eq, cmp].
note $MrDeniedPayload :: doc("Payload of event mr-denied. The event's specification facts are the typed value $spec_event_mr_denied of 20-spec-sections.nl.").
type $SdVerifyPayload :: SdVerifyPayload(dnsOk: bool).
derive $SdVerifyPayload :: [eq, cmp].
note $SdVerifyPayload :: doc("Payload of event sd-verify. The event's specification facts are the typed value $spec_event_sd_verify of 20-spec-sections.nl.").
type $SdSendPayload :: SdSendPayload().
derive $SdSendPayload :: [eq, cmp].
note $SdSendPayload :: doc("Payload of event sd-send. The event's specification facts are the typed value $spec_event_sd_send of 20-spec-sections.nl.").
type $SdSentPlatformPayload :: SdSentPlatformPayload().
derive $SdSentPlatformPayload :: [eq, cmp].
note $SdSentPlatformPayload :: doc("Payload of event sd-sent-platform. The event's specification facts are the typed value $spec_event_sd_sent_platform of 20-spec-sections.nl.").
type $SdSentTenantPayload :: SdSentTenantPayload().
derive $SdSentTenantPayload :: [eq, cmp].
note $SdSentTenantPayload :: doc("Payload of event sd-sent-tenant. The event's specification facts are the typed value $spec_event_sd_sent_tenant of 20-spec-sections.nl.").
type $RdRenderPayload :: RdRenderPayload(hasMarkup: bool).
derive $RdRenderPayload :: [eq, cmp].
note $RdRenderPayload :: doc("Payload of event rd-render. The event's specification facts are the typed value $spec_event_rd_render of 20-spec-sections.nl.").
type $RdRenderedPayload :: RdRenderedPayload().
derive $RdRenderedPayload :: [eq, cmp].
note $RdRenderedPayload :: doc("Payload of event rd-rendered. The event's specification facts are the typed value $spec_event_rd_rendered of 20-spec-sections.nl.").
type $DrReportPayload :: DrReportPayload(kind: str, valid: bool).
derive $DrReportPayload :: [eq, cmp].
note $DrReportPayload :: doc("Payload of event dr-report. The event's specification facts are the typed value $spec_event_dr_report of 20-spec-sections.nl.").
type $DrSuppressedPayload :: DrSuppressedPayload().
derive $DrSuppressedPayload :: [eq, cmp].
note $DrSuppressedPayload :: doc("Payload of event dr-suppressed. The event's specification facts are the typed value $spec_event_dr_suppressed of 20-spec-sections.nl.").
type $DrRejectedPayload :: DrRejectedPayload().
derive $DrRejectedPayload :: [eq, cmp].
note $DrRejectedPayload :: doc("Payload of event dr-rejected. The event's specification facts are the typed value $spec_event_dr_rejected of 20-spec-sections.nl.").
type $AmSendPayload :: AmSendPayload(audience: bool).
derive $AmSendPayload :: [eq, cmp].
note $AmSendPayload :: doc("Payload of event am-send. The event's specification facts are the typed value $spec_event_am_send of 20-spec-sections.nl.").
type $AmClickPayload :: AmClickPayload(signedIn: bool).
derive $AmClickPayload :: [eq, cmp].
note $AmClickPayload :: doc("Payload of event am-click. The event's specification facts are the typed value $spec_event_am_click of 20-spec-sections.nl.").
type $AmSentPayload :: AmSentPayload().
derive $AmSentPayload :: [eq, cmp].
note $AmSentPayload :: doc("Payload of event am-sent. The event's specification facts are the typed value $spec_event_am_sent of 20-spec-sections.nl.").
type $AmUnsubscribedPayload :: AmUnsubscribedPayload().
derive $AmUnsubscribedPayload :: [eq, cmp].
note $AmUnsubscribedPayload :: doc("Payload of event am-unsubscribed. The event's specification facts are the typed value $spec_event_am_unsubscribed of 20-spec-sections.nl.").
type $UiLiveResyncPayload :: UiLiveResyncPayload(head: u64).
derive $UiLiveResyncPayload :: [eq, cmp].
note $UiLiveResyncPayload :: doc("Payload of event ui-live-resync. The event's specification facts are the typed value $spec_event_ui_live_resync of 20-spec-sections.nl.").
type $TenantCreatedPayload :: TenantCreatedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), name: str).
derive $TenantCreatedPayload :: [eq, cmp].
note $TenantCreatedPayload :: doc("Payload of event tenant-created. The event's specification facts are the typed value $spec_event_tenant_created of 20-spec-sections.nl.").
type $SchemaChangedPayload :: SchemaChangedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), version: adt(strata.types.SchemaVersion, []), changes: u64, grandfathered: u64).
derive $SchemaChangedPayload :: [eq, cmp].
note $SchemaChangedPayload :: doc("Payload of event schema-changed. The event's specification facts are the typed value $spec_event_schema_changed of 20-spec-sections.nl.").
type $MemberChangedPayload :: MemberChangedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), principal: adt(strata.types.PrincipalId, []), roles: array(str)).
derive $MemberChangedPayload :: [eq, cmp].
note $MemberChangedPayload :: doc("Payload of event member-changed. The event's specification facts are the typed value $spec_event_member_changed of 20-spec-sections.nl.").
type $RecordCreatedPayload :: RecordCreatedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.RecordId, []), version: u64, fields: adt(strata.types.EventBody, [])).
note $RecordCreatedPayload :: doc("Payload of event record-created. The event's specification facts are the typed value $spec_event_record_created of 20-spec-sections.nl.").
type $RecordUpdatedPayload :: RecordUpdatedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.RecordId, []), version: u64, transition: option(option(str)), before: adt(strata.types.EventBody, []), after: adt(strata.types.EventBody, [])).
note $RecordUpdatedPayload :: doc("Payload of event record-updated. The event's specification facts are the typed value $spec_event_record_updated of 20-spec-sections.nl.").
type $RecordDeletedPayload :: RecordDeletedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.RecordId, []), before: adt(strata.types.EventBody, [])).
note $RecordDeletedPayload :: doc("Payload of event record-deleted. The event's specification facts are the typed value $spec_event_record_deleted of 20-spec-sections.nl.").
type $SessionStartedPayload :: SessionStartedPayload(tenant: adt(strata.types.TenantId, []), session: adt(strata.types.SessionId, []), principal: adt(strata.types.PrincipalId, []), method: adt(strata.types.CredentialKind, []), token: adt(strata.types.SessionToken, []), csrf_token: adt(strata.types.Secret, [])).
note $SessionStartedPayload :: doc("Payload of event session-started. The event's specification facts are the typed value $spec_event_session_started of 20-spec-sections.nl.").
type $SessionEndedPayload :: SessionEndedPayload(tenant: adt(strata.types.TenantId, []), session: adt(strata.types.SessionId, [])).
derive $SessionEndedPayload :: [eq, cmp].
note $SessionEndedPayload :: doc("Payload of event session-ended. The event's specification facts are the typed value $spec_event_session_ended of 20-spec-sections.nl.").
type $JrCreatedPayload :: JrCreatedPayload().
derive $JrCreatedPayload :: [eq, cmp].
note $JrCreatedPayload :: doc("Payload of event jr-created. The event's specification facts are the typed value $spec_event_jr_created of 20-spec-sections.nl.").
type $TsWriteRequestedPayload :: TsWriteRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TsWriteRequestedPayload :: [eq, cmp].
note $TsWriteRequestedPayload :: doc("Payload of event ts-write-requested. The event's specification facts are the typed value $spec_event_ts_write_requested of 20-spec-sections.nl.").
type $TsPlanChosenPayload :: TsPlanChosenPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TsPlanChosenPayload :: [eq, cmp].
note $TsPlanChosenPayload :: doc("Payload of event ts-plan-chosen. The event's specification facts are the typed value $spec_event_ts_plan_chosen of 20-spec-sections.nl.").
type $TsTrialEndedPayload :: TsTrialEndedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TsTrialEndedPayload :: [eq, cmp].
note $TsTrialEndedPayload :: doc("Payload of event ts-trial-ended. The event's specification facts are the typed value $spec_event_ts_trial_ended of 20-spec-sections.nl.").
type $TsWriteAcceptedPayload :: TsWriteAcceptedPayload().
derive $TsWriteAcceptedPayload :: [eq, cmp].
note $TsWriteAcceptedPayload :: doc("Payload of event ts-write-accepted. The event's specification facts are the typed value $spec_event_ts_write_accepted of 20-spec-sections.nl.").
type $TsWriteRefusedPayload :: TsWriteRefusedPayload().
derive $TsWriteRefusedPayload :: [eq, cmp].
note $TsWriteRefusedPayload :: doc("Payload of event ts-write-refused. The event's specification facts are the typed value $spec_event_ts_write_refused of 20-spec-sections.nl.").
type $TsTenantSuspendedPayload :: TsTenantSuspendedPayload().
derive $TsTenantSuspendedPayload :: [eq, cmp].
note $TsTenantSuspendedPayload :: doc("Payload of event ts-tenant-suspended. The event's specification facts are the typed value $spec_event_ts_tenant_suspended of 20-spec-sections.nl.").
type $WqWriteRequestedPayload :: WqWriteRequestedPayload(tenant_id: adt(strata.types.TenantId, []), kind: str).
derive $WqWriteRequestedPayload :: [eq, cmp].
note $WqWriteRequestedPayload :: doc("Payload of event wq-write-requested. The event's specification facts are the typed value $spec_event_wq_write_requested of 20-spec-sections.nl.").
type $WqWriteAcceptedPayload :: WqWriteAcceptedPayload().
derive $WqWriteAcceptedPayload :: [eq, cmp].
note $WqWriteAcceptedPayload :: doc("Payload of event wq-write-accepted. The event's specification facts are the typed value $spec_event_wq_write_accepted of 20-spec-sections.nl.").
type $WqRefusedRecordsPayload :: WqRefusedRecordsPayload().
derive $WqRefusedRecordsPayload :: [eq, cmp].
note $WqRefusedRecordsPayload :: doc("Payload of event wq-refused-records. The event's specification facts are the typed value $spec_event_wq_refused_records of 20-spec-sections.nl.").
type $WqRefusedFilesPayload :: WqRefusedFilesPayload().
derive $WqRefusedFilesPayload :: [eq, cmp].
note $WqRefusedFilesPayload :: doc("Payload of event wq-refused-files. The event's specification facts are the typed value $spec_event_wq_refused_files of 20-spec-sections.nl.").
type $PcChangeRequestedPayload :: PcChangeRequestedPayload(tenant_id: adt(strata.types.TenantId, []), recordsLimit: u64, filesLimit: u64).
derive $PcChangeRequestedPayload :: [eq, cmp].
note $PcChangeRequestedPayload :: doc("Payload of event pc-change-requested. The event's specification facts are the typed value $spec_event_pc_change_requested of 20-spec-sections.nl.").
type $PcPlanChangedPayload :: PcPlanChangedPayload().
derive $PcPlanChangedPayload :: [eq, cmp].
note $PcPlanChangedPayload :: doc("Payload of event pc-plan-changed. The event's specification facts are the typed value $spec_event_pc_plan_changed of 20-spec-sections.nl.").
type $PcRefusedRecordsPayload :: PcRefusedRecordsPayload().
derive $PcRefusedRecordsPayload :: [eq, cmp].
note $PcRefusedRecordsPayload :: doc("Payload of event pc-refused-records. The event's specification facts are the typed value $spec_event_pc_refused_records of 20-spec-sections.nl.").
type $PcRefusedFilesPayload :: PcRefusedFilesPayload().
derive $PcRefusedFilesPayload :: [eq, cmp].
note $PcRefusedFilesPayload :: doc("Payload of event pc-refused-files. The event's specification facts are the typed value $spec_event_pc_refused_files of 20-spec-sections.nl.").
type $CqConnectionRequestedPayload :: CqConnectionRequestedPayload(tenant: str).
derive $CqConnectionRequestedPayload :: [eq, cmp].
note $CqConnectionRequestedPayload :: doc("Payload of event cq-connection-requested. The event's specification facts are the typed value $spec_event_cq_connection_requested of 20-spec-sections.nl.").
type $CqServedPayload :: CqServedPayload().
derive $CqServedPayload :: [eq, cmp].
note $CqServedPayload :: doc("Payload of event cq-served. The event's specification facts are the typed value $spec_event_cq_served of 20-spec-sections.nl.").
type $CqThrottledPayload :: CqThrottledPayload().
derive $CqThrottledPayload :: [eq, cmp].
note $CqThrottledPayload :: doc("Payload of event cq-throttled. The event's specification facts are the typed value $spec_event_cq_throttled of 20-spec-sections.nl.").
type $BcIssueRequestedPayload :: BcIssueRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $BcIssueRequestedPayload :: [eq, cmp].
note $BcIssueRequestedPayload :: doc("Payload of event bc-issue-requested. The event's specification facts are the typed value $spec_event_bc_issue_requested of 20-spec-sections.nl.").
type $BcPresentedPayload :: BcPresentedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $BcPresentedPayload :: [eq, cmp].
note $BcPresentedPayload :: doc("Payload of event bc-presented. The event's specification facts are the typed value $spec_event_bc_presented of 20-spec-sections.nl.").
type $BcExpiryReachedPayload :: BcExpiryReachedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $BcExpiryReachedPayload :: [eq, cmp].
note $BcExpiryReachedPayload :: doc("Payload of event bc-expiry-reached. The event's specification facts are the typed value $spec_event_bc_expiry_reached of 20-spec-sections.nl.").
type $BcCredentialIssuedPayload :: BcCredentialIssuedPayload().
derive $BcCredentialIssuedPayload :: [eq, cmp].
note $BcCredentialIssuedPayload :: doc("Payload of event bc-credential-issued. The event's specification facts are the typed value $spec_event_bc_credential_issued of 20-spec-sections.nl.").
type $BcAcceptedPayload :: BcAcceptedPayload().
derive $BcAcceptedPayload :: [eq, cmp].
note $BcAcceptedPayload :: doc("Payload of event bc-accepted. The event's specification facts are the typed value $spec_event_bc_accepted of 20-spec-sections.nl.").
type $BcRefusedPayload :: BcRefusedPayload().
derive $BcRefusedPayload :: [eq, cmp].
note $BcRefusedPayload :: doc("Payload of event bc-refused. The event's specification facts are the typed value $spec_event_bc_refused of 20-spec-sections.nl.").
type $RgCreateRequestedPayload :: RgCreateRequestedPayload(tenant_id: adt(strata.types.TenantId, []), region: str).
derive $RgCreateRequestedPayload :: [eq, cmp].
note $RgCreateRequestedPayload :: doc("Payload of event rg-create-requested. The event's specification facts are the typed value $spec_event_rg_create_requested of 20-spec-sections.nl.").
type $RgTenantPlacedPayload :: RgTenantPlacedPayload().
derive $RgTenantPlacedPayload :: [eq, cmp].
note $RgTenantPlacedPayload :: doc("Payload of event rg-tenant-placed. The event's specification facts are the typed value $spec_event_rg_tenant_placed of 20-spec-sections.nl.").
type $RgPlacementRefusedPayload :: RgPlacementRefusedPayload().
derive $RgPlacementRefusedPayload :: [eq, cmp].
note $RgPlacementRefusedPayload :: doc("Payload of event rg-placement-refused. The event's specification facts are the typed value $spec_event_rg_placement_refused of 20-spec-sections.nl.").
type $TdDeleteRequestedPayload :: TdDeleteRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TdDeleteRequestedPayload :: [eq, cmp].
note $TdDeleteRequestedPayload :: doc("Payload of event td-delete-requested. The event's specification facts are the typed value $spec_event_td_delete_requested of 20-spec-sections.nl.").
type $TdDatabaseRemovedPayload :: TdDatabaseRemovedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TdDatabaseRemovedPayload :: [eq, cmp].
note $TdDatabaseRemovedPayload :: doc("Payload of event td-database-removed. The event's specification facts are the typed value $spec_event_td_database_removed of 20-spec-sections.nl.").
type $TdFilesRemovedPayload :: TdFilesRemovedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TdFilesRemovedPayload :: [eq, cmp].
note $TdFilesRemovedPayload :: doc("Payload of event td-files-removed. The event's specification facts are the typed value $spec_event_td_files_removed of 20-spec-sections.nl.").
type $TdKeyDestroyedPayload :: TdKeyDestroyedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TdKeyDestroyedPayload :: [eq, cmp].
note $TdKeyDestroyedPayload :: doc("Payload of event td-key-destroyed. The event's specification facts are the typed value $spec_event_td_key_destroyed of 20-spec-sections.nl.").
type $TdStepFailedPayload :: TdStepFailedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TdStepFailedPayload :: [eq, cmp].
note $TdStepFailedPayload :: doc("Payload of event td-step-failed. The event's specification facts are the typed value $spec_event_td_step_failed of 20-spec-sections.nl.").
type $TdTenantDeletedPayload :: TdTenantDeletedPayload().
derive $TdTenantDeletedPayload :: [eq, cmp].
note $TdTenantDeletedPayload :: doc("Payload of event td-tenant-deleted. The event's specification facts are the typed value $spec_event_td_tenant_deleted of 20-spec-sections.nl.").
type $TdDeletionFailedPayload :: TdDeletionFailedPayload().
derive $TdDeletionFailedPayload :: [eq, cmp].
note $TdDeletionFailedPayload :: doc("Payload of event td-deletion-failed. The event's specification facts are the typed value $spec_event_td_deletion_failed of 20-spec-sections.nl.").
type $BkReadRequestedPayload :: BkReadRequestedPayload(tenant_id: adt(strata.types.TenantId, []), keyOwner: str).
derive $BkReadRequestedPayload :: [eq, cmp].
note $BkReadRequestedPayload :: doc("Payload of event bk-read-requested. The event's specification facts are the typed value $spec_event_bk_read_requested of 20-spec-sections.nl.").
type $BkReadAcceptedPayload :: BkReadAcceptedPayload().
derive $BkReadAcceptedPayload :: [eq, cmp].
note $BkReadAcceptedPayload :: doc("Payload of event bk-read-accepted. The event's specification facts are the typed value $spec_event_bk_read_accepted of 20-spec-sections.nl.").
type $BkReadRefusedPayload :: BkReadRefusedPayload().
derive $BkReadRefusedPayload :: [eq, cmp].
note $BkReadRefusedPayload :: doc("Payload of event bk-read-refused. The event's specification facts are the typed value $spec_event_bk_read_refused of 20-spec-sections.nl.").
type $RcServeRequestedPayload :: RcServeRequestedPayload(tenant_id: adt(strata.types.TenantId, []), placement: str).
derive $RcServeRequestedPayload :: [eq, cmp].
note $RcServeRequestedPayload :: doc("Payload of event rc-serve-requested. The event's specification facts are the typed value $spec_event_rc_serve_requested of 20-spec-sections.nl.").
type $RcStopServingPayload :: RcStopServingPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $RcStopServingPayload :: [eq, cmp].
note $RcStopServingPayload :: doc("Payload of event rc-stop-serving. The event's specification facts are the typed value $spec_event_rc_stop_serving of 20-spec-sections.nl.").
type $RcOpenRequestedPayload :: RcOpenRequestedPayload(tenant_id: adt(strata.types.TenantId, []), placement: str).
derive $RcOpenRequestedPayload :: [eq, cmp].
note $RcOpenRequestedPayload :: doc("Payload of event rc-open-requested. The event's specification facts are the typed value $spec_event_rc_open_requested of 20-spec-sections.nl.").
type $RcDatabaseOpenedPayload :: RcDatabaseOpenedPayload().
derive $RcDatabaseOpenedPayload :: [eq, cmp].
note $RcDatabaseOpenedPayload :: doc("Payload of event rc-database-opened. The event's specification facts are the typed value $spec_event_rc_database_opened of 20-spec-sections.nl.").
type $RcOpenRefusedPayload :: RcOpenRefusedPayload().
derive $RcOpenRefusedPayload :: [eq, cmp].
note $RcOpenRefusedPayload :: doc("Payload of event rc-open-refused. The event's specification facts are the typed value $spec_event_rc_open_refused of 20-spec-sections.nl.").
type $ErWriteRequestedPayload :: ErWriteRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $ErWriteRequestedPayload :: [eq, cmp].
note $ErWriteRequestedPayload :: doc("Payload of event er-write-requested. The event's specification facts are the typed value $spec_event_er_write_requested of 20-spec-sections.nl.").
type $ErExportRequestedPayload :: ErExportRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $ErExportRequestedPayload :: [eq, cmp].
note $ErExportRequestedPayload :: doc("Payload of event er-export-requested. The event's specification facts are the typed value $spec_event_er_export_requested of 20-spec-sections.nl.").
type $ErRestoreRequestedPayload :: ErRestoreRequestedPayload(tenant_id: adt(strata.types.TenantId, []), empty: bool).
derive $ErRestoreRequestedPayload :: [eq, cmp].
note $ErRestoreRequestedPayload :: doc("Payload of event er-restore-requested. The event's specification facts are the typed value $spec_event_er_restore_requested of 20-spec-sections.nl.").
type $ErTenantRestoredPayload :: ErTenantRestoredPayload().
derive $ErTenantRestoredPayload :: [eq, cmp].
note $ErTenantRestoredPayload :: doc("Payload of event er-tenant-restored. The event's specification facts are the typed value $spec_event_er_tenant_restored of 20-spec-sections.nl.").
type $ErRestoreRefusedPayload :: ErRestoreRefusedPayload().
derive $ErRestoreRefusedPayload :: [eq, cmp].
note $ErRestoreRefusedPayload :: doc("Payload of event er-restore-refused. The event's specification facts are the typed value $spec_event_er_restore_refused of 20-spec-sections.nl.").
type $PtWriteRequestedPayload :: PtWriteRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $PtWriteRequestedPayload :: [eq, cmp].
note $PtWriteRequestedPayload :: doc("Payload of event pt-write-requested. The event's specification facts are the typed value $spec_event_pt_write_requested of 20-spec-sections.nl.").
type $PtPointReachedPayload :: PtPointReachedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $PtPointReachedPayload :: [eq, cmp].
note $PtPointReachedPayload :: doc("Payload of event pt-point-reached. The event's specification facts are the typed value $spec_event_pt_point_reached of 20-spec-sections.nl.").
type $PtRestoreRequestedPayload :: PtRestoreRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $PtRestoreRequestedPayload :: [eq, cmp].
note $PtRestoreRequestedPayload :: doc("Payload of event pt-restore-requested. The event's specification facts are the typed value $spec_event_pt_restore_requested of 20-spec-sections.nl.").
type $PtTenantRestoredPayload :: PtTenantRestoredPayload().
derive $PtTenantRestoredPayload :: [eq, cmp].
note $PtTenantRestoredPayload :: doc("Payload of event pt-tenant-restored. The event's specification facts are the typed value $spec_event_pt_tenant_restored of 20-spec-sections.nl.").
type $PtRestoreRefusedPayload :: PtRestoreRefusedPayload().
derive $PtRestoreRefusedPayload :: [eq, cmp].
note $PtRestoreRefusedPayload :: doc("Payload of event pt-restore-refused. The event's specification facts are the typed value $spec_event_pt_restore_refused of 20-spec-sections.nl.").
type $KuReplayFinishedPayload :: KuReplayFinishedPayload(tenant_id: adt(strata.types.TenantId, []), replayedHash: u64).
derive $KuReplayFinishedPayload :: [eq, cmp].
note $KuReplayFinishedPayload :: doc("Payload of event ku-replay-finished. The event's specification facts are the typed value $spec_event_ku_replay_finished of 20-spec-sections.nl.").
type $KuServeRequestedPayload :: KuServeRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $KuServeRequestedPayload :: [eq, cmp].
note $KuServeRequestedPayload :: doc("Payload of event ku-serve-requested. The event's specification facts are the typed value $spec_event_ku_serve_requested of 20-spec-sections.nl.").
type $KuServedByNewPayload :: KuServedByNewPayload().
derive $KuServedByNewPayload :: [eq, cmp].
note $KuServedByNewPayload :: doc("Payload of event ku-served-by-new. The event's specification facts are the typed value $spec_event_ku_served_by_new of 20-spec-sections.nl.").
type $KuServeRefusedPayload :: KuServeRefusedPayload().
derive $KuServeRefusedPayload :: [eq, cmp].
note $KuServeRefusedPayload :: doc("Payload of event ku-serve-refused. The event's specification facts are the typed value $spec_event_ku_serve_refused of 20-spec-sections.nl.").
type $PsSwitchedPayload :: PsSwitchedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $PsSwitchedPayload :: [eq, cmp].
note $PsSwitchedPayload :: doc("Payload of event ps-switched. The event's specification facts are the typed value $spec_event_ps_switched of 20-spec-sections.nl.").
type $PsRequestBegunPayload :: PsRequestBegunPayload(tenant_id: adt(strata.types.TenantId, []), req: str).
derive $PsRequestBegunPayload :: [eq, cmp].
note $PsRequestBegunPayload :: doc("Payload of event ps-request-begun. The event's specification facts are the typed value $spec_event_ps_request_begun of 20-spec-sections.nl.").
type $PsRequestCompletedPayload :: PsRequestCompletedPayload(tenant_id: adt(strata.types.TenantId, []), req: str).
derive $PsRequestCompletedPayload :: [eq, cmp].
note $PsRequestCompletedPayload :: doc("Payload of event ps-request-completed. The event's specification facts are the typed value $spec_event_ps_request_completed of 20-spec-sections.nl.").
type $PsAddressResolvedPayload :: PsAddressResolvedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $PsAddressResolvedPayload :: [eq, cmp].
note $PsAddressResolvedPayload :: doc("Payload of event ps-address-resolved. The event's specification facts are the typed value $spec_event_ps_address_resolved of 20-spec-sections.nl.").
type $ScPreviewRequestedPayload :: ScPreviewRequestedPayload(tenant_id: adt(strata.types.TenantId, []), preview: str).
derive $ScPreviewRequestedPayload :: [eq, cmp].
note $ScPreviewRequestedPayload :: doc("Payload of event sc-preview-requested. The event's specification facts are the typed value $spec_event_sc_preview_requested of 20-spec-sections.nl.").
type $ScApplyRequestedPayload :: ScApplyRequestedPayload(tenant_id: adt(strata.types.TenantId, []), principal: str).
derive $ScApplyRequestedPayload :: [eq, cmp].
note $ScApplyRequestedPayload :: doc("Payload of event sc-apply-requested. The event's specification facts are the typed value $spec_event_sc_apply_requested of 20-spec-sections.nl.").
type $ScBatchCommittedPayload :: ScBatchCommittedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $ScBatchCommittedPayload :: [eq, cmp].
note $ScBatchCommittedPayload :: doc("Payload of event sc-batch-committed. The event's specification facts are the typed value $spec_event_sc_batch_committed of 20-spec-sections.nl.").
type $ScBatchFailedPayload :: ScBatchFailedPayload(tenant_id: adt(strata.types.TenantId, []), reason: str).
derive $ScBatchFailedPayload :: [eq, cmp].
note $ScBatchFailedPayload :: doc("Payload of event sc-batch-failed. The event's specification facts are the typed value $spec_event_sc_batch_failed of 20-spec-sections.nl.").
type $ScStopRequestedPayload :: ScStopRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $ScStopRequestedPayload :: [eq, cmp].
note $ScStopRequestedPayload :: doc("Payload of event sc-stop-requested. The event's specification facts are the typed value $spec_event_sc_stop_requested of 20-spec-sections.nl.").
type $ScRunStartedPayload :: ScRunStartedPayload().
derive $ScRunStartedPayload :: [eq, cmp].
note $ScRunStartedPayload :: doc("Payload of event sc-run-started. The event's specification facts are the typed value $spec_event_sc_run_started of 20-spec-sections.nl.").
type $ScApplyRefusedPayload :: ScApplyRefusedPayload().
derive $ScApplyRefusedPayload :: [eq, cmp].
note $ScApplyRefusedPayload :: doc("Payload of event sc-apply-refused. The event's specification facts are the typed value $spec_event_sc_apply_refused of 20-spec-sections.nl.").
type $ScRunCompletePayload :: ScRunCompletePayload().
derive $ScRunCompletePayload :: [eq, cmp].
note $ScRunCompletePayload :: doc("Payload of event sc-run-complete. The event's specification facts are the typed value $spec_event_sc_run_complete of 20-spec-sections.nl.").
type $ScRunFailedPayload :: ScRunFailedPayload().
derive $ScRunFailedPayload :: [eq, cmp].
note $ScRunFailedPayload :: doc("Payload of event sc-run-failed. The event's specification facts are the typed value $spec_event_sc_run_failed of 20-spec-sections.nl.").
type $ScRunStoppedPayload :: ScRunStoppedPayload().
derive $ScRunStoppedPayload :: [eq, cmp].
note $ScRunStoppedPayload :: doc("Payload of event sc-run-stopped. The event's specification facts are the typed value $spec_event_sc_run_stopped of 20-spec-sections.nl.").
type $LrApplyRequestedPayload :: LrApplyRequestedPayload(tenant: str, ok: bool).
derive $LrApplyRequestedPayload :: [eq, cmp].
note $LrApplyRequestedPayload :: doc("Payload of event lr-apply-requested. The event's specification facts are the typed value $spec_event_lr_apply_requested of 20-spec-sections.nl.").
type $SpStagingAppliedPayload :: SpStagingAppliedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $SpStagingAppliedPayload :: [eq, cmp].
note $SpStagingAppliedPayload :: doc("Payload of event sp-staging-applied. The event's specification facts are the typed value $spec_event_sp_staging_applied of 20-spec-sections.nl.").
type $SpProdPreviewRequestedPayload :: SpProdPreviewRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $SpProdPreviewRequestedPayload :: [eq, cmp].
note $SpProdPreviewRequestedPayload :: doc("Payload of event sp-prod-preview-requested. The event's specification facts are the typed value $spec_event_sp_prod_preview_requested of 20-spec-sections.nl.").
type $SpPromoteRequestedPayload :: SpPromoteRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $SpPromoteRequestedPayload :: [eq, cmp].
note $SpPromoteRequestedPayload :: doc("Payload of event sp-promote-requested. The event's specification facts are the typed value $spec_event_sp_promote_requested of 20-spec-sections.nl.").
type $SpProdRunStartedPayload :: SpProdRunStartedPayload().
derive $SpProdRunStartedPayload :: [eq, cmp].
note $SpProdRunStartedPayload :: doc("Payload of event sp-prod-run-started. The event's specification facts are the typed value $spec_event_sp_prod_run_started of 20-spec-sections.nl.").
type $SpPromoteRefusedPayload :: SpPromoteRefusedPayload().
derive $SpPromoteRefusedPayload :: [eq, cmp].
note $SpPromoteRefusedPayload :: doc("Payload of event sp-promote-refused. The event's specification facts are the typed value $spec_event_sp_promote_refused of 20-spec-sections.nl.").
type $FcFieldAddedPayload :: FcFieldAddedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $FcFieldAddedPayload :: [eq, cmp].
note $FcFieldAddedPayload :: doc("Payload of event fc-field-added. The event's specification facts are the typed value $spec_event_fc_field_added of 20-spec-sections.nl.").
type $FcRenameAppliedPayload :: FcRenameAppliedPayload(tenant_id: adt(strata.types.TenantId, []), newName: str).
derive $FcRenameAppliedPayload :: [eq, cmp].
note $FcRenameAppliedPayload :: doc("Payload of event fc-rename-applied. The event's specification facts are the typed value $spec_event_fc_rename_applied of 20-spec-sections.nl.").
type $FcReadRequestedPayload :: FcReadRequestedPayload(tenant_id: adt(strata.types.TenantId, []), name: str).
derive $FcReadRequestedPayload :: [eq, cmp].
note $FcReadRequestedPayload :: doc("Payload of event fc-read-requested. The event's specification facts are the typed value $spec_event_fc_read_requested of 20-spec-sections.nl.").
type $FcServedPayload :: FcServedPayload().
derive $FcServedPayload :: [eq, cmp].
note $FcServedPayload :: doc("Payload of event fc-served. The event's specification facts are the typed value $spec_event_fc_served of 20-spec-sections.nl.").
type $FcReadRefusedPayload :: FcReadRefusedPayload().
derive $FcReadRefusedPayload :: [eq, cmp].
note $FcReadRefusedPayload :: doc("Payload of event fc-read-refused. The event's specification facts are the typed value $spec_event_fc_read_refused of 20-spec-sections.nl.").
type $DsSchemaChangedPayload :: DsSchemaChangedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $DsSchemaChangedPayload :: [eq, cmp].
note $DsSchemaChangedPayload :: doc("Payload of event ds-schema-changed. The event's specification facts are the typed value $spec_event_ds_schema_changed of 20-spec-sections.nl.").
type $DsSaveRequestedPayload :: DsSaveRequestedPayload(tenant_id: adt(strata.types.TenantId, []), draftVersion: u64).
derive $DsSaveRequestedPayload :: [eq, cmp].
note $DsSaveRequestedPayload :: doc("Payload of event ds-save-requested. The event's specification facts are the typed value $spec_event_ds_save_requested of 20-spec-sections.nl.").
type $DsSavedPayload :: DsSavedPayload().
derive $DsSavedPayload :: [eq, cmp].
note $DsSavedPayload :: doc("Payload of event ds-saved. The event's specification facts are the typed value $spec_event_ds_saved of 20-spec-sections.nl.").
type $DsSaveRefusedPayload :: DsSaveRefusedPayload().
derive $DsSaveRefusedPayload :: [eq, cmp].
note $DsSaveRefusedPayload :: doc("Payload of event ds-save-refused. The event's specification facts are the typed value $spec_event_ds_save_refused of 20-spec-sections.nl.").
type $WfRunStartedPayload :: WfRunStartedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $WfRunStartedPayload :: [eq, cmp].
note $WfRunStartedPayload :: doc("Payload of event wf-run-started. The event's specification facts are the typed value $spec_event_wf_run_started of 20-spec-sections.nl.").
type $WfDefinitionChangedPayload :: WfDefinitionChangedPayload(tenant_id: adt(strata.types.TenantId, []), retained: bool).
derive $WfDefinitionChangedPayload :: [eq, cmp].
note $WfDefinitionChangedPayload :: doc("Payload of event wf-definition-changed. The event's specification facts are the typed value $spec_event_wf_definition_changed of 20-spec-sections.nl.").
type $WfStepDuePayload :: WfStepDuePayload(tenant_id: adt(strata.types.TenantId, [])).
derive $WfStepDuePayload :: [eq, cmp].
note $WfStepDuePayload :: doc("Payload of event wf-step-due. The event's specification facts are the typed value $spec_event_wf_step_due of 20-spec-sections.nl.").
type $WfRunStoppedPayload :: WfRunStoppedPayload().
derive $WfRunStoppedPayload :: [eq, cmp].
note $WfRunStoppedPayload :: doc("Payload of event wf-run-stopped. The event's specification facts are the typed value $spec_event_wf_run_stopped of 20-spec-sections.nl.").
type $SjSchemaChangedPayload :: SjSchemaChangedPayload(tenant_id: adt(strata.types.TenantId, []), field: str).
derive $SjSchemaChangedPayload :: [eq, cmp].
note $SjSchemaChangedPayload :: doc("Payload of event sj-schema-changed. The event's specification facts are the typed value $spec_event_sj_schema_changed of 20-spec-sections.nl.").
type $SjJobDuePayload :: SjJobDuePayload(tenant_id: adt(strata.types.TenantId, [])).
derive $SjJobDuePayload :: [eq, cmp].
note $SjJobDuePayload :: doc("Payload of event sj-job-due. The event's specification facts are the typed value $spec_event_sj_job_due of 20-spec-sections.nl.").
type $SjJobRunPayload :: SjJobRunPayload().
derive $SjJobRunPayload :: [eq, cmp].
note $SjJobRunPayload :: doc("Payload of event sj-job-run. The event's specification facts are the typed value $spec_event_sj_job_run of 20-spec-sections.nl.").
type $SjJobRefusedPayload :: SjJobRefusedPayload().
derive $SjJobRefusedPayload :: [eq, cmp].
note $SjJobRefusedPayload :: doc("Payload of event sj-job-refused. The event's specification facts are the typed value $spec_event_sj_job_refused of 20-spec-sections.nl.").
type $TpVersionPublishedPayload :: TpVersionPublishedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TpVersionPublishedPayload :: [eq, cmp].
note $TpVersionPublishedPayload :: doc("Payload of event tp-version-published. The event's specification facts are the typed value $spec_event_tp_version_published of 20-spec-sections.nl.").
type $TpTenantApprovedPayload :: TpTenantApprovedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TpTenantApprovedPayload :: [eq, cmp].
note $TpTenantApprovedPayload :: doc("Payload of event tp-tenant-approved. The event's specification facts are the typed value $spec_event_tp_tenant_approved of 20-spec-sections.nl.").
type $TpApplyRequestedPayload :: TpApplyRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TpApplyRequestedPayload :: [eq, cmp].
note $TpApplyRequestedPayload :: doc("Payload of event tp-apply-requested. The event's specification facts are the typed value $spec_event_tp_apply_requested of 20-spec-sections.nl.").
type $TpProposalCreatedPayload :: TpProposalCreatedPayload().
derive $TpProposalCreatedPayload :: [eq, cmp].
note $TpProposalCreatedPayload :: doc("Payload of event tp-proposal-created. The event's specification facts are the typed value $spec_event_tp_proposal_created of 20-spec-sections.nl.").
type $TpTemplateAppliedPayload :: TpTemplateAppliedPayload().
derive $TpTemplateAppliedPayload :: [eq, cmp].
note $TpTemplateAppliedPayload :: doc("Payload of event tp-template-applied. The event's specification facts are the typed value $spec_event_tp_template_applied of 20-spec-sections.nl.").
type $TpApplyRefusedPayload :: TpApplyRefusedPayload().
derive $TpApplyRefusedPayload :: [eq, cmp].
note $TpApplyRefusedPayload :: doc("Payload of event tp-apply-refused. The event's specification facts are the typed value $spec_event_tp_apply_refused of 20-spec-sections.nl.").
type $ImRecordImportedPayload :: ImRecordImportedPayload(tenant_id: adt(strata.types.TenantId, []), record: str).
derive $ImRecordImportedPayload :: [eq, cmp].
note $ImRecordImportedPayload :: doc("Payload of event im-record-imported. The event's specification facts are the typed value $spec_event_im_record_imported of 20-spec-sections.nl.").
type $ImPageImportedPayload :: ImPageImportedPayload(tenant_id: adt(strata.types.TenantId, []), formers: u64).
derive $ImPageImportedPayload :: [eq, cmp].
note $ImPageImportedPayload :: doc("Payload of event im-page-imported. The event's specification facts are the typed value $spec_event_im_page_imported of 20-spec-sections.nl.").
type $SamlvPresentedPayload :: SamlvPresentedPayload(signer: str, covered: str, issuer: str, audience: str, recipient: str, answers: str, idpInitiated: bool).
derive $SamlvPresentedPayload :: [eq, cmp].
note $SamlvPresentedPayload :: doc("Payload of event samlv-presented. The event's specification facts are the typed value $spec_event_samlv_presented of 20-spec-sections.nl.").
type $SamlvAcceptedPayload :: SamlvAcceptedPayload().
derive $SamlvAcceptedPayload :: [eq, cmp].
note $SamlvAcceptedPayload :: doc("Payload of event samlv-accepted. The event's specification facts are the typed value $spec_event_samlv_accepted of 20-spec-sections.nl.").
type $SamlvRefusedPayload :: SamlvRefusedPayload().
derive $SamlvRefusedPayload :: [eq, cmp].
note $SamlvRefusedPayload :: doc("Payload of event samlv-refused. The event's specification facts are the typed value $spec_event_samlv_refused of 20-spec-sections.nl.").
type $OidcvPresentedPayload :: OidcvPresentedPayload(issuer: str, audience: str, signature: str, nonce: str, alg: str, configuredAlg: str, keyOwner: str, provider: str).
derive $OidcvPresentedPayload :: [eq, cmp].
note $OidcvPresentedPayload :: doc("Payload of event oidcv-presented. The event's specification facts are the typed value $spec_event_oidcv_presented of 20-spec-sections.nl.").
type $OidcvAcceptedPayload :: OidcvAcceptedPayload().
derive $OidcvAcceptedPayload :: [eq, cmp].
note $OidcvAcceptedPayload :: doc("Payload of event oidcv-accepted. The event's specification facts are the typed value $spec_event_oidcv_accepted of 20-spec-sections.nl.").
type $OidcvRefusedPayload :: OidcvRefusedPayload().
derive $OidcvRefusedPayload :: [eq, cmp].
note $OidcvRefusedPayload :: doc("Payload of event oidcv-refused. The event's specification facts are the typed value $spec_event_oidcv_refused of 20-spec-sections.nl.").
type $OidcsPresentedPayload :: OidcsPresentedPayload(flow: str, pkce: bool).
derive $OidcsPresentedPayload :: [eq, cmp].
note $OidcsPresentedPayload :: doc("Payload of event oidcs-presented. The event's specification facts are the typed value $spec_event_oidcs_presented of 20-spec-sections.nl.").
type $OidcsAcceptedPayload :: OidcsAcceptedPayload().
derive $OidcsAcceptedPayload :: [eq, cmp].
note $OidcsAcceptedPayload :: doc("Payload of event oidcs-accepted. The event's specification facts are the typed value $spec_event_oidcs_accepted of 20-spec-sections.nl.").
type $OidcsRefusedPayload :: OidcsRefusedPayload().
derive $OidcsRefusedPayload :: [eq, cmp].
note $OidcsRefusedPayload :: doc("Payload of event oidcs-refused. The event's specification facts are the typed value $spec_event_oidcs_refused of 20-spec-sections.nl.").
type $FedpPresentedPayload :: FedpPresentedPayload(method: str, domainBound: bool).
derive $FedpPresentedPayload :: [eq, cmp].
note $FedpPresentedPayload :: doc("Payload of event fedp-presented. The event's specification facts are the typed value $spec_event_fedp_presented of 20-spec-sections.nl.").
type $FedpAcceptedPayload :: FedpAcceptedPayload().
derive $FedpAcceptedPayload :: [eq, cmp].
note $FedpAcceptedPayload :: doc("Payload of event fedp-accepted. The event's specification facts are the typed value $spec_event_fedp_accepted of 20-spec-sections.nl.").
type $FedpRefusedPayload :: FedpRefusedPayload().
derive $FedpRefusedPayload :: [eq, cmp].
note $FedpRefusedPayload :: doc("Payload of event fedp-refused. The event's specification facts are the typed value $spec_event_fedp_refused of 20-spec-sections.nl.").
type $FedcPresentedPayload :: FedcPresentedPayload(creationEnabled: bool).
derive $FedcPresentedPayload :: [eq, cmp].
note $FedcPresentedPayload :: doc("Payload of event fedc-presented. The event's specification facts are the typed value $spec_event_fedc_presented of 20-spec-sections.nl.").
type $FedcAcceptedPayload :: FedcAcceptedPayload().
derive $FedcAcceptedPayload :: [eq, cmp].
note $FedcAcceptedPayload :: doc("Payload of event fedc-accepted. The event's specification facts are the typed value $spec_event_fedc_accepted of 20-spec-sections.nl.").
type $FedcRefusedPayload :: FedcRefusedPayload().
derive $FedcRefusedPayload :: [eq, cmp].
note $FedcRefusedPayload :: doc("Payload of event fedc-refused. The event's specification facts are the typed value $spec_event_fedc_refused of 20-spec-sections.nl.").
type $FedlPresentedPayload :: FedlPresentedPayload(authenticated: bool, emailVerified: bool).
derive $FedlPresentedPayload :: [eq, cmp].
note $FedlPresentedPayload :: doc("Payload of event fedl-presented. The event's specification facts are the typed value $spec_event_fedl_presented of 20-spec-sections.nl.").
type $FedlAcceptedPayload :: FedlAcceptedPayload().
derive $FedlAcceptedPayload :: [eq, cmp].
note $FedlAcceptedPayload :: doc("Payload of event fedl-accepted. The event's specification facts are the typed value $spec_event_fedl_accepted of 20-spec-sections.nl.").
type $FedlRefusedPayload :: FedlRefusedPayload().
derive $FedlRefusedPayload :: [eq, cmp].
note $FedlRefusedPayload :: doc("Payload of event fedl-refused. The event's specification facts are the typed value $spec_event_fedl_refused of 20-spec-sections.nl.").
type $ProvPresentedPayload :: ProvPresentedPayload(endpoint: str, realm: str, tokenRealm: str, roleChange: str).
derive $ProvPresentedPayload :: [eq, cmp].
note $ProvPresentedPayload :: doc("Payload of event prov-presented. The event's specification facts are the typed value $spec_event_prov_presented of 20-spec-sections.nl.").
type $ProvAcceptedPayload :: ProvAcceptedPayload().
derive $ProvAcceptedPayload :: [eq, cmp].
note $ProvAcceptedPayload :: doc("Payload of event prov-accepted. The event's specification facts are the typed value $spec_event_prov_accepted of 20-spec-sections.nl.").
type $ProvRefusedPayload :: ProvRefusedPayload().
derive $ProvRefusedPayload :: [eq, cmp].
note $ProvRefusedPayload :: doc("Payload of event prov-refused. The event's specification facts are the typed value $spec_event_prov_refused of 20-spec-sections.nl.").
type $IdpaPresentedPayload :: IdpaPresentedPayload(address: str, route: str).
derive $IdpaPresentedPayload :: [eq, cmp].
note $IdpaPresentedPayload :: doc("Payload of event idpa-presented. The event's specification facts are the typed value $spec_event_idpa_presented of 20-spec-sections.nl.").
type $IdpaAcceptedPayload :: IdpaAcceptedPayload().
derive $IdpaAcceptedPayload :: [eq, cmp].
note $IdpaAcceptedPayload :: doc("Payload of event idpa-accepted. The event's specification facts are the typed value $spec_event_idpa_accepted of 20-spec-sections.nl.").
type $IdpaRefusedPayload :: IdpaRefusedPayload().
derive $IdpaRefusedPayload :: [eq, cmp].
note $IdpaRefusedPayload :: doc("Payload of event idpa-refused. The event's specification facts are the typed value $spec_event_idpa_refused of 20-spec-sections.nl.").
type $TokissPresentedPayload :: TokissPresentedPayload(grant: str, secret: str).
derive $TokissPresentedPayload :: [eq, cmp].
note $TokissPresentedPayload :: doc("Payload of event tokiss-presented. The event's specification facts are the typed value $spec_event_tokiss_presented of 20-spec-sections.nl.").
type $TokissAcceptedPayload :: TokissAcceptedPayload().
derive $TokissAcceptedPayload :: [eq, cmp].
note $TokissAcceptedPayload :: doc("Payload of event tokiss-accepted. The event's specification facts are the typed value $spec_event_tokiss_accepted of 20-spec-sections.nl.").
type $TokissRefusedPayload :: TokissRefusedPayload().
derive $TokissRefusedPayload :: [eq, cmp].
note $TokissRefusedPayload :: doc("Payload of event tokiss-refused. The event's specification facts are the typed value $spec_event_tokiss_refused of 20-spec-sections.nl.").
type $TokactPresentedPayload :: TokactPresentedPayload(kind: str, agent: str, person: str).
derive $TokactPresentedPayload :: [eq, cmp].
note $TokactPresentedPayload :: doc("Payload of event tokact-presented. The event's specification facts are the typed value $spec_event_tokact_presented of 20-spec-sections.nl.").
type $TokactAcceptedPayload :: TokactAcceptedPayload().
derive $TokactAcceptedPayload :: [eq, cmp].
note $TokactAcceptedPayload :: doc("Payload of event tokact-accepted. The event's specification facts are the typed value $spec_event_tokact_accepted of 20-spec-sections.nl.").
type $TokactRefusedPayload :: TokactRefusedPayload().
derive $TokactRefusedPayload :: [eq, cmp].
note $TokactRefusedPayload :: doc("Payload of event tokact-refused. The event's specification facts are the typed value $spec_event_tokact_refused of 20-spec-sections.nl.").
type $TokintPresentedPayload :: TokintPresentedPayload(caller: str, scopes: str, subject: str, expiry: u64).
derive $TokintPresentedPayload :: [eq, cmp].
note $TokintPresentedPayload :: doc("Payload of event tokint-presented. The event's specification facts are the typed value $spec_event_tokint_presented of 20-spec-sections.nl.").
type $TokintAcceptedPayload :: TokintAcceptedPayload(scopes: str, subject: str, expiry: u64).
derive $TokintAcceptedPayload :: [eq, cmp].
note $TokintAcceptedPayload :: doc("Payload of event tokint-accepted. The event's specification facts are the typed value $spec_event_tokint_accepted of 20-spec-sections.nl.").
type $TokintRefusedPayload :: TokintRefusedPayload().
derive $TokintRefusedPayload :: [eq, cmp].
note $TokintRefusedPayload :: doc("Payload of event tokint-refused. The event's specification facts are the typed value $spec_event_tokint_refused of 20-spec-sections.nl.").
type $StepupPresentedPayload :: StepupPresentedPayload(sensitive: bool, authAge: u64, contextChanged: bool, authSinceChange: bool).
derive $StepupPresentedPayload :: [eq, cmp].
note $StepupPresentedPayload :: doc("Payload of event stepup-presented. The event's specification facts are the typed value $spec_event_stepup_presented of 20-spec-sections.nl.").
type $StepupAcceptedPayload :: StepupAcceptedPayload().
derive $StepupAcceptedPayload :: [eq, cmp].
note $StepupAcceptedPayload :: doc("Payload of event stepup-accepted. The event's specification facts are the typed value $spec_event_stepup_accepted of 20-spec-sections.nl.").
type $StepupRefusedPayload :: StepupRefusedPayload().
derive $StepupRefusedPayload :: [eq, cmp].
note $StepupRefusedPayload :: doc("Payload of event stepup-refused. The event's specification facts are the typed value $spec_event_stepup_refused of 20-spec-sections.nl.").
type $FacgPresentedPayload :: FacgPresentedPayload(secondRequired: bool, factors: u64).
derive $FacgPresentedPayload :: [eq, cmp].
note $FacgPresentedPayload :: doc("Payload of event facg-presented. The event's specification facts are the typed value $spec_event_facg_presented of 20-spec-sections.nl.").
type $FacgAcceptedPayload :: FacgAcceptedPayload().
derive $FacgAcceptedPayload :: [eq, cmp].
note $FacgAcceptedPayload :: doc("Payload of event facg-accepted. The event's specification facts are the typed value $spec_event_facg_accepted of 20-spec-sections.nl.").
type $FacgRefusedPayload :: FacgRefusedPayload().
derive $FacgRefusedPayload :: [eq, cmp].
note $FacgRefusedPayload :: doc("Payload of event facg-refused. The event's specification facts are the typed value $spec_event_facg_refused of 20-spec-sections.nl.").
type $RealmPresentedPayload :: RealmPresentedPayload(change: str, ownerHasOtherMethod: bool, ownerHasRecovery: bool).
derive $RealmPresentedPayload :: [eq, cmp].
note $RealmPresentedPayload :: doc("Payload of event realm-presented. The event's specification facts are the typed value $spec_event_realm_presented of 20-spec-sections.nl.").
type $RealmAcceptedPayload :: RealmAcceptedPayload().
derive $RealmAcceptedPayload :: [eq, cmp].
note $RealmAcceptedPayload :: doc("Payload of event realm-accepted. The event's specification facts are the typed value $spec_event_realm_accepted of 20-spec-sections.nl.").
type $RealmRefusedPayload :: RealmRefusedPayload().
derive $RealmRefusedPayload :: [eq, cmp].
note $RealmRefusedPayload :: doc("Payload of event realm-refused. The event's specification facts are the typed value $spec_event_realm_refused of 20-spec-sections.nl.").
type $AuditkPresentedPayload :: AuditkPresentedPayload(ageDays: u64, tenantDays: u64, defaultDays: u64).
derive $AuditkPresentedPayload :: [eq, cmp].
note $AuditkPresentedPayload :: doc("Payload of event auditk-presented. The event's specification facts are the typed value $spec_event_auditk_presented of 20-spec-sections.nl.").
type $AuditkAcceptedPayload :: AuditkAcceptedPayload().
derive $AuditkAcceptedPayload :: [eq, cmp].
note $AuditkAcceptedPayload :: doc("Payload of event auditk-accepted. The event's specification facts are the typed value $spec_event_auditk_accepted of 20-spec-sections.nl.").
type $AuditkRefusedPayload :: AuditkRefusedPayload().
derive $AuditkRefusedPayload :: [eq, cmp].
note $AuditkRefusedPayload :: doc("Payload of event auditk-refused. The event's specification facts are the typed value $spec_event_auditk_refused of 20-spec-sections.nl.").
type $PpregPresentedPayload :: PpregPresentedPayload(rpId: str, tenantAddress: str).
derive $PpregPresentedPayload :: [eq, cmp].
note $PpregPresentedPayload :: doc("Payload of event ppreg-presented. The event's specification facts are the typed value $spec_event_ppreg_presented of 20-spec-sections.nl.").
type $PpregAcceptedPayload :: PpregAcceptedPayload().
derive $PpregAcceptedPayload :: [eq, cmp].
note $PpregAcceptedPayload :: doc("Payload of event ppreg-accepted. The event's specification facts are the typed value $spec_event_ppreg_accepted of 20-spec-sections.nl.").
type $PpregRefusedPayload :: PpregRefusedPayload().
derive $PpregRefusedPayload :: [eq, cmp].
note $PpregRefusedPayload :: doc("Payload of event ppreg-refused. The event's specification facts are the typed value $spec_event_ppreg_refused of 20-spec-sections.nl.").
type $PpauthPresentedPayload :: PpauthPresentedPayload(challenge: str, challengeAddress: str, requestAddress: str).
derive $PpauthPresentedPayload :: [eq, cmp].
note $PpauthPresentedPayload :: doc("Payload of event ppauth-presented. The event's specification facts are the typed value $spec_event_ppauth_presented of 20-spec-sections.nl.").
type $PpauthAcceptedPayload :: PpauthAcceptedPayload().
derive $PpauthAcceptedPayload :: [eq, cmp].
note $PpauthAcceptedPayload :: doc("Payload of event ppauth-accepted. The event's specification facts are the typed value $spec_event_ppauth_accepted of 20-spec-sections.nl.").
type $PpauthRefusedPayload :: PpauthRefusedPayload().
derive $PpauthRefusedPayload :: [eq, cmp].
note $PpauthRefusedPayload :: doc("Payload of event ppauth-refused. The event's specification facts are the typed value $spec_event_ppauth_refused of 20-spec-sections.nl.").
type $AsrtPresentedPayload :: AsrtPresentedPayload(signer: str).
derive $AsrtPresentedPayload :: [eq, cmp].
note $AsrtPresentedPayload :: doc("Payload of event asrt-presented. The event's specification facts are the typed value $spec_event_asrt_presented of 20-spec-sections.nl.").
type $AsrtAcceptedPayload :: AsrtAcceptedPayload().
derive $AsrtAcceptedPayload :: [eq, cmp].
note $AsrtAcceptedPayload :: doc("Payload of event asrt-accepted. The event's specification facts are the typed value $spec_event_asrt_accepted of 20-spec-sections.nl.").
type $AsrtRefusedPayload :: AsrtRefusedPayload().
derive $AsrtRefusedPayload :: [eq, cmp].
note $AsrtRefusedPayload :: doc("Payload of event asrt-refused. The event's specification facts are the typed value $spec_event_asrt_refused of 20-spec-sections.nl.").
type $SlUsedPayload :: SlUsedPayload(idleHours: i64, absoluteHours: i64).
derive $SlUsedPayload :: [eq, cmp].
note $SlUsedPayload :: doc("Payload of event sl-used. The event's specification facts are the typed value $spec_event_sl_used of 20-spec-sections.nl.").
type $SlSessionValidPayload :: SlSessionValidPayload().
derive $SlSessionValidPayload :: [eq, cmp].
note $SlSessionValidPayload :: doc("Payload of event sl-session-valid. The event's specification facts are the typed value $spec_event_sl_session_valid of 20-spec-sections.nl.").
type $SlSessionEndedPayload :: SlSessionEndedPayload().
derive $SlSessionEndedPayload :: [eq, cmp].
note $SlSessionEndedPayload :: doc("Payload of event sl-session-ended. The event's specification facts are the typed value $spec_event_sl_session_ended of 20-spec-sections.nl.").
type $SfPrimaryPayload :: SfPrimaryPayload(secondRequired: bool).
derive $SfPrimaryPayload :: [eq, cmp].
note $SfPrimaryPayload :: doc("Payload of event sf-primary. The event's specification facts are the typed value $spec_event_sf_primary of 20-spec-sections.nl.").
type $SfSecondPayload :: SfSecondPayload(valid: bool).
derive $SfSecondPayload :: [eq, cmp].
note $SfSecondPayload :: doc("Payload of event sf-second. The event's specification facts are the typed value $spec_event_sf_second of 20-spec-sections.nl.").
type $SfSessionIssuedPayload :: SfSessionIssuedPayload().
derive $SfSessionIssuedPayload :: [eq, cmp].
note $SfSessionIssuedPayload :: doc("Payload of event sf-session-issued. The event's specification facts are the typed value $spec_event_sf_session_issued of 20-spec-sections.nl.").
type $SfSecondAskedPayload :: SfSecondAskedPayload().
derive $SfSecondAskedPayload :: [eq, cmp].
note $SfSecondAskedPayload :: doc("Payload of event sf-second-asked. The event's specification facts are the typed value $spec_event_sf_second_asked of 20-spec-sections.nl.").
type $SfRefusedPayload :: SfRefusedPayload().
derive $SfRefusedPayload :: [eq, cmp].
note $SfRefusedPayload :: doc("Payload of event sf-refused. The event's specification facts are the typed value $spec_event_sf_refused of 20-spec-sections.nl.").
type $RcRequestedPayload :: RcRequestedPayload(contacts: u64).
derive $RcRequestedPayload :: [eq, cmp].
note $RcRequestedPayload :: doc("Payload of event rc-requested. The event's specification facts are the typed value $spec_event_rc_requested of 20-spec-sections.nl.").
type $RcCompletionAskedPayload :: RcCompletionAskedPayload().
derive $RcCompletionAskedPayload :: [eq, cmp].
note $RcCompletionAskedPayload :: doc("Payload of event rc-completion-asked. The event's specification facts are the typed value $spec_event_rc_completion_asked of 20-spec-sections.nl.").
type $RcSignedInPayload :: RcSignedInPayload().
derive $RcSignedInPayload :: [eq, cmp].
note $RcSignedInPayload :: doc("Payload of event rc-signed-in. The event's specification facts are the typed value $spec_event_rc_signed_in of 20-spec-sections.nl.").
type $RcNoticePayload :: RcNoticePayload().
derive $RcNoticePayload :: [eq, cmp].
note $RcNoticePayload :: doc("Payload of event rc-notice. The event's specification facts are the typed value $spec_event_rc_notice of 20-spec-sections.nl.").
type $RcCompletedPayload :: RcCompletedPayload().
derive $RcCompletedPayload :: [eq, cmp].
note $RcCompletedPayload :: doc("Payload of event rc-completed. The event's specification facts are the typed value $spec_event_rc_completed of 20-spec-sections.nl.").
type $RcTooEarlyPayload :: RcTooEarlyPayload().
derive $RcTooEarlyPayload :: [eq, cmp].
note $RcTooEarlyPayload :: doc("Payload of event rc-too-early. The event's specification facts are the typed value $spec_event_rc_too_early of 20-spec-sections.nl.").
type $RcSecondFactorAskedPayload :: RcSecondFactorAskedPayload().
derive $RcSecondFactorAskedPayload :: [eq, cmp].
note $RcSecondFactorAskedPayload :: doc("Payload of event rc-second-factor-asked. The event's specification facts are the typed value $spec_event_rc_second_factor_asked of 20-spec-sections.nl.").
type $RcSessionIssuedPayload :: RcSessionIssuedPayload().
derive $RcSessionIssuedPayload :: [eq, cmp].
note $RcSessionIssuedPayload :: doc("Payload of event rc-session-issued. The event's specification facts are the typed value $spec_event_rc_session_issued of 20-spec-sections.nl.").
type $CsPresentedPayload :: CsPresentedPayload(guess: str).
derive $CsPresentedPayload :: [eq, cmp].
note $CsPresentedPayload :: doc("Payload of event cs-presented. The event's specification facts are the typed value $spec_event_cs_presented of 20-spec-sections.nl.").
type $CsAcceptedPayload :: CsAcceptedPayload().
derive $CsAcceptedPayload :: [eq, cmp].
note $CsAcceptedPayload :: doc("Payload of event cs-accepted. The event's specification facts are the typed value $spec_event_cs_accepted of 20-spec-sections.nl.").
type $CsRefusedPayload :: CsRefusedPayload().
derive $CsRefusedPayload :: [eq, cmp].
note $CsRefusedPayload :: doc("Payload of event cs-refused. The event's specification facts are the typed value $spec_event_cs_refused of 20-spec-sections.nl.").
type $MfpRequestedPayload :: MfpRequestedPayload().
derive $MfpRequestedPayload :: [eq, cmp].
note $MfpRequestedPayload :: doc("Payload of event mfp-requested. The event's specification facts are the typed value $spec_event_mfp_requested of 20-spec-sections.nl.").
type $MfpTightenedPayload :: MfpTightenedPayload(limit: u64).
derive $MfpTightenedPayload :: [eq, cmp].
note $MfpTightenedPayload :: doc("Payload of event mfp-tightened. The event's specification facts are the typed value $spec_event_mfp_tightened of 20-spec-sections.nl.").
type $MfpAcceptedPayload :: MfpAcceptedPayload().
derive $MfpAcceptedPayload :: [eq, cmp].
note $MfpAcceptedPayload :: doc("Payload of event mfp-accepted. The event's specification facts are the typed value $spec_event_mfp_accepted of 20-spec-sections.nl.").
type $MfpRefusedPayload :: MfpRefusedPayload().
derive $MfpRefusedPayload :: [eq, cmp].
note $MfpRefusedPayload :: doc("Payload of event mfp-refused. The event's specification facts are the typed value $spec_event_mfp_refused of 20-spec-sections.nl.").
type $LeaRequestedPayload :: LeaRequestedPayload().
derive $LeaRequestedPayload :: [eq, cmp].
note $LeaRequestedPayload :: doc("Payload of event lea-requested. The event's specification facts are the typed value $spec_event_lea_requested of 20-spec-sections.nl.").
type $LeaTightenedPayload :: LeaTightenedPayload(limit: u64).
derive $LeaTightenedPayload :: [eq, cmp].
note $LeaTightenedPayload :: doc("Payload of event lea-tightened. The event's specification facts are the typed value $spec_event_lea_tightened of 20-spec-sections.nl.").
type $LeaAcceptedPayload :: LeaAcceptedPayload().
derive $LeaAcceptedPayload :: [eq, cmp].
note $LeaAcceptedPayload :: doc("Payload of event lea-accepted. The event's specification facts are the typed value $spec_event_lea_accepted of 20-spec-sections.nl.").
type $LeaRefusedPayload :: LeaRefusedPayload().
derive $LeaRefusedPayload :: [eq, cmp].
note $LeaRefusedPayload :: doc("Payload of event lea-refused. The event's specification facts are the typed value $spec_event_lea_refused of 20-spec-sections.nl.").
type $LebRequestedPayload :: LebRequestedPayload().
derive $LebRequestedPayload :: [eq, cmp].
note $LebRequestedPayload :: doc("Payload of event leb-requested. The event's specification facts are the typed value $spec_event_leb_requested of 20-spec-sections.nl.").
type $LebTightenedPayload :: LebTightenedPayload(limit: u64).
derive $LebTightenedPayload :: [eq, cmp].
note $LebTightenedPayload :: doc("Payload of event leb-tightened. The event's specification facts are the typed value $spec_event_leb_tightened of 20-spec-sections.nl.").
type $LebAcceptedPayload :: LebAcceptedPayload().
derive $LebAcceptedPayload :: [eq, cmp].
note $LebAcceptedPayload :: doc("Payload of event leb-accepted. The event's specification facts are the typed value $spec_event_leb_accepted of 20-spec-sections.nl.").
type $LebRefusedPayload :: LebRefusedPayload().
derive $LebRefusedPayload :: [eq, cmp].
note $LebRefusedPayload :: doc("Payload of event leb-refused. The event's specification facts are the typed value $spec_event_leb_refused of 20-spec-sections.nl.").
type $SusRequestedPayload :: SusRequestedPayload().
derive $SusRequestedPayload :: [eq, cmp].
note $SusRequestedPayload :: doc("Payload of event sus-requested. The event's specification facts are the typed value $spec_event_sus_requested of 20-spec-sections.nl.").
type $SusTightenedPayload :: SusTightenedPayload(limit: u64).
derive $SusTightenedPayload :: [eq, cmp].
note $SusTightenedPayload :: doc("Payload of event sus-tightened. The event's specification facts are the typed value $spec_event_sus_tightened of 20-spec-sections.nl.").
type $SusAcceptedPayload :: SusAcceptedPayload().
derive $SusAcceptedPayload :: [eq, cmp].
note $SusAcceptedPayload :: doc("Payload of event sus-accepted. The event's specification facts are the typed value $spec_event_sus_accepted of 20-spec-sections.nl.").
type $SusRefusedPayload :: SusRefusedPayload().
derive $SusRefusedPayload :: [eq, cmp].
note $SusRefusedPayload :: doc("Payload of event sus-refused. The event's specification facts are the typed value $spec_event_sus_refused of 20-spec-sections.nl.").
type $TclRequestedPayload :: TclRequestedPayload().
derive $TclRequestedPayload :: [eq, cmp].
note $TclRequestedPayload :: doc("Payload of event tcl-requested. The event's specification facts are the typed value $spec_event_tcl_requested of 20-spec-sections.nl.").
type $TclTightenedPayload :: TclTightenedPayload(limit: u64).
derive $TclTightenedPayload :: [eq, cmp].
note $TclTightenedPayload :: doc("Payload of event tcl-tightened. The event's specification facts are the typed value $spec_event_tcl_tightened of 20-spec-sections.nl.").
type $TclAcceptedPayload :: TclAcceptedPayload().
derive $TclAcceptedPayload :: [eq, cmp].
note $TclAcceptedPayload :: doc("Payload of event tcl-accepted. The event's specification facts are the typed value $spec_event_tcl_accepted of 20-spec-sections.nl.").
type $TclRefusedPayload :: TclRefusedPayload().
derive $TclRefusedPayload :: [eq, cmp].
note $TclRefusedPayload :: doc("Payload of event tcl-refused. The event's specification facts are the typed value $spec_event_tcl_refused of 20-spec-sections.nl.").
type $RlFailedPayload :: RlFailedPayload().
derive $RlFailedPayload :: [eq, cmp].
note $RlFailedPayload :: doc("Payload of event rl-failed. The event's specification facts are the typed value $spec_event_rl_failed of 20-spec-sections.nl.").
type $RlAttemptPayload :: RlAttemptPayload().
derive $RlAttemptPayload :: [eq, cmp].
note $RlAttemptPayload :: doc("Payload of event rl-attempt. The event's specification facts are the typed value $spec_event_rl_attempt of 20-spec-sections.nl.").
type $RlTightenedPayload :: RlTightenedPayload(limit: u64).
derive $RlTightenedPayload :: [eq, cmp].
note $RlTightenedPayload :: doc("Payload of event rl-tightened. The event's specification facts are the typed value $spec_event_rl_tightened of 20-spec-sections.nl.").
type $RlSlowedPayload :: RlSlowedPayload().
derive $RlSlowedPayload :: [eq, cmp].
note $RlSlowedPayload :: doc("Payload of event rl-slowed. The event's specification facts are the typed value $spec_event_rl_slowed of 20-spec-sections.nl.").
type $RlImmediatePayload :: RlImmediatePayload().
derive $RlImmediatePayload :: [eq, cmp].
note $RlImmediatePayload :: doc("Payload of event rl-immediate. The event's specification facts are the typed value $spec_event_rl_immediate of 20-spec-sections.nl.").
type $IoOutagePayload :: IoOutagePayload().
derive $IoOutagePayload :: [eq, cmp].
note $IoOutagePayload :: doc("Payload of event io-outage. The event's specification facts are the typed value $spec_event_io_outage of 20-spec-sections.nl.").
type $IoSignInPayload :: IoSignInPayload(method: str).
derive $IoSignInPayload :: [eq, cmp].
note $IoSignInPayload :: doc("Payload of event io-sign-in. The event's specification facts are the typed value $spec_event_io_sign_in of 20-spec-sections.nl.").
type $IoSessionIssuedPayload :: IoSessionIssuedPayload().
derive $IoSessionIssuedPayload :: [eq, cmp].
note $IoSessionIssuedPayload :: doc("Payload of event io-session-issued. The event's specification facts are the typed value $spec_event_io_session_issued of 20-spec-sections.nl.").
type $IoUnavailablePayload :: IoUnavailablePayload().
derive $IoUnavailablePayload :: [eq, cmp].
note $IoUnavailablePayload :: doc("Payload of event io-unavailable. The event's specification facts are the typed value $spec_event_io_unavailable of 20-spec-sections.nl.").
type $JwTokenPayload :: JwTokenPayload(kid: str, metadataHas: bool).
derive $JwTokenPayload :: [eq, cmp].
note $JwTokenPayload :: doc("Payload of event jw-token. The event's specification facts are the typed value $spec_event_jw_token of 20-spec-sections.nl.").
type $JwVerifiedPayload :: JwVerifiedPayload().
derive $JwVerifiedPayload :: [eq, cmp].
note $JwVerifiedPayload :: doc("Payload of event jw-verified. The event's specification facts are the typed value $spec_event_jw_verified of 20-spec-sections.nl.").
type $JwRefreshedPayload :: JwRefreshedPayload().
derive $JwRefreshedPayload :: [eq, cmp].
note $JwRefreshedPayload :: doc("Payload of event jw-refreshed. The event's specification facts are the typed value $spec_event_jw_refreshed of 20-spec-sections.nl.").
type $JwRejectedPayload :: JwRejectedPayload().
derive $JwRejectedPayload :: [eq, cmp].
note $JwRejectedPayload :: doc("Payload of event jw-rejected. The event's specification facts are the typed value $spec_event_jw_rejected of 20-spec-sections.nl.").
type $PoPagePayload :: PoPagePayload(realm: str).
derive $PoPagePayload :: [eq, cmp].
note $PoPagePayload :: doc("Payload of event po-page. The event's specification facts are the typed value $spec_event_po_page of 20-spec-sections.nl.").
type $PoOfferedPayload :: PoOfferedPayload().
derive $PoOfferedPayload :: [eq, cmp].
note $PoOfferedPayload :: doc("Payload of event po-offered. The event's specification facts are the typed value $spec_event_po_offered of 20-spec-sections.nl.").
type $FrCreatedPayload :: FrCreatedPayload(asserted: str, defaultRole: str).
derive $FrCreatedPayload :: [eq, cmp].
note $FrCreatedPayload :: doc("Payload of event fr-created. The event's specification facts are the typed value $spec_event_fr_created of 20-spec-sections.nl.").
type $FrPrincipalCreatedPayload :: FrPrincipalCreatedPayload().
derive $FrPrincipalCreatedPayload :: [eq, cmp].
note $FrPrincipalCreatedPayload :: doc("Payload of event fr-principal-created. The event's specification facts are the typed value $spec_event_fr_principal_created of 20-spec-sections.nl.").
type $TgNoticePayload :: TgNoticePayload().
derive $TgNoticePayload :: [eq, cmp].
note $TgNoticePayload :: doc("Payload of event tg-notice. The event's specification facts are the typed value $spec_event_tg_notice of 20-spec-sections.nl.").
type $TgPresentedPayload :: TgPresentedPayload(grantRevoked: bool).
derive $TgPresentedPayload :: [eq, cmp].
note $TgPresentedPayload :: doc("Payload of event tg-presented. The event's specification facts are the typed value $spec_event_tg_presented of 20-spec-sections.nl.").
type $TgAcceptedPayload :: TgAcceptedPayload().
derive $TgAcceptedPayload :: [eq, cmp].
note $TgAcceptedPayload :: doc("Payload of event tg-accepted. The event's specification facts are the typed value $spec_event_tg_accepted of 20-spec-sections.nl.").
type $TgRefusedPayload :: TgRefusedPayload().
derive $TgRefusedPayload :: [eq, cmp].
note $TgRefusedPayload :: doc("Payload of event tg-refused. The event's specification facts are the typed value $spec_event_tg_refused of 20-spec-sections.nl.").
type $SkRotatedPayload :: SkRotatedPayload(newKid: str).
derive $SkRotatedPayload :: [eq, cmp].
note $SkRotatedPayload :: doc("Payload of event sk-rotated. The event's specification facts are the typed value $spec_event_sk_rotated of 20-spec-sections.nl.").
type $SkCompromisedPayload :: SkCompromisedPayload(kid: str, replacement: str).
derive $SkCompromisedPayload :: [eq, cmp].
note $SkCompromisedPayload :: doc("Payload of event sk-compromised. The event's specification facts are the typed value $spec_event_sk_compromised of 20-spec-sections.nl.").
type $SkTokenPayload :: SkTokenPayload(kid: str, expired: bool).
derive $SkTokenPayload :: [eq, cmp].
note $SkTokenPayload :: doc("Payload of event sk-token. The event's specification facts are the typed value $spec_event_sk_token of 20-spec-sections.nl.").
type $SkAcceptedPayload :: SkAcceptedPayload().
derive $SkAcceptedPayload :: [eq, cmp].
note $SkAcceptedPayload :: doc("Payload of event sk-accepted. The event's specification facts are the typed value $spec_event_sk_accepted of 20-spec-sections.nl.").
type $SkRefusedPayload :: SkRefusedPayload().
derive $SkRefusedPayload :: [eq, cmp].
note $SkRefusedPayload :: doc("Payload of event sk-refused. The event's specification facts are the typed value $spec_event_sk_refused of 20-spec-sections.nl.").
type $SuRequestedPayload :: SuRequestedPayload(addressExists: bool, kind: str).
derive $SuRequestedPayload :: [eq, cmp].
note $SuRequestedPayload :: doc("Payload of event su-requested. The event's specification facts are the typed value $spec_event_su_requested of 20-spec-sections.nl.").
type $SuResponseSentPayload :: SuResponseSentPayload().
derive $SuResponseSentPayload :: [eq, cmp].
note $SuResponseSentPayload :: doc("Payload of event su-response-sent. The event's specification facts are the typed value $spec_event_su_response_sent of 20-spec-sections.nl.").
type $SuAddressTakenPayload :: SuAddressTakenPayload().
derive $SuAddressTakenPayload :: [eq, cmp].
note $SuAddressTakenPayload :: doc("Payload of event su-address-taken. The event's specification facts are the typed value $spec_event_su_address_taken of 20-spec-sections.nl.").
type $SuOwnerNotifiedPayload :: SuOwnerNotifiedPayload().
derive $SuOwnerNotifiedPayload :: [eq, cmp].
note $SuOwnerNotifiedPayload :: doc("Payload of event su-owner-notified. The event's specification facts are the typed value $spec_event_su_owner_notified of 20-spec-sections.nl.").
type $NdSignedInPayload :: NdSignedInPayload(known: bool).
derive $NdSignedInPayload :: [eq, cmp].
note $NdSignedInPayload :: doc("Payload of event nd-signed-in. The event's specification facts are the typed value $spec_event_nd_signed_in of 20-spec-sections.nl.").
type $NdSessionIssuedPayload :: NdSessionIssuedPayload().
derive $NdSessionIssuedPayload :: [eq, cmp].
note $NdSessionIssuedPayload :: doc("Payload of event nd-session-issued. The event's specification facts are the typed value $spec_event_nd_session_issued of 20-spec-sections.nl.").
type $NdNoticeSentPayload :: NdNoticeSentPayload().
derive $NdNoticeSentPayload :: [eq, cmp].
note $NdNoticeSentPayload :: doc("Payload of event nd-notice-sent. The event's specification facts are the typed value $spec_event_nd_notice_sent of 20-spec-sections.nl.").
type $SrAuthenticatedPayload :: SrAuthenticatedPayload(sameBrowser: bool).
derive $SrAuthenticatedPayload :: [eq, cmp].
note $SrAuthenticatedPayload :: doc("Payload of event sr-authenticated. The event's specification facts are the typed value $spec_event_sr_authenticated of 20-spec-sections.nl.").
type $SrPasswordChangedPayload :: SrPasswordChangedPayload(initiator: str).
derive $SrPasswordChangedPayload :: [eq, cmp].
note $SrPasswordChangedPayload :: doc("Payload of event sr-password-changed. The event's specification facts are the typed value $spec_event_sr_password_changed of 20-spec-sections.nl.").
type $SrRecoveredPayload :: SrRecoveredPayload().
derive $SrRecoveredPayload :: [eq, cmp].
note $SrRecoveredPayload :: doc("Payload of event sr-recovered. The event's specification facts are the typed value $spec_event_sr_recovered of 20-spec-sections.nl.").
type $SrSignedOutPayload :: SrSignedOutPayload().
derive $SrSignedOutPayload :: [eq, cmp].
note $SrSignedOutPayload :: doc("Payload of event sr-signed-out. The event's specification facts are the typed value $spec_event_sr_signed_out of 20-spec-sections.nl.").
type $SrDeactivatedPayload :: SrDeactivatedPayload().
derive $SrDeactivatedPayload :: [eq, cmp].
note $SrDeactivatedPayload :: doc("Payload of event sr-deactivated. The event's specification facts are the typed value $spec_event_sr_deactivated of 20-spec-sections.nl.").
type $SrOwnerRevokedPayload :: SrOwnerRevokedPayload(target: str).
derive $SrOwnerRevokedPayload :: [eq, cmp].
note $SrOwnerRevokedPayload :: doc("Payload of event sr-owner-revoked. The event's specification facts are the typed value $spec_event_sr_owner_revoked of 20-spec-sections.nl.").
type $SrListPayload :: SrListPayload().
derive $SrListPayload :: [eq, cmp].
note $SrListPayload :: doc("Payload of event sr-list. The event's specification facts are the typed value $spec_event_sr_list of 20-spec-sections.nl.").
type $SrSessionValidPayload :: SrSessionValidPayload().
derive $SrSessionValidPayload :: [eq, cmp].
note $SrSessionValidPayload :: doc("Payload of event sr-session-valid. The event's specification facts are the typed value $spec_event_sr_session_valid of 20-spec-sections.nl.").
type $SrSessionInvalidPayload :: SrSessionInvalidPayload().
derive $SrSessionInvalidPayload :: [eq, cmp].
note $SrSessionInvalidPayload :: doc("Payload of event sr-session-invalid. The event's specification facts are the typed value $spec_event_sr_session_invalid of 20-spec-sections.nl.").
type $SrListedPayload :: SrListedPayload().
derive $SrListedPayload :: [eq, cmp].
note $SrListedPayload :: doc("Payload of event sr-listed. The event's specification facts are the typed value $spec_event_sr_listed of 20-spec-sections.nl.").
type $SrPublicRequestPayload :: SrPublicRequestPayload(session_id: adt(strata.types.SessionId, [])).
derive $SrPublicRequestPayload :: [eq, cmp].
note $SrPublicRequestPayload :: doc("Payload of event sr-public-request. The event's specification facts are the typed value $spec_event_sr_public_request of 20-spec-sections.nl.").
type $SrPublicServedPayload :: SrPublicServedPayload().
derive $SrPublicServedPayload :: [eq, cmp].
note $SrPublicServedPayload :: doc("Payload of event sr-public-served. The event's specification facts are the typed value $spec_event_sr_public_served of 20-spec-sections.nl.").
type $SlIssuedPayload :: SlIssuedPayload().
derive $SlIssuedPayload :: [eq, cmp].
note $SlIssuedPayload :: doc("Payload of event sl-issued. The event's specification facts are the typed value $spec_event_sl_issued of 20-spec-sections.nl.").
type $PwLockoutEndedPayload :: PwLockoutEndedPayload().
derive $PwLockoutEndedPayload :: [eq, cmp].
note $PwLockoutEndedPayload :: doc("Payload of event pw-lockout-ended. The event's specification facts are the typed value $spec_event_pw_lockout_ended of 20-spec-sections.nl.").
type $SrExpiredPayload :: SrExpiredPayload(idleMs: u64, ageMs: u64).
derive $SrExpiredPayload :: [eq, cmp].
note $SrExpiredPayload :: doc("Payload of event sr-expired. The event's specification facts are the typed value $spec_event_sr_expired of 20-spec-sections.nl.").
type $LedgerEntryPostedPayload :: LedgerEntryPostedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), account: adt(strata.types.LedgerAccountId, []), unit: adt(strata.types.LedgerUnit, []), owner: adt(strata.types.LedgerOwner, []), amount: adt(strata.types.LedgerAmount, []), balance: adt(strata.types.LedgerAmount, []), entry_sequence: u64, reason: str).
derive $LedgerEntryPostedPayload :: [eq, cmp].
note $LedgerEntryPostedPayload :: doc("Payload of event ledger-entry-posted. The event's specification facts are the typed value $spec_event_ledger_entry_posted of 20-spec-sections.nl.").
type $LdgPostRequestedPayload :: LdgPostRequestedPayload(key: str, amount: i64).
derive $LdgPostRequestedPayload :: [eq, cmp].
note $LdgPostRequestedPayload :: doc("Payload of event ldg-post-requested. The event's specification facts are the typed value $spec_event_ldg_post_requested of 20-spec-sections.nl.").
type $LdgEntryRecordedPayload :: LdgEntryRecordedPayload().
derive $LdgEntryRecordedPayload :: [eq, cmp].
note $LdgEntryRecordedPayload :: doc("Payload of event ldg-entry-recorded. The event's specification facts are the typed value $spec_event_ldg_entry_recorded of 20-spec-sections.nl.").
type $LdgPostReplayedPayload :: LdgPostReplayedPayload().
derive $LdgPostReplayedPayload :: [eq, cmp].
note $LdgPostReplayedPayload :: doc("Payload of event ldg-post-replayed. The event's specification facts are the typed value $spec_event_ldg_post_replayed of 20-spec-sections.nl.").
type $LdgRefusedFloorPayload :: LdgRefusedFloorPayload().
derive $LdgRefusedFloorPayload :: [eq, cmp].
note $LdgRefusedFloorPayload :: doc("Payload of event ldg-refused-floor. The event's specification facts are the typed value $spec_event_ldg_refused_floor of 20-spec-sections.nl.").
type $LdgRefusedCapPayload :: LdgRefusedCapPayload().
derive $LdgRefusedCapPayload :: [eq, cmp].
note $LdgRefusedCapPayload :: doc("Payload of event ldg-refused-cap. The event's specification facts are the typed value $spec_event_ldg_refused_cap of 20-spec-sections.nl.").
type $LdgAdjustRequestedPayload :: LdgAdjustRequestedPayload(value: i64).
derive $LdgAdjustRequestedPayload :: [eq, cmp].
note $LdgAdjustRequestedPayload :: doc("Payload of event ldg-adjust-requested. The event's specification facts are the typed value $spec_event_ldg_adjust_requested of 20-spec-sections.nl.").
type $LdgReplayRequestedPayload :: LdgReplayRequestedPayload().
derive $LdgReplayRequestedPayload :: [eq, cmp].
note $LdgReplayRequestedPayload :: doc("Payload of event ldg-replay-requested. The event's specification facts are the typed value $spec_event_ldg_replay_requested of 20-spec-sections.nl.").
type $LdgReplayedPayload :: LdgReplayedPayload().
derive $LdgReplayedPayload :: [eq, cmp].
note $LdgReplayedPayload :: doc("Payload of event ldg-replayed. The event's specification facts are the typed value $spec_event_ldg_replayed of 20-spec-sections.nl.").
type $LdgAttemptPayload :: LdgAttemptPayload(poster: str, amount: i64, snapshot: u64, seen: i64).
derive $LdgAttemptPayload :: [eq, cmp].
note $LdgAttemptPayload :: doc("Payload of event ldg-attempt. The event's specification facts are the typed value $spec_event_ldg_attempt of 20-spec-sections.nl.").
type $LdgRacePostedPayload :: LdgRacePostedPayload().
derive $LdgRacePostedPayload :: [eq, cmp].
note $LdgRacePostedPayload :: doc("Payload of event ldg-race-posted. The event's specification facts are the typed value $spec_event_ldg_race_posted of 20-spec-sections.nl.").
type $LdgRaceConflictPayload :: LdgRaceConflictPayload().
derive $LdgRaceConflictPayload :: [eq, cmp].
note $LdgRaceConflictPayload :: doc("Payload of event ldg-race-conflict. The event's specification facts are the typed value $spec_event_ldg_race_conflict of 20-spec-sections.nl.").
type $LdgRaceRefusedPayload :: LdgRaceRefusedPayload().
derive $LdgRaceRefusedPayload :: [eq, cmp].
note $LdgRaceRefusedPayload :: doc("Payload of event ldg-race-refused. The event's specification facts are the typed value $spec_event_ldg_race_refused of 20-spec-sections.nl.").
type $LdgChangeCommittedPayload :: LdgChangeCommittedPayload().
derive $LdgChangeCommittedPayload :: [eq, cmp].
note $LdgChangeCommittedPayload :: doc("Payload of event ldg-change-committed. The event's specification facts are the typed value $spec_event_ldg_change_committed of 20-spec-sections.nl.").
type $LdgChangeRolledBackPayload :: LdgChangeRolledBackPayload().
derive $LdgChangeRolledBackPayload :: [eq, cmp].
note $LdgChangeRolledBackPayload :: doc("Payload of event ldg-change-rolled-back. The event's specification facts are the typed value $spec_event_ldg_change_rolled_back of 20-spec-sections.nl.").
type $LdgPostingLatePayload :: LdgPostingLatePayload().
derive $LdgPostingLatePayload :: [eq, cmp].
note $LdgPostingLatePayload :: doc("Payload of event ldg-posting-late. The event's specification facts are the typed value $spec_event_ldg_posting_late of 20-spec-sections.nl.").
type $SgRecordChangedPayload :: SgRecordChangedPayload(holds: bool).
derive $SgRecordChangedPayload :: [eq, cmp].
note $SgRecordChangedPayload :: doc("Payload of event sg-record-changed. The event's specification facts are the typed value $spec_event_sg_record_changed of 20-spec-sections.nl.").
type $SgPredicateChangedPayload :: SgPredicateChangedPayload(holds: bool).
derive $SgPredicateChangedPayload :: [eq, cmp].
note $SgPredicateChangedPayload :: doc("Payload of event sg-predicate-changed. The event's specification facts are the typed value $spec_event_sg_predicate_changed of 20-spec-sections.nl.").
type $SgRolledBackPayload :: SgRolledBackPayload(holds: bool).
derive $SgRolledBackPayload :: [eq, cmp].
note $SgRolledBackPayload :: doc("Payload of event sg-rolled-back. The event's specification facts are the typed value $spec_event_sg_rolled_back of 20-spec-sections.nl.").
type $SgErasedPayload :: SgErasedPayload().
derive $SgErasedPayload :: [eq, cmp].
note $SgErasedPayload :: doc("Payload of event sg-erased. The event's specification facts are the typed value $spec_event_sg_erased of 20-spec-sections.nl.").
type $SgEnteredPayload :: SgEnteredPayload().
derive $SgEnteredPayload :: [eq, cmp].
note $SgEnteredPayload :: doc("Payload of event sg-entered. The event's specification facts are the typed value $spec_event_sg_entered of 20-spec-sections.nl.").
type $SgExitedPayload :: SgExitedPayload().
derive $SgExitedPayload :: [eq, cmp].
note $SgExitedPayload :: doc("Payload of event sg-exited. The event's specification facts are the typed value $spec_event_sg_exited of 20-spec-sections.nl.").
type $SgWriteEntryPayload :: SgWriteEntryPayload().
derive $SgWriteEntryPayload :: [eq, cmp].
note $SgWriteEntryPayload :: doc("Payload of event sg-write-entry. The event's specification facts are the typed value $spec_event_sg_write_entry of 20-spec-sections.nl.").
type $SgTimePassesPayload :: SgTimePassesPayload(holds: bool).
derive $SgTimePassesPayload :: [eq, cmp].
note $SgTimePassesPayload :: doc("Payload of event sg-time-passes. The event's specification facts are the typed value $spec_event_sg_time_passes of 20-spec-sections.nl.").
type $SgRefreshDuePayload :: SgRefreshDuePayload().
derive $SgRefreshDuePayload :: [eq, cmp].
note $SgRefreshDuePayload :: doc("Payload of event sg-refresh-due. The event's specification facts are the typed value $spec_event_sg_refresh_due of 20-spec-sections.nl.").
type $SgPredicateRedefinedPayload :: SgPredicateRedefinedPayload(people: u64).
derive $SgPredicateRedefinedPayload :: [eq, cmp].
note $SgPredicateRedefinedPayload :: doc("Payload of event sg-predicate-redefined. The event's specification facts are the typed value $spec_event_sg_predicate_redefined of 20-spec-sections.nl.").
type $SgBatchDuePayload :: SgBatchDuePayload(version: u64).
derive $SgBatchDuePayload :: [eq, cmp].
note $SgBatchDuePayload :: doc("Payload of event sg-batch-due. The event's specification facts are the typed value $spec_event_sg_batch_due of 20-spec-sections.nl.").
type $SgRebuiltPayload :: SgRebuiltPayload().
derive $SgRebuiltPayload :: [eq, cmp].
note $SgRebuiltPayload :: doc("Payload of event sg-rebuilt. The event's specification facts are the typed value $spec_event_sg_rebuilt of 20-spec-sections.nl.").
type $SgBatchDroppedPayload :: SgBatchDroppedPayload().
derive $SgBatchDroppedPayload :: [eq, cmp].
note $SgBatchDroppedPayload :: doc("Payload of event sg-batch-dropped. The event's specification facts are the typed value $spec_event_sg_batch_dropped of 20-spec-sections.nl.").
type $SgChainEditPayload :: SgChainEditPayload(hop: u64).
derive $SgChainEditPayload :: [eq, cmp].
note $SgChainEditPayload :: doc("Payload of event sg-chain-edit. The event's specification facts are the typed value $spec_event_sg_chain_edit of 20-spec-sections.nl.").
type $SgChainJobPayload :: SgChainJobPayload().
derive $SgChainJobPayload :: [eq, cmp].
note $SgChainJobPayload :: doc("Payload of event sg-chain-job. The event's specification facts are the typed value $spec_event_sg_chain_job of 20-spec-sections.nl.").
type $SgChainCutPayload :: SgChainCutPayload().
derive $SgChainCutPayload :: [eq, cmp].
note $SgChainCutPayload :: doc("Payload of event sg-chain-cut. The event's specification facts are the typed value $spec_event_sg_chain_cut of 20-spec-sections.nl.").
type $EvSettingOverrideEndedPayload :: EvSettingOverrideEndedPayload(setting_id: adt(strata.types.SettingId, [])).
derive $EvSettingOverrideEndedPayload :: [eq, cmp].
note $EvSettingOverrideEndedPayload :: doc("Payload of event ev-setting-override-ended. The event's specification facts are the typed value $spec_event_ev_setting_override_ended of 20-spec-sections.nl.").
type $EvSettingChangeRetentionElapsedPayload :: EvSettingChangeRetentionElapsedPayload(seq: u64).
derive $EvSettingChangeRetentionElapsedPayload :: [eq, cmp].
note $EvSettingChangeRetentionElapsedPayload :: doc("Payload of event ev-setting-change-retention-elapsed. The event's specification facts are the typed value $spec_event_ev_setting_change_retention_elapsed of 20-spec-sections.nl.").
type $SettingChangedPayload :: SettingChangedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str).
derive $SettingChangedPayload :: [eq, cmp].
note $SettingChangedPayload :: doc("Payload of event setting-changed. The event's specification facts are the typed value $spec_event_setting_changed of 20-spec-sections.nl.").
type $UiSettingNoticeReceivedPayload :: UiSettingNoticeReceivedPayload(setting: str, level: str).
derive $UiSettingNoticeReceivedPayload :: [eq, cmp].
note $UiSettingNoticeReceivedPayload :: doc("Payload of event ui-setting-notice-received. The event's specification facts are the typed value $spec_event_ui_setting_notice_received of 20-spec-sections.nl.").
type $StWriteAskedPayload :: StWriteAskedPayload(level: str, subject: str, value: u64, expected: u64).
derive $StWriteAskedPayload :: [eq, cmp].
note $StWriteAskedPayload :: doc("Payload of event st-write-asked. The event's specification facts are the typed value $spec_event_st_write_asked of 20-spec-sections.nl.").
type $StReadAskedPayload :: StReadAskedPayload().
derive $StReadAskedPayload :: [eq, cmp].
note $StReadAskedPayload :: doc("Payload of event st-read-asked. The event's specification facts are the typed value $spec_event_st_read_asked of 20-spec-sections.nl.").
type $StTeamLevelClosedPayload :: StTeamLevelClosedPayload().
derive $StTeamLevelClosedPayload :: [eq, cmp].
note $StTeamLevelClosedPayload :: doc("Payload of event st-team-level-closed. The event's specification facts are the typed value $spec_event_st_team_level_closed of 20-spec-sections.nl.").
type $StTenantLockSetPayload :: StTenantLockSetPayload().
derive $StTenantLockSetPayload :: [eq, cmp].
note $StTenantLockSetPayload :: doc("Payload of event st-tenant-lock-set. The event's specification facts are the typed value $spec_event_st_tenant_lock_set of 20-spec-sections.nl.").
type $StTenantLockLiftedPayload :: StTenantLockLiftedPayload().
derive $StTenantLockLiftedPayload :: [eq, cmp].
note $StTenantLockLiftedPayload :: doc("Payload of event st-tenant-lock-lifted. The event's specification facts are the typed value $spec_event_st_tenant_lock_lifted of 20-spec-sections.nl.").
type $StCommittedPayload :: StCommittedPayload().
derive $StCommittedPayload :: [eq, cmp].
note $StCommittedPayload :: doc("Payload of event st-committed. The event's specification facts are the typed value $spec_event_st_committed of 20-spec-sections.nl.").
type $StConflictPayload :: StConflictPayload().
derive $StConflictPayload :: [eq, cmp].
note $StConflictPayload :: doc("Payload of event st-conflict. The event's specification facts are the typed value $spec_event_st_conflict of 20-spec-sections.nl.").
type $StRefusedPayload :: StRefusedPayload().
derive $StRefusedPayload :: [eq, cmp].
note $StRefusedPayload :: doc("Payload of event st-refused. The event's specification facts are the typed value $spec_event_st_refused of 20-spec-sections.nl.").
type $StAnsweredPayload :: StAnsweredPayload().
derive $StAnsweredPayload :: [eq, cmp].
note $StAnsweredPayload :: doc("Payload of event st-answered. The event's specification facts are the typed value $spec_event_st_answered of 20-spec-sections.nl.").
type $AgRecordCommittedPayload :: AgRecordCommittedPayload().
derive $AgRecordCommittedPayload :: [eq, cmp].
note $AgRecordCommittedPayload :: doc("Payload of event ag-record-committed. The event's specification facts are the typed value $spec_event_ag_record_committed of 20-spec-sections.nl.").
type $AgAskedPayload :: AgAskedPayload(class: u64, scan: u64).
derive $AgAskedPayload :: [eq, cmp].
note $AgAskedPayload :: doc("Payload of event ag-asked. The event's specification facts are the typed value $spec_event_ag_asked of 20-spec-sections.nl.").
type $AgComputedPayload :: AgComputedPayload().
derive $AgComputedPayload :: [eq, cmp].
note $AgComputedPayload :: doc("Payload of event ag-computed. The event's specification facts are the typed value $spec_event_ag_computed of 20-spec-sections.nl.").
type $AgServedFromCopyPayload :: AgServedFromCopyPayload().
derive $AgServedFromCopyPayload :: [eq, cmp].
note $AgServedFromCopyPayload :: doc("Payload of event ag-served-from-copy. The event's specification facts are the typed value $spec_event_ag_served_from_copy of 20-spec-sections.nl.").
type $AgRefusedBoundPayload :: AgRefusedBoundPayload().
derive $AgRefusedBoundPayload :: [eq, cmp].
note $AgRefusedBoundPayload :: doc("Payload of event ag-refused-bound. The event's specification facts are the typed value $spec_event_ag_refused_bound of 20-spec-sections.nl.").
type $AgPartialAnsweredPayload :: AgPartialAnsweredPayload().
derive $AgPartialAnsweredPayload :: [eq, cmp].
note $AgPartialAnsweredPayload :: doc("Payload of event ag-partial-answered. The event's specification facts are the typed value $spec_event_ag_partial_answered of 20-spec-sections.nl.").
type $MailDeliveredPayload :: MailDeliveredPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), message: adt(strata.types.MessageId, []), recipient: adt(strata.types.PrincipalId, []), category: option(adt(strata.types.MessageCategoryId, [])), reference: option(adt(strata.types.SendReference, []))).
derive $MailDeliveredPayload :: [eq, cmp].
note $MailDeliveredPayload :: doc("Payload of event mail-delivered. The event's specification facts are the typed value $spec_event_mail_delivered of 20-spec-sections.nl.").
type $MailBouncedPayload :: MailBouncedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), message: adt(strata.types.MessageId, []), recipient: adt(strata.types.PrincipalId, []), category: option(adt(strata.types.MessageCategoryId, [])), reference: option(adt(strata.types.SendReference, [])), permanent: bool).
derive $MailBouncedPayload :: [eq, cmp].
note $MailBouncedPayload :: doc("Payload of event mail-bounced. The event's specification facts are the typed value $spec_event_mail_bounced of 20-spec-sections.nl.").
type $MailComplainedPayload :: MailComplainedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), message: adt(strata.types.MessageId, []), recipient: adt(strata.types.PrincipalId, []), category: option(adt(strata.types.MessageCategoryId, [])), reference: option(adt(strata.types.SendReference, []))).
derive $MailComplainedPayload :: [eq, cmp].
note $MailComplainedPayload :: doc("Payload of event mail-complained. The event's specification facts are the typed value $spec_event_mail_complained of 20-spec-sections.nl.").
type $MailUnsubscribedPayload :: MailUnsubscribedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), message: option(adt(strata.types.MessageId, [])), recipient: adt(strata.types.PrincipalId, []), category: str).
derive $MailUnsubscribedPayload :: [eq, cmp].
note $MailUnsubscribedPayload :: doc("Payload of event mail-unsubscribed. The event's specification facts are the typed value $spec_event_mail_unsubscribed of 20-spec-sections.nl.").
type $InboxNoticeReadPayload :: InboxNoticeReadPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), principal: adt(strata.types.PrincipalId, []), notice: str, topic: adt(strata.types.InboxTopic, [])).
derive $InboxNoticeReadPayload :: [eq, cmp].
note $InboxNoticeReadPayload :: doc("Payload of event inbox-notice-read. The event's specification facts are the typed value $spec_event_inbox_notice_read of 20-spec-sections.nl.").
type $FormSubmittedPayload :: FormSubmittedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), form: adt(strata.types.FormId, []), submission: adt(strata.types.SubmissionId, [])).
derive $FormSubmittedPayload :: [eq, cmp].
note $FormSubmittedPayload :: doc("Payload of event form-submitted. The event's specification facts are the typed value $spec_event_form_submitted of 20-spec-sections.nl.").
type $FileScanFinishedPayload :: FileScanFinishedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), file: str, verdict: str).
derive $FileScanFinishedPayload :: [eq, cmp].
note $FileScanFinishedPayload :: doc("Payload of event file-scan-finished. The event's specification facts are the typed value $spec_event_file_scan_finished of 20-spec-sections.nl.").
type $AppEventEmittedPayload :: AppEventEmittedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), kind: adt(strata.types.EventKind, []), payload: adt(strata.types.ValueMap, [])).
derive $AppEventEmittedPayload :: [eq, cmp].
note $AppEventEmittedPayload :: doc("Payload of event app-event-emitted. The event's specification facts are the typed value $spec_event_app_event_emitted of 20-spec-sections.nl.").
type $EvWebhookEndpointRemovedPayload :: EvWebhookEndpointRemovedPayload().
derive $EvWebhookEndpointRemovedPayload :: [eq, cmp].
note $EvWebhookEndpointRemovedPayload :: doc("Payload of event ev-webhook-endpoint-removed. The event's specification facts are the typed value $spec_event_ev_webhook_endpoint_removed of 20-spec-sections.nl.").
type $FileScannedPayload :: FileScannedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), file: adt(strata.types.Hash, []), clean: bool).
derive $FileScannedPayload :: [eq, cmp].
note $FileScannedPayload :: doc("Payload of event file-scanned. The event's specification facts are the typed value $spec_event_file_scanned of 20-spec-sections.nl.").
type $RenditionReadyPayload :: RenditionReadyPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), file: adt(strata.types.Hash, []), rendition: str, result: adt(strata.types.Hash, [])).
derive $RenditionReadyPayload :: [eq, cmp].
note $RenditionReadyPayload :: doc("Payload of event rendition-ready. The event's specification facts are the typed value $spec_event_rendition_ready of 20-spec-sections.nl.").
type $OprRedeemRequestedPayload :: OprRedeemRequestedPayload(person: str, key: str, member: bool).
derive $OprRedeemRequestedPayload :: [eq, cmp].
note $OprRedeemRequestedPayload :: doc("Payload of event opr-redeem-requested. The event's specification facts are the typed value $spec_event_opr_redeem_requested of 20-spec-sections.nl.").
type $OprWindowClosedPayload :: OprWindowClosedPayload().
derive $OprWindowClosedPayload :: [eq, cmp].
note $OprWindowClosedPayload :: doc("Payload of event opr-window-closed. The event's specification facts are the typed value $spec_event_opr_window_closed of 20-spec-sections.nl.").
type $OprRedeemCommittedPayload :: OprRedeemCommittedPayload().
derive $OprRedeemCommittedPayload :: [eq, cmp].
note $OprRedeemCommittedPayload :: doc("Payload of event opr-redeem-committed. The event's specification facts are the typed value $spec_event_opr_redeem_committed of 20-spec-sections.nl.").
type $OprRedeemReplayedPayload :: OprRedeemReplayedPayload().
derive $OprRedeemReplayedPayload :: [eq, cmp].
note $OprRedeemReplayedPayload :: doc("Payload of event opr-redeem-replayed. The event's specification facts are the typed value $spec_event_opr_redeem_replayed of 20-spec-sections.nl.").
type $OprRefusedConditionPayload :: OprRefusedConditionPayload().
derive $OprRefusedConditionPayload :: [eq, cmp].
note $OprRefusedConditionPayload :: doc("Payload of event opr-refused-condition. The event's specification facts are the typed value $spec_event_opr_refused_condition of 20-spec-sections.nl.").
type $OprRefusedLimitPayload :: OprRefusedLimitPayload().
derive $OprRefusedLimitPayload :: [eq, cmp].
note $OprRefusedLimitPayload :: doc("Payload of event opr-refused-limit. The event's specification facts are the typed value $spec_event_opr_refused_limit of 20-spec-sections.nl.").
type $OprRefusedPoolPayload :: OprRefusedPoolPayload().
derive $OprRefusedPoolPayload :: [eq, cmp].
note $OprRefusedPoolPayload :: doc("Payload of event opr-refused-pool. The event's specification facts are the typed value $spec_event_opr_refused_pool of 20-spec-sections.nl.").
type $EvWorkflowStepRunRetentionElapsedPayload :: EvWorkflowStepRunRetentionElapsedPayload(run_id: adt(strata.types.RunId, [])).
derive $EvWorkflowStepRunRetentionElapsedPayload :: [eq, cmp].
note $EvWorkflowStepRunRetentionElapsedPayload :: doc("Payload of event ev-workflow-step-run-retention-elapsed. The event's specification facts are the typed value $spec_event_ev_workflow_step_run_retention_elapsed of 20-spec-sections.nl.").
type $RaStepPayload :: RaStepPayload().
derive $RaStepPayload :: [eq, cmp].
note $RaStepPayload :: doc("Payload of event ra-step. The event's specification facts are the typed value $spec_event_ra_step of 20-spec-sections.nl.").
type $RaAuthorityPayload :: RaAuthorityPayload(holds: bool).
derive $RaAuthorityPayload :: [eq, cmp].
note $RaAuthorityPayload :: doc("Payload of event ra-authority. The event's specification facts are the typed value $spec_event_ra_authority of 20-spec-sections.nl.").
type $RaRedefinePayload :: RaRedefinePayload(holds: bool).
derive $RaRedefinePayload :: [eq, cmp].
note $RaRedefinePayload :: doc("Payload of event ra-redefine. The event's specification facts are the typed value $spec_event_ra_redefine of 20-spec-sections.nl.").
type $RaRanPayload :: RaRanPayload().
derive $RaRanPayload :: [eq, cmp].
note $RaRanPayload :: doc("Payload of event ra-ran. The event's specification facts are the typed value $spec_event_ra_ran of 20-spec-sections.nl.").
type $RaParkedPayload :: RaParkedPayload().
derive $RaParkedPayload :: [eq, cmp].
note $RaParkedPayload :: doc("Payload of event ra-parked. The event's specification facts are the typed value $spec_event_ra_parked of 20-spec-sections.nl.").
type $RaSuspendedPayload :: RaSuspendedPayload().
derive $RaSuspendedPayload :: [eq, cmp].
note $RaSuspendedPayload :: doc("Payload of event ra-suspended. The event's specification facts are the typed value $spec_event_ra_suspended of 20-spec-sections.nl.").
type $RaRefusedPayload :: RaRefusedPayload().
derive $RaRefusedPayload :: [eq, cmp].
note $RaRefusedPayload :: doc("Payload of event ra-refused. The event's specification facts are the typed value $spec_event_ra_refused of 20-spec-sections.nl.").
type $WhEventPayload :: WhEventPayload(hop: u64).
derive $WhEventPayload :: [eq, cmp].
note $WhEventPayload :: doc("Payload of event wh-event. The event's specification facts are the typed value $spec_event_wh_event of 20-spec-sections.nl.").
type $WhRunPayload :: WhRunPayload().
derive $WhRunPayload :: [eq, cmp].
note $WhRunPayload :: doc("Payload of event wh-run. The event's specification facts are the typed value $spec_event_wh_run of 20-spec-sections.nl.").
type $WhDeclinedPayload :: WhDeclinedPayload().
derive $WhDeclinedPayload :: [eq, cmp].
note $WhDeclinedPayload :: doc("Payload of event wh-declined. The event's specification facts are the typed value $spec_event_wh_declined of 20-spec-sections.nl.").
type $JqCommitPayload :: JqCommitPayload().
derive $JqCommitPayload :: [eq, cmp].
note $JqCommitPayload :: doc("Payload of event jq-commit. The event's specification facts are the typed value $spec_event_jq_commit of 20-spec-sections.nl.").
type $JqDayPayload :: JqDayPayload().
derive $JqDayPayload :: [eq, cmp].
note $JqDayPayload :: doc("Payload of event jq-day. The event's specification facts are the typed value $spec_event_jq_day of 20-spec-sections.nl.").
type $JqJobPayload :: JqJobPayload().
derive $JqJobPayload :: [eq, cmp].
note $JqJobPayload :: doc("Payload of event jq-job. The event's specification facts are the typed value $spec_event_jq_job of 20-spec-sections.nl.").
type $JqHeldPayload :: JqHeldPayload().
derive $JqHeldPayload :: [eq, cmp].
note $JqHeldPayload :: doc("Payload of event jq-held. The event's specification facts are the typed value $spec_event_jq_held of 20-spec-sections.nl.").
type $JqRefusedPayload :: JqRefusedPayload().
derive $JqRefusedPayload :: [eq, cmp].
note $JqRefusedPayload :: doc("Payload of event jq-refused. The event's specification facts are the typed value $spec_event_jq_refused of 20-spec-sections.nl.").
type $SkAttemptPayload :: SkAttemptPayload().
derive $SkAttemptPayload :: [eq, cmp].
note $SkAttemptPayload :: doc("Payload of event sk-attempt. The event's specification facts are the typed value $spec_event_sk_attempt of 20-spec-sections.nl.").
type $SkAppliedPayload :: SkAppliedPayload().
derive $SkAppliedPayload :: [eq, cmp].
note $SkAppliedPayload :: doc("Payload of event sk-applied. The event's specification facts are the typed value $spec_event_sk_applied of 20-spec-sections.nl.").
type $SkAnsweredPayload :: SkAnsweredPayload().
derive $SkAnsweredPayload :: [eq, cmp].
note $SkAnsweredPayload :: doc("Payload of event sk-answered. The event's specification facts are the typed value $spec_event_sk_answered of 20-spec-sections.nl.").
type $CiInvokedPayload :: CiInvokedPayload(capability: str).
derive $CiInvokedPayload :: [eq, cmp].
note $CiInvokedPayload :: doc("Payload of event ci-invoked. The event's specification facts are the typed value $spec_event_ci_invoked of 20-spec-sections.nl.").
type $CiAppliedPayload :: CiAppliedPayload().
derive $CiAppliedPayload :: [eq, cmp].
note $CiAppliedPayload :: doc("Payload of event ci-applied. The event's specification facts are the typed value $spec_event_ci_applied of 20-spec-sections.nl.").
type $CiRefusedPayload :: CiRefusedPayload().
derive $CiRefusedPayload :: [eq, cmp].
note $CiRefusedPayload :: doc("Payload of event ci-refused. The event's specification facts are the typed value $spec_event_ci_refused of 20-spec-sections.nl.").
type $CchProposedOverlappingPayload :: CchProposedOverlappingPayload().
derive $CchProposedOverlappingPayload :: [eq, cmp].
note $CchProposedOverlappingPayload :: doc("Payload of event cch-proposed-overlapping. The event's specification facts are the typed value $spec_event_cch_proposed_overlapping of 20-spec-sections.nl.").
type $CchProposedDisjointPayload :: CchProposedDisjointPayload().
derive $CchProposedDisjointPayload :: [eq, cmp].
note $CchProposedDisjointPayload :: doc("Payload of event cch-proposed-disjoint. The event's specification facts are the typed value $spec_event_cch_proposed_disjoint of 20-spec-sections.nl.").
type $CchRenameCommittedPayload :: CchRenameCommittedPayload().
derive $CchRenameCommittedPayload :: [eq, cmp].
note $CchRenameCommittedPayload :: doc("Payload of event cch-rename-committed. The event's specification facts are the typed value $spec_event_cch_rename_committed of 20-spec-sections.nl.").
type $CchDependentCommittedPayload :: CchDependentCommittedPayload().
derive $CchDependentCommittedPayload :: [eq, cmp].
note $CchDependentCommittedPayload :: doc("Payload of event cch-dependent-committed. The event's specification facts are the typed value $spec_event_cch_dependent_committed of 20-spec-sections.nl.").
type $DspRewriteBPayload :: DspRewriteBPayload().
derive $DspRewriteBPayload :: [eq, cmp].
note $DspRewriteBPayload :: doc("Payload of event dsp-rewrite-b. The event's specification facts are the typed value $spec_event_dsp_rewrite_b of 20-spec-sections.nl.").
type $DspRewriteCPayload :: DspRewriteCPayload().
derive $DspRewriteCPayload :: [eq, cmp].
note $DspRewriteCPayload :: doc("Payload of event dsp-rewrite-c. The event's specification facts are the typed value $spec_event_dsp_rewrite_c of 20-spec-sections.nl.").
type $DspRewriteDPayload :: DspRewriteDPayload().
derive $DspRewriteDPayload :: [eq, cmp].
note $DspRewriteDPayload :: doc("Payload of event dsp-rewrite-d. The event's specification facts are the typed value $spec_event_dsp_rewrite_d of 20-spec-sections.nl.").
type $RpnRemovalRequestedPayload :: RpnRemovalRequestedPayload().
derive $RpnRemovalRequestedPayload :: [eq, cmp].
note $RpnRemovalRequestedPayload :: doc("Payload of event rpn-removal-requested. The event's specification facts are the typed value $spec_event_rpn_removal_requested of 20-spec-sections.nl.").
type $RpnDependentMigratedPayload :: RpnDependentMigratedPayload().
derive $RpnDependentMigratedPayload :: [eq, cmp].
note $RpnDependentMigratedPayload :: doc("Payload of event rpn-dependent-migrated. The event's specification facts are the typed value $spec_event_rpn_dependent_migrated of 20-spec-sections.nl.").
type $RpnWindowClosedPayload :: RpnWindowClosedPayload().
derive $RpnWindowClosedPayload :: [eq, cmp].
note $RpnWindowClosedPayload :: doc("Payload of event rpn-window-closed. The event's specification facts are the typed value $spec_event_rpn_window_closed of 20-spec-sections.nl.").
type $NreARenamedPayload :: NreARenamedPayload().
derive $NreARenamedPayload :: [eq, cmp].
note $NreARenamedPayload :: doc("Payload of event nre-a-renamed. The event's specification facts are the typed value $spec_event_nre_a_renamed of 20-spec-sections.nl.").
type $NreBCreatedPayload :: NreBCreatedPayload().
derive $NreBCreatedPayload :: [eq, cmp].
note $NreBCreatedPayload :: doc("Payload of event nre-b-created. The event's specification facts are the typed value $spec_event_nre_b_created of 20-spec-sections.nl.").
type $NreEvaluatedPayload :: NreEvaluatedPayload().
derive $NreEvaluatedPayload :: [eq, cmp].
note $NreEvaluatedPayload :: doc("Payload of event nre-evaluated. The event's specification facts are the typed value $spec_event_nre_evaluated of 20-spec-sections.nl.").
type $SwbMigratedForwardPayload :: SwbMigratedForwardPayload().
derive $SwbMigratedForwardPayload :: [eq, cmp].
note $SwbMigratedForwardPayload :: doc("Payload of event swb-migrated-forward. The event's specification facts are the typed value $spec_event_swb_migrated_forward of 20-spec-sections.nl.").
type $SwbElementAddedPayload :: SwbElementAddedPayload().
derive $SwbElementAddedPayload :: [eq, cmp].
note $SwbElementAddedPayload :: doc("Payload of event swb-element-added. The event's specification facts are the typed value $spec_event_swb_element_added of 20-spec-sections.nl.").
type $SwbSwitchBackRequestedPayload :: SwbSwitchBackRequestedPayload().
derive $SwbSwitchBackRequestedPayload :: [eq, cmp].
note $SwbSwitchBackRequestedPayload :: doc("Payload of event swb-switch-back-requested. The event's specification facts are the typed value $spec_event_swb_switch_back_requested of 20-spec-sections.nl.").
type $TwrTakeoverPayload :: TwrTakeoverPayload(writer: str).
derive $TwrTakeoverPayload :: [eq, cmp].
note $TwrTakeoverPayload :: doc("Payload of event twr-takeover. The event's specification facts are the typed value $spec_event_twr_takeover of 20-spec-sections.nl.").
type $TwrLeaseGrantedPayload :: TwrLeaseGrantedPayload(epoch: u32, writer: str).
derive $TwrLeaseGrantedPayload :: [eq, cmp].
note $TwrLeaseGrantedPayload :: doc("Payload of event twr-lease-granted. The event's specification facts are the typed value $spec_event_twr_lease_granted of 20-spec-sections.nl.").
type $TwrIntentPayload :: TwrIntentPayload().
derive $TwrIntentPayload :: [eq, cmp].
note $TwrIntentPayload :: doc("Payload of event twr-intent. The event's specification facts are the typed value $spec_event_twr_intent of 20-spec-sections.nl.").
type $TwrDecidedPayload :: TwrDecidedPayload(writer: str).
derive $TwrDecidedPayload :: [eq, cmp].
note $TwrDecidedPayload :: doc("Payload of event twr-decided. The event's specification facts are the typed value $spec_event_twr_decided of 20-spec-sections.nl.").
type $TwrAppendPayload :: TwrAppendPayload(epoch: u32, writer: str, count: u32, base: u32).
derive $TwrAppendPayload :: [eq, cmp].
note $TwrAppendPayload :: doc("Payload of event twr-append. The event's specification facts are the typed value $spec_event_twr_append of 20-spec-sections.nl.").
type $TwrAppendedPayload :: TwrAppendedPayload(writer: str, count: u32).
derive $TwrAppendedPayload :: [eq, cmp].
note $TwrAppendedPayload :: doc("Payload of event twr-appended. The event's specification facts are the typed value $spec_event_twr_appended of 20-spec-sections.nl.").
type $TwrFencedPayload :: TwrFencedPayload(writer: str, length: u32, epoch: u32).
derive $TwrFencedPayload :: [eq, cmp].
note $TwrFencedPayload :: doc("Payload of event twr-fenced. The event's specification facts are the typed value $spec_event_twr_fenced of 20-spec-sections.nl.").
type $TwrRepliedPayload :: TwrRepliedPayload(writer: str).
derive $TwrRepliedPayload :: [eq, cmp].
note $TwrRepliedPayload :: doc("Payload of event twr-replied. The event's specification facts are the typed value $spec_event_twr_replied of 20-spec-sections.nl.").
type $TwrRoutePayload :: TwrRoutePayload(writer: str).
derive $TwrRoutePayload :: [eq, cmp].
note $TwrRoutePayload :: doc("Payload of event twr-route. The event's specification facts are the typed value $spec_event_twr_route of 20-spec-sections.nl.").
type $TwrRecoverPayload :: TwrRecoverPayload(writer: str).
derive $TwrRecoverPayload :: [eq, cmp].
note $TwrRecoverPayload :: doc("Payload of event twr-recover. The event's specification facts are the typed value $spec_event_twr_recover of 20-spec-sections.nl.").
type $TwrLogStatePayload :: TwrLogStatePayload(writer: str, length: u32, epoch: u32, mine: u32).
derive $TwrLogStatePayload :: [eq, cmp].
note $TwrLogStatePayload :: doc("Payload of event twr-log-state. The event's specification facts are the typed value $spec_event_twr_log_state of 20-spec-sections.nl.").
type $TwrLogLeasePayload :: TwrLogLeasePayload(epoch: u32).
derive $TwrLogLeasePayload :: [eq, cmp].
note $TwrLogLeasePayload :: doc("Payload of event twr-log-lease. The event's specification facts are the typed value $spec_event_twr_log_lease of 20-spec-sections.nl.").
type $TwrLogFencedPayload :: TwrLogFencedPayload(epoch: u32).
derive $TwrLogFencedPayload :: [eq, cmp].
note $TwrLogFencedPayload :: doc("Payload of event twr-log-fenced. The event's specification facts are the typed value $spec_event_twr_log_fenced of 20-spec-sections.nl.").
type $TwrDurablePayload :: TwrDurablePayload(writer: str, count: u32).
derive $TwrDurablePayload :: [eq, cmp].
note $TwrDurablePayload :: doc("Payload of event twr-durable. The event's specification facts are the typed value $spec_event_twr_durable of 20-spec-sections.nl.").
type $UiViewReplyPayload :: UiViewReplyPayload(gen: u32, person: u32).
derive $UiViewReplyPayload :: [eq, cmp].
note $UiViewReplyPayload :: doc("Payload of event ui-view-reply. The event's specification facts are the typed value $spec_event_ui_view_reply of 20-spec-sections.nl.").
type $RwChangePayload :: RwChangePayload(power: str, path: str).
derive $RwChangePayload :: [eq, cmp].
note $RwChangePayload :: doc("Payload of event rw-change. The event's specification facts are the typed value $spec_event_rw_change of 20-spec-sections.nl.").
type $RwAppliedPayload :: RwAppliedPayload().
derive $RwAppliedPayload :: [eq, cmp].
note $RwAppliedPayload :: doc("Payload of event rw-applied. The event's specification facts are the typed value $spec_event_rw_applied of 20-spec-sections.nl.").
type $RwRefusedPayload :: RwRefusedPayload().
derive $RwRefusedPayload :: [eq, cmp].
note $RwRefusedPayload :: doc("Payload of event rw-refused. The event's specification facts are the typed value $spec_event_rw_refused of 20-spec-sections.nl.").
type $AtRequestPayload :: AtRequestPayload(token: str, scope: str).
derive $AtRequestPayload :: [eq, cmp].
note $AtRequestPayload :: doc("Payload of event at-request. The event's specification facts are the typed value $spec_event_at_request of 20-spec-sections.nl.").
type $AtRevokePayload :: AtRevokePayload().
derive $AtRevokePayload :: [eq, cmp].
note $AtRevokePayload :: doc("Payload of event at-revoke. The event's specification facts are the typed value $spec_event_at_revoke of 20-spec-sections.nl.").
type $AtAppliedPayload :: AtAppliedPayload().
derive $AtAppliedPayload :: [eq, cmp].
note $AtAppliedPayload :: doc("Payload of event at-applied. The event's specification facts are the typed value $spec_event_at_applied of 20-spec-sections.nl.").
type $AtRefusedPayload :: AtRefusedPayload().
derive $AtRefusedPayload :: [eq, cmp].
note $AtRefusedPayload :: doc("Payload of event at-refused. The event's specification facts are the typed value $spec_event_at_refused of 20-spec-sections.nl.").
type $AtAuditedPayload :: AtAuditedPayload().
derive $AtAuditedPayload :: [eq, cmp].
note $AtAuditedPayload :: doc("Payload of event at-audited. The event's specification facts are the typed value $spec_event_at_audited of 20-spec-sections.nl.").
type $SbScriptOutputPayload :: SbScriptOutputPayload(kind: str).
derive $SbScriptOutputPayload :: [eq, cmp].
note $SbScriptOutputPayload :: doc("Payload of event sb-script-output. The event's specification facts are the typed value $spec_event_sb_script_output of 20-spec-sections.nl.").
type $SbTileRenderedPayload :: SbTileRenderedPayload().
derive $SbTileRenderedPayload :: [eq, cmp].
note $SbTileRenderedPayload :: doc("Payload of event sb-tile-rendered. The event's specification facts are the typed value $spec_event_sb_tile_rendered of 20-spec-sections.nl.").
type $SbTileErrorPayload :: SbTileErrorPayload().
derive $SbTileErrorPayload :: [eq, cmp].
note $SbTileErrorPayload :: doc("Payload of event sb-tile-error. The event's specification facts are the typed value $spec_event_sb_tile_error of 20-spec-sections.nl.").
type $SbIntentForwardedPayload :: SbIntentForwardedPayload().
derive $SbIntentForwardedPayload :: [eq, cmp].
note $SbIntentForwardedPayload :: doc("Payload of event sb-intent-forwarded. The event's specification facts are the typed value $spec_event_sb_intent_forwarded of 20-spec-sections.nl.").
type $SbScriptStartedPayload :: SbScriptStartedPayload().
derive $SbScriptStartedPayload :: [eq, cmp].
note $SbScriptStartedPayload :: doc("Payload of event sb-script-started. The event's specification facts are the typed value $spec_event_sb_script_started of 20-spec-sections.nl.").
type $SbScriptYieldedPayload :: SbScriptYieldedPayload().
derive $SbScriptYieldedPayload :: [eq, cmp].
note $SbScriptYieldedPayload :: doc("Payload of event sb-script-yielded. The event's specification facts are the typed value $spec_event_sb_script_yielded of 20-spec-sections.nl.").
type $SbScriptTimeoutPayload :: SbScriptTimeoutPayload().
derive $SbScriptTimeoutPayload :: [eq, cmp].
note $SbScriptTimeoutPayload :: doc("Payload of event sb-script-timeout. The event's specification facts are the typed value $spec_event_sb_script_timeout of 20-spec-sections.nl.").
type $SbWorkerTerminatedPayload :: SbWorkerTerminatedPayload().
derive $SbWorkerTerminatedPayload :: [eq, cmp].
note $SbWorkerTerminatedPayload :: doc("Payload of event sb-worker-terminated. The event's specification facts are the typed value $spec_event_sb_worker_terminated of 20-spec-sections.nl.").
type $AdDecidePayload :: AdDecidePayload(decider: str).
derive $AdDecidePayload :: [eq, cmp].
note $AdDecidePayload :: doc("Payload of event ad-decide. The event's specification facts are the typed value $spec_event_ad_decide of 20-spec-sections.nl.").
type $AdWritePayload :: AdWritePayload(expected: u64).
derive $AdWritePayload :: [eq, cmp].
note $AdWritePayload :: doc("Payload of event ad-write. The event's specification facts are the typed value $spec_event_ad_write of 20-spec-sections.nl.").
type $SrvJobFailedPayload :: SrvJobFailedPayload().
derive $SrvJobFailedPayload :: [eq, cmp].
note $SrvJobFailedPayload :: doc("Payload of event srv-job-failed. The event's specification facts are the typed value $spec_event_srv_job_failed of 20-spec-sections.nl.").
type $SrvDefineSchedulePayload :: SrvDefineSchedulePayload().
derive $SrvDefineSchedulePayload :: [eq, cmp].
note $SrvDefineSchedulePayload :: doc("Payload of event srv-define-schedule. The event's specification facts are the typed value $spec_event_srv_define_schedule of 20-spec-sections.nl.").
type $RsSweepPayload :: RsSweepPayload().
derive $RsSweepPayload :: [eq, cmp].
note $RsSweepPayload :: doc("Payload of event rs-sweep. The event's specification facts are the typed value $spec_event_rs_sweep of 20-spec-sections.nl.").
type $RsHoldPlacedPayload :: RsHoldPlacedPayload(count: u64).
derive $RsHoldPlacedPayload :: [eq, cmp].
note $RsHoldPlacedPayload :: doc("Payload of event rs-hold-placed. The event's specification facts are the typed value $spec_event_rs_hold_placed of 20-spec-sections.nl.").
type $LhHoldPlacedPayload :: LhHoldPlacedPayload().
derive $LhHoldPlacedPayload :: [eq, cmp].
note $LhHoldPlacedPayload :: doc("Payload of event lh-hold-placed. The event's specification facts are the typed value $spec_event_lh_hold_placed of 20-spec-sections.nl.").
type $LhHoldReleasedPayload :: LhHoldReleasedPayload().
derive $LhHoldReleasedPayload :: [eq, cmp].
note $LhHoldReleasedPayload :: doc("Payload of event lh-hold-released. The event's specification facts are the typed value $spec_event_lh_hold_released of 20-spec-sections.nl.").
type $LhEraseRequestedPayload :: LhEraseRequestedPayload().
derive $LhEraseRequestedPayload :: [eq, cmp].
note $LhEraseRequestedPayload :: doc("Payload of event lh-erase-requested. The event's specification facts are the typed value $spec_event_lh_erase_requested of 20-spec-sections.nl.").
type $WsrRoundPayload :: WsrRoundPayload().
derive $WsrRoundPayload :: [eq, cmp].
note $WsrRoundPayload :: doc("Payload of event wsr-round. The event's specification facts are the typed value $spec_event_wsr_round of 20-spec-sections.nl.").
type $WsrCommitPayload :: WsrCommitPayload().
derive $WsrCommitPayload :: [eq, cmp].
note $WsrCommitPayload :: doc("Payload of event wsr-commit. The event's specification facts are the typed value $spec_event_wsr_commit of 20-spec-sections.nl.").
type $WscCommitPayload :: WscCommitPayload().
derive $WscCommitPayload :: [eq, cmp].
note $WscCommitPayload :: doc("Payload of event wsc-commit. The event's specification facts are the typed value $spec_event_wsc_commit of 20-spec-sections.nl.").
type $WscReceiptPayload :: WscReceiptPayload().
derive $WscReceiptPayload :: [eq, cmp].
note $WscReceiptPayload :: doc("Payload of event wsc-receipt. The event's specification facts are the typed value $spec_event_wsc_receipt of 20-spec-sections.nl.").
type $WscReadPayload :: WscReadPayload().
derive $WscReadPayload :: [eq, cmp].
note $WscReadPayload :: doc("Payload of event wsc-read. The event's specification facts are the typed value $spec_event_wsc_read of 20-spec-sections.nl.").
type $WsbAdmitPayload :: WsbAdmitPayload(size: u64).
derive $WsbAdmitPayload :: [eq, cmp].
note $WsbAdmitPayload :: doc("Payload of event wsb-admit. The event's specification facts are the typed value $spec_event_wsb_admit of 20-spec-sections.nl.").
type $WsbEvictPayload :: WsbEvictPayload(pinned: u64, size: u64).
derive $WsbEvictPayload :: [eq, cmp].
note $WsbEvictPayload :: doc("Payload of event wsb-evict. The event's specification facts are the typed value $spec_event_wsb_evict of 20-spec-sections.nl.").
type $TlCommitPayload :: TlCommitPayload(fence: u64).
derive $TlCommitPayload :: [eq, cmp].
note $TlCommitPayload :: doc("Payload of event tl-commit. The event's specification facts are the typed value $spec_event_tl_commit of 20-spec-sections.nl.").
type $TlTakeoverPayload :: TlTakeoverPayload().
derive $TlTakeoverPayload :: [eq, cmp].
note $TlTakeoverPayload :: doc("Payload of event tl-takeover. The event's specification facts are the typed value $spec_event_tl_takeover of 20-spec-sections.nl.").
type $TlRenewedPayload :: TlRenewedPayload().
derive $TlRenewedPayload :: [eq, cmp].
note $TlRenewedPayload :: doc("Payload of event tl-renewed. The event's specification facts are the typed value $spec_event_tl_renewed of 20-spec-sections.nl.").
type $TlReadPayload :: TlReadPayload().
derive $TlReadPayload :: [eq, cmp].
note $TlReadPayload :: doc("Payload of event tl-read. The event's specification facts are the typed value $spec_event_tl_read of 20-spec-sections.nl.").
type $QcRequestPayload :: QcRequestPayload(proc: str).
derive $QcRequestPayload :: [eq, cmp].
note $QcRequestPayload :: doc("Payload of event qc-request. The event's specification facts are the typed value $spec_event_qc_request of 20-spec-sections.nl.").
type $QcWritePayload :: QcWritePayload(proc: str, seen: u64).
derive $QcWritePayload :: [eq, cmp].
note $QcWritePayload :: doc("Payload of event qc-write. The event's specification facts are the typed value $spec_event_qc_write of 20-spec-sections.nl.").
type $FsScanFinishedPayload :: FsScanFinishedPayload(clean: u64).
derive $FsScanFinishedPayload :: [eq, cmp].
note $FsScanFinishedPayload :: doc("Payload of event fs-scan-finished. The event's specification facts are the typed value $spec_event_fs_scan_finished of 20-spec-sections.nl.").
type $FsDeliveryAskedPayload :: FsDeliveryAskedPayload().
derive $FsDeliveryAskedPayload :: [eq, cmp].
note $FsDeliveryAskedPayload :: doc("Payload of event fs-delivery-asked. The event's specification facts are the typed value $spec_event_fs_delivery_asked of 20-spec-sections.nl.").
type $LecJobEndedPayload :: LecJobEndedPayload().
derive $LecJobEndedPayload :: [eq, cmp].
note $LecJobEndedPayload :: doc("Payload of event lec-job-ended. The event's specification facts are the typed value $spec_event_lec_job_ended of 20-spec-sections.nl.").
type $LecExpireAskedPayload :: LecExpireAskedPayload().
derive $LecExpireAskedPayload :: [eq, cmp].
note $LecExpireAskedPayload :: doc("Payload of event lec-expire-asked. The event's specification facts are the typed value $spec_event_lec_expire_asked of 20-spec-sections.nl.").
type $HemEmitPayload :: HemEmitPayload(id: u64).
derive $HemEmitPayload :: [eq, cmp].
note $HemEmitPayload :: doc("Payload of event hem-emit. The event's specification facts are the typed value $spec_event_hem_emit of 20-spec-sections.nl.").
type $SchChangeAskedPayload :: SchChangeAskedPayload(base: u64, overlaps: u64).
derive $SchChangeAskedPayload :: [eq, cmp].
note $SchChangeAskedPayload :: doc("Payload of event sch-change-asked. The event's specification facts are the typed value $spec_event_sch_change_asked of 20-spec-sections.nl.").
type $AgrCallPayload :: AgrCallPayload().
derive $AgrCallPayload :: [eq, cmp].
note $AgrCallPayload :: doc("Payload of event agr-call. The event's specification facts are the typed value $spec_event_agr_call of 20-spec-sections.nl.").
type $IvSignedInPayload :: IvSignedInPayload(verified: u64).
derive $IvSignedInPayload :: [eq, cmp].
note $IvSignedInPayload :: doc("Payload of event iv-signed-in. The event's specification facts are the typed value $spec_event_iv_signed_in of 20-spec-sections.nl.").
type $IvRedeemPayload :: IvRedeemPayload().
derive $IvRedeemPayload :: [eq, cmp].
note $IvRedeemPayload :: doc("Payload of event iv-redeem. The event's specification facts are the typed value $spec_event_iv_redeem of 20-spec-sections.nl.").
type $NpNoticePayload :: NpNoticePayload(topic: str).
derive $NpNoticePayload :: [eq, cmp].
note $NpNoticePayload :: doc("Payload of event np-notice. The event's specification facts are the typed value $spec_event_np_notice of 20-spec-sections.nl.").
type $QhNoticePayload :: QhNoticePayload().
derive $QhNoticePayload :: [eq, cmp].
note $QhNoticePayload :: doc("Payload of event qh-notice. The event's specification facts are the typed value $spec_event_qh_notice of 20-spec-sections.nl.").
type $QhReleasePayload :: QhReleasePayload().
derive $QhReleasePayload :: [eq, cmp].
note $QhReleasePayload :: doc("Payload of event qh-release. The event's specification facts are the typed value $spec_event_qh_release of 20-spec-sections.nl.").
type $DsThemeStepPayload :: DsThemeStepPayload(passes: u64).
derive $DsThemeStepPayload :: [eq, cmp].
note $DsThemeStepPayload :: doc("Payload of event ds-theme-step. The event's specification facts are the typed value $spec_event_ds_theme_step of 20-spec-sections.nl.").
type $DsThemePairDeployedPayload :: DsThemePairDeployedPayload(storedPasses: u64).
derive $DsThemePairDeployedPayload :: [eq, cmp].
note $DsThemePairDeployedPayload :: doc("Payload of event ds-theme-pair-deployed. The event's specification facts are the typed value $spec_event_ds_theme_pair_deployed of 20-spec-sections.nl.").
type $DsThemeDerivationUpgradedPayload :: DsThemeDerivationUpgradedPayload().
derive $DsThemeDerivationUpgradedPayload :: [eq, cmp].
note $DsThemeDerivationUpgradedPayload :: doc("Payload of event ds-theme-derivation-upgraded. The event's specification facts are the typed value $spec_event_ds_theme_derivation_upgraded of 20-spec-sections.nl.").
type $DsThemeStepAcceptedPayload :: DsThemeStepAcceptedPayload().
derive $DsThemeStepAcceptedPayload :: [eq, cmp].
note $DsThemeStepAcceptedPayload :: doc("Payload of event ds-theme-step-accepted. The event's specification facts are the typed value $spec_event_ds_theme_step_accepted of 20-spec-sections.nl.").
type $DsThemeRefusedPayload :: DsThemeRefusedPayload().
derive $DsThemeRefusedPayload :: [eq, cmp].
note $DsThemeRefusedPayload :: doc("Payload of event ds-theme-refused. The event's specification facts are the typed value $spec_event_ds_theme_refused of 20-spec-sections.nl.").
type $DsThemeWarnedPayload :: DsThemeWarnedPayload().
derive $DsThemeWarnedPayload :: [eq, cmp].
note $DsThemeWarnedPayload :: doc("Payload of event ds-theme-warned. The event's specification facts are the typed value $spec_event_ds_theme_warned of 20-spec-sections.nl.").
type $DsThemeSetRewrittenPayload :: DsThemeSetRewrittenPayload().
derive $DsThemeSetRewrittenPayload :: [eq, cmp].
note $DsThemeSetRewrittenPayload :: doc("Payload of event ds-theme-set-rewritten. The event's specification facts are the typed value $spec_event_ds_theme_set_rewritten of 20-spec-sections.nl.").
type $DsDraftWritePayload :: DsDraftWritePayload(expected: u64, agent: u64).
derive $DsDraftWritePayload :: [eq, cmp].
note $DsDraftWritePayload :: doc("Payload of event ds-draft-write. The event's specification facts are the typed value $spec_event_ds_draft_write of 20-spec-sections.nl.").
type $DsDraftWrittenPayload :: DsDraftWrittenPayload().
derive $DsDraftWrittenPayload :: [eq, cmp].
note $DsDraftWrittenPayload :: doc("Payload of event ds-draft-written. The event's specification facts are the typed value $spec_event_ds_draft_written of 20-spec-sections.nl.").
type $DsDraftRevisionMovedPayload :: DsDraftRevisionMovedPayload().
derive $DsDraftRevisionMovedPayload :: [eq, cmp].
note $DsDraftRevisionMovedPayload :: doc("Payload of event ds-draft-revision-moved. The event's specification facts are the typed value $spec_event_ds_draft_revision_moved of 20-spec-sections.nl.").
type $DsDraftDiscardPayload :: DsDraftDiscardPayload().
derive $DsDraftDiscardPayload :: [eq, cmp].
note $DsDraftDiscardPayload :: doc("Payload of event ds-draft-discard. The event's specification facts are the typed value $spec_event_ds_draft_discard of 20-spec-sections.nl.").
type $DsDraftPublishPayload :: DsDraftPublishPayload(base: u64).
derive $DsDraftPublishPayload :: [eq, cmp].
note $DsDraftPublishPayload :: doc("Payload of event ds-draft-publish. The event's specification facts are the typed value $spec_event_ds_draft_publish of 20-spec-sections.nl.").
type $DsDraftPublishedPayload :: DsDraftPublishedPayload().
derive $DsDraftPublishedPayload :: [eq, cmp].
note $DsDraftPublishedPayload :: doc("Payload of event ds-draft-published. The event's specification facts are the typed value $spec_event_ds_draft_published of 20-spec-sections.nl.").
type $DsDraftBaseStalePayload :: DsDraftBaseStalePayload().
derive $DsDraftBaseStalePayload :: [eq, cmp].
note $DsDraftBaseStalePayload :: doc("Payload of event ds-draft-base-stale. The event's specification facts are the typed value $spec_event_ds_draft_base_stale of 20-spec-sections.nl.").
type $DsDraftPublishedOnMovedBasePayload :: DsDraftPublishedOnMovedBasePayload().
derive $DsDraftPublishedOnMovedBasePayload :: [eq, cmp].
note $DsDraftPublishedOnMovedBasePayload :: doc("Payload of event ds-draft-published-on-moved-base. The event's specification facts are the typed value $spec_event_ds_draft_published_on_moved_base of 20-spec-sections.nl.").
type $DsDraftUpgradeInstalledPayload :: DsDraftUpgradeInstalledPayload().
derive $DsDraftUpgradeInstalledPayload :: [eq, cmp].
note $DsDraftUpgradeInstalledPayload :: doc("Payload of event ds-draft-upgrade-installed. The event's specification facts are the typed value $spec_event_ds_draft_upgrade_installed of 20-spec-sections.nl.").
type $DsCcRequestPayload :: DsCcRequestPayload(cls: u64).
derive $DsCcRequestPayload :: [eq, cmp].
note $DsCcRequestPayload :: doc("Payload of event ds-cc-request. The event's specification facts are the typed value $spec_event_ds_cc_request of 20-spec-sections.nl.").
type $DsCcClassPartServedPayload :: DsCcClassPartServedPayload().
derive $DsCcClassPartServedPayload :: [eq, cmp].
note $DsCcClassPartServedPayload :: doc("Payload of event ds-cc-class-part-served. The event's specification facts are the typed value $spec_event_ds_cc_class_part_served of 20-spec-sections.nl.").
type $DsCcTeamChangedPayload :: DsCcTeamChangedPayload().
derive $DsCcTeamChangedPayload :: [eq, cmp].
note $DsCcTeamChangedPayload :: doc("Payload of event ds-cc-team-changed. The event's specification facts are the typed value $spec_event_ds_cc_team_changed of 20-spec-sections.nl.").
type $DsCcGenerationNoticePayload :: DsCcGenerationNoticePayload(gen: u64).
derive $DsCcGenerationNoticePayload :: [eq, cmp].
note $DsCcGenerationNoticePayload :: doc("Payload of event ds-cc-generation-notice. The event's specification facts are the typed value $spec_event_ds_cc_generation_notice of 20-spec-sections.nl.").
type $DsCcBrowserRefetchedPayload :: DsCcBrowserRefetchedPayload().
derive $DsCcBrowserRefetchedPayload :: [eq, cmp].
note $DsCcBrowserRefetchedPayload :: doc("Payload of event ds-cc-browser-refetched. The event's specification facts are the typed value $spec_event_ds_cc_browser_refetched of 20-spec-sections.nl.").
type $DsOvUpgradeRequestedPayload :: DsOvUpgradeRequestedPayload(failing: u64).
derive $DsOvUpgradeRequestedPayload :: [eq, cmp].
note $DsOvUpgradeRequestedPayload :: doc("Payload of event ds-ov-upgrade-requested. The event's specification facts are the typed value $spec_event_ds_ov_upgrade_requested of 20-spec-sections.nl.").
type $DsOvUpgradeAppliedPayload :: DsOvUpgradeAppliedPayload().
derive $DsOvUpgradeAppliedPayload :: [eq, cmp].
note $DsOvUpgradeAppliedPayload :: doc("Payload of event ds-ov-upgrade-applied. The event's specification facts are the typed value $spec_event_ds_ov_upgrade_applied of 20-spec-sections.nl.").
type $DsOvUpgradeHeldPayload :: DsOvUpgradeHeldPayload().
derive $DsOvUpgradeHeldPayload :: [eq, cmp].
note $DsOvUpgradeHeldPayload :: doc("Payload of event ds-ov-upgrade-held. The event's specification facts are the typed value $spec_event_ds_ov_upgrade_held of 20-spec-sections.nl.").
type $DsOvOwnerNotifyPayload :: DsOvOwnerNotifyPayload().
derive $DsOvOwnerNotifyPayload :: [eq, cmp].
note $DsOvOwnerNotifyPayload :: doc("Payload of event ds-ov-owner-notify. The event's specification facts are the typed value $spec_event_ds_ov_owner_notify of 20-spec-sections.nl.").
type $DsOvOwnerNotifiedPayload :: DsOvOwnerNotifiedPayload().
derive $DsOvOwnerNotifiedPayload :: [eq, cmp].
note $DsOvOwnerNotifiedPayload :: doc("Payload of event ds-ov-owner-notified. The event's specification facts are the typed value $spec_event_ds_ov_owner_notified of 20-spec-sections.nl.").
type $DsSiStartPayload :: DsSiStartPayload().
derive $DsSiStartPayload :: [eq, cmp].
note $DsSiStartPayload :: doc("Payload of event ds-si-start. The event's specification facts are the typed value $spec_event_ds_si_start of 20-spec-sections.nl.").
type $DsSiStagePayload :: DsSiStagePayload(n: u64).
derive $DsSiStagePayload :: [eq, cmp].
note $DsSiStagePayload :: doc("Payload of event ds-si-stage. The event's specification facts are the typed value $spec_event_ds_si_stage of 20-spec-sections.nl.").
type $DsSiResumePayload :: DsSiResumePayload().
derive $DsSiResumePayload :: [eq, cmp].
note $DsSiResumePayload :: doc("Payload of event ds-si-resume. The event's specification facts are the typed value $spec_event_ds_si_resume of 20-spec-sections.nl.").
type $DsSiCompletePayload :: DsSiCompletePayload().
derive $DsSiCompletePayload :: [eq, cmp].
note $DsSiCompletePayload :: doc("Payload of event ds-si-complete. The event's specification facts are the typed value $spec_event_ds_si_complete of 20-spec-sections.nl.").
type $DsSiOtherUpgradePayload :: DsSiOtherUpgradePayload().
derive $DsSiOtherUpgradePayload :: [eq, cmp].
note $DsSiOtherUpgradePayload :: doc("Payload of event ds-si-other-upgrade. The event's specification facts are the typed value $spec_event_ds_si_other_upgrade of 20-spec-sections.nl.").
type $DsSiOtherRefusedPayload :: DsSiOtherRefusedPayload().
derive $DsSiOtherRefusedPayload :: [eq, cmp].
note $DsSiOtherRefusedPayload :: doc("Payload of event ds-si-other-refused. The event's specification facts are the typed value $spec_event_ds_si_other_refused of 20-spec-sections.nl.").
type $DsSiOtherAppliedPayload :: DsSiOtherAppliedPayload().
derive $DsSiOtherAppliedPayload :: [eq, cmp].
note $DsSiOtherAppliedPayload :: doc("Payload of event ds-si-other-applied. The event's specification facts are the typed value $spec_event_ds_si_other_applied of 20-spec-sections.nl.").
type $DsSiAbandonPayload :: DsSiAbandonPayload().
derive $DsSiAbandonPayload :: [eq, cmp].
note $DsSiAbandonPayload :: doc("Payload of event ds-si-abandon. The event's specification facts are the typed value $spec_event_ds_si_abandon of 20-spec-sections.nl.").
type $DsSiAbandonedPayload :: DsSiAbandonedPayload().
derive $DsSiAbandonedPayload :: [eq, cmp].
note $DsSiAbandonedPayload :: doc("Payload of event ds-si-abandoned. The event's specification facts are the typed value $spec_event_ds_si_abandoned of 20-spec-sections.nl.").
type $DsDrvRefusedPayload :: DsDrvRefusedPayload(inSeq: u64).
derive $DsDrvRefusedPayload :: [eq, cmp].
note $DsDrvRefusedPayload :: doc("Payload of event ds-drv-refused. The event's specification facts are the typed value $spec_event_ds_drv_refused of 20-spec-sections.nl.").
type $DsDrvCheckPayload :: DsDrvCheckPayload().
derive $DsDrvCheckPayload :: [eq, cmp].
note $DsDrvCheckPayload :: doc("Payload of event ds-drv-check. The event's specification facts are the typed value $spec_event_ds_drv_check of 20-spec-sections.nl.").
type $DsDrvStoppedPayload :: DsDrvStoppedPayload().
derive $DsDrvStoppedPayload :: [eq, cmp].
note $DsDrvStoppedPayload :: doc("Payload of event ds-drv-stopped. The event's specification facts are the typed value $spec_event_ds_drv_stopped of 20-spec-sections.nl.").
type $DsDrvSeqStepPayload :: DsDrvSeqStepPayload(last: u64).
derive $DsDrvSeqStepPayload :: [eq, cmp].
note $DsDrvSeqStepPayload :: doc("Payload of event ds-drv-seq-step. The event's specification facts are the typed value $spec_event_ds_drv_seq_step of 20-spec-sections.nl.").
type $DsDrvSequenceCompletePayload :: DsDrvSequenceCompletePayload().
derive $DsDrvSequenceCompletePayload :: [eq, cmp].
note $DsDrvSequenceCompletePayload :: doc("Payload of event ds-drv-sequence-complete. The event's specification facts are the typed value $spec_event_ds_drv_sequence_complete of 20-spec-sections.nl.").
type $DsPubRequestPayload :: DsPubRequestPayload(key: u64).
derive $DsPubRequestPayload :: [eq, cmp].
note $DsPubRequestPayload :: doc("Payload of event ds-pub-request. The event's specification facts are the typed value $spec_event_ds_pub_request of 20-spec-sections.nl.").
type $DsPubCommitPayload :: DsPubCommitPayload().
derive $DsPubCommitPayload :: [eq, cmp].
note $DsPubCommitPayload :: doc("Payload of event ds-pub-commit. The event's specification facts are the typed value $spec_event_ds_pub_commit of 20-spec-sections.nl.").
type $DsPubSchemaChangedPayload :: DsPubSchemaChangedPayload(alters: u64).
derive $DsPubSchemaChangedPayload :: [eq, cmp].
note $DsPubSchemaChangedPayload :: doc("Payload of event ds-pub-schema-changed. The event's specification facts are the typed value $spec_event_ds_pub_schema_changed of 20-spec-sections.nl.").
type $DsPubAppliedPayload :: DsPubAppliedPayload().
derive $DsPubAppliedPayload :: [eq, cmp].
note $DsPubAppliedPayload :: doc("Payload of event ds-pub-applied. The event's specification facts are the typed value $spec_event_ds_pub_applied of 20-spec-sections.nl.").
type $DsPubReplayedPayload :: DsPubReplayedPayload().
derive $DsPubReplayedPayload :: [eq, cmp].
note $DsPubReplayedPayload :: doc("Payload of event ds-pub-replayed. The event's specification facts are the typed value $spec_event_ds_pub_replayed of 20-spec-sections.nl.").
type $DsPubBaseMovedPayload :: DsPubBaseMovedPayload().
derive $DsPubBaseMovedPayload :: [eq, cmp].
note $DsPubBaseMovedPayload :: doc("Payload of event ds-pub-base-moved. The event's specification facts are the typed value $spec_event_ds_pub_base_moved of 20-spec-sections.nl.").
type $DsPubAppliedChangedDiffPayload :: DsPubAppliedChangedDiffPayload().
derive $DsPubAppliedChangedDiffPayload :: [eq, cmp].
note $DsPubAppliedChangedDiffPayload :: doc("Payload of event ds-pub-applied-changed-diff. The event's specification facts are the typed value $spec_event_ds_pub_applied_changed_diff of 20-spec-sections.nl.").
type $DsDsetNextPayload :: DsDsetNextPayload().
derive $DsDsetNextPayload :: [eq, cmp].
note $DsDsetNextPayload :: doc("Payload of event ds-dset-next. The event's specification facts are the typed value $spec_event_ds_dset_next of 20-spec-sections.nl.").
type $DsSkFloorNoticePayload :: DsSkFloorNoticePayload().
derive $DsSkFloorNoticePayload :: [eq, cmp].
note $DsSkFloorNoticePayload :: doc("Payload of event ds-sk-floor-notice. The event's specification facts are the typed value $spec_event_ds_sk_floor_notice of 20-spec-sections.nl.").
type $DsSkManifestFetchPayload :: DsSkManifestFetchPayload().
derive $DsSkManifestFetchPayload :: [eq, cmp].
note $DsSkManifestFetchPayload :: doc("Payload of event ds-sk-manifest-fetch. The event's specification facts are the typed value $spec_event_ds_sk_manifest_fetch of 20-spec-sections.nl.").
type $DsSkDrawPayload :: DsSkDrawPayload().
derive $DsSkDrawPayload :: [eq, cmp].
note $DsSkDrawPayload :: doc("Payload of event ds-sk-draw. The event's specification facts are the typed value $spec_event_ds_sk_draw of 20-spec-sections.nl.").
type $DsSkPartPayload :: DsSkPartPayload(m: u64).
derive $DsSkPartPayload :: [eq, cmp].
note $DsSkPartPayload :: doc("Payload of event ds-sk-part. The event's specification facts are the typed value $spec_event_ds_sk_part of 20-spec-sections.nl.").
type $DsSkReloadNoticePayload :: DsSkReloadNoticePayload().
derive $DsSkReloadNoticePayload :: [eq, cmp].
note $DsSkReloadNoticePayload :: doc("Payload of event ds-sk-reload-notice. The event's specification facts are the typed value $spec_event_ds_sk_reload_notice of 20-spec-sections.nl.").
type $DsSkDrawnMismatchPayload :: DsSkDrawnMismatchPayload().
derive $DsSkDrawnMismatchPayload :: [eq, cmp].
note $DsSkDrawnMismatchPayload :: doc("Payload of event ds-sk-drawn-mismatch. The event's specification facts are the typed value $spec_event_ds_sk_drawn_mismatch of 20-spec-sections.nl.").
type $DsSkRollbackPayload :: DsSkRollbackPayload().
derive $DsSkRollbackPayload :: [eq, cmp].
note $DsSkRollbackPayload :: doc("Payload of event ds-sk-rollback. The event's specification facts are the typed value $spec_event_ds_sk_rollback of 20-spec-sections.nl.").
type $DsMjWarningOpenedPayload :: DsMjWarningOpenedPayload().
derive $DsMjWarningOpenedPayload :: [eq, cmp].
note $DsMjWarningOpenedPayload :: doc("Payload of event ds-mj-warning-opened. The event's specification facts are the typed value $spec_event_ds_mj_warning_opened of 20-spec-sections.nl.").
type $DsMjOwnerMailedPayload :: DsMjOwnerMailedPayload().
derive $DsMjOwnerMailedPayload :: [eq, cmp].
note $DsMjOwnerMailedPayload :: doc("Payload of event ds-mj-owner-mailed. The event's specification facts are the typed value $spec_event_ds_mj_owner_mailed of 20-spec-sections.nl.").
type $DsMjMoveRequestedPayload :: DsMjMoveRequestedPayload().
derive $DsMjMoveRequestedPayload :: [eq, cmp].
note $DsMjMoveRequestedPayload :: doc("Payload of event ds-mj-move-requested. The event's specification facts are the typed value $spec_event_ds_mj_move_requested of 20-spec-sections.nl.").
type $DsMjMovedPayload :: DsMjMovedPayload().
derive $DsMjMovedPayload :: [eq, cmp].
note $DsMjMovedPayload :: doc("Payload of event ds-mj-moved. The event's specification facts are the typed value $spec_event_ds_mj_moved of 20-spec-sections.nl.").
type $DsMjMigrationRunPayload :: DsMjMigrationRunPayload().
derive $DsMjMigrationRunPayload :: [eq, cmp].
note $DsMjMigrationRunPayload :: doc("Payload of event ds-mj-migration-run. The event's specification facts are the typed value $spec_event_ds_mj_migration_run of 20-spec-sections.nl.").
type $DsPwGesturePayload :: DsPwGesturePayload(rank: u64, ok: u64).
derive $DsPwGesturePayload :: [eq, cmp].
note $DsPwGesturePayload :: doc("Payload of event ds-pw-gesture. The event's specification facts are the typed value $spec_event_ds_pw_gesture of 20-spec-sections.nl.").
type $DsPwWriteSentPayload :: DsPwWriteSentPayload(rank: u64, ok: u64).
derive $DsPwWriteSentPayload :: [eq, cmp].
note $DsPwWriteSentPayload :: doc("Payload of event ds-pw-write-sent. The event's specification facts are the typed value $spec_event_ds_pw_write_sent of 20-spec-sections.nl.").
type $DsPwReceiptPayload :: DsPwReceiptPayload(rank: u64).
derive $DsPwReceiptPayload :: [eq, cmp].
note $DsPwReceiptPayload :: doc("Payload of event ds-pw-receipt. The event's specification facts are the typed value $spec_event_ds_pw_receipt of 20-spec-sections.nl.").
type $DsPwRefusedPayload :: DsPwRefusedPayload().
derive $DsPwRefusedPayload :: [eq, cmp].
note $DsPwRefusedPayload :: doc("Payload of event ds-pw-refused. The event's specification facts are the typed value $spec_event_ds_pw_refused of 20-spec-sections.nl.").
type $DsWzStepPayload :: DsWzStepPayload().
derive $DsWzStepPayload :: [eq, cmp].
note $DsWzStepPayload :: doc("Payload of event ds-wz-step. The event's specification facts are the typed value $spec_event_ds_wz_step of 20-spec-sections.nl.").
type $DsWzBackPayload :: DsWzBackPayload().
derive $DsWzBackPayload :: [eq, cmp].
note $DsWzBackPayload :: doc("Payload of event ds-wz-back. The event's specification facts are the typed value $spec_event_ds_wz_back of 20-spec-sections.nl.").
type $DsWzSubmitPayload :: DsWzSubmitPayload().
derive $DsWzSubmitPayload :: [eq, cmp].
note $DsWzSubmitPayload :: doc("Payload of event ds-wz-submit. The event's specification facts are the typed value $spec_event_ds_wz_submit of 20-spec-sections.nl.").
type $DsWzIdlePayload :: DsWzIdlePayload().
derive $DsWzIdlePayload :: [eq, cmp].
note $DsWzIdlePayload :: doc("Payload of event ds-wz-idle. The event's specification facts are the typed value $spec_event_ds_wz_idle of 20-spec-sections.nl.").
type $TgTogglePayload :: TgTogglePayload(snap: u64).
derive $TgTogglePayload :: [eq, cmp].
note $TgTogglePayload :: doc("Payload of event tg-toggle. The event's specification facts are the typed value $spec_event_tg_toggle of 20-spec-sections.nl.").
type $TgConflictPayload :: TgConflictPayload().
derive $TgConflictPayload :: [eq, cmp].
note $TgConflictPayload :: doc("Payload of event tg-conflict. The event's specification facts are the typed value $spec_event_tg_conflict of 20-spec-sections.nl.").
type $TgRetriedPayload :: TgRetriedPayload().
derive $TgRetriedPayload :: [eq, cmp].
note $TgRetriedPayload :: doc("Payload of event tg-retried. The event's specification facts are the typed value $spec_event_tg_retried of 20-spec-sections.nl.").
type $LdgPostAddPayload :: LdgPostAddPayload(ref: u64).
derive $LdgPostAddPayload :: [eq, cmp].
note $LdgPostAddPayload :: doc("Payload of event ldg-post-add. The event's specification facts are the typed value $spec_event_ldg_post_add of 20-spec-sections.nl.").
type $LdgCapRefusedPayload :: LdgCapRefusedPayload().
derive $LdgCapRefusedPayload :: [eq, cmp].
note $LdgCapRefusedPayload :: doc("Payload of event ldg-cap-refused. The event's specification facts are the typed value $spec_event_ldg_cap_refused of 20-spec-sections.nl.").
type $LdgReversePayload :: LdgReversePayload(ref: u64).
derive $LdgReversePayload :: [eq, cmp].
note $LdgReversePayload :: doc("Payload of event ldg-reverse. The event's specification facts are the typed value $spec_event_ldg_reverse of 20-spec-sections.nl.").
type $LdgReverseRefusedPayload :: LdgReverseRefusedPayload().
derive $LdgReverseRefusedPayload :: [eq, cmp].
note $LdgReverseRefusedPayload :: doc("Payload of event ldg-reverse-refused. The event's specification facts are the typed value $spec_event_ldg_reverse_refused of 20-spec-sections.nl.").
type $DsCfWritePayload :: DsCfWritePayload(value: u64).
derive $DsCfWritePayload :: [eq, cmp].
note $DsCfWritePayload :: doc("Payload of event ds-cf-write. The event's specification facts are the typed value $spec_event_ds_cf_write of 20-spec-sections.nl.").
type $DsCfTickPayload :: DsCfTickPayload(minute: u64, changes: u64).
derive $DsCfTickPayload :: [eq, cmp].
note $DsCfTickPayload :: doc("Payload of event ds-cf-tick. The event's specification facts are the typed value $spec_event_ds_cf_tick of 20-spec-sections.nl.").
type $DsCrjIntervalPayload :: DsCrjIntervalPayload().
derive $DsCrjIntervalPayload :: [eq, cmp].
note $DsCrjIntervalPayload :: doc("Payload of event ds-crj-interval. The event's specification facts are the typed value $spec_event_ds_crj_interval of 20-spec-sections.nl.").
type $DsCrjBatchPayload :: DsCrjBatchPayload(n: u64).
derive $DsCrjBatchPayload :: [eq, cmp].
note $DsCrjBatchPayload :: doc("Payload of event ds-crj-batch. The event's specification facts are the typed value $spec_event_ds_crj_batch of 20-spec-sections.nl.").
type $DsCrjBatchDonePayload :: DsCrjBatchDonePayload(n: u64).
derive $DsCrjBatchDonePayload :: [eq, cmp].
note $DsCrjBatchDonePayload :: doc("Payload of event ds-crj-batch-done. The event's specification facts are the typed value $spec_event_ds_crj_batch_done of 20-spec-sections.nl.").
type $DsCrjCompletePayload :: DsCrjCompletePayload().
derive $DsCrjCompletePayload :: [eq, cmp].
note $DsCrjCompletePayload :: doc("Payload of event ds-crj-complete. The event's specification facts are the typed value $spec_event_ds_crj_complete of 20-spec-sections.nl.").
type $DsCrjRecordWrittenUnchangedPayload :: DsCrjRecordWrittenUnchangedPayload().
derive $DsCrjRecordWrittenUnchangedPayload :: [eq, cmp].
note $DsCrjRecordWrittenUnchangedPayload :: doc("Payload of event ds-crj-record-written-unchanged. The event's specification facts are the typed value $spec_event_ds_crj_record_written_unchanged of 20-spec-sections.nl.").
type $MigWritePayload :: MigWritePayload(v: u64).
derive $MigWritePayload :: [eq, cmp].
note $MigWritePayload :: doc("Payload of event mig-write. The event's specification facts are the typed value $spec_event_mig_write of 20-spec-sections.nl.").
type $MigCopyBatchPayload :: MigCopyBatchPayload().
derive $MigCopyBatchPayload :: [eq, cmp].
note $MigCopyBatchPayload :: doc("Payload of event mig-copy-batch. The event's specification facts are the typed value $spec_event_mig_copy_batch of 20-spec-sections.nl.").
type $MigMigrationWritePayload :: MigMigrationWritePayload().
derive $MigMigrationWritePayload :: [eq, cmp].
note $MigMigrationWritePayload :: doc("Payload of event mig-migration-write. The event's specification facts are the typed value $spec_event_mig_migration_write of 20-spec-sections.nl.").
type $MigRecordChangedPayload :: MigRecordChangedPayload().
derive $MigRecordChangedPayload :: [eq, cmp].
note $MigRecordChangedPayload :: doc("Payload of event mig-record-changed. The event's specification facts are the typed value $spec_event_mig_record_changed of 20-spec-sections.nl.").
type $MigReportPayload :: MigReportPayload().
derive $MigReportPayload :: [eq, cmp].
note $MigReportPayload :: doc("Payload of event mig-report. The event's specification facts are the typed value $spec_event_mig_report of 20-spec-sections.nl.").
type $MigSegmentRewrittenPayload :: MigSegmentRewrittenPayload().
derive $MigSegmentRewrittenPayload :: [eq, cmp].
note $MigSegmentRewrittenPayload :: doc("Payload of event mig-segment-rewritten. The event's specification facts are the typed value $spec_event_mig_segment_rewritten of 20-spec-sections.nl.").
type $MigRebindPayload :: MigRebindPayload().
derive $MigRebindPayload :: [eq, cmp].
note $MigRebindPayload :: doc("Payload of event mig-rebind. The event's specification facts are the typed value $spec_event_mig_rebind of 20-spec-sections.nl.").
type $MigReboundPayload :: MigReboundPayload().
derive $MigReboundPayload :: [eq, cmp].
note $MigReboundPayload :: doc("Payload of event mig-rebound. The event's specification facts are the typed value $spec_event_mig_rebound of 20-spec-sections.nl.").
type $MigRebindRefusedPayload :: MigRebindRefusedPayload().
derive $MigRebindRefusedPayload :: [eq, cmp].
note $MigRebindRefusedPayload :: doc("Payload of event mig-rebind-refused. The event's specification facts are the typed value $spec_event_mig_rebind_refused of 20-spec-sections.nl.").
type $MigReboundEarlyPayload :: MigReboundEarlyPayload().
derive $MigReboundEarlyPayload :: [eq, cmp].
note $MigReboundEarlyPayload :: doc("Payload of event mig-rebound-early. The event's specification facts are the typed value $spec_event_mig_rebound_early of 20-spec-sections.nl.").
type $MigContractPayload :: MigContractPayload().
derive $MigContractPayload :: [eq, cmp].
note $MigContractPayload :: doc("Payload of event mig-contract. The event's specification facts are the typed value $spec_event_mig_contract of 20-spec-sections.nl.").
type $MigContractedPayload :: MigContractedPayload().
derive $MigContractedPayload :: [eq, cmp].
note $MigContractedPayload :: doc("Payload of event mig-contracted. The event's specification facts are the typed value $spec_event_mig_contracted of 20-spec-sections.nl.").
type $MigFreezePayload :: MigFreezePayload().
derive $MigFreezePayload :: [eq, cmp].
note $MigFreezePayload :: doc("Payload of event mig-freeze. The event's specification facts are the typed value $spec_event_mig_freeze of 20-spec-sections.nl.").
type $MigFrozenRefusedPayload :: MigFrozenRefusedPayload().
derive $MigFrozenRefusedPayload :: [eq, cmp].
note $MigFrozenRefusedPayload :: doc("Payload of event mig-frozen-refused. The event's specification facts are the typed value $spec_event_mig_frozen_refused of 20-spec-sections.nl.").
type $MigFrozenChangeAcceptedPayload :: MigFrozenChangeAcceptedPayload().
derive $MigFrozenChangeAcceptedPayload :: [eq, cmp].
note $MigFrozenChangeAcceptedPayload :: doc("Payload of event mig-frozen-change-accepted. The event's specification facts are the typed value $spec_event_mig_frozen_change_accepted of 20-spec-sections.nl.").
type $MigTriggerFiredPayload :: MigTriggerFiredPayload().
derive $MigTriggerFiredPayload :: [eq, cmp].
note $MigTriggerFiredPayload :: doc("Payload of event mig-trigger-fired. The event's specification facts are the typed value $spec_event_mig_trigger_fired of 20-spec-sections.nl.").
type $MigTriggerFiredOnMigrationPayload :: MigTriggerFiredOnMigrationPayload().
derive $MigTriggerFiredOnMigrationPayload :: [eq, cmp].
note $MigTriggerFiredOnMigrationPayload :: doc("Payload of event mig-trigger-fired-on-migration. The event's specification facts are the typed value $spec_event_mig_trigger_fired_on_migration of 20-spec-sections.nl.").
type $FbcOptedInPayload :: FbcOptedInPayload().
derive $FbcOptedInPayload :: [eq, cmp].
note $FbcOptedInPayload :: doc("Payload of event fbc-opted-in. The event's specification facts are the typed value $spec_event_fbc_opted_in of 20-spec-sections.nl.").
type $FbcChangedPayload :: FbcChangedPayload().
derive $FbcChangedPayload :: [eq, cmp].
note $FbcChangedPayload :: doc("Payload of event fbc-changed. The event's specification facts are the typed value $spec_event_fbc_changed of 20-spec-sections.nl.").
type $FbcNoticePayload :: FbcNoticePayload().
derive $FbcNoticePayload :: [eq, cmp].
note $FbcNoticePayload :: doc("Payload of event fbc-notice. The event's specification facts are the typed value $spec_event_fbc_notice of 20-spec-sections.nl.").
type $FbcOfflinePayload :: FbcOfflinePayload().
derive $FbcOfflinePayload :: [eq, cmp].
note $FbcOfflinePayload :: doc("Payload of event fbc-offline. The event's specification facts are the typed value $spec_event_fbc_offline of 20-spec-sections.nl.").
type $FbcOnlinePayload :: FbcOnlinePayload().
derive $FbcOnlinePayload :: [eq, cmp].
note $FbcOnlinePayload :: doc("Payload of event fbc-online. The event's specification facts are the typed value $spec_event_fbc_online of 20-spec-sections.nl.").
type $FbcIdleLifetimePassedPayload :: FbcIdleLifetimePassedPayload().
derive $FbcIdleLifetimePassedPayload :: [eq, cmp].
note $FbcIdleLifetimePassedPayload :: doc("Payload of event fbc-idle-lifetime-passed. The event's specification facts are the typed value $spec_event_fbc_idle_lifetime_passed of 20-spec-sections.nl.").
type $FbcDrawPayload :: FbcDrawPayload().
derive $FbcDrawPayload :: [eq, cmp].
note $FbcDrawPayload :: doc("Payload of event fbc-draw. The event's specification facts are the typed value $spec_event_fbc_draw of 20-spec-sections.nl.").
type $FbcDrawnPayload :: FbcDrawnPayload().
derive $FbcDrawnPayload :: [eq, cmp].
note $FbcDrawnPayload :: doc("Payload of event fbc-drawn. The event's specification facts are the typed value $spec_event_fbc_drawn of 20-spec-sections.nl.").
type $FnpCommitDeferredPayload :: FnpCommitDeferredPayload().
derive $FnpCommitDeferredPayload :: [eq, cmp].
note $FnpCommitDeferredPayload :: doc("Payload of event fnp-commit-deferred. The event's specification facts are the typed value $spec_event_fnp_commit_deferred of 20-spec-sections.nl.").
type $FnpHeartbeatDuePayload :: FnpHeartbeatDuePayload().
derive $FnpHeartbeatDuePayload :: [eq, cmp].
note $FnpHeartbeatDuePayload :: doc("Payload of event fnp-heartbeat-due. The event's specification facts are the typed value $spec_event_fnp_heartbeat_due of 20-spec-sections.nl.").
type $FnpWindowEndPayload :: FnpWindowEndPayload().
derive $FnpWindowEndPayload :: [eq, cmp].
note $FnpWindowEndPayload :: doc("Payload of event fnp-window-end. The event's specification facts are the typed value $spec_event_fnp_window_end of 20-spec-sections.nl.").
type $FnpFramePayload :: FnpFramePayload().
derive $FnpFramePayload :: [eq, cmp].
note $FnpFramePayload :: doc("Payload of event fnp-frame. The event's specification facts are the typed value $spec_event_fnp_frame of 20-spec-sections.nl.").
type $FfsOriginalPayload :: FfsOriginalPayload().
derive $FfsOriginalPayload :: [eq, cmp].
note $FfsOriginalPayload :: doc("Payload of event ffs-original. The event's specification facts are the typed value $spec_event_ffs_original of 20-spec-sections.nl.").
type $FfsLookupPayload :: FfsLookupPayload().
derive $FfsLookupPayload :: [eq, cmp].
note $FfsLookupPayload :: doc("Payload of event ffs-lookup. The event's specification facts are the typed value $spec_event_ffs_lookup of 20-spec-sections.nl.").
type $FfsLookupNotFoundPayload :: FfsLookupNotFoundPayload().
derive $FfsLookupNotFoundPayload :: [eq, cmp].
note $FfsLookupNotFoundPayload :: doc("Payload of event ffs-lookup-not-found. The event's specification facts are the typed value $spec_event_ffs_lookup_not_found of 20-spec-sections.nl.").
type $FfsRefusedPayload :: FfsRefusedPayload().
derive $FfsRefusedPayload :: [eq, cmp].
note $FfsRefusedPayload :: doc("Payload of event ffs-refused. The event's specification facts are the typed value $spec_event_ffs_refused of 20-spec-sections.nl.").
type $FtoServedPayload :: FtoServedPayload().
derive $FtoServedPayload :: [eq, cmp].
note $FtoServedPayload :: doc("Payload of event fto-served. The event's specification facts are the typed value $spec_event_fto_served of 20-spec-sections.nl.").
type $FtoSnapshotPayload :: FtoSnapshotPayload().
derive $FtoSnapshotPayload :: [eq, cmp].
note $FtoSnapshotPayload :: doc("Payload of event fto-snapshot. The event's specification facts are the typed value $spec_event_fto_snapshot of 20-spec-sections.nl.").
type $FtoRotatedPayload :: FtoRotatedPayload().
derive $FtoRotatedPayload :: [eq, cmp].
note $FtoRotatedPayload :: doc("Payload of event fto-rotated. The event's specification facts are the typed value $spec_event_fto_rotated of 20-spec-sections.nl.").
type $FtoRestoredPayload :: FtoRestoredPayload().
derive $FtoRestoredPayload :: [eq, cmp].
note $FtoRestoredPayload :: doc("Payload of event fto-restored. The event's specification facts are the typed value $spec_event_fto_restored of 20-spec-sections.nl.").
type $FeoReadStartPayload :: FeoReadStartPayload().
derive $FeoReadStartPayload :: [eq, cmp].
note $FeoReadStartPayload :: doc("Payload of event feo-read-start. The event's specification facts are the typed value $spec_event_feo_read_start of 20-spec-sections.nl.").
type $FeoReadOpenPayload :: FeoReadOpenPayload().
derive $FeoReadOpenPayload :: [eq, cmp].
note $FeoReadOpenPayload :: doc("Payload of event feo-read-open. The event's specification facts are the typed value $spec_event_feo_read_open of 20-spec-sections.nl.").
type $FeoReplyPayload :: FeoReplyPayload().
derive $FeoReplyPayload :: [eq, cmp].
note $FeoReplyPayload :: doc("Payload of event feo-reply. The event's specification facts are the typed value $spec_event_feo_reply of 20-spec-sections.nl.").
type $FeoKeyDestroyedPayload :: FeoKeyDestroyedPayload().
derive $FeoKeyDestroyedPayload :: [eq, cmp].
note $FeoKeyDestroyedPayload :: doc("Payload of event feo-key-destroyed. The event's specification facts are the typed value $spec_event_feo_key_destroyed of 20-spec-sections.nl.").
type $FqNetDownPayload :: FqNetDownPayload().
derive $FqNetDownPayload :: [eq, cmp].
note $FqNetDownPayload :: doc("Payload of event fq-net-down. The event's specification facts are the typed value $spec_event_fq_net_down of 20-spec-sections.nl.").
type $FqNetUpPayload :: FqNetUpPayload().
derive $FqNetUpPayload :: [eq, cmp].
note $FqNetUpPayload :: doc("Payload of event fq-net-up. The event's specification facts are the typed value $spec_event_fq_net_up of 20-spec-sections.nl.").
type $FqDrainPayload :: FqDrainPayload().
derive $FqDrainPayload :: [eq, cmp].
note $FqDrainPayload :: doc("Payload of event fq-drain. The event's specification facts are the typed value $spec_event_fq_drain of 20-spec-sections.nl.").
type $FqSendPayload :: FqSendPayload(key: u32).
derive $FqSendPayload :: [eq, cmp].
note $FqSendPayload :: doc("Payload of event fq-send. The event's specification facts are the typed value $spec_event_fq_send of 20-spec-sections.nl.").
type $FqReplyPayload :: FqReplyPayload(key: u32).
derive $FqReplyPayload :: [eq, cmp].
note $FqReplyPayload :: doc("Payload of event fq-reply. The event's specification facts are the typed value $spec_event_fq_reply of 20-spec-sections.nl.").
type $FqRefusedPayload :: FqRefusedPayload().
derive $FqRefusedPayload :: [eq, cmp].
note $FqRefusedPayload :: doc("Payload of event fq-refused. The event's specification facts are the typed value $spec_event_fq_refused of 20-spec-sections.nl.").
type $FqTimeoutPayload :: FqTimeoutPayload().
derive $FqTimeoutPayload :: [eq, cmp].
note $FqTimeoutPayload :: doc("Payload of event fq-timeout. The event's specification facts are the typed value $spec_event_fq_timeout of 20-spec-sections.nl.").
type $FqLookupPayload :: FqLookupPayload(key: u32).
derive $FqLookupPayload :: [eq, cmp].
note $FqLookupPayload :: doc("Payload of event fq-lookup. The event's specification facts are the typed value $spec_event_fq_lookup of 20-spec-sections.nl.").
type $FqLookupFoundPayload :: FqLookupFoundPayload().
derive $FqLookupFoundPayload :: [eq, cmp].
note $FqLookupFoundPayload :: doc("Payload of event fq-lookup-found. The event's specification facts are the typed value $spec_event_fq_lookup_found of 20-spec-sections.nl.").
type $FqLookupNotFoundPayload :: FqLookupNotFoundPayload().
derive $FqLookupNotFoundPayload :: [eq, cmp].
note $FqLookupNotFoundPayload :: doc("Payload of event fq-lookup-not-found. The event's specification facts are the typed value $spec_event_fq_lookup_not_found of 20-spec-sections.nl.").
type $FqReloadedPayload :: FqReloadedPayload().
derive $FqReloadedPayload :: [eq, cmp].
note $FqReloadedPayload :: doc("Payload of event fq-reloaded. The event's specification facts are the typed value $spec_event_fq_reloaded of 20-spec-sections.nl.").
type $FqConfirmedPayload :: FqConfirmedPayload().
derive $FqConfirmedPayload :: [eq, cmp].
note $FqConfirmedPayload :: doc("Payload of event fq-confirmed. The event's specification facts are the typed value $spec_event_fq_confirmed of 20-spec-sections.nl.").
type $FqDepSendPayload :: FqDepSendPayload().
derive $FqDepSendPayload :: [eq, cmp].
note $FqDepSendPayload :: doc("Payload of event fq-dep-send. The event's specification facts are the typed value $spec_event_fq_dep_send of 20-spec-sections.nl.").
type $FtlTabOpenedPayload :: FtlTabOpenedPayload(tab: u32).
derive $FtlTabOpenedPayload :: [eq, cmp].
note $FtlTabOpenedPayload :: doc("Payload of event ftl-tab-opened. The event's specification facts are the typed value $spec_event_ftl_tab_opened of 20-spec-sections.nl.").
type $FtlLockRequestPayload :: FtlLockRequestPayload(tab: u32, steal: u32).
derive $FtlLockRequestPayload :: [eq, cmp].
note $FtlLockRequestPayload :: doc("Payload of event ftl-lock-request. The event's specification facts are the typed value $spec_event_ftl_lock_request of 20-spec-sections.nl.").
type $FtlGrantedPayload :: FtlGrantedPayload(tab: u32).
derive $FtlGrantedPayload :: [eq, cmp].
note $FtlGrantedPayload :: doc("Payload of event ftl-granted. The event's specification facts are the typed value $spec_event_ftl_granted of 20-spec-sections.nl.").
type $FtlLostPayload :: FtlLostPayload(tab: u32).
derive $FtlLostPayload :: [eq, cmp].
note $FtlLostPayload :: doc("Payload of event ftl-lost. The event's specification facts are the typed value $spec_event_ftl_lost of 20-spec-sections.nl.").
type $FtlFreezePayload :: FtlFreezePayload(tab: u32).
derive $FtlFreezePayload :: [eq, cmp].
note $FtlFreezePayload :: doc("Payload of event ftl-freeze. The event's specification facts are the typed value $spec_event_ftl_freeze of 20-spec-sections.nl.").
type $FtlThawPayload :: FtlThawPayload(tab: u32).
derive $FtlThawPayload :: [eq, cmp].
note $FtlThawPayload :: doc("Payload of event ftl-thaw. The event's specification facts are the typed value $spec_event_ftl_thaw of 20-spec-sections.nl.").
type $FtlClosePayload :: FtlClosePayload(tab: u32).
derive $FtlClosePayload :: [eq, cmp].
note $FtlClosePayload :: doc("Payload of event ftl-close. The event's specification facts are the typed value $spec_event_ftl_close of 20-spec-sections.nl.").
type $FtlHeartbeatStalePayload :: FtlHeartbeatStalePayload(tab: u32).
derive $FtlHeartbeatStalePayload :: [eq, cmp].
note $FtlHeartbeatStalePayload :: doc("Payload of event ftl-heartbeat-stale. The event's specification facts are the typed value $spec_event_ftl_heartbeat_stale of 20-spec-sections.nl.").
type $FtlSteppedDownPayload :: FtlSteppedDownPayload(tab: u32).
derive $FtlSteppedDownPayload :: [eq, cmp].
note $FtlSteppedDownPayload :: doc("Payload of event ftl-stepped-down. The event's specification facts are the typed value $spec_event_ftl_stepped_down of 20-spec-sections.nl.").
type $FtlLeadingPayload :: FtlLeadingPayload().
derive $FtlLeadingPayload :: [eq, cmp].
note $FtlLeadingPayload :: doc("Payload of event ftl-leading. The event's specification facts are the typed value $spec_event_ftl_leading of 20-spec-sections.nl.").
type $FtlNotLeadingPayload :: FtlNotLeadingPayload().
derive $FtlNotLeadingPayload :: [eq, cmp].
note $FtlNotLeadingPayload :: doc("Payload of event ftl-not-leading. The event's specification facts are the typed value $spec_event_ftl_not_leading of 20-spec-sections.nl.").
type $FtlDrainDuePayload :: FtlDrainDuePayload().
derive $FtlDrainDuePayload :: [eq, cmp].
note $FtlDrainDuePayload :: doc("Payload of event ftl-drain-due. The event's specification facts are the typed value $spec_event_ftl_drain_due of 20-spec-sections.nl.").
type $FtlLeaderActsPayload :: FtlLeaderActsPayload(tab: u32).
derive $FtlLeaderActsPayload :: [eq, cmp].
note $FtlLeaderActsPayload :: doc("Payload of event ftl-leader-acts. The event's specification facts are the typed value $spec_event_ftl_leader_acts of 20-spec-sections.nl.").
type $FcrSessionReadPayload :: FcrSessionReadPayload(authenticated: u32).
derive $FcrSessionReadPayload :: [eq, cmp].
note $FcrSessionReadPayload :: doc("Payload of event fcr-session-read. The event's specification facts are the typed value $spec_event_fcr_session_read of 20-spec-sections.nl.").
type $FcrRouteEnteredPayload :: FcrRouteEnteredPayload(guarded: u32).
derive $FcrRouteEnteredPayload :: [eq, cmp].
note $FcrRouteEnteredPayload :: doc("Payload of event fcr-route-entered. The event's specification facts are the typed value $spec_event_fcr_route_entered of 20-spec-sections.nl.").
type $FcrViewRepliedPayload :: FcrViewRepliedPayload(failed: u32, unauthenticated: u32).
derive $FcrViewRepliedPayload :: [eq, cmp].
note $FcrViewRepliedPayload :: doc("Payload of event fcr-view-replied. The event's specification facts are the typed value $spec_event_fcr_view_replied of 20-spec-sections.nl.").
type $FcrDrewSigninPayload :: FcrDrewSigninPayload().
derive $FcrDrewSigninPayload :: [eq, cmp].
note $FcrDrewSigninPayload :: doc("Payload of event fcr-drew-signin. The event's specification facts are the typed value $spec_event_fcr_drew_signin of 20-spec-sections.nl.").
type $FcrDrewErrorPayload :: FcrDrewErrorPayload().
derive $FcrDrewErrorPayload :: [eq, cmp].
note $FcrDrewErrorPayload :: doc("Payload of event fcr-drew-error. The event's specification facts are the typed value $spec_event_fcr_drew_error of 20-spec-sections.nl.").
type $FcrDrewViewPayload :: FcrDrewViewPayload().
derive $FcrDrewViewPayload :: [eq, cmp].
note $FcrDrewViewPayload :: doc("Payload of event fcr-drew-view. The event's specification facts are the typed value $spec_event_fcr_drew_view of 20-spec-sections.nl.").
type $RsiFailedPayload :: RsiFailedPayload().
derive $RsiFailedPayload :: [eq, cmp].
note $RsiFailedPayload :: doc("Payload of event rsi-failed. The event's specification facts are the typed value $spec_event_rsi_failed of 20-spec-sections.nl.").
type $RsiAttemptPayload :: RsiAttemptPayload().
derive $RsiAttemptPayload :: [eq, cmp].
note $RsiAttemptPayload :: doc("Payload of event rsi-attempt. The event's specification facts are the typed value $spec_event_rsi_attempt of 20-spec-sections.nl.").
type $RsiLetThroughPayload :: RsiLetThroughPayload().
derive $RsiLetThroughPayload :: [eq, cmp].
note $RsiLetThroughPayload :: doc("Payload of event rsi-let-through. The event's specification facts are the typed value $spec_event_rsi_let_through of 20-spec-sections.nl.").
type $RsiSlowedPayload :: RsiSlowedPayload().
derive $RsiSlowedPayload :: [eq, cmp].
note $RsiSlowedPayload :: doc("Payload of event rsi-slowed. The event's specification facts are the typed value $spec_event_rsi_slowed of 20-spec-sections.nl.").
type $NarReplacedPayload :: NarReplacedPayload().
derive $NarReplacedPayload :: [eq, cmp].
note $NarReplacedPayload :: doc("Payload of event nar-replaced. The event's specification facts are the typed value $spec_event_nar_replaced of 20-spec-sections.nl.").
type $NarPurgePayload :: NarPurgePayload().
derive $NarPurgePayload :: [eq, cmp].
note $NarPurgePayload :: doc("Payload of event nar-purge. The event's specification facts are the typed value $spec_event_nar_purge of 20-spec-sections.nl.").
type $NarReadPayload :: NarReadPayload().
derive $NarReadPayload :: [eq, cmp].
note $NarReadPayload :: doc("Payload of event nar-read. The event's specification facts are the typed value $spec_event_nar_read of 20-spec-sections.nl.").
type $FswNewBuildWaitingPayload :: FswNewBuildWaitingPayload().
derive $FswNewBuildWaitingPayload :: [eq, cmp].
note $FswNewBuildWaitingPayload :: doc("Payload of event fsw-new-build-waiting. The event's specification facts are the typed value $spec_event_fsw_new_build_waiting of 20-spec-sections.nl.").
type $FswActivateCheckPayload :: FswActivateCheckPayload().
derive $FswActivateCheckPayload :: [eq, cmp].
note $FswActivateCheckPayload :: doc("Payload of event fsw-activate-check. The event's specification facts are the typed value $spec_event_fsw_activate_check of 20-spec-sections.nl.").
type $FswDrainStartedPayload :: FswDrainStartedPayload().
derive $FswDrainStartedPayload :: [eq, cmp].
note $FswDrainStartedPayload :: doc("Payload of event fsw-drain-started. The event's specification facts are the typed value $spec_event_fsw_drain_started of 20-spec-sections.nl.").
type $FswDrainDonePayload :: FswDrainDonePayload().
derive $FswDrainDonePayload :: [eq, cmp].
note $FswDrainDonePayload :: doc("Payload of event fsw-drain-done. The event's specification facts are the typed value $spec_event_fsw_drain_done of 20-spec-sections.nl.").
type $FswActivatedPayload :: FswActivatedPayload().
derive $FswActivatedPayload :: [eq, cmp].
note $FswActivatedPayload :: doc("Payload of event fsw-activated. The event's specification facts are the typed value $spec_event_fsw_activated of 20-spec-sections.nl.").
type $FnvRequestedPayload :: FnvRequestedPayload().
derive $FnvRequestedPayload :: [eq, cmp].
note $FnvRequestedPayload :: doc("Payload of event fnv-requested. The event's specification facts are the typed value $spec_event_fnv_requested of 20-spec-sections.nl.").
type $FnvResponsePayload :: FnvResponsePayload().
derive $FnvResponsePayload :: [eq, cmp].
note $FnvResponsePayload :: doc("Payload of event fnv-response. The event's specification facts are the typed value $spec_event_fnv_response of 20-spec-sections.nl.").
type $FnvTimeoutPayload :: FnvTimeoutPayload().
derive $FnvTimeoutPayload :: [eq, cmp].
note $FnvTimeoutPayload :: doc("Payload of event fnv-timeout. The event's specification facts are the typed value $spec_event_fnv_timeout of 20-spec-sections.nl.").
type $FnvPageServedPayload :: FnvPageServedPayload().
derive $FnvPageServedPayload :: [eq, cmp].
note $FnvPageServedPayload :: doc("Payload of event fnv-page-served. The event's specification facts are the typed value $spec_event_fnv_page_served of 20-spec-sections.nl.").
type $FnvShellServedPayload :: FnvShellServedPayload().
derive $FnvShellServedPayload :: [eq, cmp].
note $FnvShellServedPayload :: doc("Payload of event fnv-shell-served. The event's specification facts are the typed value $spec_event_fnv_shell_served of 20-spec-sections.nl.").
type $RqJobQueuedPayload :: RqJobQueuedPayload().
derive $RqJobQueuedPayload :: [eq, cmp].
note $RqJobQueuedPayload :: doc("Payload of event rq-job-queued. The event's specification facts are the typed value $spec_event_rq_job_queued of 20-spec-sections.nl.").
type $RqSnapshotPayload :: RqSnapshotPayload().
derive $RqSnapshotPayload :: [eq, cmp].
note $RqSnapshotPayload :: doc("Payload of event rq-snapshot. The event's specification facts are the typed value $spec_event_rq_snapshot of 20-spec-sections.nl.").
type $RqWorkerStartPayload :: RqWorkerStartPayload().
derive $RqWorkerStartPayload :: [eq, cmp].
note $RqWorkerStartPayload :: doc("Payload of event rq-worker-start. The event's specification facts are the typed value $spec_event_rq_worker_start of 20-spec-sections.nl.").
type $RqRestorePayload :: RqRestorePayload().
derive $RqRestorePayload :: [eq, cmp].
note $RqRestorePayload :: doc("Payload of event rq-restore. The event's specification facts are the typed value $spec_event_rq_restore of 20-spec-sections.nl.").
type $RqDropPayload :: RqDropPayload().
derive $RqDropPayload :: [eq, cmp].
note $RqDropPayload :: doc("Payload of event rq-drop. The event's specification facts are the typed value $spec_event_rq_drop of 20-spec-sections.nl.").
type $RqReleasePayload :: RqReleasePayload().
derive $RqReleasePayload :: [eq, cmp].
note $RqReleasePayload :: doc("Payload of event rq-release. The event's specification facts are the typed value $spec_event_rq_release of 20-spec-sections.nl.").
type $RqMailSentPayload :: RqMailSentPayload().
derive $RqMailSentPayload :: [eq, cmp].
note $RqMailSentPayload :: doc("Payload of event rq-mail-sent. The event's specification facts are the typed value $spec_event_rq_mail_sent of 20-spec-sections.nl.").
type $RqCommitEventPayload :: RqCommitEventPayload().
derive $RqCommitEventPayload :: [eq, cmp].
note $RqCommitEventPayload :: doc("Payload of event rq-commit-event. The event's specification facts are the typed value $spec_event_rq_commit_event of 20-spec-sections.nl.").
type $RqPublishPayload :: RqPublishPayload().
derive $RqPublishPayload :: [eq, cmp].
note $RqPublishPayload :: doc("Payload of event rq-publish. The event's specification facts are the typed value $spec_event_rq_publish of 20-spec-sections.nl.").
type $RqPublishedPayload :: RqPublishedPayload(seq: u64).
derive $RqPublishedPayload :: [eq, cmp].
note $RqPublishedPayload :: doc("Payload of event rq-published. The event's specification facts are the typed value $spec_event_rq_published of 20-spec-sections.nl.").
type $SoSetupPayload :: SoSetupPayload(owners: u64).
derive $SoSetupPayload :: [eq, cmp].
note $SoSetupPayload :: doc("Payload of event so-setup. The event's specification facts are the typed value $spec_event_so_setup of 20-spec-sections.nl.").
type $ScimDeactivateRequestedPayload :: ScimDeactivateRequestedPayload().
derive $ScimDeactivateRequestedPayload :: [eq, cmp].
note $ScimDeactivateRequestedPayload :: doc("Payload of event scim-deactivate-requested. The event's specification facts are the typed value $spec_event_scim_deactivate_requested of 20-spec-sections.nl.").
type $ScimDeleteRequestedPayload :: ScimDeleteRequestedPayload().
derive $ScimDeleteRequestedPayload :: [eq, cmp].
note $ScimDeleteRequestedPayload :: doc("Payload of event scim-delete-requested. The event's specification facts are the typed value $spec_event_scim_delete_requested of 20-spec-sections.nl.").
type $OwnerDemoteRequestedPayload :: OwnerDemoteRequestedPayload().
derive $OwnerDemoteRequestedPayload :: [eq, cmp].
note $OwnerDemoteRequestedPayload :: doc("Payload of event owner-demote-requested. The event's specification facts are the typed value $spec_event_owner_demote_requested of 20-spec-sections.nl.").
type $SoCommitPayload :: SoCommitPayload(path: str).
derive $SoCommitPayload :: [eq, cmp].
note $SoCommitPayload :: doc("Payload of event so-commit. The event's specification facts are the typed value $spec_event_so_commit of 20-spec-sections.nl.").
type $SoAppliedPayload :: SoAppliedPayload(path: str).
derive $SoAppliedPayload :: [eq, cmp].
note $SoAppliedPayload :: doc("Payload of event so-applied. The event's specification facts are the typed value $spec_event_so_applied of 20-spec-sections.nl.").
type $ScimOwnerRefusedPayload :: ScimOwnerRefusedPayload(path: str).
derive $ScimOwnerRefusedPayload :: [eq, cmp].
note $ScimOwnerRefusedPayload :: doc("Payload of event scim-owner-refused. The event's specification facts are the typed value $spec_event_scim_owner_refused of 20-spec-sections.nl.").
type $FkAttemptPayload :: FkAttemptPayload(member: str, visit: u64).
derive $FkAttemptPayload :: [eq, cmp].
note $FkAttemptPayload :: doc("Payload of event fk-attempt. The event's specification facts are the typed value $spec_event_fk_attempt of 20-spec-sections.nl.").
type $FkAppliedPayload :: FkAppliedPayload().
derive $FkAppliedPayload :: [eq, cmp].
note $FkAppliedPayload :: doc("Payload of event fk-applied. The event's specification facts are the typed value $spec_event_fk_applied of 20-spec-sections.nl.").
type $FkAnsweredPayload :: FkAnsweredPayload().
derive $FkAnsweredPayload :: [eq, cmp].
note $FkAnsweredPayload :: doc("Payload of event fk-answered. The event's specification facts are the typed value $spec_event_fk_answered of 20-spec-sections.nl.").
type $WsReceiverPayload :: WsReceiverPayload(status: u64).
derive $WsReceiverPayload :: [eq, cmp].
note $WsReceiverPayload :: doc("Payload of event ws-receiver. The event's specification facts are the typed value $spec_event_ws_receiver of 20-spec-sections.nl.").
type $WsStepStartPayload :: WsStepStartPayload(wait: bool).
derive $WsStepStartPayload :: [eq, cmp].
note $WsStepStartPayload :: doc("Payload of event ws-step-start. The event's specification facts are the typed value $spec_event_ws_step_start of 20-spec-sections.nl.").
type $WsSendPayload :: WsSendPayload().
derive $WsSendPayload :: [eq, cmp].
note $WsSendPayload :: doc("Payload of event ws-send. The event's specification facts are the typed value $spec_event_ws_send of 20-spec-sections.nl.").
type $WsAttemptPayload :: WsAttemptPayload().
derive $WsAttemptPayload :: [eq, cmp].
note $WsAttemptPayload :: doc("Payload of event ws-attempt. The event's specification facts are the typed value $spec_event_ws_attempt of 20-spec-sections.nl.").
type $WsDeliveryDeliveredPayload :: WsDeliveryDeliveredPayload(status: u64).
derive $WsDeliveryDeliveredPayload :: [eq, cmp].
note $WsDeliveryDeliveredPayload :: doc("Payload of event ws-delivery-delivered. The event's specification facts are the typed value $spec_event_ws_delivery_delivered of 20-spec-sections.nl.").
type $WsDeliveryDeadPayload :: WsDeliveryDeadPayload().
derive $WsDeliveryDeadPayload :: [eq, cmp].
note $WsDeliveryDeadPayload :: doc("Payload of event ws-delivery-dead. The event's specification facts are the typed value $spec_event_ws_delivery_dead of 20-spec-sections.nl.").
type $WsCompensatePayload :: WsCompensatePayload(step: u64).
derive $WsCompensatePayload :: [eq, cmp].
note $WsCompensatePayload :: doc("Payload of event ws-compensate. The event's specification facts are the typed value $spec_event_ws_compensate of 20-spec-sections.nl.").
type $AcctSuspendRequestedPayload :: AcctSuspendRequestedPayload(owner: bool).
derive $AcctSuspendRequestedPayload :: [eq, cmp].
note $AcctSuspendRequestedPayload :: doc("Payload of event acct-suspend-requested. The event's specification facts are the typed value $spec_event_acct_suspend_requested of 20-spec-sections.nl.").
type $AcctReactivateRequestedPayload :: AcctReactivateRequestedPayload().
derive $AcctReactivateRequestedPayload :: [eq, cmp].
note $AcctReactivateRequestedPayload :: doc("Payload of event acct-reactivate-requested. The event's specification facts are the typed value $spec_event_acct_reactivate_requested of 20-spec-sections.nl.").
type $AcctStepupDonePayload :: AcctStepupDonePayload().
derive $AcctStepupDonePayload :: [eq, cmp].
note $AcctStepupDonePayload :: doc("Payload of event acct-stepup-done. The event's specification facts are the typed value $spec_event_acct_stepup_done of 20-spec-sections.nl.").
type $AdminSessionsEndRequestedPayload :: AdminSessionsEndRequestedPayload().
derive $AdminSessionsEndRequestedPayload :: [eq, cmp].
note $AdminSessionsEndRequestedPayload :: doc("Payload of event admin-sessions-end-requested. The event's specification facts are the typed value $spec_event_admin_sessions_end_requested of 20-spec-sections.nl.").
type $SigninAttemptedPayload :: SigninAttemptedPayload().
derive $SigninAttemptedPayload :: [eq, cmp].
note $SigninAttemptedPayload :: doc("Payload of event signin-attempted. The event's specification facts are the typed value $spec_event_signin_attempted of 20-spec-sections.nl.").
type $AsSigninAcceptedPayload :: AsSigninAcceptedPayload().
derive $AsSigninAcceptedPayload :: [eq, cmp].
note $AsSigninAcceptedPayload :: doc("Payload of event as-signin-accepted. The event's specification facts are the typed value $spec_event_as_signin_accepted of 20-spec-sections.nl.").
type $AsSigninRefusedPayload :: AsSigninRefusedPayload().
derive $AsSigninRefusedPayload :: [eq, cmp].
note $AsSigninRefusedPayload :: doc("Payload of event as-signin-refused. The event's specification facts are the typed value $spec_event_as_signin_refused of 20-spec-sections.nl.").
type $AsSessionsEndedPayload :: AsSessionsEndedPayload().
derive $AsSessionsEndedPayload :: [eq, cmp].
note $AsSessionsEndedPayload :: doc("Payload of event as-sessions-ended. The event's specification facts are the typed value $spec_event_as_sessions_ended of 20-spec-sections.nl.").
type $AsStepupRequiredPayload :: AsStepupRequiredPayload().
derive $AsStepupRequiredPayload :: [eq, cmp].
note $AsStepupRequiredPayload :: doc("Payload of event as-stepup-required. The event's specification facts are the typed value $spec_event_as_stepup_required of 20-spec-sections.nl.").
type $AsRefusedLastOwnerPayload :: AsRefusedLastOwnerPayload().
derive $AsRefusedLastOwnerPayload :: [eq, cmp].
note $AsRefusedLastOwnerPayload :: doc("Payload of event as-refused-last-owner. The event's specification facts are the typed value $spec_event_as_refused_last_owner of 20-spec-sections.nl.").
type $IbReceivedPayload :: IbReceivedPayload(key: str, body: str).
derive $IbReceivedPayload :: [eq, cmp].
note $IbReceivedPayload :: doc("Payload of event ib-received. The event's specification facts are the typed value $spec_event_ib_received of 20-spec-sections.nl.").
type $IbRunStartedPayload :: IbRunStartedPayload().
derive $IbRunStartedPayload :: [eq, cmp].
note $IbRunStartedPayload :: doc("Payload of event ib-run-started. The event's specification facts are the typed value $spec_event_ib_run_started of 20-spec-sections.nl.").
type $IbRepeatPayload :: IbRepeatPayload().
derive $IbRepeatPayload :: [eq, cmp].
note $IbRepeatPayload :: doc("Payload of event ib-repeat. The event's specification facts are the typed value $spec_event_ib_repeat of 20-spec-sections.nl.").
type $IbMismatchRefusedPayload :: IbMismatchRefusedPayload().
derive $IbMismatchRefusedPayload :: [eq, cmp].
note $IbMismatchRefusedPayload :: doc("Payload of event ib-mismatch-refused. The event's specification facts are the typed value $spec_event_ib_mismatch_refused of 20-spec-sections.nl.").
type $RjSetupPayload :: RjSetupPayload(quorum: u64, branches: u64).
derive $RjSetupPayload :: [eq, cmp].
note $RjSetupPayload :: doc("Payload of event rj-setup. The event's specification facts are the typed value $spec_event_rj_setup of 20-spec-sections.nl.").
type $RjBranchDonePayload :: RjBranchDonePayload().
derive $RjBranchDonePayload :: [eq, cmp].
note $RjBranchDonePayload :: doc("Payload of event rj-branch-done. The event's specification facts are the typed value $spec_event_rj_branch_done of 20-spec-sections.nl.").
type $RjContinuedPayload :: RjContinuedPayload().
derive $RjContinuedPayload :: [eq, cmp].
note $RjContinuedPayload :: doc("Payload of event rj-continued. The event's specification facts are the typed value $spec_event_rj_continued of 20-spec-sections.nl.").
type $SgWaitStartPayload :: SgWaitStartPayload().
derive $SgWaitStartPayload :: [eq, cmp].
note $SgWaitStartPayload :: doc("Payload of event sg-wait-start. The event's specification facts are the typed value $spec_event_sg_wait_start of 20-spec-sections.nl.").
type $SgSignalPayload :: SgSignalPayload().
derive $SgSignalPayload :: [eq, cmp].
note $SgSignalPayload :: doc("Payload of event sg-signal. The event's specification facts are the typed value $spec_event_sg_signal of 20-spec-sections.nl.").
type $SgRunClosedPayload :: SgRunClosedPayload().
derive $SgRunClosedPayload :: [eq, cmp].
note $SgRunClosedPayload :: doc("Payload of event sg-run-closed. The event's specification facts are the typed value $spec_event_sg_run_closed of 20-spec-sections.nl.").
type $CrChildStartPayload :: CrChildStartPayload().
derive $CrChildStartPayload :: [eq, cmp].
note $CrChildStartPayload :: doc("Payload of event cr-child-start. The event's specification facts are the typed value $spec_event_cr_child_start of 20-spec-sections.nl.").
type $CrChildDonePayload :: CrChildDonePayload().
derive $CrChildDonePayload :: [eq, cmp].
note $CrChildDonePayload :: doc("Payload of event cr-child-done. The event's specification facts are the typed value $spec_event_cr_child_done of 20-spec-sections.nl.").
type $CrParentCancelPayload :: CrParentCancelPayload().
derive $CrParentCancelPayload :: [eq, cmp].
note $CrParentCancelPayload :: doc("Payload of event cr-parent-cancel. The event's specification facts are the typed value $spec_event_cr_parent_cancel of 20-spec-sections.nl.").
type $HtClaimPayload :: HtClaimPayload(by: str).
derive $HtClaimPayload :: [eq, cmp].
note $HtClaimPayload :: doc("Payload of event ht-claim. The event's specification facts are the typed value $spec_event_ht_claim of 20-spec-sections.nl.").
type $HtReleasePayload :: HtReleasePayload(by: str).
derive $HtReleasePayload :: [eq, cmp].
note $HtReleasePayload :: doc("Payload of event ht-release. The event's specification facts are the typed value $spec_event_ht_release of 20-spec-sections.nl.").
type $HtReassignPayload :: HtReassignPayload(by: str, to: str).
derive $HtReassignPayload :: [eq, cmp].
note $HtReassignPayload :: doc("Payload of event ht-reassign. The event's specification facts are the typed value $spec_event_ht_reassign of 20-spec-sections.nl.").
type $HtDecidePayload :: HtDecidePayload(by: str).
derive $HtDecidePayload :: [eq, cmp].
note $HtDecidePayload :: doc("Payload of event ht-decide. The event's specification facts are the typed value $spec_event_ht_decide of 20-spec-sections.nl.").
type $HtRefusedPayload :: HtRefusedPayload().
derive $HtRefusedPayload :: [eq, cmp].
note $HtRefusedPayload :: doc("Payload of event ht-refused. The event's specification facts are the typed value $spec_event_ht_refused of 20-spec-sections.nl.").
type $TsFirstDecidedPayload :: TsFirstDecidedPayload(by: str).
derive $TsFirstDecidedPayload :: [eq, cmp].
note $TsFirstDecidedPayload :: doc("Payload of event ts-first-decided. The event's specification facts are the typed value $spec_event_ts_first_decided of 20-spec-sections.nl.").
type $TsDecidePayload :: TsDecidePayload(by: str).
derive $TsDecidePayload :: [eq, cmp].
note $TsDecidePayload :: doc("Payload of event ts-decide. The event's specification facts are the typed value $spec_event_ts_decide of 20-spec-sections.nl.").
type $RsRunStartPayload :: RsRunStartPayload().
derive $RsRunStartPayload :: [eq, cmp].
note $RsRunStartPayload :: doc("Payload of event rs-run-start. The event's specification facts are the typed value $spec_event_rs_run_start of 20-spec-sections.nl.").
type $RsSuspendRequestedPayload :: RsSuspendRequestedPayload().
derive $RsSuspendRequestedPayload :: [eq, cmp].
note $RsSuspendRequestedPayload :: doc("Payload of event rs-suspend-requested. The event's specification facts are the typed value $spec_event_rs_suspend_requested of 20-spec-sections.nl.").
type $RsResumeRequestedPayload :: RsResumeRequestedPayload().
derive $RsResumeRequestedPayload :: [eq, cmp].
note $RsResumeRequestedPayload :: doc("Payload of event rs-resume-requested. The event's specification facts are the typed value $spec_event_rs_resume_requested of 20-spec-sections.nl.").
type $RsDeadlineFiredPayload :: RsDeadlineFiredPayload().
derive $RsDeadlineFiredPayload :: [eq, cmp].
note $RsDeadlineFiredPayload :: doc("Payload of event rs-deadline-fired. The event's specification facts are the typed value $spec_event_rs_deadline_fired of 20-spec-sections.nl.").
type $RsExtendRequestedPayload :: RsExtendRequestedPayload(by: i64).
derive $RsExtendRequestedPayload :: [eq, cmp].
note $RsExtendRequestedPayload :: doc("Payload of event rs-extend-requested. The event's specification facts are the typed value $spec_event_rs_extend_requested of 20-spec-sections.nl.").
type $RvDecidedPayload :: RvDecidedPayload().
derive $RvDecidedPayload :: [eq, cmp].
note $RvDecidedPayload :: doc("Payload of event rv-decided. The event's specification facts are the typed value $spec_event_rv_decided of 20-spec-sections.nl.").
type $RvWindowClosedPayload :: RvWindowClosedPayload().
derive $RvWindowClosedPayload :: [eq, cmp].
note $RvWindowClosedPayload :: doc("Payload of event rv-window-closed. The event's specification facts are the typed value $spec_event_rv_window_closed of 20-spec-sections.nl.").
type $RvRevokeRequestedPayload :: RvRevokeRequestedPayload().
derive $RvRevokeRequestedPayload :: [eq, cmp].
note $RvRevokeRequestedPayload :: doc("Payload of event rv-revoke-requested. The event's specification facts are the typed value $spec_event_rv_revoke_requested of 20-spec-sections.nl.").
type $CalClosePayload :: CalClosePayload().
derive $CalClosePayload :: [eq, cmp].
note $CalClosePayload :: doc("Payload of event cal-close. The event's specification facts are the typed value $spec_event_cal_close of 20-spec-sections.nl.").
type $CalOpenPayload :: CalOpenPayload().
derive $CalOpenPayload :: [eq, cmp].
note $CalOpenPayload :: doc("Payload of event cal-open. The event's specification facts are the typed value $spec_event_cal_open of 20-spec-sections.nl.").
type $CalHolidayAddedPayload :: CalHolidayAddedPayload().
derive $CalHolidayAddedPayload :: [eq, cmp].
note $CalHolidayAddedPayload :: doc("Payload of event cal-holiday-added. The event's specification facts are the typed value $spec_event_cal_holiday_added of 20-spec-sections.nl.").
type $CalHolidayStartPayload :: CalHolidayStartPayload().
derive $CalHolidayStartPayload :: [eq, cmp].
note $CalHolidayStartPayload :: doc("Payload of event cal-holiday-start. The event's specification facts are the typed value $spec_event_cal_holiday_start of 20-spec-sections.nl.").
type $CalHolidayEndPayload :: CalHolidayEndPayload().
derive $CalHolidayEndPayload :: [eq, cmp].
note $CalHolidayEndPayload :: doc("Payload of event cal-holiday-end. The event's specification facts are the typed value $spec_event_cal_holiday_end of 20-spec-sections.nl.").
type $SlcStartPayload :: SlcStartPayload().
derive $SlcStartPayload :: [eq, cmp].
note $SlcStartPayload :: doc("Payload of event slc-start. The event's specification facts are the typed value $spec_event_slc_start of 20-spec-sections.nl.").
type $SlcTickPayload :: SlcTickPayload().
derive $SlcTickPayload :: [eq, cmp].
note $SlcTickPayload :: doc("Payload of event slc-tick. The event's specification facts are the typed value $spec_event_slc_tick of 20-spec-sections.nl.").
type $SlcPausePayload :: SlcPausePayload().
derive $SlcPausePayload :: [eq, cmp].
note $SlcPausePayload :: doc("Payload of event slc-pause. The event's specification facts are the typed value $spec_event_slc_pause of 20-spec-sections.nl.").
type $SlcResumePayload :: SlcResumePayload().
derive $SlcResumePayload :: [eq, cmp].
note $SlcResumePayload :: doc("Payload of event slc-resume. The event's specification facts are the typed value $spec_event_slc_resume of 20-spec-sections.nl.").
type $SlcMetPayload :: SlcMetPayload().
derive $SlcMetPayload :: [eq, cmp].
note $SlcMetPayload :: doc("Payload of event slc-met. The event's specification facts are the typed value $spec_event_slc_met of 20-spec-sections.nl.").
type $WdSetPayload :: WdSetPayload().
derive $WdSetPayload :: [eq, cmp].
note $WdSetPayload :: doc("Payload of event wd-set. The event's specification facts are the typed value $spec_event_wd_set of 20-spec-sections.nl.").
type $WdDuePayload :: WdDuePayload(version: u64).
derive $WdDuePayload :: [eq, cmp].
note $WdDuePayload :: doc("Payload of event wd-due. The event's specification facts are the typed value $spec_event_wd_due of 20-spec-sections.nl.").
type $WdFiredPayload :: WdFiredPayload().
derive $WdFiredPayload :: [eq, cmp].
note $WdFiredPayload :: doc("Payload of event wd-fired. The event's specification facts are the typed value $spec_event_wd_fired of 20-spec-sections.nl.").
type $AgGrantedPayload :: AgGrantedPayload().
derive $AgGrantedPayload :: [eq, cmp].
note $AgGrantedPayload :: doc("Payload of event ag-granted. The event's specification facts are the typed value $spec_event_ag_granted of 20-spec-sections.nl.").
type $AgRevocationDuePayload :: AgRevocationDuePayload().
derive $AgRevocationDuePayload :: [eq, cmp].
note $AgRevocationDuePayload :: doc("Payload of event ag-revocation-due. The event's specification facts are the typed value $spec_event_ag_revocation_due of 20-spec-sections.nl.").
type $AgAccessUsedPayload :: AgAccessUsedPayload().
derive $AgAccessUsedPayload :: [eq, cmp].
note $AgAccessUsedPayload :: doc("Payload of event ag-access-used. The event's specification facts are the typed value $spec_event_ag_access_used of 20-spec-sections.nl.").
type $RsAssignStepPayload :: RsAssignStepPayload(powers: bool).
derive $RsAssignStepPayload :: [eq, cmp].
note $RsAssignStepPayload :: doc("Payload of event rs-assign-step. The event's specification facts are the typed value $spec_event_rs_assign_step of 20-spec-sections.nl.").
type $BgIssueRequestedPayload :: BgIssueRequestedPayload(forbidden: bool).
derive $BgIssueRequestedPayload :: [eq, cmp].
note $BgIssueRequestedPayload :: doc("Payload of event bg-issue-requested. The event's specification facts are the typed value $spec_event_bg_issue_requested of 20-spec-sections.nl.").
type $BgExpiredPayload :: BgExpiredPayload().
derive $BgExpiredPayload :: [eq, cmp].
note $BgExpiredPayload :: doc("Payload of event bg-expired. The event's specification facts are the typed value $spec_event_bg_expired of 20-spec-sections.nl.").
type $BgReadAttemptedPayload :: BgReadAttemptedPayload().
derive $BgReadAttemptedPayload :: [eq, cmp].
note $BgReadAttemptedPayload :: doc("Payload of event bg-read-attempted. The event's specification facts are the typed value $spec_event_bg_read_attempted of 20-spec-sections.nl.").
type $CnCallPayload :: CnCallPayload().
derive $CnCallPayload :: [eq, cmp].
note $CnCallPayload :: doc("Payload of event cn-call. The event's specification facts are the typed value $spec_event_cn_call of 20-spec-sections.nl.").
type $CnResponsePayload :: CnResponsePayload(status: u64, retryAfter: u64).
derive $CnResponsePayload :: [eq, cmp].
note $CnResponsePayload :: doc("Payload of event cn-response. The event's specification facts are the typed value $spec_event_cn_response of 20-spec-sections.nl.").
type $CnRetryDuePayload :: CnRetryDuePayload().
derive $CnRetryDuePayload :: [eq, cmp].
note $CnRetryDuePayload :: doc("Payload of event cn-retry-due. The event's specification facts are the typed value $spec_event_cn_retry_due of 20-spec-sections.nl.").
type $CnAttemptPayload :: CnAttemptPayload().
derive $CnAttemptPayload :: [eq, cmp].
note $CnAttemptPayload :: doc("Payload of event cn-attempt. The event's specification facts are the typed value $spec_event_cn_attempt of 20-spec-sections.nl.").
type $PlFetchPayload :: PlFetchPayload().
derive $PlFetchPayload :: [eq, cmp].
note $PlFetchPayload :: doc("Payload of event pl-fetch. The event's specification facts are the typed value $spec_event_pl_fetch of 20-spec-sections.nl.").
type $PlCommitPayload :: PlCommitPayload().
derive $PlCommitPayload :: [eq, cmp].
note $PlCommitPayload :: doc("Payload of event pl-commit. The event's specification facts are the typed value $spec_event_pl_commit of 20-spec-sections.nl.").
type $PlWritePayload :: PlWritePayload().
derive $PlWritePayload :: [eq, cmp].
note $PlWritePayload :: doc("Payload of event pl-write. The event's specification facts are the typed value $spec_event_pl_write of 20-spec-sections.nl.").
type $PlRestartPayload :: PlRestartPayload().
derive $PlRestartPayload :: [eq, cmp].
note $PlRestartPayload :: doc("Payload of event pl-restart. The event's specification facts are the typed value $spec_event_pl_restart of 20-spec-sections.nl.").
type $FofReconnectPayload :: FofReconnectPayload().
derive $FofReconnectPayload :: [eq, cmp].
note $FofReconnectPayload :: doc("Payload of event fof-reconnect. The event's specification facts are the typed value $spec_event_fof_reconnect of 20-spec-sections.nl.").
type $FofDeliverPayload :: FofDeliverPayload(seq: u64).
derive $FofDeliverPayload :: [eq, cmp].
note $FofDeliverPayload :: doc("Payload of event fof-deliver. The event's specification facts are the typed value $spec_event_fof_deliver of 20-spec-sections.nl.").
type $FofAckPayload :: FofAckPayload(seq: u64).
derive $FofAckPayload :: [eq, cmp].
note $FofAckPayload :: doc("Payload of event fof-ack. The event's specification facts are the typed value $spec_event_fof_ack of 20-spec-sections.nl.").
type $RplHumanEditPayload :: RplHumanEditPayload().
derive $RplHumanEditPayload :: [eq, cmp].
note $RplHumanEditPayload :: doc("Payload of event rpl-human-edit. The event's specification facts are the typed value $spec_event_rpl_human_edit of 20-spec-sections.nl.").
type $RplEntryPayload :: RplEntryPayload(version: u64, dry: bool).
derive $RplEntryPayload :: [eq, cmp].
note $RplEntryPayload :: doc("Payload of event rpl-entry. The event's specification facts are the typed value $spec_event_rpl_entry of 20-spec-sections.nl.").
type $RhUpdatePayload :: RhUpdatePayload().
derive $RhUpdatePayload :: [eq, cmp].
note $RhUpdatePayload :: doc("Payload of event rh-update. The event's specification facts are the typed value $spec_event_rh_update of 20-spec-sections.nl.").
type $RhErasePayload :: RhErasePayload().
derive $RhErasePayload :: [eq, cmp].
note $RhErasePayload :: doc("Payload of event rh-erase. The event's specification facts are the typed value $spec_event_rh_erase of 20-spec-sections.nl.").
type $RhCorrectPayload :: RhCorrectPayload().
derive $RhCorrectPayload :: [eq, cmp].
note $RhCorrectPayload :: doc("Payload of event rh-correct. The event's specification facts are the typed value $spec_event_rh_correct of 20-spec-sections.nl.").
type $RhReadKnownAtT1Payload :: RhReadKnownAtT1Payload().
derive $RhReadKnownAtT1Payload :: [eq, cmp].
note $RhReadKnownAtT1Payload :: doc("Payload of event rh-read-known-at-t1. The event's specification facts are the typed value $spec_event_rh_read_known_at_t1 of 20-spec-sections.nl.").
type $SeqCreatePayload :: SeqCreatePayload().
derive $SeqCreatePayload :: [eq, cmp].
note $SeqCreatePayload :: doc("Payload of event seq-create. The event's specification facts are the typed value $spec_event_seq_create of 20-spec-sections.nl.").
type $SeqCommitPayload :: SeqCommitPayload(n: u64).
derive $SeqCommitPayload :: [eq, cmp].
note $SeqCommitPayload :: doc("Payload of event seq-commit. The event's specification facts are the typed value $spec_event_seq_commit of 20-spec-sections.nl.").
type $RetAgePayload :: RetAgePayload().
derive $RetAgePayload :: [eq, cmp].
note $RetAgePayload :: doc("Payload of event ret-age. The event's specification facts are the typed value $spec_event_ret_age of 20-spec-sections.nl.").
type $RetSweepSelectPayload :: RetSweepSelectPayload().
derive $RetSweepSelectPayload :: [eq, cmp].
note $RetSweepSelectPayload :: doc("Payload of event ret-sweep-select. The event's specification facts are the typed value $spec_event_ret_sweep_select of 20-spec-sections.nl.").
type $RetSweepDeletePayload :: RetSweepDeletePayload().
derive $RetSweepDeletePayload :: [eq, cmp].
note $RetSweepDeletePayload :: doc("Payload of event ret-sweep-delete. The event's specification facts are the typed value $spec_event_ret_sweep_delete of 20-spec-sections.nl.").
type $RetHoldPlacedPayload :: RetHoldPlacedPayload().
derive $RetHoldPlacedPayload :: [eq, cmp].
note $RetHoldPlacedPayload :: doc("Payload of event ret-hold-placed. The event's specification facts are the typed value $spec_event_ret_hold_placed of 20-spec-sections.nl.").
type $AaTruncatePayload :: AaTruncatePayload().
derive $AaTruncatePayload :: [eq, cmp].
note $AaTruncatePayload :: doc("Payload of event aa-truncate. The event's specification facts are the typed value $spec_event_aa_truncate of 20-spec-sections.nl.").
type $AaVerifyPayload :: AaVerifyPayload().
derive $AaVerifyPayload :: [eq, cmp].
note $AaVerifyPayload :: doc("Payload of event aa-verify. The event's specification facts are the typed value $spec_event_aa_verify of 20-spec-sections.nl.").
type $RsDeadlineDuePayload :: RsDeadlineDuePayload().
derive $RsDeadlineDuePayload :: [eq, cmp].
note $RsDeadlineDuePayload :: doc("Payload of event rs-deadline-due. The event's specification facts are the typed value $spec_event_rs_deadline_due of 20-spec-sections.nl.").
type $TlHolderWritePayload :: TlHolderWritePayload().
derive $TlHolderWritePayload :: [eq, cmp].
note $TlHolderWritePayload :: doc("Payload of event tl-holder-write. The event's specification facts are the typed value $spec_event_tl_holder_write of 20-spec-sections.nl.").
type $PvcRequestedPayload :: PvcRequestedPayload().
derive $PvcRequestedPayload :: [eq, cmp].
note $PvcRequestedPayload :: doc("Payload of event pvc-requested. The event's specification facts are the typed value $spec_event_pvc_requested of 20-spec-sections.nl.").
type $PvcDbCreatedPayload :: PvcDbCreatedPayload().
derive $PvcDbCreatedPayload :: [eq, cmp].
note $PvcDbCreatedPayload :: doc("Payload of event pvc-db-created. The event's specification facts are the typed value $spec_event_pvc_db_created of 20-spec-sections.nl.").
type $PvcLayoutDonePayload :: PvcLayoutDonePayload().
derive $PvcLayoutDonePayload :: [eq, cmp].
note $PvcLayoutDonePayload :: doc("Payload of event pvc-layout-done. The event's specification facts are the typed value $spec_event_pvc_layout_done of 20-spec-sections.nl.").
type $PvcTemplateDonePayload :: PvcTemplateDonePayload().
derive $PvcTemplateDonePayload :: [eq, cmp].
note $PvcTemplateDonePayload :: doc("Payload of event pvc-template-done. The event's specification facts are the typed value $spec_event_pvc_template_done of 20-spec-sections.nl.").
type $PvcActivatePayload :: PvcActivatePayload().
derive $PvcActivatePayload :: [eq, cmp].
note $PvcActivatePayload :: doc("Payload of event pvc-activate. The event's specification facts are the typed value $spec_event_pvc_activate of 20-spec-sections.nl.").
type $PvcActivatedPayload :: PvcActivatedPayload().
derive $PvcActivatedPayload :: [eq, cmp].
note $PvcActivatedPayload :: doc("Payload of event pvc-activated. The event's specification facts are the typed value $spec_event_pvc_activated of 20-spec-sections.nl.").
type $PvcStepDuePayload :: PvcStepDuePayload().
derive $PvcStepDuePayload :: [eq, cmp].
note $PvcStepDuePayload :: doc("Payload of event pvc-step-due. The event's specification facts are the typed value $spec_event_pvc_step_due of 20-spec-sections.nl.").
type $PvcWorkerCrashedPayload :: PvcWorkerCrashedPayload(behavior: str, instance: u32).
derive $PvcWorkerCrashedPayload :: [eq, cmp].
note $PvcWorkerCrashedPayload :: doc("Payload of event pvc-worker-crashed. The event's specification facts are the typed value $spec_event_pvc_worker_crashed of 20-spec-sections.nl.").
type $HecSendPayload :: HecSendPayload().
derive $HecSendPayload :: [eq, cmp].
note $HecSendPayload :: doc("Payload of event hec-send. The event's specification facts are the typed value $spec_event_hec_send of 20-spec-sections.nl.").
type $HecEmitPayload :: HecEmitPayload(id: u64).
derive $HecEmitPayload :: [eq, cmp].
note $HecEmitPayload :: doc("Payload of event hec-emit. The event's specification facts are the typed value $spec_event_hec_emit of 20-spec-sections.nl.").
type $HecApplyPayload :: HecApplyPayload(id: u64).
derive $HecApplyPayload :: [eq, cmp].
note $HecApplyPayload :: doc("Payload of event hec-apply. The event's specification facts are the typed value $spec_event_hec_apply of 20-spec-sections.nl.").
type $HecAckPayload :: HecAckPayload().
derive $HecAckPayload :: [eq, cmp].
note $HecAckPayload :: doc("Payload of event hec-ack. The event's specification facts are the typed value $spec_event_hec_ack of 20-spec-sections.nl.").
type $HecRedeliverDuePayload :: HecRedeliverDuePayload().
derive $HecRedeliverDuePayload :: [eq, cmp].
note $HecRedeliverDuePayload :: doc("Payload of event hec-redeliver-due. The event's specification facts are the typed value $spec_event_hec_redeliver_due of 20-spec-sections.nl.").
type $PvcStartupScanPayload :: PvcStartupScanPayload().
derive $PvcStartupScanPayload :: [eq, cmp].
note $PvcStartupScanPayload :: doc("Payload of event pvc-startup-scan. The event's specification facts are the typed value $spec_event_pvc_startup_scan of 20-spec-sections.nl.").
type $PvcScanDuePayload :: PvcScanDuePayload().
derive $PvcScanDuePayload :: [eq, cmp].
note $PvcScanDuePayload :: doc("Payload of event pvc-scan-due. The event's specification facts are the typed value $spec_event_pvc_scan_due of 20-spec-sections.nl.").
type $HecAckDuePayload :: HecAckDuePayload().
derive $HecAckDuePayload :: [eq, cmp].
note $HecAckDuePayload :: doc("Payload of event hec-ack-due. The event's specification facts are the typed value $spec_event_hec_ack_due of 20-spec-sections.nl.").
type $TwrAppendFailedPayload :: TwrAppendFailedPayload(writer: str).
derive $TwrAppendFailedPayload :: [eq, cmp].
note $TwrAppendFailedPayload :: doc("Payload of event twr-append-failed. The event's specification facts are the typed value $spec_event_twr_append_failed of 20-spec-sections.nl.").
type $TwrFailedPayload :: TwrFailedPayload(writer: str).
derive $TwrFailedPayload :: [eq, cmp].
note $TwrFailedPayload :: doc("Payload of event twr-failed. The event's specification facts are the typed value $spec_event_twr_failed of 20-spec-sections.nl.").
type $TwrKickPayload :: TwrKickPayload(writer: str).
derive $TwrKickPayload :: [eq, cmp].
note $TwrKickPayload :: doc("Payload of event twr-kick. The event's specification facts are the typed value $spec_event_twr_kick of 20-spec-sections.nl.").
type $TwrTailPayload :: TwrTailPayload(count: u32).
derive $TwrTailPayload :: [eq, cmp].
note $TwrTailPayload :: doc("Payload of event twr-tail. The event's specification facts are the typed value $spec_event_twr_tail of 20-spec-sections.nl.").
type $TwrReadPayload :: TwrReadPayload(rev: u32).
derive $TwrReadPayload :: [eq, cmp].
note $TwrReadPayload :: doc("Payload of event twr-read. The event's specification facts are the typed value $spec_event_twr_read of 20-spec-sections.nl.").
type $TwrReadAnsweredPayload :: TwrReadAnsweredPayload(rev: u32).
derive $TwrReadAnsweredPayload :: [eq, cmp].
note $TwrReadAnsweredPayload :: doc("Payload of event twr-read-answered. The event's specification facts are the typed value $spec_event_twr_read_answered of 20-spec-sections.nl.").
type $TwrConflictPayload :: TwrConflictPayload(writer: str, length: u32, epoch: u32).
derive $TwrConflictPayload :: [eq, cmp].
note $TwrConflictPayload :: doc("Payload of event twr-conflict. The event's specification facts are the typed value $spec_event_twr_conflict of 20-spec-sections.nl.").
type $TwrYieldOverPayload :: TwrYieldOverPayload(writer: str).
derive $TwrYieldOverPayload :: [eq, cmp].
note $TwrYieldOverPayload :: doc("Payload of event twr-yield-over. The event's specification facts are the typed value $spec_event_twr_yield_over of 20-spec-sections.nl.").
type $TwrNotCommittedPayload :: TwrNotCommittedPayload(writer: str).
derive $TwrNotCommittedPayload :: [eq, cmp].
note $TwrNotCommittedPayload :: doc("Payload of event twr-not-committed. The event's specification facts are the typed value $spec_event_twr_not_committed of 20-spec-sections.nl.").
type $FstSignInPayload :: FstSignInPayload(tab: u32, person: u32).
derive $FstSignInPayload :: [eq, cmp].
note $FstSignInPayload :: doc("Payload of event fst-sign-in. The event's specification facts are the typed value $spec_event_fst_sign_in of 20-spec-sections.nl.").
type $FstSignedInPayload :: FstSignedInPayload(tab: u32, session: u32, person: u32).
derive $FstSignedInPayload :: [eq, cmp].
note $FstSignedInPayload :: doc("Payload of event fst-signed-in. The event's specification facts are the typed value $spec_event_fst_signed_in of 20-spec-sections.nl.").
type $FstSignOutPayload :: FstSignOutPayload(tab: u32).
derive $FstSignOutPayload :: [eq, cmp].
note $FstSignOutPayload :: doc("Payload of event fst-sign-out. The event's specification facts are the typed value $spec_event_fst_sign_out of 20-spec-sections.nl.").
type $FstSignedOutPayload :: FstSignedOutPayload(tab: u32).
derive $FstSignedOutPayload :: [eq, cmp].
note $FstSignedOutPayload :: doc("Payload of event fst-signed-out. The event's specification facts are the typed value $spec_event_fst_signed_out of 20-spec-sections.nl.").
type $FstSessionEndedPayload :: FstSessionEndedPayload(session: u32).
derive $FstSessionEndedPayload :: [eq, cmp].
note $FstSessionEndedPayload :: doc("Payload of event fst-session-ended. The event's specification facts are the typed value $spec_event_fst_session_ended of 20-spec-sections.nl.").
type $FstSocketClosedPayload :: FstSocketClosedPayload(session: u32).
derive $FstSocketClosedPayload :: [eq, cmp].
note $FstSocketClosedPayload :: doc("Payload of event fst-socket-closed. The event's specification facts are the typed value $spec_event_fst_socket_closed of 20-spec-sections.nl.").
type $FstSavePayload :: FstSavePayload(tab: u32).
derive $FstSavePayload :: [eq, cmp].
note $FstSavePayload :: doc("Payload of event fst-save. The event's specification facts are the typed value $spec_event_fst_save of 20-spec-sections.nl.").
type $FstWritePayload :: FstWritePayload(tab: u32, token: u32, person: u32).
derive $FstWritePayload :: [eq, cmp].
note $FstWritePayload :: doc("Payload of event fst-write. The event's specification facts are the typed value $spec_event_fst_write of 20-spec-sections.nl.").
type $FstWriteRefusedPayload :: FstWriteRefusedPayload(tab: u32).
derive $FstWriteRefusedPayload :: [eq, cmp].
note $FstWriteRefusedPayload :: doc("Payload of event fst-write-refused. The event's specification facts are the typed value $spec_event_fst_write_refused of 20-spec-sections.nl.").
type $FstSessionReadPayload :: FstSessionReadPayload(tab: u32).
derive $FstSessionReadPayload :: [eq, cmp].
note $FstSessionReadPayload :: doc("Payload of event fst-session-read. The event's specification facts are the typed value $spec_event_fst_session_read of 20-spec-sections.nl.").
type $FstSessionIsPayload :: FstSessionIsPayload(tab: u32, session: u32, person: u32).
derive $FstSessionIsPayload :: [eq, cmp].
note $FstSessionIsPayload :: doc("Payload of event fst-session-is. The event's specification facts are the typed value $spec_event_fst_session_is of 20-spec-sections.nl.").
type $FstTabSignedOutPayload :: FstTabSignedOutPayload(tab: u32).
derive $FstTabSignedOutPayload :: [eq, cmp].
note $FstTabSignedOutPayload :: doc("Payload of event fst-tab-signed-out. The event's specification facts are the typed value $spec_event_fst_tab_signed_out of 20-spec-sections.nl.").
type $FstTabShowsPayload :: FstTabShowsPayload(tab: u32, person: u32).
derive $FstTabShowsPayload :: [eq, cmp].
note $FstTabShowsPayload :: doc("Payload of event fst-tab-shows. The event's specification facts are the typed value $spec_event_fst_tab_shows of 20-spec-sections.nl.").
type $LdCommitPayload :: LdCommitPayload(proc: str).
derive $LdCommitPayload :: [eq, cmp].
note $LdCommitPayload :: doc("Payload of event ld-commit. The event's specification facts are the typed value $spec_event_ld_commit of 20-spec-sections.nl.").
type $LdAppendPayload :: LdAppendPayload(proc: str).
derive $LdAppendPayload :: [eq, cmp].
note $LdAppendPayload :: doc("Payload of event ld-append. The event's specification facts are the typed value $spec_event_ld_append of 20-spec-sections.nl.").
type $LdHintPayload :: LdHintPayload(seq: u32).
derive $LdHintPayload :: [eq, cmp].
note $LdHintPayload :: doc("Payload of event ld-hint. The event's specification facts are the typed value $spec_event_ld_hint of 20-spec-sections.nl.").
type $LdTickPayload :: LdTickPayload(proc: str).
derive $LdTickPayload :: [eq, cmp].
note $LdTickPayload :: doc("Payload of event ld-tick. The event's specification facts are the typed value $spec_event_ld_tick of 20-spec-sections.nl.").
type $LdDeliveredPayload :: LdDeliveredPayload(proc: str, seq: u32).
derive $LdDeliveredPayload :: [eq, cmp].
note $LdDeliveredPayload :: doc("Payload of event ld-delivered. The event's specification facts are the typed value $spec_event_ld_delivered of 20-spec-sections.nl.").
type $LdReconnectPayload :: LdReconnectPayload(to: str).
derive $LdReconnectPayload :: [eq, cmp].
note $LdReconnectPayload :: doc("Payload of event ld-reconnect. The event's specification facts are the typed value $spec_event_ld_reconnect of 20-spec-sections.nl.").
type $LdResumePayload :: LdResumePayload(proc: str, from: u32).
derive $LdResumePayload :: [eq, cmp].
note $LdResumePayload :: doc("Payload of event ld-resume. The event's specification facts are the typed value $spec_event_ld_resume of 20-spec-sections.nl.").
type $DfrPublishPayload :: DfrPublishPayload(author: u32, base: u32, content: u32, widens: u32, approved: u32, staged: u32).
derive $DfrPublishPayload :: [eq, cmp].
note $DfrPublishPayload :: doc("Payload of event dfr-publish. The event's specification facts are the typed value $spec_event_dfr_publish of 20-spec-sections.nl.").
type $DfrRollbackPayload :: DfrRollbackPayload(author: u32, base: u32, to: u32, reversible: u32).
derive $DfrRollbackPayload :: [eq, cmp].
note $DfrRollbackPayload :: doc("Payload of event dfr-rollback. The event's specification facts are the typed value $spec_event_dfr_rollback of 20-spec-sections.nl.").
type $DfrDirectPayload :: DfrDirectPayload(author: u32).
derive $DfrDirectPayload :: [eq, cmp].
note $DfrDirectPayload :: doc("Payload of event dfr-direct. The event's specification facts are the typed value $spec_event_dfr_direct of 20-spec-sections.nl.").
type $DfrRefusedPayload :: DfrRefusedPayload(author: u32, reason: u32).
derive $DfrRefusedPayload :: [eq, cmp].
note $DfrRefusedPayload :: doc("Payload of event dfr-refused. The event's specification facts are the typed value $spec_event_dfr_refused of 20-spec-sections.nl.").
type $DfrAdvancedPayload :: DfrAdvancedPayload(rev: u32).
derive $DfrAdvancedPayload :: [eq, cmp].
note $DfrAdvancedPayload :: doc("Payload of event dfr-advanced. The event's specification facts are the typed value $spec_event_dfr_advanced of 20-spec-sections.nl.").
type $DfrFetchPayload :: DfrFetchPayload(client: u32).
derive $DfrFetchPayload :: [eq, cmp].
note $DfrFetchPayload :: doc("Payload of event dfr-fetch. The event's specification facts are the typed value $spec_event_dfr_fetch of 20-spec-sections.nl.").
type $DfrManifestPayload :: DfrManifestPayload(client: u32, rev: u32).
derive $DfrManifestPayload :: [eq, cmp].
note $DfrManifestPayload :: doc("Payload of event dfr-manifest. The event's specification facts are the typed value $spec_event_dfr_manifest of 20-spec-sections.nl.").
type $DfrHeartbeatPayload :: DfrHeartbeatPayload(client: u32).
derive $DfrHeartbeatPayload :: [eq, cmp].
note $DfrHeartbeatPayload :: doc("Payload of event dfr-heartbeat. The event's specification facts are the typed value $spec_event_dfr_heartbeat of 20-spec-sections.nl.").
type $DfrHeartbeatQPayload :: DfrHeartbeatQPayload(client: u32).
derive $DfrHeartbeatQPayload :: [eq, cmp].
note $DfrHeartbeatQPayload :: doc("Payload of event dfr-heartbeat-q. The event's specification facts are the typed value $spec_event_dfr_heartbeat_q of 20-spec-sections.nl.").
type $DfrPongPayload :: DfrPongPayload(client: u32, rev: u32).
derive $DfrPongPayload :: [eq, cmp].
note $DfrPongPayload :: doc("Payload of event dfr-pong. The event's specification facts are the typed value $spec_event_dfr_pong of 20-spec-sections.nl.").
type $DfrSavePayload :: DfrSavePayload(client: u32).
derive $DfrSavePayload :: [eq, cmp].
note $DfrSavePayload :: doc("Payload of event dfr-save. The event's specification facts are the typed value $spec_event_dfr_save of 20-spec-sections.nl.").
type $DfrWritePayload :: DfrWritePayload(client: u32, rev: u32).
derive $DfrWritePayload :: [eq, cmp].
note $DfrWritePayload :: doc("Payload of event dfr-write. The event's specification facts are the typed value $spec_event_dfr_write of 20-spec-sections.nl.").
type $DfrWriteRefusedPayload :: DfrWriteRefusedPayload(client: u32).
derive $DfrWriteRefusedPayload :: [eq, cmp].
note $DfrWriteRefusedPayload :: doc("Payload of event dfr-write-refused. The event's specification facts are the typed value $spec_event_dfr_write_refused of 20-spec-sections.nl.").
type $DfrPreviewPayload :: DfrPreviewPayload(client: u32, rev: u32).
derive $DfrPreviewPayload :: [eq, cmp].
note $DfrPreviewPayload :: doc("Payload of event dfr-preview. The event's specification facts are the typed value $spec_event_dfr_preview of 20-spec-sections.nl.").
type $CmMoveRequestedPayload :: CmMoveRequestedPayload(targetBackend: str).
derive $CmMoveRequestedPayload :: [eq, cmp].
note $CmMoveRequestedPayload :: doc("Payload of event cm-move-requested. The event's specification facts are the typed value $spec_event_cm_move_requested of 20-spec-sections.nl.").
type $CmWriteRequestedPayload :: CmWriteRequestedPayload().
derive $CmWriteRequestedPayload :: [eq, cmp].
note $CmWriteRequestedPayload :: doc("Payload of event cm-write-requested. The event's specification facts are the typed value $spec_event_cm_write_requested of 20-spec-sections.nl.").
type $CmSourceWritePayload :: CmSourceWritePayload().
derive $CmSourceWritePayload :: [eq, cmp].
note $CmSourceWritePayload :: doc("Payload of event cm-source-write. The event's specification facts are the typed value $spec_event_cm_source_write of 20-spec-sections.nl.").
type $CmTargetWritePayload :: CmTargetWritePayload().
derive $CmTargetWritePayload :: [eq, cmp].
note $CmTargetWritePayload :: doc("Payload of event cm-target-write. The event's specification facts are the typed value $spec_event_cm_target_write of 20-spec-sections.nl.").
type $CmWriteDeferredPayload :: CmWriteDeferredPayload().
derive $CmWriteDeferredPayload :: [eq, cmp].
note $CmWriteDeferredPayload :: doc("Payload of event cm-write-deferred. The event's specification facts are the typed value $spec_event_cm_write_deferred of 20-spec-sections.nl.").
type $CmWriteRefusedPayload :: CmWriteRefusedPayload().
derive $CmWriteRefusedPayload :: [eq, cmp].
note $CmWriteRefusedPayload :: doc("Payload of event cm-write-refused. The event's specification facts are the typed value $spec_event_cm_write_refused of 20-spec-sections.nl.").
type $CmExportRequestedPayload :: CmExportRequestedPayload().
derive $CmExportRequestedPayload :: [eq, cmp].
note $CmExportRequestedPayload :: doc("Payload of event cm-export-requested. The event's specification facts are the typed value $spec_event_cm_export_requested of 20-spec-sections.nl.").
type $CmExportedPayload :: CmExportedPayload(upTo: u64).
derive $CmExportedPayload :: [eq, cmp].
note $CmExportedPayload :: doc("Payload of event cm-exported. The event's specification facts are the typed value $spec_event_cm_exported of 20-spec-sections.nl.").
type $CmImportedPayload :: CmImportedPayload(upTo: u64).
derive $CmImportedPayload :: [eq, cmp].
note $CmImportedPayload :: doc("Payload of event cm-imported. The event's specification facts are the typed value $spec_event_cm_imported of 20-spec-sections.nl.").
type $CmImportRefusedPayload :: CmImportRefusedPayload().
derive $CmImportRefusedPayload :: [eq, cmp].
note $CmImportRefusedPayload :: doc("Payload of event cm-import-refused. The event's specification facts are the typed value $spec_event_cm_import_refused of 20-spec-sections.nl.").
type $CmFencePayload :: CmFencePayload(gen: u64).
derive $CmFencePayload :: [eq, cmp].
note $CmFencePayload :: doc("Payload of event cm-fence. The event's specification facts are the typed value $spec_event_cm_fence of 20-spec-sections.nl.").
type $CmFencedPayload :: CmFencedPayload(upTo: u64).
derive $CmFencedPayload :: [eq, cmp].
note $CmFencedPayload :: doc("Payload of event cm-fenced. The event's specification facts are the typed value $spec_event_cm_fenced of 20-spec-sections.nl.").
type $CmCatchUpPayload :: CmCatchUpPayload(from: u64, upTo: u64).
derive $CmCatchUpPayload :: [eq, cmp].
note $CmCatchUpPayload :: doc("Payload of event cm-catch-up. The event's specification facts are the typed value $spec_event_cm_catch_up of 20-spec-sections.nl.").
type $CmCaughtUpPayload :: CmCaughtUpPayload(upTo: u64).
derive $CmCaughtUpPayload :: [eq, cmp].
note $CmCaughtUpPayload :: doc("Payload of event cm-caught-up. The event's specification facts are the typed value $spec_event_cm_caught_up of 20-spec-sections.nl.").
type $CmActivatePayload :: CmActivatePayload().
derive $CmActivatePayload :: [eq, cmp].
note $CmActivatePayload :: doc("Payload of event cm-activate. The event's specification facts are the typed value $spec_event_cm_activate of 20-spec-sections.nl.").
type $CmSwitchedPayload :: CmSwitchedPayload().
derive $CmSwitchedPayload :: [eq, cmp].
note $CmSwitchedPayload :: doc("Payload of event cm-switched. The event's specification facts are the typed value $spec_event_cm_switched of 20-spec-sections.nl.").
type $CmUnfencePayload :: CmUnfencePayload(gen: u64).
derive $CmUnfencePayload :: [eq, cmp].
note $CmUnfencePayload :: doc("Payload of event cm-unfence. The event's specification facts are the typed value $spec_event_cm_unfence of 20-spec-sections.nl.").
type $CmUnfencedPayload :: CmUnfencedPayload().
derive $CmUnfencedPayload :: [eq, cmp].
note $CmUnfencedPayload :: doc("Payload of event cm-unfenced. The event's specification facts are the typed value $spec_event_cm_unfenced of 20-spec-sections.nl.").
type $CmDiscardPayload :: CmDiscardPayload().
derive $CmDiscardPayload :: [eq, cmp].
note $CmDiscardPayload :: doc("Payload of event cm-discard. The event's specification facts are the typed value $spec_event_cm_discard of 20-spec-sections.nl.").
type $CmMoveRolledBackPayload :: CmMoveRolledBackPayload().
derive $CmMoveRolledBackPayload :: [eq, cmp].
note $CmMoveRolledBackPayload :: doc("Payload of event cm-move-rolled-back. The event's specification facts are the typed value $spec_event_cm_move_rolled_back of 20-spec-sections.nl.").
type $CmMoverCrashedPayload :: CmMoverCrashedPayload().
derive $CmMoverCrashedPayload :: [eq, cmp].
note $CmMoverCrashedPayload :: doc("Payload of event cm-mover-crashed. The event's specification facts are the typed value $spec_event_cm_mover_crashed of 20-spec-sections.nl.").
type $CmMoverRestartedPayload :: CmMoverRestartedPayload().
derive $CmMoverRestartedPayload :: [eq, cmp].
note $CmMoverRestartedPayload :: doc("Payload of event cm-mover-restarted. The event's specification facts are the typed value $spec_event_cm_mover_restarted of 20-spec-sections.nl.").
type $CmTargetFilledPayload :: CmTargetFilledPayload().
derive $CmTargetFilledPayload :: [eq, cmp].
note $CmTargetFilledPayload :: doc("Payload of event cm-target-filled. The event's specification facts are the typed value $spec_event_cm_target_filled of 20-spec-sections.nl.").
type $CmCopyDamagedPayload :: CmCopyDamagedPayload().
derive $CmCopyDamagedPayload :: [eq, cmp].
note $CmCopyDamagedPayload :: doc("Payload of event cm-copy-damaged. The event's specification facts are the typed value $spec_event_cm_copy_damaged of 20-spec-sections.nl.").
type $TsrWritePayload :: TsrWritePayload().
derive $TsrWritePayload :: [eq, cmp].
note $TsrWritePayload :: doc("Payload of event tsr-write. The event's specification facts are the typed value $spec_event_tsr_write of 20-spec-sections.nl.").
type $TsrNeighbourWritePayload :: TsrNeighbourWritePayload().
derive $TsrNeighbourWritePayload :: [eq, cmp].
note $TsrNeighbourWritePayload :: doc("Payload of event tsr-neighbour-write. The event's specification facts are the typed value $spec_event_tsr_neighbour_write of 20-spec-sections.nl.").
type $TsrSegmentPayload :: TsrSegmentPayload(from: u64, upTo: u64).
derive $TsrSegmentPayload :: [eq, cmp].
note $TsrSegmentPayload :: doc("Payload of event tsr-segment. The event's specification facts are the typed value $spec_event_tsr_segment of 20-spec-sections.nl.").
type $TsrSnapshotPayload :: TsrSnapshotPayload().
derive $TsrSnapshotPayload :: [eq, cmp].
note $TsrSnapshotPayload :: doc("Payload of event tsr-snapshot. The event's specification facts are the typed value $spec_event_tsr_snapshot of 20-spec-sections.nl.").
type $TsrRestoreRequestedPayload :: TsrRestoreRequestedPayload(point: u64).
derive $TsrRestoreRequestedPayload :: [eq, cmp].
note $TsrRestoreRequestedPayload :: doc("Payload of event tsr-restore-requested. The event's specification facts are the typed value $spec_event_tsr_restore_requested of 20-spec-sections.nl.").
type $TsrRestoreRefusedPayload :: TsrRestoreRefusedPayload().
derive $TsrRestoreRefusedPayload :: [eq, cmp].
note $TsrRestoreRefusedPayload :: doc("Payload of event tsr-restore-refused. The event's specification facts are the typed value $spec_event_tsr_restore_refused of 20-spec-sections.nl.").
type $TsrSideBuiltPayload :: TsrSideBuiltPayload().
derive $TsrSideBuiltPayload :: [eq, cmp].
note $TsrSideBuiltPayload :: doc("Payload of event tsr-side-built. The event's specification facts are the typed value $spec_event_tsr_side_built of 20-spec-sections.nl.").
type $TsrVerifyPayload :: TsrVerifyPayload().
derive $TsrVerifyPayload :: [eq, cmp].
note $TsrVerifyPayload :: doc("Payload of event tsr-verify. The event's specification facts are the typed value $spec_event_tsr_verify of 20-spec-sections.nl.").
type $TsrSwapPayload :: TsrSwapPayload().
derive $TsrSwapPayload :: [eq, cmp].
note $TsrSwapPayload :: doc("Payload of event tsr-swap. The event's specification facts are the typed value $spec_event_tsr_swap of 20-spec-sections.nl.").
type $TsrRestoredPayload :: TsrRestoredPayload().
derive $TsrRestoredPayload :: [eq, cmp].
note $TsrRestoredPayload :: doc("Payload of event tsr-restored. The event's specification facts are the typed value $spec_event_tsr_restored of 20-spec-sections.nl.").
type $TsrWriteRefusedPayload :: TsrWriteRefusedPayload().
derive $TsrWriteRefusedPayload :: [eq, cmp].
note $TsrWriteRefusedPayload :: doc("Payload of event tsr-write-refused. The event's specification facts are the typed value $spec_event_tsr_write_refused of 20-spec-sections.nl.").
type $PgrWritePayload :: PgrWritePayload().
derive $PgrWritePayload :: [eq, cmp].
note $PgrWritePayload :: doc("Payload of event pgr-write. The event's specification facts are the typed value $spec_event_pgr_write of 20-spec-sections.nl.").
type $PgrNeighbourWritePayload :: PgrNeighbourWritePayload().
derive $PgrNeighbourWritePayload :: [eq, cmp].
note $PgrNeighbourWritePayload :: doc("Payload of event pgr-neighbour-write. The event's specification facts are the typed value $spec_event_pgr_neighbour_write of 20-spec-sections.nl.").
type $PgrRestoreRequestedPayload :: PgrRestoreRequestedPayload(point: u64).
derive $PgrRestoreRequestedPayload :: [eq, cmp].
note $PgrRestoreRequestedPayload :: doc("Payload of event pgr-restore-requested. The event's specification facts are the typed value $spec_event_pgr_restore_requested of 20-spec-sections.nl.").
type $PgrSideRecoveredPayload :: PgrSideRecoveredPayload(point: u64).
derive $PgrSideRecoveredPayload :: [eq, cmp].
note $PgrSideRecoveredPayload :: doc("Payload of event pgr-side-recovered. The event's specification facts are the typed value $spec_event_pgr_side_recovered of 20-spec-sections.nl.").
type $PgrRecoveryTimedOutPayload :: PgrRecoveryTimedOutPayload().
derive $PgrRecoveryTimedOutPayload :: [eq, cmp].
note $PgrRecoveryTimedOutPayload :: doc("Payload of event pgr-recovery-timed-out. The event's specification facts are the typed value $spec_event_pgr_recovery_timed_out of 20-spec-sections.nl.").
type $PgrSwapPayload :: PgrSwapPayload().
derive $PgrSwapPayload :: [eq, cmp].
note $PgrSwapPayload :: doc("Payload of event pgr-swap. The event's specification facts are the typed value $spec_event_pgr_swap of 20-spec-sections.nl.").
type $PgrRestoredPayload :: PgrRestoredPayload().
derive $PgrRestoredPayload :: [eq, cmp].
note $PgrRestoredPayload :: doc("Payload of event pgr-restored. The event's specification facts are the typed value $spec_event_pgr_restored of 20-spec-sections.nl.").
type $PgrRestoreRefusedPayload :: PgrRestoreRefusedPayload().
derive $PgrRestoreRefusedPayload :: [eq, cmp].
note $PgrRestoreRefusedPayload :: doc("Payload of event pgr-restore-refused. The event's specification facts are the typed value $spec_event_pgr_restore_refused of 20-spec-sections.nl.").
type $PgrSideDestroyPayload :: PgrSideDestroyPayload().
derive $PgrSideDestroyPayload :: [eq, cmp].
note $PgrSideDestroyPayload :: doc("Payload of event pgr-side-destroy. The event's specification facts are the typed value $spec_event_pgr_side_destroy of 20-spec-sections.nl.").
type $PgrWriteRefusedPayload :: PgrWriteRefusedPayload().
derive $PgrWriteRefusedPayload :: [eq, cmp].
note $PgrWriteRefusedPayload :: doc("Payload of event pgr-write-refused. The event's specification facts are the typed value $spec_event_pgr_write_refused of 20-spec-sections.nl.").
type $BkeTenantPlacedPayload :: BkeTenantPlacedPayload(backend: str).
derive $BkeTenantPlacedPayload :: [eq, cmp].
note $BkeTenantPlacedPayload :: doc("Payload of event bke-tenant-placed. The event's specification facts are the typed value $spec_event_bke_tenant_placed of 20-spec-sections.nl.").
type $BkeInstanceBackupTakenPayload :: BkeInstanceBackupTakenPayload().
derive $BkeInstanceBackupTakenPayload :: [eq, cmp].
note $BkeInstanceBackupTakenPayload :: doc("Payload of event bke-instance-backup-taken. The event's specification facts are the typed value $spec_event_bke_instance_backup_taken of 20-spec-sections.nl.").
type $BkeKeyedCopyWrittenPayload :: BkeKeyedCopyWrittenPayload().
derive $BkeKeyedCopyWrittenPayload :: [eq, cmp].
note $BkeKeyedCopyWrittenPayload :: doc("Payload of event bke-keyed-copy-written. The event's specification facts are the typed value $spec_event_bke_keyed_copy_written of 20-spec-sections.nl.").
type $BkeSideInstanceMadePayload :: BkeSideInstanceMadePayload().
derive $BkeSideInstanceMadePayload :: [eq, cmp].
note $BkeSideInstanceMadePayload :: doc("Payload of event bke-side-instance-made. The event's specification facts are the typed value $spec_event_bke_side_instance_made of 20-spec-sections.nl.").
type $BkeSideInstanceDestroyedPayload :: BkeSideInstanceDestroyedPayload().
derive $BkeSideInstanceDestroyedPayload :: [eq, cmp].
note $BkeSideInstanceDestroyedPayload :: doc("Payload of event bke-side-instance-destroyed. The event's specification facts are the typed value $spec_event_bke_side_instance_destroyed of 20-spec-sections.nl.").
type $BkeBackupExpiredPayload :: BkeBackupExpiredPayload().
derive $BkeBackupExpiredPayload :: [eq, cmp].
note $BkeBackupExpiredPayload :: doc("Payload of event bke-backup-expired. The event's specification facts are the typed value $spec_event_bke_backup_expired of 20-spec-sections.nl.").
type $BkeEraseRequestedPayload :: BkeEraseRequestedPayload().
derive $BkeEraseRequestedPayload :: [eq, cmp].
note $BkeEraseRequestedPayload :: doc("Payload of event bke-erase-requested. The event's specification facts are the typed value $spec_event_bke_erase_requested of 20-spec-sections.nl.").
type $BkeReceiptIssuedPayload :: BkeReceiptIssuedPayload().
derive $BkeReceiptIssuedPayload :: [eq, cmp].
note $BkeReceiptIssuedPayload :: doc("Payload of event bke-receipt-issued. The event's specification facts are the typed value $spec_event_bke_receipt_issued of 20-spec-sections.nl.").
type $BkeReceiptDeferredPayload :: BkeReceiptDeferredPayload().
derive $BkeReceiptDeferredPayload :: [eq, cmp].
note $BkeReceiptDeferredPayload :: doc("Payload of event bke-receipt-deferred. The event's specification facts are the typed value $spec_event_bke_receipt_deferred of 20-spec-sections.nl.").
type $RtsRequestPayload :: RtsRequestPayload().
derive $RtsRequestPayload :: [eq, cmp].
note $RtsRequestPayload :: doc("Payload of event rts-request. The event's specification facts are the typed value $spec_event_rts_request of 20-spec-sections.nl.").
type $RtsBlueWritePayload :: RtsBlueWritePayload().
derive $RtsBlueWritePayload :: [eq, cmp].
note $RtsBlueWritePayload :: doc("Payload of event rts-blue-write. The event's specification facts are the typed value $spec_event_rts_blue_write of 20-spec-sections.nl.").
type $RtsGreenWritePayload :: RtsGreenWritePayload().
derive $RtsGreenWritePayload :: [eq, cmp].
note $RtsGreenWritePayload :: doc("Payload of event rts-green-write. The event's specification facts are the typed value $spec_event_rts_green_write of 20-spec-sections.nl.").
type $RtsReadinessPayload :: RtsReadinessPayload(deps: bool).
derive $RtsReadinessPayload :: [eq, cmp].
note $RtsReadinessPayload :: doc("Payload of event rts-readiness. The event's specification facts are the typed value $spec_event_rts_readiness of 20-spec-sections.nl.").
type $RtsSwitchRequestedPayload :: RtsSwitchRequestedPayload().
derive $RtsSwitchRequestedPayload :: [eq, cmp].
note $RtsSwitchRequestedPayload :: doc("Payload of event rts-switch-requested. The event's specification facts are the typed value $spec_event_rts_switch_requested of 20-spec-sections.nl.").
type $RtsSwitchRefusedPayload :: RtsSwitchRefusedPayload().
derive $RtsSwitchRefusedPayload :: [eq, cmp].
note $RtsSwitchRefusedPayload :: doc("Payload of event rts-switch-refused. The event's specification facts are the typed value $spec_event_rts_switch_refused of 20-spec-sections.nl.").
type $RtsHoldPayload :: RtsHoldPayload().
derive $RtsHoldPayload :: [eq, cmp].
note $RtsHoldPayload :: doc("Payload of event rts-hold. The event's specification facts are the typed value $spec_event_rts_hold of 20-spec-sections.nl.").
type $RtsFencePayload :: RtsFencePayload(gen: u64).
derive $RtsFencePayload :: [eq, cmp].
note $RtsFencePayload :: doc("Payload of event rts-fence. The event's specification facts are the typed value $spec_event_rts_fence of 20-spec-sections.nl.").
type $RtsDrainedPayload :: RtsDrainedPayload().
derive $RtsDrainedPayload :: [eq, cmp].
note $RtsDrainedPayload :: doc("Payload of event rts-drained. The event's specification facts are the typed value $spec_event_rts_drained of 20-spec-sections.nl.").
type $RtsHandbackPayload :: RtsHandbackPayload().
derive $RtsHandbackPayload :: [eq, cmp].
note $RtsHandbackPayload :: doc("Payload of event rts-handback. The event's specification facts are the typed value $spec_event_rts_handback of 20-spec-sections.nl.").
type $RtsActivatePayload :: RtsActivatePayload(gen: u64).
derive $RtsActivatePayload :: [eq, cmp].
note $RtsActivatePayload :: doc("Payload of event rts-activate. The event's specification facts are the typed value $spec_event_rts_activate of 20-spec-sections.nl.").
type $RtsUnfencePayload :: RtsUnfencePayload(gen: u64).
derive $RtsUnfencePayload :: [eq, cmp].
note $RtsUnfencePayload :: doc("Payload of event rts-unfence. The event's specification facts are the typed value $spec_event_rts_unfence of 20-spec-sections.nl.").
type $RtsReleasePayload :: RtsReleasePayload(colour: str).
derive $RtsReleasePayload :: [eq, cmp].
note $RtsReleasePayload :: doc("Payload of event rts-release. The event's specification facts are the typed value $spec_event_rts_release of 20-spec-sections.nl.").
type $RtsFlushPayload :: RtsFlushPayload(n: u64, colour: str).
derive $RtsFlushPayload :: [eq, cmp].
note $RtsFlushPayload :: doc("Payload of event rts-flush. The event's specification facts are the typed value $spec_event_rts_flush of 20-spec-sections.nl.").
type $RtsRefusedPayload :: RtsRefusedPayload().
derive $RtsRefusedPayload :: [eq, cmp].
note $RtsRefusedPayload :: doc("Payload of event rts-refused. The event's specification facts are the typed value $spec_event_rts_refused of 20-spec-sections.nl.").
type $RtsSwitchedPayload :: RtsSwitchedPayload().
derive $RtsSwitchedPayload :: [eq, cmp].
note $RtsSwitchedPayload :: doc("Payload of event rts-switched. The event's specification facts are the typed value $spec_event_rts_switched of 20-spec-sections.nl.").
type $RtsSwitchRolledBackPayload :: RtsSwitchRolledBackPayload().
derive $RtsSwitchRolledBackPayload :: [eq, cmp].
note $RtsSwitchRolledBackPayload :: doc("Payload of event rts-switch-rolled-back. The event's specification facts are the typed value $spec_event_rts_switch_rolled_back of 20-spec-sections.nl.").
type $RtsControllerCrashedPayload :: RtsControllerCrashedPayload().
derive $RtsControllerCrashedPayload :: [eq, cmp].
note $RtsControllerCrashedPayload :: doc("Payload of event rts-controller-crashed. The event's specification facts are the typed value $spec_event_rts_controller_crashed of 20-spec-sections.nl.").
type $RtsControllerRestartedPayload :: RtsControllerRestartedPayload().
derive $RtsControllerRestartedPayload :: [eq, cmp].
note $RtsControllerRestartedPayload :: doc("Payload of event rts-controller-restarted. The event's specification facts are the typed value $spec_event_rts_controller_restarted of 20-spec-sections.nl.").
type $MwStepStartedPayload :: MwStepStartedPayload().
derive $MwStepStartedPayload :: [eq, cmp].
note $MwStepStartedPayload :: doc("Payload of event mw-step-started. The event's specification facts are the typed value $spec_event_mw_step_started of 20-spec-sections.nl.").
type $MwExpandPayload :: MwExpandPayload(tenant: str, backend: str).
derive $MwExpandPayload :: [eq, cmp].
note $MwExpandPayload :: doc("Payload of event mw-expand. The event's specification facts are the typed value $spec_event_mw_expand of 20-spec-sections.nl.").
type $MwExpandedPayload :: MwExpandedPayload(tenant: str).
derive $MwExpandedPayload :: [eq, cmp].
note $MwExpandedPayload :: doc("Payload of event mw-expanded. The event's specification facts are the typed value $spec_event_mw_expanded of 20-spec-sections.nl.").
type $MwExpandFailedPayload :: MwExpandFailedPayload(tenant: str).
derive $MwExpandFailedPayload :: [eq, cmp].
note $MwExpandFailedPayload :: doc("Payload of event mw-expand-failed. The event's specification facts are the typed value $spec_event_mw_expand_failed of 20-spec-sections.nl.").
type $MwLayoutBrokenPayload :: MwLayoutBrokenPayload(tenant: str).
derive $MwLayoutBrokenPayload :: [eq, cmp].
note $MwLayoutBrokenPayload :: doc("Payload of event mw-layout-broken. The event's specification facts are the typed value $spec_event_mw_layout_broken of 20-spec-sections.nl.").
type $MwCanaryHealthyPayload :: MwCanaryHealthyPayload().
derive $MwCanaryHealthyPayload :: [eq, cmp].
note $MwCanaryHealthyPayload :: doc("Payload of event mw-canary-healthy. The event's specification facts are the typed value $spec_event_mw_canary_healthy of 20-spec-sections.nl.").
type $MwStepCompletedPayload :: MwStepCompletedPayload().
derive $MwStepCompletedPayload :: [eq, cmp].
note $MwStepCompletedPayload :: doc("Payload of event mw-step-completed. The event's specification facts are the typed value $spec_event_mw_step_completed of 20-spec-sections.nl.").
type $MwStepStoppedPayload :: MwStepStoppedPayload().
derive $MwStepStoppedPayload :: [eq, cmp].
note $MwStepStoppedPayload :: doc("Payload of event mw-step-stopped. The event's specification facts are the typed value $spec_event_mw_step_stopped of 20-spec-sections.nl.").
type $SfExpandedPayload :: SfExpandedPayload().
derive $SfExpandedPayload :: [eq, cmp].
note $SfExpandedPayload :: doc("Payload of event sf-expanded. The event's specification facts are the typed value $spec_event_sf_expanded of 20-spec-sections.nl.").
type $SfSwitchPayload :: SfSwitchPayload().
derive $SfSwitchPayload :: [eq, cmp].
note $SfSwitchPayload :: doc("Payload of event sf-switch. The event's specification facts are the typed value $spec_event_sf_switch of 20-spec-sections.nl.").
type $SfRollbackPayload :: SfRollbackPayload().
derive $SfRollbackPayload :: [eq, cmp].
note $SfRollbackPayload :: doc("Payload of event sf-rollback. The event's specification facts are the typed value $spec_event_sf_rollback of 20-spec-sections.nl.").
type $SfWritePayload :: SfWritePayload(val: u64, x: u64).
derive $SfWritePayload :: [eq, cmp].
note $SfWritePayload :: doc("Payload of event sf-write. The event's specification facts are the typed value $spec_event_sf_write of 20-spec-sections.nl.").
type $SfReadPayload :: SfReadPayload(by: str).
derive $SfReadPayload :: [eq, cmp].
note $SfReadPayload :: doc("Payload of event sf-read. The event's specification facts are the typed value $spec_event_sf_read of 20-spec-sections.nl.").
type $SfRetireNPayload :: SfRetireNPayload().
derive $SfRetireNPayload :: [eq, cmp].
note $SfRetireNPayload :: doc("Payload of event sf-retire-n. The event's specification facts are the typed value $spec_event_sf_retire_n of 20-spec-sections.nl.").
type $SfRaiseWriteVersionPayload :: SfRaiseWriteVersionPayload().
derive $SfRaiseWriteVersionPayload :: [eq, cmp].
note $SfRaiseWriteVersionPayload :: doc("Payload of event sf-raise-write-version. The event's specification facts are the typed value $spec_event_sf_raise_write_version of 20-spec-sections.nl.").
type $SfWriteVersionRefusedPayload :: SfWriteVersionRefusedPayload().
derive $SfWriteVersionRefusedPayload :: [eq, cmp].
note $SfWriteVersionRefusedPayload :: doc("Payload of event sf-write-version-refused. The event's specification facts are the typed value $spec_event_sf_write_version_refused of 20-spec-sections.nl.").
type $SfBackfillPayload :: SfBackfillPayload().
derive $SfBackfillPayload :: [eq, cmp].
note $SfBackfillPayload :: doc("Payload of event sf-backfill. The event's specification facts are the typed value $spec_event_sf_backfill of 20-spec-sections.nl.").
type $SfContractPayload :: SfContractPayload().
derive $SfContractPayload :: [eq, cmp].
note $SfContractPayload :: doc("Payload of event sf-contract. The event's specification facts are the typed value $spec_event_sf_contract of 20-spec-sections.nl.").
type $SfContractedPayload :: SfContractedPayload().
derive $SfContractedPayload :: [eq, cmp].
note $SfContractedPayload :: doc("Payload of event sf-contracted. The event's specification facts are the typed value $spec_event_sf_contracted of 20-spec-sections.nl.").
type $SfContractRefusedPayload :: SfContractRefusedPayload().
derive $SfContractRefusedPayload :: [eq, cmp].
note $SfContractRefusedPayload :: doc("Payload of event sf-contract-refused. The event's specification facts are the typed value $spec_event_sf_contract_refused of 20-spec-sections.nl.").
type $SfRollbackRefusedPayload :: SfRollbackRefusedPayload().
derive $SfRollbackRefusedPayload :: [eq, cmp].
note $SfRollbackRefusedPayload :: doc("Payload of event sf-rollback-refused. The event's specification facts are the typed value $spec_event_sf_rollback_refused of 20-spec-sections.nl.").
type $JqRowCorruptedPayload :: JqRowCorruptedPayload().
derive $JqRowCorruptedPayload :: [eq, cmp].
note $JqRowCorruptedPayload :: doc("Payload of event jq-row-corrupted. The event's specification facts are the typed value $spec_event_jq_row_corrupted of 20-spec-sections.nl.").
type $JqRowNewerPayload :: JqRowNewerPayload().
derive $JqRowNewerPayload :: [eq, cmp].
note $JqRowNewerPayload :: doc("Payload of event jq-row-newer. The event's specification facts are the typed value $spec_event_jq_row_newer of 20-spec-sections.nl.").
type $JqPollPayload :: JqPollPayload().
derive $JqPollPayload :: [eq, cmp].
note $JqPollPayload :: doc("Payload of event jq-poll. The event's specification facts are the typed value $spec_event_jq_poll of 20-spec-sections.nl.").
type $JqQuarantinedPayload :: JqQuarantinedPayload().
derive $JqQuarantinedPayload :: [eq, cmp].
note $JqQuarantinedPayload :: doc("Payload of event jq-quarantined. The event's specification facts are the typed value $spec_event_jq_quarantined of 20-spec-sections.nl.").
type $JqParkedPayload :: JqParkedPayload().
derive $JqParkedPayload :: [eq, cmp].
note $JqParkedPayload :: doc("Payload of event jq-parked. The event's specification facts are the typed value $spec_event_jq_parked of 20-spec-sections.nl.").
type $JqDecoderFixedPayload :: JqDecoderFixedPayload().
derive $JqDecoderFixedPayload :: [eq, cmp].
note $JqDecoderFixedPayload :: doc("Payload of event jq-decoder-fixed. The event's specification facts are the typed value $spec_event_jq_decoder_fixed of 20-spec-sections.nl.").
type $JqQuarantineReleasedPayload :: JqQuarantineReleasedPayload().
derive $JqQuarantineReleasedPayload :: [eq, cmp].
note $JqQuarantineReleasedPayload :: doc("Payload of event jq-quarantine-released. The event's specification facts are the typed value $spec_event_jq_quarantine_released of 20-spec-sections.nl.").
type $JqReaderUpgradedPayload :: JqReaderUpgradedPayload().
derive $JqReaderUpgradedPayload :: [eq, cmp].
note $JqReaderUpgradedPayload :: doc("Payload of event jq-reader-upgraded. The event's specification facts are the typed value $spec_event_jq_reader_upgraded of 20-spec-sections.nl.").
type $JuKernelDecidesDifferentlyPayload :: JuKernelDecidesDifferentlyPayload().
derive $JuKernelDecidesDifferentlyPayload :: [eq, cmp].
note $JuKernelDecidesDifferentlyPayload :: doc("Payload of event ju-kernel-decides-differently. The event's specification facts are the typed value $spec_event_ju_kernel_decides_differently of 20-spec-sections.nl.").
type $JuEntryDamagedPayload :: JuEntryDamagedPayload().
derive $JuEntryDamagedPayload :: [eq, cmp].
note $JuEntryDamagedPayload :: doc("Payload of event ju-entry-damaged. The event's specification facts are the typed value $spec_event_ju_entry_damaged of 20-spec-sections.nl.").
type $JuUpgradeRequestedPayload :: JuUpgradeRequestedPayload().
derive $JuUpgradeRequestedPayload :: [eq, cmp].
note $JuUpgradeRequestedPayload :: doc("Payload of event ju-upgrade-requested. The event's specification facts are the typed value $spec_event_ju_upgrade_requested of 20-spec-sections.nl.").
type $JuServedByNewPayload :: JuServedByNewPayload().
derive $JuServedByNewPayload :: [eq, cmp].
note $JuServedByNewPayload :: doc("Payload of event ju-served-by-new. The event's specification facts are the typed value $spec_event_ju_served_by_new of 20-spec-sections.nl.").
type $JuServeRefusedPayload :: JuServeRefusedPayload().
derive $JuServeRefusedPayload :: [eq, cmp].
note $JuServeRefusedPayload :: doc("Payload of event ju-serve-refused. The event's specification facts are the typed value $spec_event_ju_serve_refused of 20-spec-sections.nl.").
type $JuDifferentialRunPayload :: JuDifferentialRunPayload().
derive $JuDifferentialRunPayload :: [eq, cmp].
note $JuDifferentialRunPayload :: doc("Payload of event ju-differential-run. The event's specification facts are the typed value $spec_event_ju_differential_run of 20-spec-sections.nl.").
type $JuDivergenceReportedPayload :: JuDivergenceReportedPayload().
derive $JuDivergenceReportedPayload :: [eq, cmp].
note $JuDivergenceReportedPayload :: doc("Payload of event ju-divergence-reported. The event's specification facts are the typed value $spec_event_ju_divergence_reported of 20-spec-sections.nl.").
type $RtsRequestRefusedPayload :: RtsRequestRefusedPayload().
derive $RtsRequestRefusedPayload :: [eq, cmp].
note $RtsRequestRefusedPayload :: doc("Payload of event rts-request-refused. The event's specification facts are the typed value $spec_event_rts_request_refused of 20-spec-sections.nl.").
type $SfNPredatesPreservationPayload :: SfNPredatesPreservationPayload().
derive $SfNPredatesPreservationPayload :: [eq, cmp].
note $SfNPredatesPreservationPayload :: doc("Payload of event sf-n-predates-preservation. The event's specification facts are the typed value $spec_event_sf_n_predates_preservation of 20-spec-sections.nl.").
type $JqDiscardRequestedPayload :: JqDiscardRequestedPayload().
derive $JqDiscardRequestedPayload :: [eq, cmp].
note $JqDiscardRequestedPayload :: doc("Payload of event jq-discard-requested. The event's specification facts are the typed value $spec_event_jq_discard_requested of 20-spec-sections.nl.").
type $StbSqCommitPayload :: StbSqCommitPayload().
derive $StbSqCommitPayload :: [eq, cmp].
note $StbSqCommitPayload :: doc("Payload of event stb-sq-commit. The event's specification facts are the typed value $spec_event_stb_sq_commit of 20-spec-sections.nl.").
type $StbPgCommitPayload :: StbPgCommitPayload().
derive $StbPgCommitPayload :: [eq, cmp].
note $StbPgCommitPayload :: doc("Payload of event stb-pg-commit. The event's specification facts are the typed value $spec_event_stb_pg_commit of 20-spec-sections.nl.").
type $StbPgCommittedPayload :: StbPgCommittedPayload(count: i64, warning: bool).
derive $StbPgCommittedPayload :: [eq, cmp].
note $StbPgCommittedPayload :: doc("Payload of event stb-pg-committed. The event's specification facts are the typed value $spec_event_stb_pg_committed of 20-spec-sections.nl.").
type $StbDirCommitPayload :: StbDirCommitPayload().
derive $StbDirCommitPayload :: [eq, cmp].
note $StbDirCommitPayload :: doc("Payload of event stb-dir-commit. The event's specification facts are the typed value $spec_event_stb_dir_commit of 20-spec-sections.nl.").
type $StbDirCommittedPayload :: StbDirCommittedPayload(count: i64, warning: bool).
derive $StbDirCommittedPayload :: [eq, cmp].
note $StbDirCommittedPayload :: doc("Payload of event stb-dir-committed. The event's specification facts are the typed value $spec_event_stb_dir_committed of 20-spec-sections.nl.").
type $StbWritePayload :: StbWritePayload(backend: str).
derive $StbWritePayload :: [eq, cmp].
note $StbWritePayload :: doc("Payload of event stb-write. The event's specification facts are the typed value $spec_event_stb_write of 20-spec-sections.nl.").
type $StbMoveCutoverPayload :: StbMoveCutoverPayload(targetBackend: str).
derive $StbMoveCutoverPayload :: [eq, cmp].
note $StbMoveCutoverPayload :: doc("Payload of event stb-move-cutover. The event's specification facts are the typed value $spec_event_stb_move_cutover of 20-spec-sections.nl.").
type $StbMoveWritePayload :: StbMoveWritePayload().
derive $StbMoveWritePayload :: [eq, cmp].
note $StbMoveWritePayload :: doc("Payload of event stb-move-write. The event's specification facts are the typed value $spec_event_stb_move_write of 20-spec-sections.nl.").
type $StbCellInstanceReplacedPayload :: StbCellInstanceReplacedPayload().
derive $StbCellInstanceReplacedPayload :: [eq, cmp].
note $StbCellInstanceReplacedPayload :: doc("Payload of event stb-cell-instance-replaced. The event's specification facts are the typed value $spec_event_stb_cell_instance_replaced of 20-spec-sections.nl.").
type $StbPgSessionsOpenPayload :: StbPgSessionsOpenPayload(level: str).
derive $StbPgSessionsOpenPayload :: [eq, cmp].
note $StbPgSessionsOpenPayload :: doc("Payload of event stb-pg-sessions-open. The event's specification facts are the typed value $spec_event_stb_pg_sessions_open of 20-spec-sections.nl.").
type $StbPgStaleAppendPayload :: StbPgStaleAppendPayload().
derive $StbPgStaleAppendPayload :: [eq, cmp].
note $StbPgStaleAppendPayload :: doc("Payload of event stb-pg-stale-append. The event's specification facts are the typed value $spec_event_stb_pg_stale_append of 20-spec-sections.nl.").
type $StbPgTakeoverRequestedPayload :: StbPgTakeoverRequestedPayload().
derive $StbPgTakeoverRequestedPayload :: [eq, cmp].
note $StbPgTakeoverRequestedPayload :: doc("Payload of event stb-pg-takeover-requested. The event's specification facts are the typed value $spec_event_stb_pg_takeover_requested of 20-spec-sections.nl.").
type $StbPgJobCompletePayload :: StbPgJobCompletePayload().
derive $StbPgJobCompletePayload :: [eq, cmp].
note $StbPgJobCompletePayload :: doc("Payload of event stb-pg-job-complete. The event's specification facts are the typed value $spec_event_stb_pg_job_complete of 20-spec-sections.nl.").
type $StbPgLeaseExpiredPayload :: StbPgLeaseExpiredPayload().
derive $StbPgLeaseExpiredPayload :: [eq, cmp].
note $StbPgLeaseExpiredPayload :: doc("Payload of event stb-pg-lease-expired. The event's specification facts are the typed value $spec_event_stb_pg_lease_expired of 20-spec-sections.nl.").
type $StbSqJobCompletePayload :: StbSqJobCompletePayload().
derive $StbSqJobCompletePayload :: [eq, cmp].
note $StbSqJobCompletePayload :: doc("Payload of event stb-sq-job-complete. The event's specification facts are the typed value $spec_event_stb_sq_job_complete of 20-spec-sections.nl.").
type $StbSqLeaseExpiredPayload :: StbSqLeaseExpiredPayload().
derive $StbSqLeaseExpiredPayload :: [eq, cmp].
note $StbSqLeaseExpiredPayload :: doc("Payload of event stb-sq-lease-expired. The event's specification facts are the typed value $spec_event_stb_sq_lease_expired of 20-spec-sections.nl.").
type $StbExpandRequestedPayload :: StbExpandRequestedPayload(backend: str).
derive $StbExpandRequestedPayload :: [eq, cmp].
note $StbExpandRequestedPayload :: doc("Payload of event stb-expand-requested. The event's specification facts are the typed value $spec_event_stb_expand_requested of 20-spec-sections.nl.").
type $StbHoldPayload :: StbHoldPayload().
derive $StbHoldPayload :: [eq, cmp].
note $StbHoldPayload :: doc("Payload of event stb-hold. The event's specification facts are the typed value $spec_event_stb_hold of 20-spec-sections.nl.").
type $StbReleasePayload :: StbReleasePayload().
derive $StbReleasePayload :: [eq, cmp].
note $StbReleasePayload :: doc("Payload of event stb-release. The event's specification facts are the typed value $spec_event_stb_release of 20-spec-sections.nl.").
type $StbTenantWritePayload :: StbTenantWritePayload().
derive $StbTenantWritePayload :: [eq, cmp].
note $StbTenantWritePayload :: doc("Payload of event stb-tenant-write. The event's specification facts are the typed value $spec_event_stb_tenant_write of 20-spec-sections.nl.").
type $StbTenantReadPayload :: StbTenantReadPayload(who: str).
derive $StbTenantReadPayload :: [eq, cmp].
note $StbTenantReadPayload :: doc("Payload of event stb-tenant-read. The event's specification facts are the typed value $spec_event_stb_tenant_read of 20-spec-sections.nl.").
type $StbArchiveWritePayload :: StbArchiveWritePayload().
derive $StbArchiveWritePayload :: [eq, cmp].
note $StbArchiveWritePayload :: doc("Payload of event stb-archive-write. The event's specification facts are the typed value $spec_event_stb_archive_write of 20-spec-sections.nl.").
type $StbZoneLostPayload :: StbZoneLostPayload().
derive $StbZoneLostPayload :: [eq, cmp].
note $StbZoneLostPayload :: doc("Payload of event stb-zone-lost. The event's specification facts are the typed value $spec_event_stb_zone_lost of 20-spec-sections.nl.").
type $StbArchiveConfiguredPayload :: StbArchiveConfiguredPayload().
derive $StbArchiveConfiguredPayload :: [eq, cmp].
note $StbArchiveConfiguredPayload :: doc("Payload of event stb-archive-configured. The event's specification facts are the typed value $spec_event_stb_archive_configured of 20-spec-sections.nl.").
type $StbTenantErasedPayload :: StbTenantErasedPayload().
derive $StbTenantErasedPayload :: [eq, cmp].
note $StbTenantErasedPayload :: doc("Payload of event stb-tenant-erased. The event's specification facts are the typed value $spec_event_stb_tenant_erased of 20-spec-sections.nl.").
type $StbExportRequestedPayload :: StbExportRequestedPayload(backend: str).
derive $StbExportRequestedPayload :: [eq, cmp].
note $StbExportRequestedPayload :: doc("Payload of event stb-export-requested. The event's specification facts are the typed value $spec_event_stb_export_requested of 20-spec-sections.nl.").
type $StbTenantPlacedPayload :: StbTenantPlacedPayload().
derive $StbTenantPlacedPayload :: [eq, cmp].
note $StbTenantPlacedPayload :: doc("Payload of event stb-tenant-placed. The event's specification facts are the typed value $spec_event_stb_tenant_placed of 20-spec-sections.nl.").
type $StbColourSwitchPayload :: StbColourSwitchPayload().
derive $StbColourSwitchPayload :: [eq, cmp].
note $StbColourSwitchPayload :: doc("Payload of event stb-colour-switch. The event's specification facts are the typed value $spec_event_stb_colour_switch of 20-spec-sections.nl.").
type $StbTenantRemovedPayload :: StbTenantRemovedPayload().
derive $StbTenantRemovedPayload :: [eq, cmp].
note $StbTenantRemovedPayload :: doc("Payload of event stb-tenant-removed. The event's specification facts are the typed value $spec_event_stb_tenant_removed of 20-spec-sections.nl.").
type $StbTenantOpenedPayload :: StbTenantOpenedPayload().
derive $StbTenantOpenedPayload :: [eq, cmp].
note $StbTenantOpenedPayload :: doc("Payload of event stb-tenant-opened. The event's specification facts are the typed value $spec_event_stb_tenant_opened of 20-spec-sections.nl.").
type $StbKeyDroppedPayload :: StbKeyDroppedPayload().
derive $StbKeyDroppedPayload :: [eq, cmp].
note $StbKeyDroppedPayload :: doc("Payload of event stb-key-dropped. The event's specification facts are the typed value $spec_event_stb_key_dropped of 20-spec-sections.nl.").
type $StbCopyReadPayload :: StbCopyReadPayload(who: str).
derive $StbCopyReadPayload :: [eq, cmp].
note $StbCopyReadPayload :: doc("Payload of event stb-copy-read. The event's specification facts are the typed value $spec_event_stb_copy_read of 20-spec-sections.nl.").
type $RcfOverlapRefusedPayload :: RcfOverlapRefusedPayload(kind: str).
derive $RcfOverlapRefusedPayload :: [eq, cmp].
note $RcfOverlapRefusedPayload :: doc("Payload of event rcf-overlap-refused. The event's specification facts are the typed value $spec_event_rcf_overlap_refused of 20-spec-sections.nl.").
type $RcfSourceChangedPayload :: RcfSourceChangedPayload(rev: u32, wellFormed: bool, refsResolve: bool).
derive $RcfSourceChangedPayload :: [eq, cmp].
note $RcfSourceChangedPayload :: doc("Payload of event rcf-source-changed. The event's specification facts are the typed value $spec_event_rcf_source_changed of 20-spec-sections.nl.").
type $RcfRequestStartPayload :: RcfRequestStartPayload(req: u32).
derive $RcfRequestStartPayload :: [eq, cmp].
note $RcfRequestStartPayload :: doc("Payload of event rcf-request-start. The event's specification facts are the typed value $spec_event_rcf_request_start of 20-spec-sections.nl.").
type $RcfRequestEndPayload :: RcfRequestEndPayload(req: u32).
derive $RcfRequestEndPayload :: [eq, cmp].
note $RcfRequestEndPayload :: doc("Payload of event rcf-request-end. The event's specification facts are the typed value $spec_event_rcf_request_end of 20-spec-sections.nl.").
type $RcfReloadAppliedPayload :: RcfReloadAppliedPayload(rev: u32).
derive $RcfReloadAppliedPayload :: [eq, cmp].
note $RcfReloadAppliedPayload :: doc("Payload of event rcf-reload-applied. The event's specification facts are the typed value $spec_event_rcf_reload_applied of 20-spec-sections.nl.").
type $RcfReloadRefusedPayload :: RcfReloadRefusedPayload(rev: u32).
derive $RcfReloadRefusedPayload :: [eq, cmp].
note $RcfReloadRefusedPayload :: doc("Payload of event rcf-reload-refused. The event's specification facts are the typed value $spec_event_rcf_reload_refused of 20-spec-sections.nl.").
type $RcfRequestServedPayload :: RcfRequestServedPayload(rev: u32).
derive $RcfRequestServedPayload :: [eq, cmp].
note $RcfRequestServedPayload :: doc("Payload of event rcf-request-served. The event's specification facts are the typed value $spec_event_rcf_request_served of 20-spec-sections.nl.").
type $RcfSkPublishPayload :: RcfSkPublishPayload(kid: u32).
derive $RcfSkPublishPayload :: [eq, cmp].
note $RcfSkPublishPayload :: doc("Payload of event rcf-sk-publish. The event's specification facts are the typed value $spec_event_rcf_sk_publish of 20-spec-sections.nl.").
type $RcfSkActivatePayload :: RcfSkActivatePayload(kid: u32).
derive $RcfSkActivatePayload :: [eq, cmp].
note $RcfSkActivatePayload :: doc("Payload of event rcf-sk-activate. The event's specification facts are the typed value $spec_event_rcf_sk_activate of 20-spec-sections.nl.").
type $RcfSkRetirePayload :: RcfSkRetirePayload(kid: u32, tokensExpired: bool).
derive $RcfSkRetirePayload :: [eq, cmp].
note $RcfSkRetirePayload :: doc("Payload of event rcf-sk-retire. The event's specification facts are the typed value $spec_event_rcf_sk_retire of 20-spec-sections.nl.").
type $RcfJwksRefreshPayload :: RcfJwksRefreshPayload(verifier: str).
derive $RcfJwksRefreshPayload :: [eq, cmp].
note $RcfJwksRefreshPayload :: doc("Payload of event rcf-jwks-refresh. The event's specification facts are the typed value $spec_event_rcf_jwks_refresh of 20-spec-sections.nl.").
type $RcfSkSignPayload :: RcfSkSignPayload(req: u32).
derive $RcfSkSignPayload :: [eq, cmp].
note $RcfSkSignPayload :: doc("Payload of event rcf-sk-sign. The event's specification facts are the typed value $spec_event_rcf_sk_sign of 20-spec-sections.nl.").
type $RcfSkTokenPayload :: RcfSkTokenPayload(kid: u32, expired: bool).
derive $RcfSkTokenPayload :: [eq, cmp].
note $RcfSkTokenPayload :: doc("Payload of event rcf-sk-token. The event's specification facts are the typed value $spec_event_rcf_sk_token of 20-spec-sections.nl.").
type $RcfSkAcceptedPayload :: RcfSkAcceptedPayload(kid: u32).
derive $RcfSkAcceptedPayload :: [eq, cmp].
note $RcfSkAcceptedPayload :: doc("Payload of event rcf-sk-accepted. The event's specification facts are the typed value $spec_event_rcf_sk_accepted of 20-spec-sections.nl.").
type $RcfSkRefusedPayload :: RcfSkRefusedPayload(kid: u32).
derive $RcfSkRefusedPayload :: [eq, cmp].
note $RcfSkRefusedPayload :: doc("Payload of event rcf-sk-refused. The event's specification facts are the typed value $spec_event_rcf_sk_refused of 20-spec-sections.nl.").
type $RcfDbRotatePayload :: RcfDbRotatePayload(pw: u32).
derive $RcfDbRotatePayload :: [eq, cmp].
note $RcfDbRotatePayload :: doc("Payload of event rcf-db-rotate. The event's specification facts are the typed value $spec_event_rcf_db_rotate of 20-spec-sections.nl.").
type $RcfDbReloadPayload :: RcfDbReloadPayload(proc: str).
derive $RcfDbReloadPayload :: [eq, cmp].
note $RcfDbReloadPayload :: doc("Payload of event rcf-db-reload. The event's specification facts are the typed value $spec_event_rcf_db_reload of 20-spec-sections.nl.").
type $RcfDbQueryPayload :: RcfDbQueryPayload(fresh: bool).
derive $RcfDbQueryPayload :: [eq, cmp].
note $RcfDbQueryPayload :: doc("Payload of event rcf-db-query. The event's specification facts are the typed value $spec_event_rcf_db_query of 20-spec-sections.nl.").
type $RcfDbServedPayload :: RcfDbServedPayload(user: str).
derive $RcfDbServedPayload :: [eq, cmp].
note $RcfDbServedPayload :: doc("Payload of event rcf-db-served. The event's specification facts are the typed value $spec_event_rcf_db_served of 20-spec-sections.nl.").
type $RcfDbRotationDeferredPayload :: RcfDbRotationDeferredPayload(pw: u32).
derive $RcfDbRotationDeferredPayload :: [eq, cmp].
note $RcfDbRotationDeferredPayload :: doc("Payload of event rcf-db-rotation-deferred. The event's specification facts are the typed value $spec_event_rcf_db_rotation_deferred of 20-spec-sections.nl.").
type $RcfKeyIntroducePayload :: RcfKeyIntroducePayload(kid: u32).
derive $RcfKeyIntroducePayload :: [eq, cmp].
note $RcfKeyIntroducePayload :: doc("Payload of event rcf-key-introduce. The event's specification facts are the typed value $spec_event_rcf_key_introduce of 20-spec-sections.nl.").
type $RcfKeyReloadPayload :: RcfKeyReloadPayload(proc: str).
derive $RcfKeyReloadPayload :: [eq, cmp].
note $RcfKeyReloadPayload :: doc("Payload of event rcf-key-reload. The event's specification facts are the typed value $spec_event_rcf_key_reload of 20-spec-sections.nl.").
type $RcfKeyActivatePayload :: RcfKeyActivatePayload(kid: u32).
derive $RcfKeyActivatePayload :: [eq, cmp].
note $RcfKeyActivatePayload :: doc("Payload of event rcf-key-activate. The event's specification facts are the typed value $spec_event_rcf_key_activate of 20-spec-sections.nl.").
type $RcfKeySealPayload :: RcfKeySealPayload(proc: str).
derive $RcfKeySealPayload :: [eq, cmp].
note $RcfKeySealPayload :: doc("Payload of event rcf-key-seal. The event's specification facts are the typed value $spec_event_rcf_key_seal of 20-spec-sections.nl.").
type $RcfKeyOpenPayload :: RcfKeyOpenPayload(proc: str).
derive $RcfKeyOpenPayload :: [eq, cmp].
note $RcfKeyOpenPayload :: doc("Payload of event rcf-key-open. The event's specification facts are the typed value $spec_event_rcf_key_open of 20-spec-sections.nl.").
type $RcfKeyRewrapPayload :: RcfKeyRewrapPayload(n: u32).
derive $RcfKeyRewrapPayload :: [eq, cmp].
note $RcfKeyRewrapPayload :: doc("Payload of event rcf-key-rewrap. The event's specification facts are the typed value $spec_event_rcf_key_rewrap of 20-spec-sections.nl.").
type $RcfKeyRetirePayload :: RcfKeyRetirePayload(kid: u32).
derive $RcfKeyRetirePayload :: [eq, cmp].
note $RcfKeyRetirePayload :: doc("Payload of event rcf-key-retire. The event's specification facts are the typed value $spec_event_rcf_key_retire of 20-spec-sections.nl.").
type $RcfKeyOpenedPayload :: RcfKeyOpenedPayload(kid: u32).
derive $RcfKeyOpenedPayload :: [eq, cmp].
note $RcfKeyOpenedPayload :: doc("Payload of event rcf-key-opened. The event's specification facts are the typed value $spec_event_rcf_key_opened of 20-spec-sections.nl.").
type $RcfKeyRefusedPayload :: RcfKeyRefusedPayload(kid: u32).
derive $RcfKeyRefusedPayload :: [eq, cmp].
note $RcfKeyRefusedPayload :: doc("Payload of event rcf-key-refused. The event's specification facts are the typed value $spec_event_rcf_key_refused of 20-spec-sections.nl.").
type $RcfKeyDeferredPayload :: RcfKeyDeferredPayload(kid: u32).
derive $RcfKeyDeferredPayload :: [eq, cmp].
note $RcfKeyDeferredPayload :: doc("Payload of event rcf-key-deferred. The event's specification facts are the typed value $spec_event_rcf_key_deferred of 20-spec-sections.nl.").
type $RcfIdpReloadPayload :: RcfIdpReloadPayload(corpPresent: bool, corpIssuer: str, corpClient: str, corpSecret: u32, acmePresent: bool).
derive $RcfIdpReloadPayload :: [eq, cmp].
note $RcfIdpReloadPayload :: doc("Payload of event rcf-idp-reload. The event's specification facts are the typed value $spec_event_rcf_idp_reload of 20-spec-sections.nl.").
type $RcfIdpSecretAddedPayload :: RcfIdpSecretAddedPayload(secret: u32).
derive $RcfIdpSecretAddedPayload :: [eq, cmp].
note $RcfIdpSecretAddedPayload :: doc("Payload of event rcf-idp-secret-added. The event's specification facts are the typed value $spec_event_rcf_idp_secret_added of 20-spec-sections.nl.").
type $RcfIdpRetireOldPayload :: RcfIdpRetireOldPayload(secret: u32).
derive $RcfIdpRetireOldPayload :: [eq, cmp].
note $RcfIdpRetireOldPayload :: doc("Payload of event rcf-idp-retire-old. The event's specification facts are the typed value $spec_event_rcf_idp_retire_old of 20-spec-sections.nl.").
type $RcfSigninStartPayload :: RcfSigninStartPayload(user: str, provider: str).
derive $RcfSigninStartPayload :: [eq, cmp].
note $RcfSigninStartPayload :: doc("Payload of event rcf-signin-start. The event's specification facts are the typed value $spec_event_rcf_signin_start of 20-spec-sections.nl.").
type $RcfSigninCallbackPayload :: RcfSigninCallbackPayload(user: str, issuer: str, sub: str).
derive $RcfSigninCallbackPayload :: [eq, cmp].
note $RcfSigninCallbackPayload :: doc("Payload of event rcf-signin-callback. The event's specification facts are the typed value $spec_event_rcf_signin_callback of 20-spec-sections.nl.").
type $RcfSigninAcceptedPayload :: RcfSigninAcceptedPayload(user: str).
derive $RcfSigninAcceptedPayload :: [eq, cmp].
note $RcfSigninAcceptedPayload :: doc("Payload of event rcf-signin-accepted. The event's specification facts are the typed value $spec_event_rcf_signin_accepted of 20-spec-sections.nl.").
type $RcfSigninRestartPayload :: RcfSigninRestartPayload(user: str).
derive $RcfSigninRestartPayload :: [eq, cmp].
note $RcfSigninRestartPayload :: doc("Payload of event rcf-signin-restart. The event's specification facts are the typed value $spec_event_rcf_signin_restart of 20-spec-sections.nl.").
type $RcfSigninRefusedPayload :: RcfSigninRefusedPayload(user: str).
derive $RcfSigninRefusedPayload :: [eq, cmp].
note $RcfSigninRefusedPayload :: doc("Payload of event rcf-signin-refused. The event's specification facts are the typed value $spec_event_rcf_signin_refused of 20-spec-sections.nl.").
type $RcfWhRotatePayload :: RcfWhRotatePayload(secret: u32).
derive $RcfWhRotatePayload :: [eq, cmp].
note $RcfWhRotatePayload :: doc("Payload of event rcf-wh-rotate. The event's specification facts are the typed value $spec_event_rcf_wh_rotate of 20-spec-sections.nl.").
type $RcfWhOverlapEndsPayload :: RcfWhOverlapEndsPayload(secret: u32).
derive $RcfWhOverlapEndsPayload :: [eq, cmp].
note $RcfWhOverlapEndsPayload :: doc("Payload of event rcf-wh-overlap-ends. The event's specification facts are the typed value $spec_event_rcf_wh_overlap_ends of 20-spec-sections.nl.").
type $RcfWhDeliveryPayload :: RcfWhDeliveryPayload(secret: u32).
derive $RcfWhDeliveryPayload :: [eq, cmp].
note $RcfWhDeliveryPayload :: doc("Payload of event rcf-wh-delivery. The event's specification facts are the typed value $spec_event_rcf_wh_delivery of 20-spec-sections.nl.").
type $RcfWhAcceptedPayload :: RcfWhAcceptedPayload(secret: u32).
derive $RcfWhAcceptedPayload :: [eq, cmp].
note $RcfWhAcceptedPayload :: doc("Payload of event rcf-wh-accepted. The event's specification facts are the typed value $spec_event_rcf_wh_accepted of 20-spec-sections.nl.").
type $RcfWhRefusedPayload :: RcfWhRefusedPayload(secret: u32).
derive $RcfWhRefusedPayload :: [eq, cmp].
note $RcfWhRefusedPayload :: doc("Payload of event rcf-wh-refused. The event's specification facts are the typed value $spec_event_rcf_wh_refused of 20-spec-sections.nl.").
type $RlpBuiltPayload :: RlpBuiltPayload(release_id: adt(strata.types.ReleaseId, []), commit: str).
derive $RlpBuiltPayload :: [eq, cmp].
note $RlpBuiltPayload :: doc("Payload of event rlp-built. The event's specification facts are the typed value $spec_event_rlp_built of 20-spec-sections.nl.").
type $RlpGatePassedPayload :: RlpGatePassedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpGatePassedPayload :: [eq, cmp].
note $RlpGatePassedPayload :: doc("Payload of event rlp-gate-passed. The event's specification facts are the typed value $spec_event_rlp_gate_passed of 20-spec-sections.nl.").
type $RlpGateFailedPayload :: RlpGateFailedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpGateFailedPayload :: [eq, cmp].
note $RlpGateFailedPayload :: doc("Payload of event rlp-gate-failed. The event's specification facts are the typed value $spec_event_rlp_gate_failed of 20-spec-sections.nl.").
type $RlpSignRequestedPayload :: RlpSignRequestedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpSignRequestedPayload :: [eq, cmp].
note $RlpSignRequestedPayload :: doc("Payload of event rlp-sign-requested. The event's specification facts are the typed value $spec_event_rlp_sign_requested of 20-spec-sections.nl.").
type $RlpPublishAckedPayload :: RlpPublishAckedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpPublishAckedPayload :: [eq, cmp].
note $RlpPublishAckedPayload :: doc("Payload of event rlp-publish-acked. The event's specification facts are the typed value $spec_event_rlp_publish_acked of 20-spec-sections.nl.").
type $RlpPromotedPayload :: RlpPromotedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpPromotedPayload :: [eq, cmp].
note $RlpPromotedPayload :: doc("Payload of event rlp-promoted. The event's specification facts are the typed value $spec_event_rlp_promoted of 20-spec-sections.nl.").
type $RlpImagePushedPayload :: RlpImagePushedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpImagePushedPayload :: [eq, cmp].
note $RlpImagePushedPayload :: doc("Payload of event rlp-image-pushed. The event's specification facts are the typed value $spec_event_rlp_image_pushed of 20-spec-sections.nl.").
type $RlpDeployRequestedPayload :: RlpDeployRequestedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpDeployRequestedPayload :: [eq, cmp].
note $RlpDeployRequestedPayload :: doc("Payload of event rlp-deploy-requested. The event's specification facts are the typed value $spec_event_rlp_deploy_requested of 20-spec-sections.nl.").
type $RlpHealthPassedPayload :: RlpHealthPassedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpHealthPassedPayload :: [eq, cmp].
note $RlpHealthPassedPayload :: doc("Payload of event rlp-health-passed. The event's specification facts are the typed value $spec_event_rlp_health_passed of 20-spec-sections.nl.").
type $RlpHealthFailedPayload :: RlpHealthFailedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpHealthFailedPayload :: [eq, cmp].
note $RlpHealthFailedPayload :: doc("Payload of event rlp-health-failed. The event's specification facts are the typed value $spec_event_rlp_health_failed of 20-spec-sections.nl.").
type $RlpMigrateRequestedPayload :: RlpMigrateRequestedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpMigrateRequestedPayload :: [eq, cmp].
note $RlpMigrateRequestedPayload :: doc("Payload of event rlp-migrate-requested. The event's specification facts are the typed value $spec_event_rlp_migrate_requested of 20-spec-sections.nl.").
type $RlpMigrationDonePayload :: RlpMigrationDonePayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpMigrationDonePayload :: [eq, cmp].
note $RlpMigrationDonePayload :: doc("Payload of event rlp-migration-done. The event's specification facts are the typed value $spec_event_rlp_migration_done of 20-spec-sections.nl.").
type $RlpMigrationFailedPayload :: RlpMigrationFailedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpMigrationFailedPayload :: [eq, cmp].
note $RlpMigrationFailedPayload :: doc("Payload of event rlp-migration-failed. The event's specification facts are the typed value $spec_event_rlp_migration_failed of 20-spec-sections.nl.").
type $RlpSwitchRequestedPayload :: RlpSwitchRequestedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpSwitchRequestedPayload :: [eq, cmp].
note $RlpSwitchRequestedPayload :: doc("Payload of event rlp-switch-requested. The event's specification facts are the typed value $spec_event_rlp_switch_requested of 20-spec-sections.nl.").
type $RlpPreviousProtectedPayload :: RlpPreviousProtectedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpPreviousProtectedPayload :: [eq, cmp].
note $RlpPreviousProtectedPayload :: doc("Payload of event rlp-previous-protected. The event's specification facts are the typed value $spec_event_rlp_previous_protected of 20-spec-sections.nl.").
type $RlpRetentionSweptPayload :: RlpRetentionSweptPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpRetentionSweptPayload :: [eq, cmp].
note $RlpRetentionSweptPayload :: doc("Payload of event rlp-retention-swept. The event's specification facts are the typed value $spec_event_rlp_retention_swept of 20-spec-sections.nl.").
type $RlpCriterionBreachedPayload :: RlpCriterionBreachedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpCriterionBreachedPayload :: [eq, cmp].
note $RlpCriterionBreachedPayload :: doc("Payload of event rlp-criterion-breached. The event's specification facts are the typed value $spec_event_rlp_criterion_breached of 20-spec-sections.nl.").
type $RlpSwitchBackRequestedPayload :: RlpSwitchBackRequestedPayload().
derive $RlpSwitchBackRequestedPayload :: [eq, cmp].
note $RlpSwitchBackRequestedPayload :: doc("Payload of event rlp-switch-back-requested. The event's specification facts are the typed value $spec_event_rlp_switch_back_requested of 20-spec-sections.nl.").
type $RlpBuildRefusedPayload :: RlpBuildRefusedPayload().
derive $RlpBuildRefusedPayload :: [eq, cmp].
note $RlpBuildRefusedPayload :: doc("Payload of event rlp-build-refused. The event's specification facts are the typed value $spec_event_rlp_build_refused of 20-spec-sections.nl.").
type $RlpSignRefusedPayload :: RlpSignRefusedPayload().
derive $RlpSignRefusedPayload :: [eq, cmp].
note $RlpSignRefusedPayload :: doc("Payload of event rlp-sign-refused. The event's specification facts are the typed value $spec_event_rlp_sign_refused of 20-spec-sections.nl.").
type $RlpPromotionRefusedPayload :: RlpPromotionRefusedPayload().
derive $RlpPromotionRefusedPayload :: [eq, cmp].
note $RlpPromotionRefusedPayload :: doc("Payload of event rlp-promotion-refused. The event's specification facts are the typed value $spec_event_rlp_promotion_refused of 20-spec-sections.nl.").
type $RlpDeployRefusedPayload :: RlpDeployRefusedPayload().
derive $RlpDeployRefusedPayload :: [eq, cmp].
note $RlpDeployRefusedPayload :: doc("Payload of event rlp-deploy-refused. The event's specification facts are the typed value $spec_event_rlp_deploy_refused of 20-spec-sections.nl.").
type $RlpForeignImageReportedPayload :: RlpForeignImageReportedPayload().
derive $RlpForeignImageReportedPayload :: [eq, cmp].
note $RlpForeignImageReportedPayload :: doc("Payload of event rlp-foreign-image-reported. The event's specification facts are the typed value $spec_event_rlp_foreign_image_reported of 20-spec-sections.nl.").
type $RlpGreenStartedPayload :: RlpGreenStartedPayload().
derive $RlpGreenStartedPayload :: [eq, cmp].
note $RlpGreenStartedPayload :: doc("Payload of event rlp-green-started. The event's specification facts are the typed value $spec_event_rlp_green_started of 20-spec-sections.nl.").
type $RlpPreviousStoppedPayload :: RlpPreviousStoppedPayload().
derive $RlpPreviousStoppedPayload :: [eq, cmp].
note $RlpPreviousStoppedPayload :: doc("Payload of event rlp-previous-stopped. The event's specification facts are the typed value $spec_event_rlp_previous_stopped of 20-spec-sections.nl.").
type $RlpGreenVerifiedPayload :: RlpGreenVerifiedPayload().
derive $RlpGreenVerifiedPayload :: [eq, cmp].
note $RlpGreenVerifiedPayload :: doc("Payload of event rlp-green-verified. The event's specification facts are the typed value $spec_event_rlp_green_verified of 20-spec-sections.nl.").
type $RlpGreenWithdrawnPayload :: RlpGreenWithdrawnPayload().
derive $RlpGreenWithdrawnPayload :: [eq, cmp].
note $RlpGreenWithdrawnPayload :: doc("Payload of event rlp-green-withdrawn. The event's specification facts are the typed value $spec_event_rlp_green_withdrawn of 20-spec-sections.nl.").
type $RlpMigrationRefusedPayload :: RlpMigrationRefusedPayload().
derive $RlpMigrationRefusedPayload :: [eq, cmp].
note $RlpMigrationRefusedPayload :: doc("Payload of event rlp-migration-refused. The event's specification facts are the typed value $spec_event_rlp_migration_refused of 20-spec-sections.nl.").
type $RlpMigrationStartedPayload :: RlpMigrationStartedPayload().
derive $RlpMigrationStartedPayload :: [eq, cmp].
note $RlpMigrationStartedPayload :: doc("Payload of event rlp-migration-started. The event's specification facts are the typed value $spec_event_rlp_migration_started of 20-spec-sections.nl.").
type $RlpSwitchRefusedPayload :: RlpSwitchRefusedPayload().
derive $RlpSwitchRefusedPayload :: [eq, cmp].
note $RlpSwitchRefusedPayload :: doc("Payload of event rlp-switch-refused. The event's specification facts are the typed value $spec_event_rlp_switch_refused of 20-spec-sections.nl.").
type $RlpTrafficNewPayload :: RlpTrafficNewPayload().
derive $RlpTrafficNewPayload :: [eq, cmp].
note $RlpTrafficNewPayload :: doc("Payload of event rlp-traffic-new. The event's specification facts are the typed value $spec_event_rlp_traffic_new of 20-spec-sections.nl.").
type $RlpTrafficPreviousPayload :: RlpTrafficPreviousPayload().
derive $RlpTrafficPreviousPayload :: [eq, cmp].
note $RlpTrafficPreviousPayload :: doc("Payload of event rlp-traffic-previous. The event's specification facts are the typed value $spec_event_rlp_traffic_previous of 20-spec-sections.nl.").
type $RlpSwitchBackFailedPayload :: RlpSwitchBackFailedPayload().
derive $RlpSwitchBackFailedPayload :: [eq, cmp].
note $RlpSwitchBackFailedPayload :: doc("Payload of event rlp-switch-back-failed. The event's specification facts are the typed value $spec_event_rlp_switch_back_failed of 20-spec-sections.nl.").
type $RlpRetentionKeptPayload :: RlpRetentionKeptPayload().
derive $RlpRetentionKeptPayload :: [eq, cmp].
note $RlpRetentionKeptPayload :: doc("Payload of event rlp-retention-kept. The event's specification facts are the typed value $spec_event_rlp_retention_kept of 20-spec-sections.nl.").
type $RlpReleaseStoppedPayload :: RlpReleaseStoppedPayload().
derive $RlpReleaseStoppedPayload :: [eq, cmp].
note $RlpReleaseStoppedPayload :: doc("Payload of event rlp-release-stopped. The event's specification facts are the typed value $spec_event_rlp_release_stopped of 20-spec-sections.nl.").
type $DbRequestPayload :: DbRequestPayload(tenant: u64, needsApproval: bool).
derive $DbRequestPayload :: [eq, cmp].
note $DbRequestPayload :: doc("Payload of event db-request. The event's specification facts are the typed value $spec_event_db_request of 20-spec-sections.nl.").
type $DbApprovePayload :: DbApprovePayload().
derive $DbApprovePayload :: [eq, cmp].
note $DbApprovePayload :: doc("Payload of event db-approve. The event's specification facts are the typed value $spec_event_db_approve of 20-spec-sections.nl.").
type $DbProofResultPayload :: DbProofResultPayload(ok: bool).
derive $DbProofResultPayload :: [eq, cmp].
note $DbProofResultPayload :: doc("Payload of event db-proof-result. The event's specification facts are the typed value $spec_event_db_proof_result of 20-spec-sections.nl.").
type $DbRecheckPayload :: DbRecheckPayload(ok: bool).
derive $DbRecheckPayload :: [eq, cmp].
note $DbRecheckPayload :: doc("Payload of event db-recheck. The event's specification facts are the typed value $spec_event_db_recheck of 20-spec-sections.nl.").
type $DbCaaResultPayload :: DbCaaResultPayload(permits: bool).
derive $DbCaaResultPayload :: [eq, cmp].
note $DbCaaResultPayload :: doc("Payload of event db-caa-result. The event's specification facts are the typed value $spec_event_db_caa_result of 20-spec-sections.nl.").
type $DbIssueResultPayload :: DbIssueResultPayload(outcome: str).
derive $DbIssueResultPayload :: [eq, cmp].
note $DbIssueResultPayload :: doc("Payload of event db-issue-result. The event's specification facts are the typed value $spec_event_db_issue_result of 20-spec-sections.nl.").
type $DbEdgeReadyPayload :: DbEdgeReadyPayload().
derive $DbEdgeReadyPayload :: [eq, cmp].
note $DbEdgeReadyPayload :: doc("Payload of event db-edge-ready. The event's specification facts are the typed value $spec_event_db_edge_ready of 20-spec-sections.nl.").
type $DbHitPayload :: DbHitPayload().
derive $DbHitPayload :: [eq, cmp].
note $DbHitPayload :: doc("Payload of event db-hit. The event's specification facts are the typed value $spec_event_db_hit of 20-spec-sections.nl.").
type $DbRemovePayload :: DbRemovePayload().
derive $DbRemovePayload :: [eq, cmp].
note $DbRemovePayload :: doc("Payload of event db-remove. The event's specification facts are the typed value $spec_event_db_remove of 20-spec-sections.nl.").
type $DbEdgeDownPayload :: DbEdgeDownPayload().
derive $DbEdgeDownPayload :: [eq, cmp].
note $DbEdgeDownPayload :: doc("Payload of event db-edge-down. The event's specification facts are the typed value $spec_event_db_edge_down of 20-spec-sections.nl.").
type $DbEdgeUpPayload :: DbEdgeUpPayload().
derive $DbEdgeUpPayload :: [eq, cmp].
note $DbEdgeUpPayload :: doc("Payload of event db-edge-up. The event's specification facts are the typed value $spec_event_db_edge_up of 20-spec-sections.nl.").
type $DbProofWindowPayload :: DbProofWindowPayload().
derive $DbProofWindowPayload :: [eq, cmp].
note $DbProofWindowPayload :: doc("Payload of event db-proof-window. The event's specification facts are the typed value $spec_event_db_proof_window of 20-spec-sections.nl.").
type $DbIssueTimeoutPayload :: DbIssueTimeoutPayload().
derive $DbIssueTimeoutPayload :: [eq, cmp].
note $DbIssueTimeoutPayload :: doc("Payload of event db-issue-timeout. The event's specification facts are the typed value $spec_event_db_issue_timeout of 20-spec-sections.nl.").
type $DbIssueRetryPayload :: DbIssueRetryPayload().
derive $DbIssueRetryPayload :: [eq, cmp].
note $DbIssueRetryPayload :: doc("Payload of event db-issue-retry. The event's specification facts are the typed value $spec_event_db_issue_retry of 20-spec-sections.nl.").
type $DbRenewDuePayload :: DbRenewDuePayload().
derive $DbRenewDuePayload :: [eq, cmp].
note $DbRenewDuePayload :: doc("Payload of event db-renew-due. The event's specification facts are the typed value $spec_event_db_renew_due of 20-spec-sections.nl.").
type $DbAlarmDuePayload :: DbAlarmDuePayload().
derive $DbAlarmDuePayload :: [eq, cmp].
note $DbAlarmDuePayload :: doc("Payload of event db-alarm-due. The event's specification facts are the typed value $spec_event_db_alarm_due of 20-spec-sections.nl.").
type $DbCertExpiredPayload :: DbCertExpiredPayload().
derive $DbCertExpiredPayload :: [eq, cmp].
note $DbCertExpiredPayload :: doc("Payload of event db-cert-expired. The event's specification facts are the typed value $spec_event_db_cert_expired of 20-spec-sections.nl.").
type $DbPurgeRetryPayload :: DbPurgeRetryPayload().
derive $DbPurgeRetryPayload :: [eq, cmp].
note $DbPurgeRetryPayload :: doc("Payload of event db-purge-retry. The event's specification facts are the typed value $spec_event_db_purge_retry of 20-spec-sections.nl.").
type $DbEdgeRemovedPayload :: DbEdgeRemovedPayload().
derive $DbEdgeRemovedPayload :: [eq, cmp].
note $DbEdgeRemovedPayload :: doc("Payload of event db-edge-removed. The event's specification facts are the typed value $spec_event_db_edge_removed of 20-spec-sections.nl.").
type $DbServedPayload :: DbServedPayload().
derive $DbServedPayload :: [eq, cmp].
note $DbServedPayload :: doc("Payload of event db-served. The event's specification facts are the typed value $spec_event_db_served of 20-spec-sections.nl.").
type $DbRefusedPayload :: DbRefusedPayload().
derive $DbRefusedPayload :: [eq, cmp].
note $DbRefusedPayload :: doc("Payload of event db-refused. The event's specification facts are the typed value $spec_event_db_refused of 20-spec-sections.nl.").
type $DbUnavailablePayload :: DbUnavailablePayload().
derive $DbUnavailablePayload :: [eq, cmp].
note $DbUnavailablePayload :: doc("Payload of event db-unavailable. The event's specification facts are the typed value $spec_event_db_unavailable of 20-spec-sections.nl.").
type $DbConflictPayload :: DbConflictPayload().
derive $DbConflictPayload :: [eq, cmp].
note $DbConflictPayload :: doc("Payload of event db-conflict. The event's specification facts are the typed value $spec_event_db_conflict of 20-spec-sections.nl.").
type $DbActivatedPayload :: DbActivatedPayload().
derive $DbActivatedPayload :: [eq, cmp].
note $DbActivatedPayload :: doc("Payload of event db-activated. The event's specification facts are the typed value $spec_event_db_activated of 20-spec-sections.nl.").
type $DbCertRenewedPayload :: DbCertRenewedPayload().
derive $DbCertRenewedPayload :: [eq, cmp].
note $DbCertRenewedPayload :: doc("Payload of event db-cert-renewed. The event's specification facts are the typed value $spec_event_db_cert_renewed of 20-spec-sections.nl.").
type $DbAlarmRaisedPayload :: DbAlarmRaisedPayload().
derive $DbAlarmRaisedPayload :: [eq, cmp].
note $DbAlarmRaisedPayload :: doc("Payload of event db-alarm-raised. The event's specification facts are the typed value $spec_event_db_alarm_raised of 20-spec-sections.nl.").
type $DbAlarmClearedPayload :: DbAlarmClearedPayload().
derive $DbAlarmClearedPayload :: [eq, cmp].
note $DbAlarmClearedPayload :: doc("Payload of event db-alarm-cleared. The event's specification facts are the typed value $spec_event_db_alarm_cleared of 20-spec-sections.nl.").
type $DbProofWarningPayload :: DbProofWarningPayload().
derive $DbProofWarningPayload :: [eq, cmp].
note $DbProofWarningPayload :: doc("Payload of event db-proof-warning. The event's specification facts are the typed value $spec_event_db_proof_warning of 20-spec-sections.nl.").
type $DbProofLostPayload :: DbProofLostPayload().
derive $DbProofLostPayload :: [eq, cmp].
note $DbProofLostPayload :: doc("Payload of event db-proof-lost. The event's specification facts are the typed value $spec_event_db_proof_lost of 20-spec-sections.nl.").
type $DbRemovalDonePayload :: DbRemovalDonePayload().
derive $DbRemovalDonePayload :: [eq, cmp].
note $DbRemovalDonePayload :: doc("Payload of event db-removal-done. The event's specification facts are the typed value $spec_event_db_removal_done of 20-spec-sections.nl.").
type $DbEdgeResyncedPayload :: DbEdgeResyncedPayload().
derive $DbEdgeResyncedPayload :: [eq, cmp].
note $DbEdgeResyncedPayload :: doc("Payload of event db-edge-resynced. The event's specification facts are the typed value $spec_event_db_edge_resynced of 20-spec-sections.nl.").
type $DbRenewResultPayload :: DbRenewResultPayload(outcome: str).
derive $DbRenewResultPayload :: [eq, cmp].
note $DbRenewResultPayload :: doc("Payload of event db-renew-result. The event's specification facts are the typed value $spec_event_db_renew_result of 20-spec-sections.nl.").
type $PerfConfigPayload :: PerfConfigPayload(m: u32).
derive $PerfConfigPayload :: [eq, cmp].
note $PerfConfigPayload :: doc("Payload of event perf-config. The event's specification facts are the typed value $spec_event_perf_config of 20-spec-sections.nl.").
type $PerfStartPayload :: PerfStartPayload(client: str).
derive $PerfStartPayload :: [eq, cmp].
note $PerfStartPayload :: doc("Payload of event perf-start. The event's specification facts are the typed value $spec_event_perf_start of 20-spec-sections.nl.").
type $PerfTicketPayload :: PerfTicketPayload().
derive $PerfTicketPayload :: [eq, cmp].
note $PerfTicketPayload :: doc("Payload of event perf-ticket. The event's specification facts are the typed value $spec_event_perf_ticket of 20-spec-sections.nl.").
type $PerfTicketIssuedPayload :: PerfTicketIssuedPayload(request: u32).
derive $PerfTicketIssuedPayload :: [eq, cmp].
note $PerfTicketIssuedPayload :: doc("Payload of event perf-ticket-issued. The event's specification facts are the typed value $spec_event_perf_ticket_issued of 20-spec-sections.nl.").
type $PerfSeqPayload :: PerfSeqPayload(seq: u32).
derive $PerfSeqPayload :: [eq, cmp].
note $PerfSeqPayload :: doc("Payload of event perf-seq. The event's specification facts are the typed value $spec_event_perf_seq of 20-spec-sections.nl.").
type $PerfFlushedPayload :: PerfFlushedPayload(upto: u32).
derive $PerfFlushedPayload :: [eq, cmp].
note $PerfFlushedPayload :: doc("Payload of event perf-flushed. The event's specification facts are the typed value $spec_event_perf_flushed of 20-spec-sections.nl.").
type $PerfHandledPayload :: PerfHandledPayload().
derive $PerfHandledPayload :: [eq, cmp].
note $PerfHandledPayload :: doc("Payload of event perf-handled. The event's specification facts are the typed value $spec_event_perf_handled of 20-spec-sections.nl.").
type $PerfWriterFreePayload :: PerfWriterFreePayload().
derive $PerfWriterFreePayload :: [eq, cmp].
note $PerfWriterFreePayload :: doc("Payload of event perf-writer-free. The event's specification facts are the typed value $spec_event_perf_writer_free of 20-spec-sections.nl.").
type $PerfStepDonePayload :: PerfStepDonePayload().
derive $PerfStepDonePayload :: [eq, cmp].
note $PerfStepDonePayload :: doc("Payload of event perf-step-done. The event's specification facts are the typed value $spec_event_perf_step_done of 20-spec-sections.nl.").
type $PerfAppendPayload :: PerfAppendPayload().
derive $PerfAppendPayload :: [eq, cmp].
note $PerfAppendPayload :: doc("Payload of event perf-append. The event's specification facts are the typed value $spec_event_perf_append of 20-spec-sections.nl.").
type $PerfLogCpuDonePayload :: PerfLogCpuDonePayload().
derive $PerfLogCpuDonePayload :: [eq, cmp].
note $PerfLogCpuDonePayload :: doc("Payload of event perf-log-cpu-done. The event's specification facts are the typed value $spec_event_perf_log_cpu_done of 20-spec-sections.nl.").
type $PerfLogFlushedPayload :: PerfLogFlushedPayload().
derive $PerfLogFlushedPayload :: [eq, cmp].
note $PerfLogFlushedPayload :: doc("Payload of event perf-log-flushed. The event's specification facts are the typed value $spec_event_perf_log_flushed of 20-spec-sections.nl.").
type $PerfDeadlinePayload :: PerfDeadlinePayload().
derive $PerfDeadlinePayload :: [eq, cmp].
note $PerfDeadlinePayload :: doc("Payload of event perf-deadline. The event's specification facts are the typed value $spec_event_perf_deadline of 20-spec-sections.nl.").
type $PerfEndedPayload :: PerfEndedPayload().
derive $PerfEndedPayload :: [eq, cmp].
note $PerfEndedPayload :: doc("Payload of event perf-ended. The event's specification facts are the typed value $spec_event_perf_ended of 20-spec-sections.nl.").
type $PerfReqPayload :: PerfReqPayload(request: u32).
derive $PerfReqPayload :: [eq, cmp].
note $PerfReqPayload :: doc("Payload of event perf-req. The event's specification facts are the typed value $spec_event_perf_req of 20-spec-sections.nl.").
type $PerfOkPayload :: PerfOkPayload(request: u32).
derive $PerfOkPayload :: [eq, cmp].
note $PerfOkPayload :: doc("Payload of event perf-ok. The event's specification facts are the typed value $spec_event_perf_ok of 20-spec-sections.nl.").
type $PerfTimeoutPayload :: PerfTimeoutPayload(request: u32).
derive $PerfTimeoutPayload :: [eq, cmp].
note $PerfTimeoutPayload :: doc("Payload of event perf-timeout. The event's specification facts are the typed value $spec_event_perf_timeout of 20-spec-sections.nl.").
