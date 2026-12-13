module strata.types.

type $MlRequestedPayload :: MlRequestedPayload().
derive $MlRequestedPayload :: [eq, cmp].
note $MlRequestedPayload :: doc("event ml-requested 'Link requested': A person asks for a sign-in link. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MlMailedPayload :: MlMailedPayload().
derive $MlMailedPayload :: [eq, cmp].
note $MlMailedPayload :: doc("event ml-mailed 'Link mailed': The identity service sends the link. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $MlPresentedPayload :: MlPresentedPayload(token: str, browser: str).
derive $MlPresentedPayload :: [eq, cmp].
note $MlPresentedPayload :: doc("event ml-presented 'Link presented': A browser presents a link. payload fields: [token: string; browser: string]; delivery: none; elapsed: False; domain: False").
type $MlSessionIssuedPayload :: MlSessionIssuedPayload().
derive $MlSessionIssuedPayload :: [eq, cmp].
note $MlSessionIssuedPayload :: doc("event ml-session-issued 'Session issued from a link': The link was accepted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PbStepPayload :: PbStepPayload().
derive $PbStepPayload :: [eq, cmp].
note $PbStepPayload :: doc("event pb-step 'Build step': A build of a projection takes its next step: a page of records, or the events since it began. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PbCrashPayload :: PbCrashPayload().
derive $PbCrashPayload :: [eq, cmp].
note $PbCrashPayload :: doc("event pb-crash 'Build interrupted': The process running a build stops. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PbWritePayload :: PbWritePayload().
derive $PbWritePayload :: [eq, cmp].
note $PbWritePayload :: doc("event pb-write 'Write during a build': A commit writes a record of the type a build covers. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PbReadyPayload :: PbReadyPayload().
derive $PbReadyPayload :: [eq, cmp].
note $PbReadyPayload :: doc("event pb-ready 'Ready commit': A build is switched into service. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RdBuildStepPayload :: RdBuildStepPayload().
derive $RdBuildStepPayload :: [eq, cmp].
note $RdBuildStepPayload :: doc("event rd-build-step 'New build step': The new build copies one more row beside the build in service. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RdReadyCommitPayload :: RdReadyCommitPayload().
derive $RdReadyCommitPayload :: [eq, cmp].
note $RdReadyCommitPayload :: doc("event rd-ready-commit 'Ready commit asked': The builder asks to switch reads to the new build. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RdReadPayload :: RdReadPayload().
derive $RdReadPayload :: [eq, cmp].
note $RdReadPayload :: doc("event rd-read 'Projection read': A reader asks the projection for its rows. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RdOldCursorPayload :: RdOldCursorPayload().
derive $RdOldCursorPayload :: [eq, cmp].
note $RdOldCursorPayload :: doc("event rd-old-cursor 'Read with an earlier cursor': A reader presents a cursor issued by the build in service before a switch. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RdAnswerPayload :: RdAnswerPayload().
derive $RdAnswerPayload :: [eq, cmp].
note $RdAnswerPayload :: doc("event rd-answer 'Answer': Rows are answered. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RdCursorRejectedPayload :: RdCursorRejectedPayload().
derive $RdCursorRejectedPayload :: [eq, cmp].
note $RdCursorRejectedPayload :: doc("event rd-cursor-rejected 'Cursor refused': A cursor of a retired build is refused. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RdCursorHonouredPayload :: RdCursorHonouredPayload().
derive $RdCursorHonouredPayload :: [eq, cmp].
note $RdCursorHonouredPayload :: doc("event rd-cursor-honoured 'Cursor honoured on another build': A cursor of a retired build is read against the new build. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FpAppliedPayload :: FpAppliedPayload().
derive $FpAppliedPayload :: [eq, cmp].
note $FpAppliedPayload :: doc("event fp-applied 'Fed projection at the head': The consumer of a fed projection has applied every event up to the head. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FpReadPayload :: FpReadPayload().
derive $FpReadPayload :: [eq, cmp].
note $FpReadPayload :: doc("event fp-read 'Fed projection read': A reader asks a fed projection for its rows. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FpServedPayload :: FpServedPayload().
derive $FpServedPayload :: [eq, cmp].
note $FpServedPayload :: doc("event fp-served 'Fed projection answered': A fed projection answers, stamped with what it reflects. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FpRefusedPayload :: FpRefusedPayload().
derive $FpRefusedPayload :: [eq, cmp].
note $FpRefusedPayload :: doc("event fp-refused 'Fed projection refused': A fed projection refuses a read for its lag bound. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WfRowPayload :: WfRowPayload(seq: u64).
derive $WfRowPayload :: [eq, cmp].
note $WfRowPayload :: doc("event wf-row 'Feed row delivered': A feed row of one subject reaches the consumer. payload fields: [seq: u64]; delivery: none; elapsed: False; domain: False").
type $WfTombstonePayload :: WfTombstonePayload(seq: u64).
derive $WfTombstonePayload :: [eq, cmp].
note $WfTombstonePayload :: doc("event wf-tombstone 'Tombstone delivered': The tombstone of an erasure of the subject reaches the consumer. payload fields: [seq: u64]; delivery: none; elapsed: False; domain: False").
type $WfIgnoredPayload :: WfIgnoredPayload().
derive $WfIgnoredPayload :: [eq, cmp].
note $WfIgnoredPayload :: doc("event wf-ignored 'Row ignored': A row at or below the consumer's cursor is ignored. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FsValuePayload :: FsValuePayload().
derive $FsValuePayload :: [eq, cmp].
note $FsValuePayload :: doc("event fs-value 'Subject value written': A personal value of the subject is written; the store seals it under the subject's live key, made if it has none. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FsErasePayload :: FsErasePayload().
derive $FsErasePayload :: [eq, cmp].
note $FsErasePayload :: doc("event fs-erase 'Subject erased': The subject is erased and its key destroyed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FsSnapshotPayload :: FsSnapshotPayload().
derive $FsSnapshotPayload :: [eq, cmp].
note $FsSnapshotPayload :: doc("event fs-snapshot 'Store snapshot': A snapshot of the store is taken. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FsRestorePayload :: FsRestorePayload().
derive $FsRestorePayload :: [eq, cmp].
note $FsRestorePayload :: doc("event fs-restore 'Store restored': The store is restored to the snapshot; keys are not restored. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FsAgainPayload :: FsAgainPayload().
derive $FsAgainPayload :: [eq, cmp].
note $FsAgainPayload :: doc("event fs-again 'Subject created again': The subject is created again and given a new key. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FsPublishPayload :: FsPublishPayload().
derive $FsPublishPayload :: [eq, cmp].
note $FsPublishPayload :: doc("event fs-publish 'Record published': The publisher publishes the subject's record as the store holds it. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FsWithheldPayload :: FsWithheldPayload().
derive $FsWithheldPayload :: [eq, cmp].
note $FsWithheldPayload :: doc("event fs-withheld 'Erased value withheld': The publisher publishes the record with the value empty: it was written before an erasure of its subject. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FsPublishedPayload :: FsPublishedPayload().
derive $FsPublishedPayload :: [eq, cmp].
note $FsPublishedPayload :: doc("event fs-published 'Value published sealed': The publisher publishes the value sealed under the subject's live key. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WfCommitPayload :: WfCommitPayload().
derive $WfCommitPayload :: [eq, cmp].
note $WfCommitPayload :: doc("event wf-commit 'Commit published': A committed change is published to the feed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WfRestorePayload :: WfRestorePayload(to: u64).
derive $WfRestorePayload :: [eq, cmp].
note $WfRestorePayload :: doc("event wf-restore 'Store restored': The tenant store is restored to an earlier position. payload fields: [to: u64]; delivery: none; elapsed: False; domain: False").
type $WfRestoreMarkerPayload :: WfRestoreMarkerPayload().
derive $WfRestoreMarkerPayload :: [eq, cmp].
note $WfRestoreMarkerPayload :: doc("event wf-restore-marker 'Restore marker': The feed emits a marker naming the restored position. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MlRefusedPayload :: MlRefusedPayload().
derive $MlRefusedPayload :: [eq, cmp].
note $MlRefusedPayload :: doc("event ml-refused 'Link refused': The link was not accepted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OidcStartedPayload :: OidcStartedPayload().
derive $OidcStartedPayload :: [eq, cmp].
note $OidcStartedPayload :: doc("event oidc-started 'OpenID Connect sign-in started': A person chooses a provider. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $OidcRedirectedPayload :: OidcRedirectedPayload().
derive $OidcRedirectedPayload :: [eq, cmp].
note $OidcRedirectedPayload :: doc("event oidc-redirected 'Redirected to the provider': The browser is sent to the provider with a state value. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OidcCallbackPayload :: OidcCallbackPayload(state: str).
derive $OidcCallbackPayload :: [eq, cmp].
note $OidcCallbackPayload :: doc("event oidc-callback 'Callback received': A callback arrives. payload fields: [state: string]; delivery: none; elapsed: False; domain: False").
type $OidcSessionIssuedPayload :: OidcSessionIssuedPayload().
derive $OidcSessionIssuedPayload :: [eq, cmp].
note $OidcSessionIssuedPayload :: doc("event oidc-session-issued 'Session issued from a provider': The callback was accepted and the token verified. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OidcRefusedPayload :: OidcRefusedPayload().
derive $OidcRefusedPayload :: [eq, cmp].
note $OidcRefusedPayload :: doc("event oidc-refused 'Callback refused': The callback was not accepted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SrRevokedPayload :: SrRevokedPayload().
derive $SrRevokedPayload :: [eq, cmp].
note $SrRevokedPayload :: doc("event sr-revoked 'Session revoked': A session is revoked. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SrNoticePayload :: SrNoticePayload().
derive $SrNoticePayload :: [eq, cmp].
note $SrNoticePayload :: doc("event sr-notice 'Revocation notice': The runtime tells the WebSocket connections of a session that it ended (a session notice), and the connections close. Gateways that keep a copy learn of it at their next check. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SrRequestPayload :: SrRequestPayload(session_id: adt(strata.types.SessionId, [])).
derive $SrRequestPayload :: [eq, cmp].
note $SrRequestPayload :: doc("event sr-request 'Request with the session': A request arrives at the gateway carrying the session. payload fields: [session-id: session-id]; delivery: none; elapsed: False; domain: False").
type $SrLookupPayload :: SrLookupPayload().
derive $SrLookupPayload :: [eq, cmp].
note $SrLookupPayload :: doc("event sr-lookup 'Session lookup': The gateway asks the identity service about the session. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SrLookupAnswerPayload :: SrLookupAnswerPayload(valid: bool).
derive $SrLookupAnswerPayload :: [eq, cmp].
note $SrLookupAnswerPayload :: doc("event sr-lookup-answer 'Session lookup answer': The identity service answers. payload fields: [valid: bool]; delivery: at-most-once; elapsed: False; domain: False").
type $SrAcceptedPayload :: SrAcceptedPayload().
derive $SrAcceptedPayload :: [eq, cmp].
note $SrAcceptedPayload :: doc("event sr-accepted 'Request accepted': The gateway treated the session as valid. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SrRefusedPayload :: SrRefusedPayload().
derive $SrRefusedPayload :: [eq, cmp].
note $SrRefusedPayload :: doc("event sr-refused 'Request refused': The gateway refused the session. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $JobDuePayload :: JobDuePayload().
derive $JobDuePayload :: [eq, cmp].
note $JobDuePayload :: doc("event job-due 'Job due': A job reaches its due time. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $LeaseGrantedPayload :: LeaseGrantedPayload().
derive $LeaseGrantedPayload :: [eq, cmp].
note $LeaseGrantedPayload :: doc("event lease-granted 'Lease granted': A worker is given the job under a new token. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $LeaseExpiredPayload :: LeaseExpiredPayload().
derive $LeaseExpiredPayload :: [eq, cmp].
note $LeaseExpiredPayload :: doc("event lease-expired 'Lease expired': The lease ran out with no result. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: True; domain: False").
type $WorkReportedPayload :: WorkReportedPayload(token: u64).
derive $WorkReportedPayload :: [eq, cmp].
note $WorkReportedPayload :: doc("event work-reported 'Work reported': A worker reports a result with the token it holds. payload fields: [token: u64]; delivery: none; elapsed: False; domain: False").
type $JobCompletedPayload :: JobCompletedPayload().
derive $JobCompletedPayload :: [eq, cmp].
note $JobCompletedPayload :: doc("event job-completed 'Job completed': The result was recorded. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ResultRefusedPayload :: ResultRefusedPayload().
derive $ResultRefusedPayload :: [eq, cmp].
note $ResultRefusedPayload :: doc("event result-refused 'Result refused': The result was not recorded. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $EcPublishedPayload :: EcPublishedPayload().
derive $EcPublishedPayload :: [eq, cmp].
note $EcPublishedPayload :: doc("event ec-published 'Content published': A change to a published record commits. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $EcPurgePayload :: EcPurgePayload().
derive $EcPurgePayload :: [eq, cmp].
note $EcPurgePayload :: doc("event ec-purge 'Purge': The surrogate keys of the changed record are purged. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $EcRequestPayload :: EcRequestPayload().
derive $EcRequestPayload :: [eq, cmp].
note $EcRequestPayload :: doc("event ec-request 'Reader request': A reader asks the edge for the page. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $EcOriginFetchPayload :: EcOriginFetchPayload().
derive $EcOriginFetchPayload :: [eq, cmp].
note $EcOriginFetchPayload :: doc("event ec-origin-fetch 'Origin fetch': The edge asks the origin. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $EcOriginAnswerPayload :: EcOriginAnswerPayload(version: u64).
derive $EcOriginAnswerPayload :: [eq, cmp].
note $EcOriginAnswerPayload :: doc("event ec-origin-answer 'Origin answer': The origin answers with the current version. payload fields: [version: u64]; delivery: at-most-once; elapsed: False; domain: False").
type $EcServedPayload :: EcServedPayload().
derive $EcServedPayload :: [eq, cmp].
note $EcServedPayload :: doc("event ec-served 'Page served': The edge answers the reader. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PvRequestedPayload :: PvRequestedPayload().
derive $PvRequestedPayload :: [eq, cmp].
note $PvRequestedPayload :: doc("event pv-requested 'Tenant requested': A tenant is to be provisioned. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PvDatabaseCreatedPayload :: PvDatabaseCreatedPayload().
derive $PvDatabaseCreatedPayload :: [eq, cmp].
note $PvDatabaseCreatedPayload :: doc("event pv-database-created 'Database created': The tenant database exists. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $PvLayoutAppliedPayload :: PvLayoutAppliedPayload().
derive $PvLayoutAppliedPayload :: [eq, cmp].
note $PvLayoutAppliedPayload :: doc("event pv-layout-applied 'Layout applied': The storage layout is in place. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $PvTemplateInstalledPayload :: PvTemplateInstalledPayload().
derive $PvTemplateInstalledPayload :: [eq, cmp].
note $PvTemplateInstalledPayload :: doc("event pv-template-installed 'Template installed': The template was installed through kernel intents. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $PvActivatedPayload :: PvActivatedPayload().
derive $PvActivatedPayload :: [eq, cmp].
note $PvActivatedPayload :: doc("event pv-activated 'Tenant activated': The directory reports the tenant as active. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PvStepFailedPayload :: PvStepFailedPayload().
derive $PvStepFailedPayload :: [eq, cmp].
note $PvStepFailedPayload :: doc("event pv-step-failed 'Provisioning step failed': A step of provisioning failed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PvRolledBackPayload :: PvRolledBackPayload().
derive $PvRolledBackPayload :: [eq, cmp].
note $PvRolledBackPayload :: doc("event pv-rolled-back 'Provisioning rolled back': What was created has been removed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CpProposedPayload :: CpProposedPayload(risky: bool).
derive $CpProposedPayload :: [eq, cmp].
note $CpProposedPayload :: doc("event cp-proposed 'Change proposed': A change is submitted. payload fields: [risky: bool]; delivery: none; elapsed: False; domain: False").
type $CpProjectedPayload :: CpProjectedPayload().
derive $CpProjectedPayload :: [eq, cmp].
note $CpProjectedPayload :: doc("event cp-projected 'Change projected': The projection of the change has run. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $CpApprovedPayload :: CpApprovedPayload().
derive $CpApprovedPayload :: [eq, cmp].
note $CpApprovedPayload :: doc("event cp-approved 'Proposal approved': A permitted principal approved. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CpRejectedPayload :: CpRejectedPayload().
derive $CpRejectedPayload :: [eq, cmp].
note $CpRejectedPayload :: doc("event cp-rejected 'Proposal rejected': A permitted principal rejected. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CpApplyRequestedPayload :: CpApplyRequestedPayload().
derive $CpApplyRequestedPayload :: [eq, cmp].
note $CpApplyRequestedPayload :: doc("event cp-apply-requested 'Apply requested': Someone asks for the change to be applied. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CpAppliedPayload :: CpAppliedPayload().
derive $CpAppliedPayload :: [eq, cmp].
note $CpAppliedPayload :: doc("event cp-applied 'Change applied': The change was committed. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $CpRefusedPayload :: CpRefusedPayload().
derive $CpRefusedPayload :: [eq, cmp].
note $CpRefusedPayload :: doc("event cp-refused 'Apply refused': The change was not committed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RtIntentPayload :: RtIntentPayload(correlation: adt(strata.types.CorrelationId, [])).
derive $RtIntentPayload :: [eq, cmp].
note $RtIntentPayload :: doc("event rt-intent 'Intent received': The runtime receives an intent. payload fields: [correlation: correlation-id]; delivery: none; elapsed: False; domain: False").
type $RtDecidedPayload :: RtDecidedPayload().
derive $RtDecidedPayload :: [eq, cmp].
note $RtDecidedPayload :: doc("event rt-decided 'Transition decided': The kernel accepted the intent. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RtCommittedPayload :: RtCommittedPayload().
derive $RtCommittedPayload :: [eq, cmp].
note $RtCommittedPayload :: doc("event rt-committed 'Commit confirmed': The store confirmed the commit. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $ArcObDeliveredPayload :: ArcObDeliveredPayload(seq: u64).
derive $ArcObDeliveredPayload :: [eq, cmp].
note $ArcObDeliveredPayload :: doc("event arc-ob-delivered 'Notice delivered': The notice queue delivers an event notice to a subscriber. payload fields: [seq: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $ArcObAcknowledgedPayload :: ArcObAcknowledgedPayload().
derive $ArcObAcknowledgedPayload :: [eq, cmp].
note $ArcObAcknowledgedPayload :: doc("event arc-ob-acknowledged 'Notice acknowledged': The subscriber acknowledges the notice. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ArcObPublishNowPayload :: ArcObPublishNowPayload().
derive $ArcObPublishNowPayload :: [eq, cmp].
note $ArcObPublishNowPayload :: doc("event arc-ob-publish-now 'Publish now': The runtime that committed publishes the events it committed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ArcObSweepDuePayload :: ArcObSweepDuePayload().
derive $ArcObSweepDuePayload :: [eq, cmp].
note $ArcObSweepDuePayload :: doc("event arc-ob-sweep-due 'Outbox job due': The outbox job of a tenant comes due. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: True; domain: False").
type $ArcObPublishedPayload :: ArcObPublishedPayload().
derive $ArcObPublishedPayload :: [eq, cmp].
note $ArcObPublishedPayload :: doc("event arc-ob-published 'Events published': The unpublished events of the tenant were handed to subscribers. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $ArcRlDeployStartedPayload :: ArcRlDeployStartedPayload().
derive $ArcRlDeployStartedPayload :: [eq, cmp].
note $ArcRlDeployStartedPayload :: doc("event arc-rl-deploy-started 'Rolling deployment started': A newer version starts beside the older one. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $ArcRlCommitPayload :: ArcRlCommitPayload().
derive $ArcRlCommitPayload :: [eq, cmp].
note $ArcRlCommitPayload :: doc("event arc-rl-commit 'Commit requested': A running version makes a commit. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $ArcRlCommittedPayload :: ArcRlCommittedPayload().
derive $ArcRlCommittedPayload :: [eq, cmp].
note $ArcRlCommittedPayload :: doc("event arc-rl-committed 'Commit written': The commit was written in the format of the version that made it. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ArcRlDeployFinishedPayload :: ArcRlDeployFinishedPayload().
derive $ArcRlDeployFinishedPayload :: [eq, cmp].
note $ArcRlDeployFinishedPayload :: doc("event arc-rl-deploy-finished 'Rolling deployment finished': The older version has stopped. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PlPresentedPayload :: PlPresentedPayload().
derive $PlPresentedPayload :: [eq, cmp].
note $PlPresentedPayload :: doc("event pl-presented 'Preview link presented': A reader presents a preview link. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PlShownPayload :: PlShownPayload().
derive $PlShownPayload :: [eq, cmp].
note $PlShownPayload :: doc("event pl-shown 'Draft shown from a preview link': The draft was shown to the reader. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PlRefusedPayload :: PlRefusedPayload().
derive $PlRefusedPayload :: [eq, cmp].
note $PlRefusedPayload :: doc("event pl-refused 'Preview link refused': The link was not accepted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $IwReceivedPayload :: IwReceivedPayload(key: str).
derive $IwReceivedPayload :: [eq, cmp].
note $IwReceivedPayload :: doc("event iw-received 'Inbound delivery received': An inbound webhook delivery arrives with its event key. payload fields: [key: string]; delivery: at-least-once; elapsed: False; domain: False").
type $IwRunStartedPayload :: IwRunStartedPayload().
derive $IwRunStartedPayload :: [eq, cmp].
note $IwRunStartedPayload :: doc("event iw-run-started 'Workflow run started': A run was started from an inbound delivery. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $IwIgnoredPayload :: IwIgnoredPayload().
derive $IwIgnoredPayload :: [eq, cmp].
note $IwIgnoredPayload :: doc("event iw-ignored 'Repeated delivery ignored': A repeated delivery started nothing. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CvProposedPayload :: CvProposedPayload().
derive $CvProposedPayload :: [eq, cmp].
note $CvProposedPayload :: doc("event cv-proposed 'Change proposed': The assistant proposes a change for a preview. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CvPreviewedPayload :: CvPreviewedPayload().
derive $CvPreviewedPayload :: [eq, cmp].
note $CvPreviewedPayload :: doc("event cv-previewed 'Preview shown': The preview of a proposed change is shown. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CvConfirmedPayload :: CvConfirmedPayload().
derive $CvConfirmedPayload :: [eq, cmp].
note $CvConfirmedPayload :: doc("event cv-confirmed 'Preview confirmed': The person confirms the preview. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CvCancelPayload :: CvCancelPayload().
derive $CvCancelPayload :: [eq, cmp].
note $CvCancelPayload :: doc("event cv-cancel 'Preview cancelled': The person cancels or replaces the preview. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CvCancelledPayload :: CvCancelledPayload().
derive $CvCancelledPayload :: [eq, cmp].
note $CvCancelledPayload :: doc("event cv-cancelled 'Proposal cancelled': The proposed change is withdrawn. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CvApplyRequestedPayload :: CvApplyRequestedPayload().
derive $CvApplyRequestedPayload :: [eq, cmp].
note $CvApplyRequestedPayload :: doc("event cv-apply-requested 'Apply requested': The assistant asks for the change to be applied. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CvAppliedPayload :: CvAppliedPayload().
derive $CvAppliedPayload :: [eq, cmp].
note $CvAppliedPayload :: doc("event cv-applied 'Change applied': The change was committed. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $CvRefusedPayload :: CvRefusedPayload().
derive $CvRefusedPayload :: [eq, cmp].
note $CvRefusedPayload :: doc("event cv-refused 'Apply refused': The change was not applied. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CvPermissionWithdrawnPayload :: CvPermissionWithdrawnPayload().
derive $CvPermissionWithdrawnPayload :: [eq, cmp].
note $CvPermissionWithdrawnPayload :: doc("event cv-permission-withdrawn 'Permission withdrawn': The person loses a permission during a conversation. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CvOperationRunPayload :: CvOperationRunPayload().
derive $CvOperationRunPayload :: [eq, cmp].
note $CvOperationRunPayload :: doc("event cv-operation-run 'Operation run': The assistant runs an operation for the person. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CvOperationCommittedPayload :: CvOperationCommittedPayload().
derive $CvOperationCommittedPayload :: [eq, cmp].
note $CvOperationCommittedPayload :: doc("event cv-operation-committed 'Operation committed': The operation committed its change. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CvOperationRefusedPayload :: CvOperationRefusedPayload().
derive $CvOperationRefusedPayload :: [eq, cmp].
note $CvOperationRefusedPayload :: doc("event cv-operation-refused 'Operation refused': The operation was refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SamlResponsePayload :: SamlResponsePayload().
derive $SamlResponsePayload :: [eq, cmp].
note $SamlResponsePayload :: doc("event saml-response 'SAML response presented': A browser presents a SAML response with its assertion. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SamlSessionIssuedPayload :: SamlSessionIssuedPayload().
derive $SamlSessionIssuedPayload :: [eq, cmp].
note $SamlSessionIssuedPayload :: doc("event saml-session-issued 'Session issued from a SAML assertion': The assertion was accepted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SamlRefusedPayload :: SamlRefusedPayload().
derive $SamlRefusedPayload :: [eq, cmp].
note $SamlRefusedPayload :: doc("event saml-refused 'SAML response refused': The assertion was not accepted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PwAttemptPayload :: PwAttemptPayload(guess: str, limit_key: str).
derive $PwAttemptPayload :: [eq, cmp].
note $PwAttemptPayload :: doc("event pw-attempt 'Password attempt': A password is presented for an account. payload fields: [guess: string; limit-key: string]; delivery: none; elapsed: False; domain: False").
type $PwAcceptedPayload :: PwAcceptedPayload().
derive $PwAcceptedPayload :: [eq, cmp].
note $PwAcceptedPayload :: doc("event pw-accepted 'Password accepted': The password was accepted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PwRefusedPayload :: PwRefusedPayload().
derive $PwRefusedPayload :: [eq, cmp].
note $PwRefusedPayload :: doc("event pw-refused 'Password refused': The password attempt was refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SrUnavailablePayload :: SrUnavailablePayload().
derive $SrUnavailablePayload :: [eq, cmp].
note $SrUnavailablePayload :: doc("event sr-unavailable 'Refused for identity outage': A request that needs a session is refused because the identity service did not answer. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TcChangePayload :: TcChangePayload(hop: u64, correlation: adt(strata.types.CorrelationId, [])).
derive $TcChangePayload :: [eq, cmp].
note $TcChangePayload :: doc("event tc-change 'Chained change': A committed change that may start a chain of triggers. payload fields: [hop: u64; correlation: correlation-id]; delivery: at-least-once; elapsed: False; domain: False").
type $TcJobCreatedPayload :: TcJobCreatedPayload().
derive $TcJobCreatedPayload :: [eq, cmp].
note $TcJobCreatedPayload :: doc("event tc-job-created 'Job created by a chain': A trigger in a chain created a job. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TcCutPayload :: TcCutPayload().
derive $TcCutPayload :: [eq, cmp].
note $TcCutPayload :: doc("event tc-cut 'Chain cut': A chain reached its hop limit and creates no job. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ErEraseCommittedPayload :: ErEraseCommittedPayload(copy_ref: adt(strata.types.Reference, [])).
derive $ErEraseCommittedPayload :: [eq, cmp].
note $ErEraseCommittedPayload :: doc("event er-erase-committed 'Erasure committed': The erasure of a principal commits in the tenant database. payload fields: [copy-ref: reference]; delivery: none; elapsed: False; domain: False").
type $ErPurgeSentPayload :: ErPurgeSentPayload(copy_ref: adt(strata.types.Reference, [])).
derive $ErPurgeSentPayload :: [eq, cmp].
note $ErPurgeSentPayload :: doc("event er-purge-sent 'Purge of the erased copy': The purge of the erased copy is sent. payload fields: [copy-ref: reference]; delivery: none; elapsed: False; domain: False").
type $ErReadPayload :: ErReadPayload(copy_ref: adt(strata.types.Reference, [])).
derive $ErReadPayload :: [eq, cmp].
note $ErReadPayload :: doc("event er-read 'Reader request for the copy': A reader asks for the copy. payload fields: [copy-ref: reference]; delivery: none; elapsed: False; domain: False").
type $ErServedPayload :: ErServedPayload().
derive $ErServedPayload :: [eq, cmp].
note $ErServedPayload :: doc("event er-served 'Copy answered': The copy answers the reader. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SkShredPayload :: SkShredPayload(key_id: adt(strata.types.KeyId, [])).
derive $SkShredPayload :: [eq, cmp].
note $SkShredPayload :: doc("event sk-shred 'Subject key destruction requested': The key of one subject is to be destroyed. payload fields: [key-id: key-id]; delivery: none; elapsed: False; domain: False").
type $SkDestroyedPayload :: SkDestroyedPayload().
derive $SkDestroyedPayload :: [eq, cmp].
note $SkDestroyedPayload :: doc("event sk-destroyed 'Subject key destroyed': The key service reports the destruction. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SkReadPayload :: SkReadPayload(key_id: adt(strata.types.KeyId, [])).
derive $SkReadPayload :: [eq, cmp].
note $SkReadPayload :: doc("event sk-read 'Sealed field read': A read of a sealed personal field. payload fields: [key-id: key-id]; delivery: none; elapsed: False; domain: False").
type $SkPlainPayload :: SkPlainPayload().
derive $SkPlainPayload :: [eq, cmp].
note $SkPlainPayload :: doc("event sk-plain 'Plain value returned': The personal value is returned in plain form. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SkSealedPayload :: SkSealedPayload().
derive $SkSealedPayload :: [eq, cmp].
note $SkSealedPayload :: doc("event sk-sealed 'Sealed value returned': Only the sealed form is returned. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AuAppendPayload :: AuAppendPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $AuAppendPayload :: [eq, cmp].
note $AuAppendPayload :: doc("event au-append 'Audit entry appended': An entry is appended to the audit chain. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $AuAppendedPayload :: AuAppendedPayload().
derive $AuAppendedPayload :: [eq, cmp].
note $AuAppendedPayload :: doc("event au-appended 'Audit entry recorded': The entry is linked into the chain. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AuErasePayload :: AuErasePayload(tenant_id: adt(strata.types.TenantId, [])).
derive $AuErasePayload :: [eq, cmp].
note $AuErasePayload :: doc("event au-erase 'Erasure reaches the audit chain': The entries of an erased principal are to be sealed. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $AuSealedPayload :: AuSealedPayload().
derive $AuSealedPayload :: [eq, cmp].
note $AuSealedPayload :: doc("event au-sealed 'Audit entries sealed': The entries of the principal are sealed. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $AhAnomalyPayload :: AhAnomalyPayload(principal_id: adt(strata.types.PrincipalId, [])).
derive $AhAnomalyPayload :: [eq, cmp].
note $AhAnomalyPayload :: doc("event ah-anomaly 'Anomaly rule trips': A rule of the tenant (error spike, violated invariant or mass deletion) trips for an agent. payload fields: [principal-id: principal-id]; delivery: none; elapsed: False; domain: False").
type $AhHaltedPayload :: AhHaltedPayload().
derive $AhHaltedPayload :: [eq, cmp].
note $AhHaltedPayload :: doc("event ah-halted 'Agent halted': The agent is halted. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $AhOperationPayload :: AhOperationPayload(principal_id: adt(strata.types.PrincipalId, [])).
derive $AhOperationPayload :: [eq, cmp].
note $AhOperationPayload :: doc("event ah-operation 'Agent operation requested': The agent asks for an operation. payload fields: [principal-id: principal-id]; delivery: none; elapsed: False; domain: False").
type $AhAppliedPayload :: AhAppliedPayload().
derive $AhAppliedPayload :: [eq, cmp].
note $AhAppliedPayload :: doc("event ah-applied 'Agent operation applied': The operation was applied. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AhRefusedPayload :: AhRefusedPayload().
derive $AhRefusedPayload :: [eq, cmp].
note $AhRefusedPayload :: doc("event ah-refused 'Agent operation refused': The operation was refused because the agent is halted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AhResumePayload :: AhResumePayload(principal_id: adt(strata.types.PrincipalId, [])).
derive $AhResumePayload :: [eq, cmp].
note $AhResumePayload :: doc("event ah-resume 'Agent resumed': A principal other than the agent resumes it. payload fields: [principal-id: principal-id]; delivery: none; elapsed: False; domain: False").
type $SpProposedPayload :: SpProposedPayload(author: adt(strata.types.PrincipalId, []), proposal_id: adt(strata.types.ProposalId, [])).
derive $SpProposedPayload :: [eq, cmp].
note $SpProposedPayload :: doc("event sp-proposed 'Proposal opened': A proposal is opened by its author. payload fields: [author: principal-id; proposal-id: proposal-id]; delivery: none; elapsed: False; domain: False").
type $SpApprovePayload :: SpApprovePayload(by: adt(strata.types.PrincipalId, []), proposal_id: adt(strata.types.ProposalId, [])).
derive $SpApprovePayload :: [eq, cmp].
note $SpApprovePayload :: doc("event sp-approve 'Approval given': A principal approves a proposal. payload fields: [by: principal-id; proposal-id: proposal-id]; delivery: none; elapsed: False; domain: False").
type $SpClearedPayload :: SpClearedPayload().
derive $SpClearedPayload :: [eq, cmp].
note $SpClearedPayload :: doc("event sp-cleared 'Proposal cleared': The proposal is cleared for application. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SpRefusedPayload :: SpRefusedPayload().
derive $SpRefusedPayload :: [eq, cmp].
note $SpRefusedPayload :: doc("event sp-refused 'Approval refused': The approval does not count toward clearing the proposal. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TkRequestPayload :: TkRequestPayload(reader: str).
derive $TkRequestPayload :: [eq, cmp].
note $TkRequestPayload :: doc("event tk-request 'Page requested': A reader asks for a page that holds a token whose value depends on the reader. payload fields: [reader: string]; delivery: none; elapsed: False; domain: False").
type $TkRenderedPayload :: TkRenderedPayload().
derive $TkRenderedPayload :: [eq, cmp].
note $TkRenderedPayload :: doc("event tk-rendered 'Page rendered': The page is answered. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $EmDuePayload :: EmDuePayload(key: str, message_id: adt(strata.types.MessageId, [])).
derive $EmDuePayload :: [eq, cmp].
note $EmDuePayload :: doc("event em-due 'Mail job due': A mail job reaches the dispatcher, with its idempotency key. payload fields: [key: string; message-id: message-id]; delivery: none; elapsed: False; domain: False").
type $EmSubmitPayload :: EmSubmitPayload(key: str).
derive $EmSubmitPayload :: [eq, cmp].
note $EmSubmitPayload :: doc("event em-submit 'Message submitted': The dispatcher hands the message to the adapter with its idempotency key. payload fields: [key: string]; delivery: at-least-once; elapsed: False; domain: False").
type $EmAckPayload :: EmAckPayload().
derive $EmAckPayload :: [eq, cmp].
note $EmAckPayload :: doc("event em-ack 'Message accepted': The adapter acknowledges the message. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $EmTimeoutPayload :: EmTimeoutPayload(message_id: adt(strata.types.MessageId, [])).
derive $EmTimeoutPayload :: [eq, cmp].
note $EmTimeoutPayload :: doc("event em-timeout 'No acknowledgement': The dispatcher has waited for an acknowledgement and has none. payload fields: [message-id: message-id]; delivery: none; elapsed: True; domain: False").
type $EmRecordedPayload :: EmRecordedPayload().
derive $EmRecordedPayload :: [eq, cmp].
note $EmRecordedPayload :: doc("event em-recorded 'Message recorded as sent': The dispatcher records the message as sent. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CsGreenDeployedPayload :: CsGreenDeployedPayload(environment_id: adt(strata.types.EnvironmentId, [])).
derive $CsGreenDeployedPayload :: [eq, cmp].
note $CsGreenDeployedPayload :: doc("event cs-green-deployed 'Green deployed': The release controller deploys the new colour beside the live one. payload fields: [environment-id: environment-id]; delivery: none; elapsed: False; domain: False").
type $CsGreenVerifiedPayload :: CsGreenVerifiedPayload(environment_id: adt(strata.types.EnvironmentId, [])).
derive $CsGreenVerifiedPayload :: [eq, cmp].
note $CsGreenVerifiedPayload :: doc("event cs-green-verified 'Green verified': The release record names the new colour as verified against production dependencies. payload fields: [environment-id: environment-id]; delivery: none; elapsed: False; domain: False").
type $CsSwitchRequestedPayload :: CsSwitchRequestedPayload(environment_id: adt(strata.types.EnvironmentId, [])).
derive $CsSwitchRequestedPayload :: [eq, cmp].
note $CsSwitchRequestedPayload :: doc("event cs-switch-requested 'Switch requested': The release controller asks the traffic switch to make green live. payload fields: [environment-id: environment-id]; delivery: none; elapsed: False; domain: False").
type $CsSwitchRefusedPayload :: CsSwitchRefusedPayload().
derive $CsSwitchRefusedPayload :: [eq, cmp].
note $CsSwitchRefusedPayload :: doc("event cs-switch-refused 'Switch refused': The traffic switch refuses a switch to a colour that is not verified. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CsTrafficGreenPayload :: CsTrafficGreenPayload().
derive $CsTrafficGreenPayload :: [eq, cmp].
note $CsTrafficGreenPayload :: doc("event cs-traffic-green 'Public traffic to green': The traffic switch sends public requests to green. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $CsTrafficBluePayload :: CsTrafficBluePayload().
derive $CsTrafficBluePayload :: [eq, cmp].
note $CsTrafficBluePayload :: doc("event cs-traffic-blue 'Public traffic to blue': The traffic switch sends public requests back to blue. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $CsRollbackRequestedPayload :: CsRollbackRequestedPayload(environment_id: adt(strata.types.EnvironmentId, [])).
derive $CsRollbackRequestedPayload :: [eq, cmp].
note $CsRollbackRequestedPayload :: doc("event cs-rollback-requested 'Switch back requested': The release controller asks the traffic switch to return to blue. payload fields: [environment-id: environment-id]; delivery: none; elapsed: False; domain: False").
type $CsRequestPayload :: CsRequestPayload(environment_id: adt(strata.types.EnvironmentId, [])).
derive $CsRequestPayload :: [eq, cmp].
note $CsRequestPayload :: doc("event cs-request 'Public request': A public request reaches the traffic switch. payload fields: [environment-id: environment-id]; delivery: none; elapsed: False; domain: False").
type $CsServedBluePayload :: CsServedBluePayload().
derive $CsServedBluePayload :: [eq, cmp].
note $CsServedBluePayload :: doc("event cs-served-blue 'Request served by blue': A public request is answered by the blue colour. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CsServedGreenPayload :: CsServedGreenPayload().
derive $CsServedGreenPayload :: [eq, cmp].
note $CsServedGreenPayload :: doc("event cs-served-green 'Request served by green': A public request is answered by the green colour. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RpStageGatedPayload :: RpStageGatedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RpStageGatedPayload :: [eq, cmp].
note $RpStageGatedPayload :: doc("event rp-stage-gated 'Gated in stage': A release records a passing result for every gate of the stage environment. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RpApprovedPayload :: RpApprovedPayload(by: adt(strata.types.PrincipalId, []), release_id: adt(strata.types.ReleaseId, [])).
derive $RpApprovedPayload :: [eq, cmp].
note $RpApprovedPayload :: doc("event rp-approved 'Approval given': A principal approves a production release. payload fields: [by: principal-id; release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RpPromoteRequestedPayload :: RpPromoteRequestedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RpPromoteRequestedPayload :: [eq, cmp].
note $RpPromoteRequestedPayload :: doc("event rp-promote-requested 'Promotion requested': The release controller asks to promote a release to production. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RpProductionReceivedPayload :: RpProductionReceivedPayload().
derive $RpProductionReceivedPayload :: [eq, cmp].
note $RpProductionReceivedPayload :: doc("event rp-production-received 'Production received release': The production environment takes the release. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RpPromotionRefusedPayload :: RpPromotionRefusedPayload().
derive $RpPromotionRefusedPayload :: [eq, cmp].
note $RpPromotionRefusedPayload :: doc("event rp-promotion-refused 'Promotion refused': The release controller refuses a promotion. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MgStartedPayload :: MgStartedPayload(run_id: adt(strata.types.RunId, [])).
derive $MgStartedPayload :: [eq, cmp].
note $MgStartedPayload :: doc("event mg-started 'Migration run started': A migration run begins for one tenant. payload fields: [run-id: run-id]; delivery: none; elapsed: False; domain: False").
type $MgBatchRunPayload :: MgBatchRunPayload(run_id: adt(strata.types.RunId, [])).
derive $MgBatchRunPayload :: [eq, cmp].
note $MgBatchRunPayload :: doc("event mg-batch-run 'Batch run': A worker commits one batch of a migration run with its cursor. payload fields: [run-id: run-id]; delivery: none; elapsed: False; domain: False").
type $MgDonePayload :: MgDonePayload().
derive $MgDonePayload :: [eq, cmp].
note $MgDonePayload :: doc("event mg-done 'Migration run complete': Every record of the run has been converted. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $MgInterruptedPayload :: MgInterruptedPayload(run_id: adt(strata.types.RunId, [])).
derive $MgInterruptedPayload :: [eq, cmp].
note $MgInterruptedPayload :: doc("event mg-interrupted 'Migration run stopped': A worker stops during a migration run. payload fields: [run-id: run-id]; delivery: none; elapsed: False; domain: False").
type $MgResumedPayload :: MgResumedPayload(run_id: adt(strata.types.RunId, [])).
derive $MgResumedPayload :: [eq, cmp].
note $MgResumedPayload :: doc("event mg-resumed 'Migration run resumed': A worker takes up a stopped migration run. payload fields: [run-id: run-id]; delivery: none; elapsed: False; domain: False").
type $TmMoveRequestedPayload :: TmMoveRequestedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmMoveRequestedPayload :: [eq, cmp].
note $TmMoveRequestedPayload :: doc("event tm-move-requested 'Move requested': A move of a tenant to another placement is requested. payload fields: [move-id: move-id]; delivery: none; elapsed: False; domain: False").
type $TmWriteRequestedPayload :: TmWriteRequestedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmWriteRequestedPayload :: [eq, cmp].
note $TmWriteRequestedPayload :: doc("event tm-write-requested 'Write requested': A write to the moving tenant is requested. payload fields: [move-id: move-id]; delivery: none; elapsed: False; domain: False").
type $TmWriteAcceptedPayload :: TmWriteAcceptedPayload().
derive $TmWriteAcceptedPayload :: [eq, cmp].
note $TmWriteAcceptedPayload :: doc("event tm-write-accepted 'Write accepted': A write to the moving tenant is committed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TmWriteRefusedPayload :: TmWriteRefusedPayload().
derive $TmWriteRefusedPayload :: [eq, cmp].
note $TmWriteRefusedPayload :: doc("event tm-write-refused 'Write refused': A write to the moving tenant is refused during its read-only window. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TmFreezeRequestedPayload :: TmFreezeRequestedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmFreezeRequestedPayload :: [eq, cmp].
note $TmFreezeRequestedPayload :: doc("event tm-freeze-requested 'Freeze requested': The read-only window of the move begins. payload fields: [move-id: move-id]; delivery: none; elapsed: False; domain: False").
type $TmHashCheckedPayload :: TmHashCheckedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmHashCheckedPayload :: [eq, cmp].
note $TmHashCheckedPayload :: doc("event tm-hash-checked 'Hash checked': The target state hash is compared with the source state hash. The comparison is computed from the state of each side. payload fields: [move-id: move-id]; delivery: none; elapsed: False; domain: False").
type $TmSwitchRequestedPayload :: TmSwitchRequestedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmSwitchRequestedPayload :: [eq, cmp].
note $TmSwitchRequestedPayload :: doc("event tm-switch-requested 'Switch requested': The directory is asked to switch the tenant to its target placement. payload fields: [move-id: move-id]; delivery: none; elapsed: False; domain: False").
type $TmDirectorySwitchedPayload :: TmDirectorySwitchedPayload().
derive $TmDirectorySwitchedPayload :: [eq, cmp].
note $TmDirectorySwitchedPayload :: doc("event tm-directory-switched 'Directory switched': The directory names the target placement for the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $TmCopyFailedPayload :: TmCopyFailedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmCopyFailedPayload :: [eq, cmp].
note $TmCopyFailedPayload :: doc("event tm-copy-failed 'Copy failed': The copy of the tenant database to the target stops. payload fields: [move-id: move-id]; delivery: none; elapsed: False; domain: False").
type $TmMoveFailedPayload :: TmMoveFailedPayload().
derive $TmMoveFailedPayload :: [eq, cmp].
note $TmMoveFailedPayload :: doc("event tm-move-failed 'Move failed': The move ends and the tenant stays on its source placement. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PlIssuePayload :: PlIssuePayload().
derive $PlIssuePayload :: [eq, cmp].
note $PlIssuePayload :: doc("event pl-issue 'Preview link issued': A preview link is issued for a draft; its expiry starts. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RtPublishedPayload :: RtPublishedPayload().
derive $RtPublishedPayload :: [eq, cmp].
note $RtPublishedPayload :: doc("event rt-published 'Event published': The domain event was handed to subscribers. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $TmReconcileRequestedPayload :: TmReconcileRequestedPayload(move_id: adt(strata.types.MoveId, [])).
derive $TmReconcileRequestedPayload :: [eq, cmp].
note $TmReconcileRequestedPayload :: doc("event tm-reconcile-requested 'Final synchronisation requested': The writes the source accepted while the copy ran are applied to the target, with the source frozen. payload fields: [move-id: move-id]; delivery: none; elapsed: False; domain: False").
type $SrcAttemptPayload :: SrcAttemptPayload(source: str, account: str, guess: str).
derive $SrcAttemptPayload :: [eq, cmp].
note $SrcAttemptPayload :: doc("event src-attempt 'Password attempt from a source': A password is presented for an account, from a source. payload fields: [source: string; account: string; guess: string]; delivery: none; elapsed: False; domain: False").
type $SrcAcceptedPayload :: SrcAcceptedPayload().
derive $SrcAcceptedPayload :: [eq, cmp].
note $SrcAcceptedPayload :: doc("event src-accepted 'Attempt from a source accepted': The password was evaluated and accepted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SrcRefusedPayload :: SrcRefusedPayload().
derive $SrcRefusedPayload :: [eq, cmp].
note $SrcRefusedPayload :: doc("event src-refused 'Attempt from a source refused': The attempt was refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $UiSessionReadPayload :: UiSessionReadPayload(authenticated: u8, person: u32).
derive $UiSessionReadPayload :: [eq, cmp].
note $UiSessionReadPayload :: doc("event ui-session-read 'Session read': The session read answers, from the page or from a request, with whether the visit is signed in and the person it is signed in as (0 for none). payload fields: [authenticated: u8; person: u32]; delivery: none; elapsed: False; domain: False").
type $UiSignedInPayload :: UiSignedInPayload().
derive $UiSignedInPayload :: [eq, cmp].
note $UiSignedInPayload :: doc("event ui-signed-in 'Sign-in accepted': The sign-in reply carries a session. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $UiSignedOutPayload :: UiSignedOutPayload().
derive $UiSignedOutPayload :: [eq, cmp].
note $UiSignedOutPayload :: doc("event ui-signed-out 'Sign-out answered': The sign-out reply says the session ended. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $UiSessionEndedPayload :: UiSessionEndedPayload().
derive $UiSessionEndedPayload :: [eq, cmp].
note $UiSessionEndedPayload :: doc("event ui-session-ended 'Session ended': A session frame says the session expired or was revoked. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $UiSessionRequestedPayload :: UiSessionRequestedPayload().
derive $UiSessionRequestedPayload :: [eq, cmp].
note $UiSessionRequestedPayload :: doc("event ui-session-requested 'Session read requested': The web application asks the gateway for the session again. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $UiNoticeReceivedPayload :: UiNoticeReceivedPayload(kind: str, object: str).
derive $UiNoticeReceivedPayload :: [eq, cmp].
note $UiNoticeReceivedPayload :: doc("event ui-notice-received 'Notice received': A notice frame arrives on the live connection. kind is upsert or remove (a record of the object type object changed), schema or membership (object is empty). payload fields: [kind: string; object: string]; delivery: none; elapsed: False; domain: False").
type $UiLiveStartPayload :: UiLiveStartPayload().
derive $UiLiveStartPayload :: [eq, cmp].
note $UiLiveStartPayload :: doc("event ui-live-start 'Live connection started': The page starts and opens the socket. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $UiLiveWelcomePayload :: UiLiveWelcomePayload(head: u64, heartbeat_ms: u32).
derive $UiLiveWelcomePayload :: [eq, cmp].
note $UiLiveWelcomePayload :: doc("event ui-live-welcome 'Welcome frame': The server accepts the socket and says where its event log stands and how often it wants a ping (heartbeat-ms). payload fields: [head: u64; heartbeat-ms: u32]; delivery: none; elapsed: False; domain: False").
type $UiLiveFramePayload :: UiLiveFramePayload(n: u64, seq: u64).
derive $UiLiveFramePayload :: [eq, cmp].
note $UiLiveFramePayload :: doc("event ui-live-frame 'Event frame': The server sends one event frame: its number on this connection and its sequence in the log. payload fields: [n: u64; seq: u64]; delivery: none; elapsed: False; domain: False").
type $UiLivePongPayload :: UiLivePongPayload(head: u64).
derive $UiLivePongPayload :: [eq, cmp].
note $UiLivePongPayload :: doc("event ui-live-pong 'Pong frame': The server answers a ping with the head of its event log. payload fields: [head: u64]; delivery: none; elapsed: False; domain: False").
type $UiLiveHeartbeatDuePayload :: UiLiveHeartbeatDuePayload().
derive $UiLiveHeartbeatDuePayload :: [eq, cmp].
note $UiLiveHeartbeatDuePayload :: doc("event ui-live-heartbeat-due 'Heartbeat due': The heartbeat interval passed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: True; domain: False").
type $UiLiveClosedPayload :: UiLiveClosedPayload().
derive $UiLiveClosedPayload :: [eq, cmp].
note $UiLiveClosedPayload :: doc("event ui-live-closed 'Socket closed': The socket closed or failed to open. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $UiLiveReconnectDuePayload :: UiLiveReconnectDuePayload().
derive $UiLiveReconnectDuePayload :: [eq, cmp].
note $UiLiveReconnectDuePayload :: doc("event ui-live-reconnect-due 'Reconnect due': The back-off interval passed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: True; domain: False").
type $UiLiveResetPayload :: UiLiveResetPayload().
derive $UiLiveResetPayload :: [eq, cmp].
note $UiLiveResetPayload :: doc("event ui-live-reset 'Connection identity changed': A sign-in or sign-out ends the identity the socket was opened with. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $UiLiveSubscribePayload :: UiLiveSubscribePayload(after: u64).
derive $UiLiveSubscribePayload :: [eq, cmp].
note $UiLiveSubscribePayload :: doc("event ui-live-subscribe 'Subscribe sent': The client subscribes to the site, after the last sequence it saw (0 on the first connection). payload fields: [after: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $UiLiveAckPayload :: UiLiveAckPayload(n: u64).
derive $UiLiveAckPayload :: [eq, cmp].
note $UiLiveAckPayload :: doc("event ui-live-ack 'Frame acknowledged': The client acknowledges an event frame by its number. payload fields: [n: u64]; delivery: at-most-once; elapsed: False; domain: False").
type $UiLivePingPayload :: UiLivePingPayload().
derive $UiLivePingPayload :: [eq, cmp].
note $UiLivePingPayload :: doc("event ui-live-ping 'Ping sent': The client pings the server. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $UiLiveCloseRequestedPayload :: UiLiveCloseRequestedPayload().
derive $UiLiveCloseRequestedPayload :: [eq, cmp].
note $UiLiveCloseRequestedPayload :: doc("event ui-live-close-requested 'Close requested': The client asks the socket to close. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $UiFormSubmittedPayload :: UiFormSubmittedPayload(complete: u8).
derive $UiFormSubmittedPayload :: [eq, cmp].
note $UiFormSubmittedPayload :: doc("event ui-form-submitted 'Form submitted': A person submits a form; complete says whether every required field holds a value. payload fields: [complete: u8]; delivery: none; elapsed: False; domain: False").
type $UiFormAcceptedPayload :: UiFormAcceptedPayload().
derive $UiFormAcceptedPayload :: [eq, cmp].
note $UiFormAcceptedPayload :: doc("event ui-form-accepted 'Submission accepted': The reply to the submitted request says it was accepted. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $UiFormRefusedPayload :: UiFormRefusedPayload().
derive $UiFormRefusedPayload :: [eq, cmp].
note $UiFormRefusedPayload :: doc("event ui-form-refused 'Submission refused': The reply to the submitted request is a refusal or the site could not be reached. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $UiRequestSentPayload :: UiRequestSentPayload().
derive $UiRequestSentPayload :: [eq, cmp].
note $UiRequestSentPayload :: doc("event ui-request-sent 'Request sent': The client sends the request of a form to the gateway. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $EvPrincipalErasedPayload :: EvPrincipalErasedPayload(principal_id: adt(strata.types.PrincipalId, [])).
derive $EvPrincipalErasedPayload :: [eq, cmp].
note $EvPrincipalErasedPayload :: doc("event ev-principal-erased 'Principal erased': An erasure request for a principal has been carried out (PRV-353); the principal record and what is keyed by it end here. The removal of the tenant ends it too, at the latest. payload fields: [principal-id: principal-id]; delivery: none; elapsed: False; domain: False").
type $EvCredentialEndedPayload :: EvCredentialEndedPayload(credential_id: adt(strata.types.CredentialId, [])).
derive $EvCredentialEndedPayload :: [eq, cmp].
note $EvCredentialEndedPayload :: doc("event ev-credential-ended 'Credential ended': A credential was replaced by a new one or its principal was erased (PRV-353). payload fields: [credential-id: credential-id]; delivery: none; elapsed: False; domain: False").
type $EvIdentityLinkEndedPayload :: EvIdentityLinkEndedPayload(link_id: adt(strata.types.LinkId, [])).
derive $EvIdentityLinkEndedPayload :: [eq, cmp].
note $EvIdentityLinkEndedPayload :: doc("event ev-identity-link-ended 'Identity link ended': An identity link was unlinked or its principal was erased (PRV-353). payload fields: [link-id: link-id]; delivery: none; elapsed: False; domain: False").
type $EvSessionRetentionElapsedPayload :: EvSessionRetentionElapsedPayload(session_id: adt(strata.types.SessionId, [])).
derive $EvSessionRetentionElapsedPayload :: [eq, cmp].
note $EvSessionRetentionElapsedPayload :: doc("event ev-session-retention-elapsed 'Session retention elapsed': A day has passed since a session ended, so a revocation could be explained until now (PRV-364). payload fields: [session-id: session-id]; delivery: none; elapsed: False; domain: False").
type $EvChallengeClosedPayload :: EvChallengeClosedPayload(challenge_id: adt(strata.types.ChallengeId, [])).
derive $EvChallengeClosedPayload :: [eq, cmp].
note $EvChallengeClosedPayload :: doc("event ev-challenge-closed 'Challenge closed': A challenge expired or was consumed, whichever came first (PRV-365). payload fields: [challenge-id: challenge-id]; delivery: none; elapsed: False; domain: False").
type $EvContentRemovedPayload :: EvContentRemovedPayload(object: adt(strata.types.ObjectTypeId, []), record_id: adt(strata.types.RecordId, [])).
derive $EvContentRemovedPayload :: [eq, cmp].
note $EvContentRemovedPayload :: doc("event ev-content-removed 'Content removed': The tenant deleted a content record or its retention rule ended it (PRV-356); every version goes with it (CMS-006). payload fields: [object: object-type-id; record-id: record-id]; delivery: none; elapsed: False; domain: False").
type $EvRestoreWindowClosedPayload :: EvRestoreWindowClosedPayload(upto_seq: u64).
derive $EvRestoreWindowClosedPayload :: [eq, cmp].
note $EvRestoreWindowClosedPayload :: doc("event ev-restore-window-closed 'Restore window closed': A snapshot closed the restore window the tenant chose (D-522); the log before it is truncated. payload fields: [upto-seq: u64]; delivery: none; elapsed: False; domain: False").
type $EvProposalRetentionElapsedPayload :: EvProposalRetentionElapsedPayload(proposal_id: adt(strata.types.ProposalId, [])).
derive $EvProposalRetentionElapsedPayload :: [eq, cmp].
note $EvProposalRetentionElapsedPayload :: doc("event ev-proposal-retention-elapsed 'Proposal retention elapsed': A year has passed since a proposal was closed. payload fields: [proposal-id: proposal-id]; delivery: none; elapsed: False; domain: False").
type $EvConversationDeletedPayload :: EvConversationDeletedPayload(turn_id: adt(strata.types.TurnId, [])).
derive $EvConversationDeletedPayload :: [eq, cmp].
note $EvConversationDeletedPayload :: doc("event ev-conversation-deleted 'Conversation deleted': A conversation was deleted (CNV-229); its turns go with it. payload fields: [turn-id: turn-id]; delivery: none; elapsed: False; domain: False").
type $EvConsentRetentionElapsedPayload :: EvConsentRetentionElapsedPayload(consent_id: adt(strata.types.ConsentId, [])).
derive $EvConsentRetentionElapsedPayload :: [eq, cmp].
note $EvConsentRetentionElapsedPayload :: doc("event ev-consent-retention-elapsed 'Consent retention elapsed': A year has passed since a consent was withdrawn (PRV-375). payload fields: [consent-id: consent-id]; delivery: none; elapsed: False; domain: False").
type $EvJobAttemptRetentionElapsedPayload :: EvJobAttemptRetentionElapsedPayload(job_id: adt(strata.types.JobId, [])).
derive $EvJobAttemptRetentionElapsedPayload :: [eq, cmp].
note $EvJobAttemptRetentionElapsedPayload :: doc("event ev-job-attempt-retention-elapsed 'Job attempt retention elapsed': Thirty days have passed since the outcome of a job (SCH-014). payload fields: [job-id: job-id]; delivery: none; elapsed: False; domain: False").
type $EvEffectRetentionElapsedPayload :: EvEffectRetentionElapsedPayload(idempotency_key: str).
derive $EvEffectRetentionElapsedPayload :: [eq, cmp].
note $EvEffectRetentionElapsedPayload :: doc("event ev-effect-retention-elapsed 'Effect retention elapsed': Ninety days have passed since the outcome of an effect, and the retry window of its job has closed (PRV-366). payload fields: [idempotency-key: string]; delivery: none; elapsed: False; domain: False").
type $EvFileBytesUnreferencedPayload :: EvFileBytesUnreferencedPayload(content_hash: adt(strata.types.Hash, [])).
derive $EvFileBytesUnreferencedPayload :: [eq, cmp].
note $EvFileBytesUnreferencedPayload :: doc("event ev-file-bytes-unreferenced 'File bytes unreferenced': No record refers to a file any more, or the uploader of private bytes was erased (PRV-353). payload fields: [content-hash: hash]; delivery: none; elapsed: False; domain: False").
type $EvMailRetentionElapsedPayload :: EvMailRetentionElapsedPayload(message_id: adt(strata.types.MessageId, [])).
derive $EvMailRetentionElapsedPayload :: [eq, cmp].
note $EvMailRetentionElapsedPayload :: doc("event ev-mail-retention-elapsed 'Mail retention elapsed': Thirty days have passed since a message reached its final state (EML-011). payload fields: [message-id: message-id]; delivery: none; elapsed: False; domain: False").
type $EvSuppressionRemovedPayload :: EvSuppressionRemovedPayload(address_hash: adt(strata.types.Hash, [])).
derive $EvSuppressionRemovedPayload :: [eq, cmp].
note $EvSuppressionRemovedPayload :: doc("event ev-suppression-removed 'Suppression removed': The tenant removed an entry of its suppression list. payload fields: [address-hash: hash]; delivery: none; elapsed: False; domain: False").
type $EvInboxItemEndedPayload :: EvInboxItemEndedPayload(item_id: adt(strata.types.Identifier, [])).
derive $EvInboxItemEndedPayload :: [eq, cmp].
note $EvInboxItemEndedPayload :: doc("event ev-inbox-item-ended 'Inbox item ended': The recipient removed an inbox item, or the record it names was erased (NTF-151). payload fields: [item-id: identifier]; delivery: none; elapsed: False; domain: False").
type $EvWebhookRemovedPayload :: EvWebhookRemovedPayload(subscription_id: adt(strata.types.Identifier, [])).
derive $EvWebhookRemovedPayload :: [eq, cmp].
note $EvWebhookRemovedPayload :: doc("event ev-webhook-removed 'Webhook subscription removed': The owner removed a webhook subscription (SEC-003, WFL-010). payload fields: [subscription-id: identifier]; delivery: none; elapsed: False; domain: False").
type $EvConnectorSecretRemovedPayload :: EvConnectorSecretRemovedPayload(secret_id: adt(strata.types.Identifier, [])).
derive $EvConnectorSecretRemovedPayload :: [eq, cmp].
note $EvConnectorSecretRemovedPayload :: doc("event ev-connector-secret-removed 'Connector secret removed': The owner removed a connector secret (SEC-003). payload fields: [secret-id: identifier]; delivery: none; elapsed: False; domain: False").
type $EvDeliveryKeyRemovedPayload :: EvDeliveryKeyRemovedPayload(key_id: adt(strata.types.Identifier, [])).
derive $EvDeliveryKeyRemovedPayload :: [eq, cmp].
note $EvDeliveryKeyRemovedPayload :: doc("event ev-delivery-key-removed 'Delivery key removed': The owner removed a delivery key (CMS-166, CMS-167). payload fields: [key-id: identifier]; delivery: none; elapsed: False; domain: False").
type $JrPollPayload :: JrPollPayload().
derive $JrPollPayload :: [eq, cmp].
note $JrPollPayload :: doc("event jr-poll 'Job poll': A worker polls for due jobs, or a failed job comes due again. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JrAttemptFailedPayload :: JrAttemptFailedPayload(error: str).
derive $JrAttemptFailedPayload :: [eq, cmp].
note $JrAttemptFailedPayload :: doc("event jr-attempt-failed 'Attempt failed': The worker reports that the attempt failed, with its error. payload fields: [error: string]; delivery: at-least-once; elapsed: False; domain: False").
type $JrAttemptSucceededPayload :: JrAttemptSucceededPayload().
derive $JrAttemptSucceededPayload :: [eq, cmp].
note $JrAttemptSucceededPayload :: doc("event jr-attempt-succeeded 'Attempt succeeded': The worker reports that the attempt succeeded. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JrCancelPayload :: JrCancelPayload().
derive $JrCancelPayload :: [eq, cmp].
note $JrCancelPayload :: doc("event jr-cancel 'Job cancelled': The tenant cancels the job. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JrOfferedPayload :: JrOfferedPayload().
derive $JrOfferedPayload :: [eq, cmp].
note $JrOfferedPayload :: doc("event jr-offered 'Job offered': The job was offered to a worker. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $JrJobFailedPayload :: JrJobFailedPayload().
derive $JrJobFailedPayload :: [eq, cmp].
note $JrJobFailedPayload :: doc("event jr-job-failed 'Job failed': The job exhausted its attempts and is recorded as failed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ScJobCompletedPayload :: ScJobCompletedPayload().
derive $ScJobCompletedPayload :: [eq, cmp].
note $ScJobCompletedPayload :: doc("event sc-job-completed 'Job of the schedule completed': The job that the schedule created last completed. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $ScPausePayload :: ScPausePayload().
derive $ScPausePayload :: [eq, cmp].
note $ScPausePayload :: doc("event sc-pause 'Schedule paused': The tenant pauses the schedule. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $ScResumePayload :: ScResumePayload().
derive $ScResumePayload :: [eq, cmp].
note $ScResumePayload :: doc("event sc-resume 'Schedule resumed': The tenant resumes the schedule. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $ScJobCreatedPayload :: ScJobCreatedPayload().
derive $ScJobCreatedPayload :: [eq, cmp].
note $ScJobCreatedPayload :: doc("event sc-job-created 'Job created by the schedule': The schedule created a job. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ScCreateNextPayload :: ScCreateNextPayload().
derive $ScCreateNextPayload :: [eq, cmp].
note $ScCreateNextPayload :: doc("event sc-create-next 'Next job to create': A separate step that creates the next job after the completion committed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TgCommitPayload :: TgCommitPayload().
derive $TgCommitPayload :: [eq, cmp].
note $TgCommitPayload :: doc("event tg-commit 'Event committed': The transaction that records a domain event commits. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $TgAbortPayload :: TgAbortPayload().
derive $TgAbortPayload :: [eq, cmp].
note $TgAbortPayload :: doc("event tg-abort 'Event rolled back': The transaction that would record a domain event rolls back. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $TgJobsCreatedPayload :: TgJobsCreatedPayload().
derive $TgJobsCreatedPayload :: [eq, cmp].
note $TgJobsCreatedPayload :: doc("event tg-jobs-created 'Trigger jobs created': The jobs of the triggers subscribed to a committed event were created. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TgCreateJobsPayload :: TgCreateJobsPayload().
derive $TgCreateJobsPayload :: [eq, cmp].
note $TgCreateJobsPayload :: doc("event tg-create-jobs 'Trigger jobs to create': A separate step that creates the trigger jobs after the commit. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LrJobDuePayload :: LrJobDuePayload().
derive $LrJobDuePayload :: [eq, cmp].
note $LrJobDuePayload :: doc("event lr-job-due 'Due job seen': The worker sees a due job and tries to lease it. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $LrUnreachablePayload :: LrUnreachablePayload().
derive $LrUnreachablePayload :: [eq, cmp].
note $LrUnreachablePayload :: doc("event lr-unreachable 'Tenant database unreachable': The worker can no longer reach the tenant database of the job. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $LrReachablePayload :: LrReachablePayload().
derive $LrReachablePayload :: [eq, cmp].
note $LrReachablePayload :: doc("event lr-reachable 'Tenant database reachable': The worker reaches the tenant database of the job again. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $LrLeaseGrantedPayload :: LrLeaseGrantedPayload().
derive $LrLeaseGrantedPayload :: [eq, cmp].
note $LrLeaseGrantedPayload :: doc("event lr-lease-granted 'Lease taken': The worker took a lease on the job. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LrLeaseSkippedPayload :: LrLeaseSkippedPayload().
derive $LrLeaseSkippedPayload :: [eq, cmp].
note $LrLeaseSkippedPayload :: doc("event lr-lease-skipped 'Lease not taken': The worker left the job for another worker. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AdBurstPayload :: AdBurstPayload(jobs: u64).
derive $AdBurstPayload :: [eq, cmp].
note $AdBurstPayload :: doc("event ad-burst 'Burst of due jobs': A number of jobs of the tenant become due at once. payload fields: [jobs: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $AdTickPayload :: AdTickPayload().
derive $AdTickPayload :: [eq, cmp].
note $AdTickPayload :: doc("event ad-tick 'Release tick': The next release of the backlog. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $AdOtherDuePayload :: AdOtherDuePayload().
derive $AdOtherDuePayload :: [eq, cmp].
note $AdOtherDuePayload :: doc("event ad-other-due 'Job of another tenant due': A job of another tenant becomes due. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $AdOtherStartedPayload :: AdOtherStartedPayload().
derive $AdOtherStartedPayload :: [eq, cmp].
note $AdOtherStartedPayload :: doc("event ad-other-started 'Job of another tenant started': The job of the other tenant was released to a worker. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WkScanPayload :: WkScanPayload(awake: bool).
derive $WkScanPayload :: [eq, cmp].
note $WkScanPayload :: doc("event wk-scan 'Tenant scanned': The worker looks one tenant up in the wake index; awake says whether the index holds an entry for it that is due. payload fields: [awake: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $WkQueryPayload :: WkQueryPayload().
derive $WkQueryPayload :: [eq, cmp].
note $WkQueryPayload :: doc("event wk-query 'Tenant database queried': The worker queried the tenant database of a tenant for its due jobs. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $BkProcessPayload :: BkProcessPayload(ok: bool).
derive $BkProcessPayload :: [eq, cmp].
note $BkProcessPayload :: doc("event bk-process 'Record processed': The job changed one record, with the result of the change. payload fields: [ok: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $BkInterruptPayload :: BkInterruptPayload().
derive $BkInterruptPayload :: [eq, cmp].
note $BkInterruptPayload :: doc("event bk-interrupt 'Bulk job stopped': The worker running the bulk job stops. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $BkResumePayload :: BkResumePayload().
derive $BkResumePayload :: [eq, cmp].
note $BkResumePayload :: doc("event bk-resume 'Bulk job resumed': A worker takes the bulk job again. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $BkOutcomeRecordedPayload :: BkOutcomeRecordedPayload().
derive $BkOutcomeRecordedPayload :: [eq, cmp].
note $BkOutcomeRecordedPayload :: doc("event bk-outcome-recorded 'Outcome recorded': The outcome of one record was recorded. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WdSavePayload :: WdSavePayload().
derive $WdSavePayload :: [eq, cmp].
note $WdSavePayload :: doc("event wd-save 'Workflow definition saved': The tenant saves the definition. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $WdMigratePayload :: WdMigratePayload(version: u64).
derive $WdMigratePayload :: [eq, cmp].
note $WdMigratePayload :: doc("event wd-migrate 'Schema migrated': The tenant schema moves to a new version. payload fields: [version: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $WaProjectPayload :: WaProjectPayload().
derive $WaProjectPayload :: [eq, cmp].
note $WaProjectPayload :: doc("event wa-project 'Projection run': A projection of the definition ran on history. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $WaActivatePayload :: WaActivatePayload(inCatalogue: bool).
derive $WaActivatePayload :: [eq, cmp].
note $WaActivatePayload :: doc("event wa-activate 'Activation requested': The tenant activates the definition; inCatalogue says whether every trigger and action it names is in the published catalogue. payload fields: [inCatalogue: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $WaActivatedPayload :: WaActivatedPayload().
derive $WaActivatedPayload :: [eq, cmp].
note $WaActivatedPayload :: doc("event wa-activated 'Workflow activated': The definition is now active. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WaRefusedPayload :: WaRefusedPayload().
derive $WaRefusedPayload :: [eq, cmp].
note $WaRefusedPayload :: doc("event wa-refused 'Activation refused': The definition was not activated. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TiReviewPayload :: TiReviewPayload().
derive $TiReviewPayload :: [eq, cmp].
note $TiReviewPayload :: doc("event ti-review 'Projection reviewed': The tenant reviewed the projection of the changes the template makes. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $TiInstallPayload :: TiInstallPayload().
derive $TiInstallPayload :: [eq, cmp].
note $TiInstallPayload :: doc("event ti-install 'Install requested': The tenant installs the template. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $TiTemplateInstalledPayload :: TiTemplateInstalledPayload().
derive $TiTemplateInstalledPayload :: [eq, cmp].
note $TiTemplateInstalledPayload :: doc("event ti-template-installed 'Template installed': The changes of the template were applied. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TiRefusedPayload :: TiRefusedPayload().
derive $TiRefusedPayload :: [eq, cmp].
note $TiRefusedPayload :: doc("event ti-refused 'Install refused': The template was not installed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WrAdvancePayload :: WrAdvancePayload().
derive $WrAdvancePayload :: [eq, cmp].
note $WrAdvancePayload :: doc("event wr-advance 'Next step': The worker executes the next step of the run. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $WrRestartPayload :: WrRestartPayload().
derive $WrRestartPayload :: [eq, cmp].
note $WrRestartPayload :: doc("event wr-restart 'Process restarted': The process that runs the workflow restarts and resumes the run from its record. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $WrRunFinishedPayload :: WrRunFinishedPayload().
derive $WrRunFinishedPayload :: [eq, cmp].
note $WrRunFinishedPayload :: doc("event wr-run-finished 'Run finished': The last step of the run completed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WcStepDonePayload :: WcStepDonePayload().
derive $WcStepDonePayload :: [eq, cmp].
note $WcStepDonePayload :: doc("event wc-step-done 'Step completed': A step of the run completed. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $WcStepFailedPayload :: WcStepFailedPayload().
derive $WcStepFailedPayload :: [eq, cmp].
note $WcStepFailedPayload :: doc("event wc-step-failed 'Step failed': The next step of the run failed. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $WcCompensatePayload :: WcCompensatePayload(step: u64).
derive $WcCompensatePayload :: [eq, cmp].
note $WcCompensatePayload :: doc("event wc-compensate 'Compensate a step': The declared compensation of one completed step runs. payload fields: [step: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $WcCompensationFinishedPayload :: WcCompensationFinishedPayload().
derive $WcCompensationFinishedPayload :: [eq, cmp].
note $WcCompensationFinishedPayload :: doc("event wc-compensation-finished 'Compensation finished': Every completed step was compensated. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WpApprovePayload :: WpApprovePayload(permitted: bool).
derive $WpApprovePayload :: [eq, cmp].
note $WpApprovePayload :: doc("event wp-approve 'Approval given': A principal approves the step; permitted is the decision of the policy of the step on that principal. payload fields: [permitted: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $WpRunContinuedPayload :: WpRunContinuedPayload().
derive $WpRunContinuedPayload :: [eq, cmp].
note $WpRunContinuedPayload :: doc("event wp-run-continued 'Run continued': The run continues past the approval step. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WpApprovalRefusedPayload :: WpApprovalRefusedPayload().
derive $WpApprovalRefusedPayload :: [eq, cmp].
note $WpApprovalRefusedPayload :: doc("event wp-approval-refused 'Approval refused': The approval was not accepted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $NiEvaluatePayload :: NiEvaluatePayload(named: bool).
derive $NiEvaluatePayload :: [eq, cmp].
note $NiEvaluatePayload :: doc("event ni-evaluate 'Principal evaluated': The notification service evaluates the policy of the approval step for one principal; named says whether the policy names the principal. payload fields: [named: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $NiItemDeliveredPayload :: NiItemDeliveredPayload().
derive $NiItemDeliveredPayload :: [eq, cmp].
note $NiItemDeliveredPayload :: doc("event ni-item-delivered 'Inbox item delivered': The task was put into the inbox of one principal. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CsCommitPayload :: CsCommitPayload().
derive $CsCommitPayload :: [eq, cmp].
note $CsCommitPayload :: doc("event cs-commit 'Step committed': The transaction of the step commits. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $CsAbortPayload :: CsAbortPayload().
derive $CsAbortPayload :: [eq, cmp].
note $CsAbortPayload :: doc("event cs-abort 'Step rolled back': The transaction of the step rolls back. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $CsRunnerPollPayload :: CsRunnerPollPayload().
derive $CsRunnerPollPayload :: [eq, cmp].
note $CsRunnerPollPayload :: doc("event cs-runner-poll 'Connector runner polls': The connector runner reads the outbox for calls to make. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $CsCallMadePayload :: CsCallMadePayload().
derive $CsCallMadePayload :: [eq, cmp].
note $CsCallMadePayload :: doc("event cs-call-made 'External call made': The connector runner called the external address. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OcRequestPayload :: OcRequestPayload(net: str).
derive $OcRequestPayload :: [eq, cmp].
note $OcRequestPayload :: doc("event oc-request 'Outbound request': A connector asks the gate for a call; net is the class of the address the gate resolved: public, private, link-local or loopback. payload fields: [net: string]; delivery: at-least-once; elapsed: False; domain: False").
type $OcRedirectPayload :: OcRedirectPayload(net: str).
derive $OcRedirectPayload :: [eq, cmp].
note $OcRedirectPayload :: doc("event oc-redirect 'Redirect received': The server answers with a redirect; net is the class of the address it names. payload fields: [net: string]; delivery: at-least-once; elapsed: False; domain: False").
type $OcChunkPayload :: OcChunkPayload(bytes: u64).
derive $OcChunkPayload :: [eq, cmp].
note $OcChunkPayload :: doc("event oc-chunk 'Response bytes received': A part of the response arrives. payload fields: [bytes: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $OcTimeoutPayload :: OcTimeoutPayload().
derive $OcTimeoutPayload :: [eq, cmp].
note $OcTimeoutPayload :: doc("event oc-timeout 'Call time passed': The time that the connector policy names has passed since the connection. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $OcConnectedPayload :: OcConnectedPayload().
derive $OcConnectedPayload :: [eq, cmp].
note $OcConnectedPayload :: doc("event oc-connected 'Call connected': The gate connected to the address it judged. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OcRefusedPayload :: OcRefusedPayload().
derive $OcRefusedPayload :: [eq, cmp].
note $OcRefusedPayload :: doc("event oc-refused 'Call refused': The gate refused the address. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OcEndedSizePayload :: OcEndedSizePayload().
derive $OcEndedSizePayload :: [eq, cmp].
note $OcEndedSizePayload :: doc("event oc-ended-size 'Call ended by size': The response passed the size limit and the call ended. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OcEndedTimePayload :: OcEndedTimePayload().
derive $OcEndedTimePayload :: [eq, cmp].
note $OcEndedTimePayload :: doc("event oc-ended-time 'Call ended by time': The call time passed and the call ended. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WhSendPayload :: WhSendPayload(subscription: str).
derive $WhSendPayload :: [eq, cmp].
note $WhSendPayload :: doc("event wh-send 'Webhook attempt': The worker sends the delivery to the subscription named; the subscription id names the secret that signs it. payload fields: [subscription: string]; delivery: at-least-once; elapsed: False; domain: False").
type $WhResponsePayload :: WhResponsePayload(status: u32).
derive $WhResponsePayload :: [eq, cmp].
note $WhResponsePayload :: doc("event wh-response 'Webhook response': The receiver answers with a status. payload fields: [status: u32]; delivery: at-least-once; elapsed: False; domain: False").
type $WhPostedPayload :: WhPostedPayload().
derive $WhPostedPayload :: [eq, cmp].
note $WhPostedPayload :: doc("event wh-posted 'Webhook posted': The signed delivery was posted to the receiver. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SpSavePayload :: SpSavePayload().
derive $SpSavePayload :: [eq, cmp].
note $SpSavePayload :: doc("event sp-save 'Record saved with a publication time': The tenant saves the record with a publication time, which creates a job. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SpJobRunPayload :: SpJobRunPayload().
derive $SpJobRunPayload :: [eq, cmp].
note $SpJobRunPayload :: doc("event sp-job-run 'Publication job runs': The scheduler offers the publication job to a worker. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SpRecordPublishedPayload :: SpRecordPublishedPayload().
derive $SpRecordPublishedPayload :: [eq, cmp].
note $SpRecordPublishedPayload :: doc("event sp-record-published 'Record published': The record was published. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $IsReceivedPayload :: IsReceivedPayload(valid: bool).
derive $IsReceivedPayload :: [eq, cmp].
note $IsReceivedPayload :: doc("event is-received 'Signed delivery received': A delivery arrives at the endpoint; valid says whether its signature matches the secret of the endpoint. payload fields: [valid: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $IsRunStartedPayload :: IsRunStartedPayload().
derive $IsRunStartedPayload :: [eq, cmp].
note $IsRunStartedPayload :: doc("event is-run-started 'Run started by delivery': A workflow run was started from the delivery. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $IsRejectedPayload :: IsRejectedPayload().
derive $IsRejectedPayload :: [eq, cmp].
note $IsRejectedPayload :: doc("event is-rejected 'Delivery rejected': The delivery was refused and started nothing. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MeCommitPayload :: MeCommitPayload().
derive $MeCommitPayload :: [eq, cmp].
note $MeCommitPayload :: doc("event me-commit 'Change committed': The transaction of a change that requests mail commits. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $MeAbortPayload :: MeAbortPayload().
derive $MeAbortPayload :: [eq, cmp].
note $MeAbortPayload :: doc("event me-abort 'Change rolled back': The transaction of a change that requests mail rolls back. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $MeJobCreatedPayload :: MeJobCreatedPayload().
derive $MeJobCreatedPayload :: [eq, cmp].
note $MeJobCreatedPayload :: doc("event me-job-created 'Mail job created': The mail job of a change was created. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MeCreateJobPayload :: MeCreateJobPayload().
derive $MeCreateJobPayload :: [eq, cmp].
note $MeCreateJobPayload :: doc("event me-create-job 'Mail job to create': A separate step that creates the mail job after the commit. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MtAttemptPayload :: MtAttemptPayload(result: str, link: bool, expiresAt: adt(strata.types.Timestamp, []), reason: str).
derive $MtAttemptPayload :: [eq, cmp].
note $MtAttemptPayload :: doc("event mt-attempt 'Mail attempt': The dispatcher attempts the message. link says whether it carries a sign-in link and expiresAt when that link expires; result is the answer of the provider: accepted, temporary or permanent, with the reason of a permanent refusal. payload fields: [result: string; link: bool; expiresAt: timestamp; reason: string]; delivery: at-least-once; elapsed: False; domain: False").
type $MtCredentialReadPayload :: MtCredentialReadPayload().
derive $MtCredentialReadPayload :: [eq, cmp].
note $MtCredentialReadPayload :: doc("event mt-credential-read 'Credential read': The dispatcher read the credential of the mail provider from the key service. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MtMessageSentPayload :: MtMessageSentPayload().
derive $MtMessageSentPayload :: [eq, cmp].
note $MtMessageSentPayload :: doc("event mt-message-sent 'Message sent': The provider accepted the message. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MtMessageFailedPayload :: MtMessageFailedPayload().
derive $MtMessageFailedPayload :: [eq, cmp].
note $MtMessageFailedPayload :: doc("event mt-message-failed 'Message failed': The provider refused the message for a permanent reason and it was recorded as failed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MtMessageDiscardedPayload :: MtMessageDiscardedPayload().
derive $MtMessageDiscardedPayload :: [eq, cmp].
note $MtMessageDiscardedPayload :: doc("event mt-message-discarded 'Message discarded': The message was discarded unsent. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MqReleasePayload :: MqReleasePayload(tenant: str, signin: bool).
derive $MqReleasePayload :: [eq, cmp].
note $MqReleasePayload :: doc("event mq-release 'Message due for release': The dispatcher takes the next message of the outbox; tenant is a or b and signin says whether it is sign-in mail. payload fields: [tenant: string; signin: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $MqSentPayload :: MqSentPayload().
derive $MqSentPayload :: [eq, cmp].
note $MqSentPayload :: doc("event mq-sent 'Message released': The message was released to the provider. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MqHeldPayload :: MqHeldPayload().
derive $MqHeldPayload :: [eq, cmp].
note $MqHeldPayload :: doc("event mq-held 'Message held': The message was held in the outbox. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MpConfigurePayload :: MpConfigurePayload(provider: str).
derive $MpConfigurePayload :: [eq, cmp].
note $MpConfigurePayload :: doc("event mp-configure 'Provider configured': An operator changes the provider named by the configuration of the deployment. payload fields: [provider: string]; delivery: at-least-once; elapsed: False; domain: False").
type $MpSendPayload :: MpSendPayload().
derive $MpSendPayload :: [eq, cmp].
note $MpSendPayload :: doc("event mp-send 'Mail sent': The dispatcher sends a message. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $MpPostedPayload :: MpPostedPayload().
derive $MpPostedPayload :: [eq, cmp].
note $MpPostedPayload :: doc("event mp-posted 'Message posted to a provider': The message was posted to the provider that was used. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MrReadPayload :: MrReadPayload(permitted: bool).
derive $MrReadPayload :: [eq, cmp].
note $MrReadPayload :: doc("event mr-read 'Mail log read': A principal reads the state of a message; permitted is the decision of the policies of the tenant on that principal. payload fields: [permitted: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $MrStateReturnedPayload :: MrStateReturnedPayload().
derive $MrStateReturnedPayload :: [eq, cmp].
note $MrStateReturnedPayload :: doc("event mr-state-returned 'Message state returned': The state of the message was returned to the reader. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MrDeniedPayload :: MrDeniedPayload().
derive $MrDeniedPayload :: [eq, cmp].
note $MrDeniedPayload :: doc("event mr-denied 'Read denied': The read was refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SdVerifyPayload :: SdVerifyPayload(dnsOk: bool).
derive $SdVerifyPayload :: [eq, cmp].
note $SdVerifyPayload :: doc("event sd-verify 'Domain verified': The tenant asks to prove control of its domain; dnsOk says whether the proof record was found in the DNS of the domain. payload fields: [dnsOk: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $SdSendPayload :: SdSendPayload().
derive $SdSendPayload :: [eq, cmp].
note $SdSendPayload :: doc("event sd-send 'Mail sent by the tenant': The dispatcher sends a message of the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SdSentPlatformPayload :: SdSentPlatformPayload().
derive $SdSentPlatformPayload :: [eq, cmp].
note $SdSentPlatformPayload :: doc("event sd-sent-platform 'Mail sent from a platform address': The message left from an address of the platform that names the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SdSentTenantPayload :: SdSentTenantPayload().
derive $SdSentTenantPayload :: [eq, cmp].
note $SdSentTenantPayload :: doc("event sd-sent-tenant 'Mail sent from the tenant domain': The message left from an address on the domain of the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RdRenderPayload :: RdRenderPayload(hasMarkup: bool).
derive $RdRenderPayload :: [eq, cmp].
note $RdRenderPayload :: doc("event rd-render 'Message rendered': A message is rendered from structured blocks; hasMarkup says whether the text of a block contains markup. payload fields: [hasMarkup: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $RdRenderedPayload :: RdRenderedPayload().
derive $RdRenderedPayload :: [eq, cmp].
note $RdRenderedPayload :: doc("event rd-rendered 'Message ready': The message has its parts. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DrReportPayload :: DrReportPayload(kind: str, valid: bool).
derive $DrReportPayload :: [eq, cmp].
note $DrReportPayload :: doc("event dr-report 'Delivery report received': The provider reports on a message; kind is delivered, bounce-temporary, bounce-permanent or complaint, and valid says whether the signature of the report is the signature of the configured provider. payload fields: [kind: string; valid: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $DrSuppressedPayload :: DrSuppressedPayload().
derive $DrSuppressedPayload :: [eq, cmp].
note $DrSuppressedPayload :: doc("event dr-suppressed 'Address suppressed': The address was added to the suppression list of the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DrRejectedPayload :: DrRejectedPayload().
derive $DrRejectedPayload :: [eq, cmp].
note $DrRejectedPayload :: doc("event dr-rejected 'Report rejected': The report was not accepted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AmSendPayload :: AmSendPayload(audience: bool).
derive $AmSendPayload :: [eq, cmp].
note $AmSendPayload :: doc("event am-send 'Message sent': The dispatcher sends a message; audience says whether it goes to an audience of the tenant rather than to one person on one transaction. payload fields: [audience: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $AmClickPayload :: AmClickPayload(signedIn: bool).
derive $AmClickPayload :: [eq, cmp].
note $AmClickPayload :: doc("event am-click 'Unsubscribe link followed': A recipient follows the unsubscribe link; signedIn says whether the recipient has a session. payload fields: [signedIn: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $AmSentPayload :: AmSentPayload().
derive $AmSentPayload :: [eq, cmp].
note $AmSentPayload :: doc("event am-sent 'Message left': The message left the platform. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AmUnsubscribedPayload :: AmUnsubscribedPayload().
derive $AmUnsubscribedPayload :: [eq, cmp].
note $AmUnsubscribedPayload :: doc("event am-unsubscribed 'Recipient unsubscribed': The recipient was removed from the audience. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $UiLiveResyncPayload :: UiLiveResyncPayload(head: u64).
derive $UiLiveResyncPayload :: [eq, cmp].
note $UiLiveResyncPayload :: doc("event ui-live-resync 'Resync frame': The server says the client fell too far behind to replay what it missed and names the head of its event log; the client reads its view again and carries on from that head. payload fields: [head: u64]; delivery: none; elapsed: False; domain: False").
type $TenantCreatedPayload :: TenantCreatedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), name: str).
derive $TenantCreatedPayload :: [eq, cmp].
note $TenantCreatedPayload :: doc("event tenant-created 'Tenant created': strata_kernel::EventBody::TenantCreated: the first event of a tenant, published by the backend from the outbox after commit. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; name: string]; delivery: none; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"tenant.created\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"name\"}]}").
type $SchemaChangedPayload :: SchemaChangedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), version: adt(strata.types.SchemaVersion, []), changes: u64, grandfathered: u64).
derive $SchemaChangedPayload :: [eq, cmp].
note $SchemaChangedPayload :: doc("event schema-changed 'Schema changed': strata_kernel::EventBody::SchemaChanged: a schema change was applied; changes counts the lines of its summary, grandfathered the records kept under the earlier rules. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; version: schema-version; changes: u64; grandfathered: u64]; delivery: none; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"schema.changed\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"version\"}, {\"field\": \"changes\"}, {\"field\": \"grandfathered\"}]}").
type $MemberChangedPayload :: MemberChangedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), principal: adt(strata.types.PrincipalId, []), roles: array(str)).
derive $MemberChangedPayload :: [eq, cmp].
note $MemberChangedPayload :: doc("event member-changed 'Member changed': strata_kernel::EventBody::MemberChanged: the roles of a principal in the tenant changed. The roles are a list and are not logged. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; principal: principal-id; roles: list<string>]; delivery: none; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"member.changed\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"principal\"}]}").
type $RecordCreatedPayload :: RecordCreatedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.RecordId, []), version: u64, fields: adt(strata.types.EventBody, [])).
note $RecordCreatedPayload :: doc("event record-created 'Record created': strata_kernel::EventBody::RecordCreated: a record of a tenant-defined object type was created. Its contents are tenant data and are never logged. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; object: object-type-id; record: record-id; version: u64; fields: event-body (sensitive=personal)]; delivery: none; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"record.created\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"object\"}, {\"field\": \"record\", \"as\": \"id\"}, {\"field\": \"version\"}]}").
type $RecordUpdatedPayload :: RecordUpdatedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.RecordId, []), version: u64, transition: option(option(str)), before: adt(strata.types.EventBody, []), after: adt(strata.types.EventBody, [])).
note $RecordUpdatedPayload :: doc("event record-updated 'Record updated': strata_kernel::EventBody::RecordUpdated: a record changed. transition names the workflow transition the change took (publish, unpublish), when it moved a workflow field. The contents before and after are never logged. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; object: object-type-id; record: record-id; version: u64; transition: option<string> (optional); before: event-body (sensitive=personal); after: event-body (sensitive=personal)]; delivery: none; elapsed: False; domain: True; optpayload transition; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"record.updated\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"object\"}, {\"field\": \"record\", \"as\": \"id\"}, {\"field\": \"version\"}, {\"field\": \"transition\"}]}").
type $RecordDeletedPayload :: RecordDeletedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.RecordId, []), before: adt(strata.types.EventBody, [])).
note $RecordDeletedPayload :: doc("event record-deleted 'Record deleted': strata_kernel::EventBody::RecordDeleted: a record was deleted. Its last contents are never logged. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; object: object-type-id; record: record-id; before: event-body (sensitive=personal)]; delivery: none; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"record.deleted\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"object\"}, {\"field\": \"record\", \"as\": \"id\"}]}").
type $SessionStartedPayload :: SessionStartedPayload(tenant: adt(strata.types.TenantId, []), session: adt(strata.types.SessionId, []), principal: adt(strata.types.PrincipalId, []), method: adt(strata.types.CredentialKind, []), token: adt(strata.types.SessionToken, []), csrf_token: adt(strata.types.Secret, [])).
note $SessionStartedPayload :: doc("event session-started 'Signed in': The backend issued a session after a sign-in. The token and the request token are secrets and are never logged; the session id is public. payload fields: [tenant: tenant-id; session: session-id; principal: principal-id; method: credential-kind; token: session-token; csrf-token: secret]; delivery: none; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"session.started\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"session\"}, {\"field\": \"principal\"}, {\"field\": \"method\"}]}").
type $SessionEndedPayload :: SessionEndedPayload(tenant: adt(strata.types.TenantId, []), session: adt(strata.types.SessionId, [])).
derive $SessionEndedPayload :: [eq, cmp].
note $SessionEndedPayload :: doc("event session-ended 'Signed out': A session was revoked by signing out or by a new sign-in from the same browser. payload fields: [tenant: tenant-id; session: session-id]; delivery: none; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"session.ended\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"session\"}]}").
type $JrCreatedPayload :: JrCreatedPayload().
derive $JrCreatedPayload :: [eq, cmp].
note $JrCreatedPayload :: doc("event jr-created 'Job created': A job is created with a due time ten seconds after its creation. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $TsWriteRequestedPayload :: TsWriteRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TsWriteRequestedPayload :: [eq, cmp].
note $TsWriteRequestedPayload :: doc("event ts-write-requested 'Write requested': A state-changing request of the tenant. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $TsPlanChosenPayload :: TsPlanChosenPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TsPlanChosenPayload :: [eq, cmp].
note $TsPlanChosenPayload :: doc("event ts-plan-chosen 'Plan chosen': The tenant owner chooses a plan. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $TsTrialEndedPayload :: TsTrialEndedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TsTrialEndedPayload :: [eq, cmp].
note $TsTrialEndedPayload :: doc("event ts-trial-ended 'Trial ended': The trial period of the tenant ends. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $TsWriteAcceptedPayload :: TsWriteAcceptedPayload().
derive $TsWriteAcceptedPayload :: [eq, cmp].
note $TsWriteAcceptedPayload :: doc("event ts-write-accepted 'Write accepted': The write is committed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TsWriteRefusedPayload :: TsWriteRefusedPayload().
derive $TsWriteRefusedPayload :: [eq, cmp].
note $TsWriteRefusedPayload :: doc("event ts-write-refused 'Write refused': The write is refused because the tenant is suspended. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TsTenantSuspendedPayload :: TsTenantSuspendedPayload().
derive $TsTenantSuspendedPayload :: [eq, cmp].
note $TsTenantSuspendedPayload :: doc("event ts-tenant-suspended 'Tenant suspended': The tenant is suspended and its data is kept. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WqWriteRequestedPayload :: WqWriteRequestedPayload(tenant_id: adt(strata.types.TenantId, []), kind: str).
derive $WqWriteRequestedPayload :: [eq, cmp].
note $WqWriteRequestedPayload :: doc("event wq-write-requested 'Write requested': A write of a record or of a file. payload fields: [tenant-id: tenant-id; kind: string]; delivery: none; elapsed: False; domain: False").
type $WqWriteAcceptedPayload :: WqWriteAcceptedPayload().
derive $WqWriteAcceptedPayload :: [eq, cmp].
note $WqWriteAcceptedPayload :: doc("event wq-write-accepted 'Write accepted': The write is committed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WqRefusedRecordsPayload :: WqRefusedRecordsPayload().
derive $WqRefusedRecordsPayload :: [eq, cmp].
note $WqRefusedRecordsPayload :: doc("event wq-refused-records 'Refused: record quota': The write is refused naming the record quota. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WqRefusedFilesPayload :: WqRefusedFilesPayload().
derive $WqRefusedFilesPayload :: [eq, cmp].
note $WqRefusedFilesPayload :: doc("event wq-refused-files 'Refused: file quota': The write is refused naming the file quota. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PcChangeRequestedPayload :: PcChangeRequestedPayload(tenant_id: adt(strata.types.TenantId, []), recordsLimit: u64, filesLimit: u64).
derive $PcChangeRequestedPayload :: [eq, cmp].
note $PcChangeRequestedPayload :: doc("event pc-change-requested 'Plan change requested': The tenant asks for a plan with the given quotas. payload fields: [tenant-id: tenant-id; recordsLimit: u64; filesLimit: u64]; delivery: none; elapsed: False; domain: False").
type $PcPlanChangedPayload :: PcPlanChangedPayload().
derive $PcPlanChangedPayload :: [eq, cmp].
note $PcPlanChangedPayload :: doc("event pc-plan-changed 'Plan changed': The new plan is in force. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PcRefusedRecordsPayload :: PcRefusedRecordsPayload().
derive $PcRefusedRecordsPayload :: [eq, cmp].
note $PcRefusedRecordsPayload :: doc("event pc-refused-records 'Refused: records held': The change is refused naming the record quantity. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PcRefusedFilesPayload :: PcRefusedFilesPayload().
derive $PcRefusedFilesPayload :: [eq, cmp].
note $PcRefusedFilesPayload :: doc("event pc-refused-files 'Refused: files held': The change is refused naming the file quantity. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CqConnectionRequestedPayload :: CqConnectionRequestedPayload(tenant: str).
derive $CqConnectionRequestedPayload :: [eq, cmp].
note $CqConnectionRequestedPayload :: doc("event cq-connection-requested 'Connection requested': A tenant opens a connection. payload fields: [tenant: string]; delivery: none; elapsed: False; domain: False").
type $CqServedPayload :: CqServedPayload().
derive $CqServedPayload :: [eq, cmp].
note $CqServedPayload :: doc("event cq-served 'Connection served': The connection is opened. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CqThrottledPayload :: CqThrottledPayload().
derive $CqThrottledPayload :: [eq, cmp].
note $CqThrottledPayload :: doc("event cq-throttled 'Connection throttled': The tenant receives a throttling response. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $BcIssueRequestedPayload :: BcIssueRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $BcIssueRequestedPayload :: [eq, cmp].
note $BcIssueRequestedPayload :: doc("event bc-issue-requested 'Issue requested': Provisioning asks for the bootstrap credential of the first owner. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $BcPresentedPayload :: BcPresentedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $BcPresentedPayload :: [eq, cmp].
note $BcPresentedPayload :: doc("event bc-presented 'Credential presented': The first owner presents the bootstrap credential. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $BcExpiryReachedPayload :: BcExpiryReachedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $BcExpiryReachedPayload :: [eq, cmp].
note $BcExpiryReachedPayload :: doc("event bc-expiry-reached 'Expiry reached': The credential reaches the end of its lifetime. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $BcCredentialIssuedPayload :: BcCredentialIssuedPayload().
derive $BcCredentialIssuedPayload :: [eq, cmp].
note $BcCredentialIssuedPayload :: doc("event bc-credential-issued 'Credential issued': The credential is issued to the first owner. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $BcAcceptedPayload :: BcAcceptedPayload().
derive $BcAcceptedPayload :: [eq, cmp].
note $BcAcceptedPayload :: doc("event bc-accepted 'Credential accepted': The first owner is let in. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $BcRefusedPayload :: BcRefusedPayload().
derive $BcRefusedPayload :: [eq, cmp].
note $BcRefusedPayload :: doc("event bc-refused 'Credential refused': The credential is refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RgCreateRequestedPayload :: RgCreateRequestedPayload(tenant_id: adt(strata.types.TenantId, []), region: str).
derive $RgCreateRequestedPayload :: [eq, cmp].
note $RgCreateRequestedPayload :: doc("event rg-create-requested 'Creation requested': A tenant is created with a region. payload fields: [tenant-id: tenant-id; region: string]; delivery: none; elapsed: False; domain: False").
type $RgTenantPlacedPayload :: RgTenantPlacedPayload().
derive $RgTenantPlacedPayload :: [eq, cmp].
note $RgTenantPlacedPayload :: doc("event rg-tenant-placed 'Tenant placed': The database and the files of the tenant are placed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RgPlacementRefusedPayload :: RgPlacementRefusedPayload().
derive $RgPlacementRefusedPayload :: [eq, cmp].
note $RgPlacementRefusedPayload :: doc("event rg-placement-refused 'Placement refused': The region is not one the platform offers. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TdDeleteRequestedPayload :: TdDeleteRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TdDeleteRequestedPayload :: [eq, cmp].
note $TdDeleteRequestedPayload :: doc("event td-delete-requested 'Deletion requested': The tenant is to be deleted. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $TdDatabaseRemovedPayload :: TdDatabaseRemovedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TdDatabaseRemovedPayload :: [eq, cmp].
note $TdDatabaseRemovedPayload :: doc("event td-database-removed 'Database removed': The database of the tenant is gone. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $TdFilesRemovedPayload :: TdFilesRemovedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TdFilesRemovedPayload :: [eq, cmp].
note $TdFilesRemovedPayload :: doc("event td-files-removed 'Files removed': The stored files of the tenant are gone. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $TdKeyDestroyedPayload :: TdKeyDestroyedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TdKeyDestroyedPayload :: [eq, cmp].
note $TdKeyDestroyedPayload :: doc("event td-key-destroyed 'Key destroyed': The encryption key of the tenant is destroyed. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $TdStepFailedPayload :: TdStepFailedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TdStepFailedPayload :: [eq, cmp].
note $TdStepFailedPayload :: doc("event td-step-failed 'Deletion step failed': A step of the deletion failed. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $TdTenantDeletedPayload :: TdTenantDeletedPayload().
derive $TdTenantDeletedPayload :: [eq, cmp].
note $TdTenantDeletedPayload :: doc("event td-tenant-deleted 'Tenant deleted': The directory reports the tenant as deleted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TdDeletionFailedPayload :: TdDeletionFailedPayload().
derive $TdDeletionFailedPayload :: [eq, cmp].
note $TdDeletionFailedPayload :: doc("event td-deletion-failed 'Deletion stopped': The deletion stopped before it was complete. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $BkReadRequestedPayload :: BkReadRequestedPayload(tenant_id: adt(strata.types.TenantId, []), keyOwner: str).
derive $BkReadRequestedPayload :: [eq, cmp].
note $BkReadRequestedPayload :: doc("event bk-read-requested 'Read requested': The backup is read with the key of the named tenant. payload fields: [tenant-id: tenant-id; keyOwner: string]; delivery: none; elapsed: False; domain: False").
type $BkReadAcceptedPayload :: BkReadAcceptedPayload().
derive $BkReadAcceptedPayload :: [eq, cmp].
note $BkReadAcceptedPayload :: doc("event bk-read-accepted 'Read accepted': The backup is decrypted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $BkReadRefusedPayload :: BkReadRefusedPayload().
derive $BkReadRefusedPayload :: [eq, cmp].
note $BkReadRefusedPayload :: doc("event bk-read-refused 'Read refused': The key does not open the backup. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RcServeRequestedPayload :: RcServeRequestedPayload(tenant_id: adt(strata.types.TenantId, []), placement: str).
derive $RcServeRequestedPayload :: [eq, cmp].
note $RcServeRequestedPayload :: doc("event rc-serve-requested 'Serve requested': The instance starts to serve a placement. payload fields: [tenant-id: tenant-id; placement: string]; delivery: none; elapsed: False; domain: False").
type $RcStopServingPayload :: RcStopServingPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $RcStopServingPayload :: [eq, cmp].
note $RcStopServingPayload :: doc("event rc-stop-serving 'Stop serving': The instance stops serving its placement. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $RcOpenRequestedPayload :: RcOpenRequestedPayload(tenant_id: adt(strata.types.TenantId, []), placement: str).
derive $RcOpenRequestedPayload :: [eq, cmp].
note $RcOpenRequestedPayload :: doc("event rc-open-requested 'Open requested': The instance opens the tenant database of a placement. payload fields: [tenant-id: tenant-id; placement: string]; delivery: none; elapsed: False; domain: False").
type $RcDatabaseOpenedPayload :: RcDatabaseOpenedPayload().
derive $RcDatabaseOpenedPayload :: [eq, cmp].
note $RcDatabaseOpenedPayload :: doc("event rc-database-opened 'Database opened': The instance opened the database with its credential. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RcOpenRefusedPayload :: RcOpenRefusedPayload().
derive $RcOpenRefusedPayload :: [eq, cmp].
note $RcOpenRefusedPayload :: doc("event rc-open-refused 'Open refused': The instance holds no credential for the placement. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ErWriteRequestedPayload :: ErWriteRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $ErWriteRequestedPayload :: [eq, cmp].
note $ErWriteRequestedPayload :: doc("event er-write-requested 'Write requested': A write to the tenant. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $ErExportRequestedPayload :: ErExportRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $ErExportRequestedPayload :: [eq, cmp].
note $ErExportRequestedPayload :: doc("event er-export-requested 'Export requested': The tenant is exported. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $ErRestoreRequestedPayload :: ErRestoreRequestedPayload(tenant_id: adt(strata.types.TenantId, []), empty: bool).
derive $ErRestoreRequestedPayload :: [eq, cmp].
note $ErRestoreRequestedPayload :: doc("event er-restore-requested 'Restore requested': The export is restored into an installation. payload fields: [tenant-id: tenant-id; empty: bool]; delivery: none; elapsed: False; domain: False").
type $ErTenantRestoredPayload :: ErTenantRestoredPayload().
derive $ErTenantRestoredPayload :: [eq, cmp].
note $ErTenantRestoredPayload :: doc("event er-tenant-restored 'Tenant restored': The export is restored. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ErRestoreRefusedPayload :: ErRestoreRefusedPayload().
derive $ErRestoreRefusedPayload :: [eq, cmp].
note $ErRestoreRefusedPayload :: doc("event er-restore-refused 'Restore refused': The installation is not empty. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PtWriteRequestedPayload :: PtWriteRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $PtWriteRequestedPayload :: [eq, cmp].
note $PtWriteRequestedPayload :: doc("event pt-write-requested 'Write requested': A write to the tenant. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $PtPointReachedPayload :: PtPointReachedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $PtPointReachedPayload :: [eq, cmp].
note $PtPointReachedPayload :: doc("event pt-point-reached 'Point reached': The point in time the tenant will be restored to; the journal records the hash. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $PtRestoreRequestedPayload :: PtRestoreRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $PtRestoreRequestedPayload :: [eq, cmp].
note $PtRestoreRequestedPayload :: doc("event pt-restore-requested 'Restore requested': The tenant is restored to the point. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $PtTenantRestoredPayload :: PtTenantRestoredPayload().
derive $PtTenantRestoredPayload :: [eq, cmp].
note $PtTenantRestoredPayload :: doc("event pt-tenant-restored 'Tenant restored': The tenant holds the state of the point. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PtRestoreRefusedPayload :: PtRestoreRefusedPayload().
derive $PtRestoreRefusedPayload :: [eq, cmp].
note $PtRestoreRefusedPayload :: doc("event pt-restore-refused 'Restore refused': No point in time was recorded. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $KuReplayFinishedPayload :: KuReplayFinishedPayload(tenant_id: adt(strata.types.TenantId, []), replayedHash: u64).
derive $KuReplayFinishedPayload :: [eq, cmp].
note $KuReplayFinishedPayload :: doc("event ku-replay-finished 'Replay finished': The journal was replayed under the newer version. payload fields: [tenant-id: tenant-id; replayedHash: u64]; delivery: none; elapsed: False; domain: False").
type $KuServeRequestedPayload :: KuServeRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $KuServeRequestedPayload :: [eq, cmp].
note $KuServeRequestedPayload :: doc("event ku-serve-requested 'Serving requested': The tenant is to be served by the newer version. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $KuServedByNewPayload :: KuServedByNewPayload().
derive $KuServedByNewPayload :: [eq, cmp].
note $KuServedByNewPayload :: doc("event ku-served-by-new 'Served by the newer version': The tenant is served by the newer kernel version. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $KuServeRefusedPayload :: KuServeRefusedPayload().
derive $KuServeRefusedPayload :: [eq, cmp].
note $KuServeRefusedPayload :: doc("event ku-serve-refused 'Serving refused': The replay did not reach the recorded hash. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PsSwitchedPayload :: PsSwitchedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $PsSwitchedPayload :: [eq, cmp].
note $PsSwitchedPayload :: doc("event ps-switched 'Directory switched': The directory names the target placement. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $PsRequestBegunPayload :: PsRequestBegunPayload(tenant_id: adt(strata.types.TenantId, []), req: str).
derive $PsRequestBegunPayload :: [eq, cmp].
note $PsRequestBegunPayload :: doc("event ps-request-begun 'Request begun': A request begins. payload fields: [tenant-id: tenant-id; req: string]; delivery: none; elapsed: False; domain: False").
type $PsRequestCompletedPayload :: PsRequestCompletedPayload(tenant_id: adt(strata.types.TenantId, []), req: str).
derive $PsRequestCompletedPayload :: [eq, cmp].
note $PsRequestCompletedPayload :: doc("event ps-request-completed 'Request completed': A request completes. payload fields: [tenant-id: tenant-id; req: string]; delivery: none; elapsed: False; domain: False").
type $PsAddressResolvedPayload :: PsAddressResolvedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $PsAddressResolvedPayload :: [eq, cmp].
note $PsAddressResolvedPayload :: doc("event ps-address-resolved 'Address resolved': The address of the tenant is resolved. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $ScPreviewRequestedPayload :: ScPreviewRequestedPayload(tenant_id: adt(strata.types.TenantId, []), preview: str).
derive $ScPreviewRequestedPayload :: [eq, cmp].
note $ScPreviewRequestedPayload :: doc("event sc-preview-requested 'Preview requested': The change is previewed on a copy of the tenant. payload fields: [tenant-id: tenant-id; preview: string]; delivery: none; elapsed: False; domain: False").
type $ScApplyRequestedPayload :: ScApplyRequestedPayload(tenant_id: adt(strata.types.TenantId, []), principal: str).
derive $ScApplyRequestedPayload :: [eq, cmp].
note $ScApplyRequestedPayload :: doc("event sc-apply-requested 'Apply requested': A principal applies the change to the tenant. payload fields: [tenant-id: tenant-id; principal: string]; delivery: none; elapsed: False; domain: False").
type $ScBatchCommittedPayload :: ScBatchCommittedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $ScBatchCommittedPayload :: [eq, cmp].
note $ScBatchCommittedPayload :: doc("event sc-batch-committed 'Batch committed': A batch of the run commits. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $ScBatchFailedPayload :: ScBatchFailedPayload(tenant_id: adt(strata.types.TenantId, []), reason: str).
derive $ScBatchFailedPayload :: [eq, cmp].
note $ScBatchFailedPayload :: doc("event sc-batch-failed 'Batch failed': A batch of the run fails. payload fields: [tenant-id: tenant-id; reason: string]; delivery: none; elapsed: False; domain: False").
type $ScStopRequestedPayload :: ScStopRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $ScStopRequestedPayload :: [eq, cmp].
note $ScStopRequestedPayload :: doc("event sc-stop-requested 'Stop requested': The tenant owner stops the run. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $ScRunStartedPayload :: ScRunStartedPayload().
derive $ScRunStartedPayload :: [eq, cmp].
note $ScRunStartedPayload :: doc("event sc-run-started 'Run started': The migration run starts. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ScApplyRefusedPayload :: ScApplyRefusedPayload().
derive $ScApplyRefusedPayload :: [eq, cmp].
note $ScApplyRefusedPayload :: doc("event sc-apply-refused 'Apply refused': The change was not previewed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ScRunCompletePayload :: ScRunCompletePayload().
derive $ScRunCompletePayload :: [eq, cmp].
note $ScRunCompletePayload :: doc("event sc-run-complete 'Run complete': The run converted the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ScRunFailedPayload :: ScRunFailedPayload().
derive $ScRunFailedPayload :: [eq, cmp].
note $ScRunFailedPayload :: doc("event sc-run-failed 'Run failed': The run failed and the tenant keeps its form. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ScRunStoppedPayload :: ScRunStoppedPayload().
derive $ScRunStoppedPayload :: [eq, cmp].
note $ScRunStoppedPayload :: doc("event sc-run-stopped 'Run stopped': The run stopped at its recorded cursor. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LrApplyRequestedPayload :: LrApplyRequestedPayload(tenant: str, ok: bool).
derive $LrApplyRequestedPayload :: [eq, cmp].
note $LrApplyRequestedPayload :: doc("event lr-apply-requested 'Layout change requested': The change is applied to the database of one tenant. payload fields: [tenant: string; ok: bool]; delivery: none; elapsed: False; domain: False").
type $SpStagingAppliedPayload :: SpStagingAppliedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $SpStagingAppliedPayload :: [eq, cmp].
note $SpStagingAppliedPayload :: doc("event sp-staging-applied 'Applied to staging': The migration is applied to the staging tenant. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $SpProdPreviewRequestedPayload :: SpProdPreviewRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $SpProdPreviewRequestedPayload :: [eq, cmp].
note $SpProdPreviewRequestedPayload :: doc("event sp-prod-preview-requested 'Production preview requested': The migration is previewed against the production data. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $SpPromoteRequestedPayload :: SpPromoteRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $SpPromoteRequestedPayload :: [eq, cmp].
note $SpPromoteRequestedPayload :: doc("event sp-promote-requested 'Promotion requested': The migration is to reach the production tenant. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $SpProdRunStartedPayload :: SpProdRunStartedPayload().
derive $SpProdRunStartedPayload :: [eq, cmp].
note $SpProdRunStartedPayload :: doc("event sp-prod-run-started 'Production run started': A migration run of the production tenant starts. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SpPromoteRefusedPayload :: SpPromoteRefusedPayload().
derive $SpPromoteRefusedPayload :: [eq, cmp].
note $SpPromoteRefusedPayload :: doc("event sp-promote-refused 'Promotion refused': The migration was not previewed against production. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $FcFieldAddedPayload :: FcFieldAddedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $FcFieldAddedPayload :: [eq, cmp].
note $FcFieldAddedPayload :: doc("event fc-field-added 'New field applied': The change that adds a field is applied to the existing records. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $FcRenameAppliedPayload :: FcRenameAppliedPayload(tenant_id: adt(strata.types.TenantId, []), newName: str).
derive $FcRenameAppliedPayload :: [eq, cmp].
note $FcRenameAppliedPayload :: doc("event fc-rename-applied 'Rename applied': The change that renames a field is applied. payload fields: [tenant-id: tenant-id; newName: string]; delivery: none; elapsed: False; domain: False").
type $FcReadRequestedPayload :: FcReadRequestedPayload(tenant_id: adt(strata.types.TenantId, []), name: str).
derive $FcReadRequestedPayload :: [eq, cmp].
note $FcReadRequestedPayload :: doc("event fc-read-requested 'Read requested': A request names the field. payload fields: [tenant-id: tenant-id; name: string]; delivery: none; elapsed: False; domain: False").
type $FcServedPayload :: FcServedPayload().
derive $FcServedPayload :: [eq, cmp].
note $FcServedPayload :: doc("event fc-served 'Field served': The request is answered with the value of the field. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $FcReadRefusedPayload :: FcReadRefusedPayload().
derive $FcReadRefusedPayload :: [eq, cmp].
note $FcReadRefusedPayload :: doc("event fc-read-refused 'Request refused': The request names a field the tenant does not have. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DsSchemaChangedPayload :: DsSchemaChangedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $DsSchemaChangedPayload :: [eq, cmp].
note $DsSchemaChangedPayload :: doc("event ds-schema-changed 'Schema changed': A schema change is applied; the schema version increases. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $DsSaveRequestedPayload :: DsSaveRequestedPayload(tenant_id: adt(strata.types.TenantId, []), draftVersion: u64).
derive $DsSaveRequestedPayload :: [eq, cmp].
note $DsSaveRequestedPayload :: doc("event ds-save-requested 'Save requested': The author saves a draft made under the given schema version. payload fields: [tenant-id: tenant-id; draftVersion: u64]; delivery: none; elapsed: False; domain: False").
type $DsSavedPayload :: DsSavedPayload().
derive $DsSavedPayload :: [eq, cmp].
note $DsSavedPayload :: doc("event ds-saved 'Draft saved': The draft is saved. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DsSaveRefusedPayload :: DsSaveRefusedPayload().
derive $DsSaveRefusedPayload :: [eq, cmp].
note $DsSaveRefusedPayload :: doc("event ds-save-refused 'Save refused': The draft was made under a prior schema version. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WfRunStartedPayload :: WfRunStartedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $WfRunStartedPayload :: [eq, cmp].
note $WfRunStartedPayload :: doc("event wf-run-started 'Run started': A run starts under the definition version in force. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $WfDefinitionChangedPayload :: WfDefinitionChangedPayload(tenant_id: adt(strata.types.TenantId, []), retained: bool).
derive $WfDefinitionChangedPayload :: [eq, cmp].
note $WfDefinitionChangedPayload :: doc("event wf-definition-changed 'Definition changed': The definition of the workflow changes. payload fields: [tenant-id: tenant-id; retained: bool]; delivery: none; elapsed: False; domain: False").
type $WfStepDuePayload :: WfStepDuePayload(tenant_id: adt(strata.types.TenantId, [])).
derive $WfStepDuePayload :: [eq, cmp].
note $WfStepDuePayload :: doc("event wf-step-due 'Step due': The next step of the run is due. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $WfRunStoppedPayload :: WfRunStoppedPayload().
derive $WfRunStoppedPayload :: [eq, cmp].
note $WfRunStoppedPayload :: doc("event wf-run-stopped 'Run stopped': The run stopped and its state is recorded. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SjSchemaChangedPayload :: SjSchemaChangedPayload(tenant_id: adt(strata.types.TenantId, []), field: str).
derive $SjSchemaChangedPayload :: [eq, cmp].
note $SjSchemaChangedPayload :: doc("event sj-schema-changed 'Schema changed': A schema change is applied to the tenant. payload fields: [tenant-id: tenant-id; field: string]; delivery: none; elapsed: False; domain: False").
type $SjJobDuePayload :: SjJobDuePayload(tenant_id: adt(strata.types.TenantId, [])).
derive $SjJobDuePayload :: [eq, cmp].
note $SjJobDuePayload :: doc("event sj-job-due 'Job due': The job falls due. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $SjJobRunPayload :: SjJobRunPayload().
derive $SjJobRunPayload :: [eq, cmp].
note $SjJobRunPayload :: doc("event sj-job-run 'Job run': The job runs. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SjJobRefusedPayload :: SjJobRefusedPayload().
derive $SjJobRefusedPayload :: [eq, cmp].
note $SjJobRefusedPayload :: doc("event sj-job-refused 'Job refused': The definition of the job no longer fits the schema. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TpVersionPublishedPayload :: TpVersionPublishedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TpVersionPublishedPayload :: [eq, cmp].
note $TpVersionPublishedPayload :: doc("event tp-version-published 'Newer version published': A newer version of the installed template exists. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $TpTenantApprovedPayload :: TpTenantApprovedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TpTenantApprovedPayload :: [eq, cmp].
note $TpTenantApprovedPayload :: doc("event tp-tenant-approved 'Tenant approved': The tenant approves the proposal. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $TpApplyRequestedPayload :: TpApplyRequestedPayload(tenant_id: adt(strata.types.TenantId, [])).
derive $TpApplyRequestedPayload :: [eq, cmp].
note $TpApplyRequestedPayload :: doc("event tp-apply-requested 'Apply requested': The proposal is to be applied. payload fields: [tenant-id: tenant-id]; delivery: none; elapsed: False; domain: False").
type $TpProposalCreatedPayload :: TpProposalCreatedPayload().
derive $TpProposalCreatedPayload :: [eq, cmp].
note $TpProposalCreatedPayload :: doc("event tp-proposal-created 'Proposal created': A proposal with its projection is offered to the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TpTemplateAppliedPayload :: TpTemplateAppliedPayload().
derive $TpTemplateAppliedPayload :: [eq, cmp].
note $TpTemplateAppliedPayload :: doc("event tp-template-applied 'Template applied': The newer version is applied to the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TpApplyRefusedPayload :: TpApplyRefusedPayload().
derive $TpApplyRefusedPayload :: [eq, cmp].
note $TpApplyRefusedPayload :: doc("event tp-apply-refused 'Apply refused': The tenant has not approved the proposal. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ImRecordImportedPayload :: ImRecordImportedPayload(tenant_id: adt(strata.types.TenantId, []), record: str).
derive $ImRecordImportedPayload :: [eq, cmp].
note $ImRecordImportedPayload :: doc("event im-record-imported 'Record imported': A record of the archive is imported. payload fields: [tenant-id: tenant-id; record: string]; delivery: none; elapsed: False; domain: False").
type $ImPageImportedPayload :: ImPageImportedPayload(tenant_id: adt(strata.types.TenantId, []), formers: u64).
derive $ImPageImportedPayload :: [eq, cmp].
note $ImPageImportedPayload :: doc("event im-page-imported 'Page imported': A page of the archive is imported; it names former addresses. payload fields: [tenant-id: tenant-id; formers: u64]; delivery: none; elapsed: False; domain: False").
type $SamlvPresentedPayload :: SamlvPresentedPayload(signer: str, covered: str, issuer: str, audience: str, recipient: str, answers: str, idpInitiated: bool).
derive $SamlvPresentedPayload :: [eq, cmp].
note $SamlvPresentedPayload :: doc("event samlv-presented 'SAML response checked': The identity service examines a SAML response. payload fields: [signer: string; covered: string; issuer: string; audience: string; recipient: string; answers: string; idpInitiated: bool]; delivery: none; elapsed: False; domain: False").
type $SamlvAcceptedPayload :: SamlvAcceptedPayload().
derive $SamlvAcceptedPayload :: [eq, cmp].
note $SamlvAcceptedPayload :: doc("event samlv-accepted 'SAML response accepted': The response yields a session. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SamlvRefusedPayload :: SamlvRefusedPayload().
derive $SamlvRefusedPayload :: [eq, cmp].
note $SamlvRefusedPayload :: doc("event samlv-refused 'SAML response rejected': The response is refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OidcvPresentedPayload :: OidcvPresentedPayload(issuer: str, audience: str, signature: str, nonce: str, alg: str, configuredAlg: str, keyOwner: str, provider: str).
derive $OidcvPresentedPayload :: [eq, cmp].
note $OidcvPresentedPayload :: doc("event oidcv-presented 'Identity token checked': The identity service verifies an identity token. payload fields: [issuer: string; audience: string; signature: string; nonce: string; alg: string; configuredAlg: string; keyOwner: string; provider: string]; delivery: none; elapsed: False; domain: False").
type $OidcvAcceptedPayload :: OidcvAcceptedPayload().
derive $OidcvAcceptedPayload :: [eq, cmp].
note $OidcvAcceptedPayload :: doc("event oidcv-accepted 'Identity token accepted': The token yields a session. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OidcvRefusedPayload :: OidcvRefusedPayload().
derive $OidcvRefusedPayload :: [eq, cmp].
note $OidcvRefusedPayload :: doc("event oidcv-refused 'Identity token rejected': The token is refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OidcsPresentedPayload :: OidcsPresentedPayload(flow: str, pkce: bool).
derive $OidcsPresentedPayload :: [eq, cmp].
note $OidcsPresentedPayload :: doc("event oidcs-presented 'OpenID Connect sign-in requested': A sign-in with an external provider is requested. payload fields: [flow: string; pkce: bool]; delivery: none; elapsed: False; domain: False").
type $OidcsAcceptedPayload :: OidcsAcceptedPayload().
derive $OidcsAcceptedPayload :: [eq, cmp].
note $OidcsAcceptedPayload :: doc("event oidcs-accepted 'OpenID Connect sign-in started': The sign-in request goes to the provider. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OidcsRefusedPayload :: OidcsRefusedPayload().
derive $OidcsRefusedPayload :: [eq, cmp].
note $OidcsRefusedPayload :: doc("event oidcs-refused 'OpenID Connect sign-in refused': The sign-in request is not made. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $FedpPresentedPayload :: FedpPresentedPayload(method: str, domainBound: bool).
derive $FedpPresentedPayload :: [eq, cmp].
note $FedpPresentedPayload :: doc("event fedp-presented 'Sign-in attempted': An address attempts to sign in with a method. payload fields: [method: string; domainBound: bool]; delivery: none; elapsed: False; domain: False").
type $FedpAcceptedPayload :: FedpAcceptedPayload().
derive $FedpAcceptedPayload :: [eq, cmp].
note $FedpAcceptedPayload :: doc("event fedp-accepted 'Sign-in method allowed': The attempt goes on. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $FedpRefusedPayload :: FedpRefusedPayload().
derive $FedpRefusedPayload :: [eq, cmp].
note $FedpRefusedPayload :: doc("event fedp-refused 'Sign-in method refused': The attempt stops. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $FedcPresentedPayload :: FedcPresentedPayload(creationEnabled: bool).
derive $FedcPresentedPayload :: [eq, cmp].
note $FedcPresentedPayload :: doc("event fedc-presented 'First federated sign-in': An external identity signs in for the first time. payload fields: [creationEnabled: bool]; delivery: none; elapsed: False; domain: False").
type $FedcAcceptedPayload :: FedcAcceptedPayload().
derive $FedcAcceptedPayload :: [eq, cmp].
note $FedcAcceptedPayload :: doc("event fedc-accepted 'Principal created': A principal is created for the external identity. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $FedcRefusedPayload :: FedcRefusedPayload().
derive $FedcRefusedPayload :: [eq, cmp].
note $FedcRefusedPayload :: doc("event fedc-refused 'First sign-in refused': No principal is created and no session issued. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $FedlPresentedPayload :: FedlPresentedPayload(authenticated: bool, emailVerified: bool).
derive $FedlPresentedPayload :: [eq, cmp].
note $FedlPresentedPayload :: doc("event fedl-presented 'Federated identity offered for linking': A federated identity asks to be linked to an existing principal. payload fields: [authenticated: bool; emailVerified: bool]; delivery: none; elapsed: False; domain: False").
type $FedlAcceptedPayload :: FedlAcceptedPayload().
derive $FedlAcceptedPayload :: [eq, cmp].
note $FedlAcceptedPayload :: doc("event fedl-accepted 'Federated identity linked': The identity is linked to the principal. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $FedlRefusedPayload :: FedlRefusedPayload().
derive $FedlRefusedPayload :: [eq, cmp].
note $FedlRefusedPayload :: doc("event fedl-refused 'Linking refused': The identity is not linked. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ProvPresentedPayload :: ProvPresentedPayload(endpoint: str, realm: str, tokenRealm: str, roleChange: str).
derive $ProvPresentedPayload :: [eq, cmp].
note $ProvPresentedPayload :: doc("event prov-presented 'Provisioning request presented': A provisioning token is presented. payload fields: [endpoint: string; realm: string; tokenRealm: string; roleChange: string]; delivery: none; elapsed: False; domain: False").
type $ProvAcceptedPayload :: ProvAcceptedPayload().
derive $ProvAcceptedPayload :: [eq, cmp].
note $ProvAcceptedPayload :: doc("event prov-accepted 'Provisioning request accepted': The request is carried out. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $ProvRefusedPayload :: ProvRefusedPayload().
derive $ProvRefusedPayload :: [eq, cmp].
note $ProvRefusedPayload :: doc("event prov-refused 'Provisioning request refused': The request is refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $IdpaPresentedPayload :: IdpaPresentedPayload(address: str, route: str).
derive $IdpaPresentedPayload :: [eq, cmp].
note $IdpaPresentedPayload :: doc("event idpa-presented 'Provider call requested': The identity service wants to reach a provider. payload fields: [address: string; route: string]; delivery: none; elapsed: False; domain: False").
type $IdpaAcceptedPayload :: IdpaAcceptedPayload().
derive $IdpaAcceptedPayload :: [eq, cmp].
note $IdpaAcceptedPayload :: doc("event idpa-accepted 'Provider call made': The call goes out. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $IdpaRefusedPayload :: IdpaRefusedPayload().
derive $IdpaRefusedPayload :: [eq, cmp].
note $IdpaRefusedPayload :: doc("event idpa-refused 'Provider call refused': The call does not go out. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TokissPresentedPayload :: TokissPresentedPayload(grant: str, secret: str).
derive $TokissPresentedPayload :: [eq, cmp].
note $TokissPresentedPayload :: doc("event tokiss-presented 'Token requested': A client asks the token endpoint for an access token. payload fields: [grant: string; secret: string]; delivery: none; elapsed: False; domain: False").
type $TokissAcceptedPayload :: TokissAcceptedPayload().
derive $TokissAcceptedPayload :: [eq, cmp].
note $TokissAcceptedPayload :: doc("event tokiss-accepted 'Access token issued': The client receives a token. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TokissRefusedPayload :: TokissRefusedPayload().
derive $TokissRefusedPayload :: [eq, cmp].
note $TokissRefusedPayload :: doc("event tokiss-refused 'Token request refused': No token is issued. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TokactPresentedPayload :: TokactPresentedPayload(kind: str, agent: str, person: str).
derive $TokactPresentedPayload :: [eq, cmp].
note $TokactPresentedPayload :: doc("event tokact-presented 'Token presented for acting': A token is presented. payload fields: [kind: string; agent: string; person: string]; delivery: none; elapsed: False; domain: False").
type $TokactAcceptedPayload :: TokactAcceptedPayload().
derive $TokactAcceptedPayload :: [eq, cmp].
note $TokactAcceptedPayload :: doc("event tokact-accepted 'Token accepted': The request goes on under the token. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TokactRefusedPayload :: TokactRefusedPayload().
derive $TokactRefusedPayload :: [eq, cmp].
note $TokactRefusedPayload :: doc("event tokact-refused 'Token refused': The request is refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TokintPresentedPayload :: TokintPresentedPayload(caller: str, scopes: str, subject: str, expiry: u64).
derive $TokintPresentedPayload :: [eq, cmp].
note $TokintPresentedPayload :: doc("event tokint-presented 'Token introspection asked': A caller asks about a token. payload fields: [caller: string; scopes: string; subject: string; expiry: u64]; delivery: none; elapsed: False; domain: False").
type $TokintAcceptedPayload :: TokintAcceptedPayload(scopes: str, subject: str, expiry: u64).
derive $TokintAcceptedPayload :: [eq, cmp].
note $TokintAcceptedPayload :: doc("event tokint-accepted 'Token introspected': The scopes, the subject and the expiry are reported. payload fields: [scopes: string; subject: string; expiry: u64]; delivery: at-most-once; elapsed: False; domain: False").
type $TokintRefusedPayload :: TokintRefusedPayload().
derive $TokintRefusedPayload :: [eq, cmp].
note $TokintRefusedPayload :: doc("event tokint-refused 'Introspection refused': Nothing is reported. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $StepupPresentedPayload :: StepupPresentedPayload(sensitive: bool, authAge: u64, contextChanged: bool, authSinceChange: bool).
derive $StepupPresentedPayload :: [eq, cmp].
note $StepupPresentedPayload :: doc("event stepup-presented 'Operation presented': An operation is presented with a session. payload fields: [sensitive: bool; authAge: u64; contextChanged: bool; authSinceChange: bool]; delivery: none; elapsed: False; domain: False").
type $StepupAcceptedPayload :: StepupAcceptedPayload().
derive $StepupAcceptedPayload :: [eq, cmp].
note $StepupAcceptedPayload :: doc("event stepup-accepted 'Operation allowed': The operation goes on. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $StepupRefusedPayload :: StepupRefusedPayload().
derive $StepupRefusedPayload :: [eq, cmp].
note $StepupRefusedPayload :: doc("event stepup-refused 'Fresh authentication required': The operation needs a fresh authentication first. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $FacgPresentedPayload :: FacgPresentedPayload(secondRequired: bool, factors: u64).
derive $FacgPresentedPayload :: [eq, cmp].
note $FacgPresentedPayload :: doc("event facg-presented 'Sign-in method presented': A sign-in method is used. payload fields: [secondRequired: bool; factors: u64]; delivery: none; elapsed: False; domain: False").
type $FacgAcceptedPayload :: FacgAcceptedPayload().
derive $FacgAcceptedPayload :: [eq, cmp].
note $FacgAcceptedPayload :: doc("event facg-accepted 'Sign-in method sufficient': The method proves what the realm requires. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $FacgRefusedPayload :: FacgRefusedPayload().
derive $FacgRefusedPayload :: [eq, cmp].
note $FacgRefusedPayload :: doc("event facg-refused 'Sign-in method refused': The method proves too little. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RealmPresentedPayload :: RealmPresentedPayload(change: str, ownerHasOtherMethod: bool, ownerHasRecovery: bool).
derive $RealmPresentedPayload :: [eq, cmp].
note $RealmPresentedPayload :: doc("event realm-presented 'Realm policy change proposed': A realm policy change is proposed. payload fields: [change: string; ownerHasOtherMethod: bool; ownerHasRecovery: bool]; delivery: none; elapsed: False; domain: False").
type $RealmAcceptedPayload :: RealmAcceptedPayload().
derive $RealmAcceptedPayload :: [eq, cmp].
note $RealmAcceptedPayload :: doc("event realm-accepted 'Realm policy changed': The change is made. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RealmRefusedPayload :: RealmRefusedPayload().
derive $RealmRefusedPayload :: [eq, cmp].
note $RealmRefusedPayload :: doc("event realm-refused 'Realm policy change refused': The change is refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AuditkPresentedPayload :: AuditkPresentedPayload(ageDays: u64, tenantDays: u64, defaultDays: u64).
derive $AuditkPresentedPayload :: [eq, cmp].
note $AuditkPresentedPayload :: doc("event auditk-presented 'Audit entry up for removal': The retention sweep reaches an entry. payload fields: [ageDays: u64; tenantDays: u64; defaultDays: u64]; delivery: none; elapsed: False; domain: False").
type $AuditkAcceptedPayload :: AuditkAcceptedPayload().
derive $AuditkAcceptedPayload :: [eq, cmp].
note $AuditkAcceptedPayload :: doc("event auditk-accepted 'Audit entry removed': The entry is removed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AuditkRefusedPayload :: AuditkRefusedPayload().
derive $AuditkRefusedPayload :: [eq, cmp].
note $AuditkRefusedPayload :: doc("event auditk-refused 'Audit entry kept': The entry stays. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PpregPresentedPayload :: PpregPresentedPayload(rpId: str, tenantAddress: str).
derive $PpregPresentedPayload :: [eq, cmp].
note $PpregPresentedPayload :: doc("event ppreg-presented 'Passkey registered': A passkey registration completes. payload fields: [rpId: string; tenantAddress: string]; delivery: none; elapsed: False; domain: False").
type $PpregAcceptedPayload :: PpregAcceptedPayload().
derive $PpregAcceptedPayload :: [eq, cmp].
note $PpregAcceptedPayload :: doc("event ppreg-accepted 'Passkey bound': The credential is stored. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PpregRefusedPayload :: PpregRefusedPayload().
derive $PpregRefusedPayload :: [eq, cmp].
note $PpregRefusedPayload :: doc("event ppreg-refused 'Passkey refused': The credential is not stored. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PpauthPresentedPayload :: PpauthPresentedPayload(challenge: str, challengeAddress: str, requestAddress: str).
derive $PpauthPresentedPayload :: [eq, cmp].
note $PpauthPresentedPayload :: doc("event ppauth-presented 'Passkey assertion presented': A passkey assertion is presented. payload fields: [challenge: string; challengeAddress: string; requestAddress: string]; delivery: none; elapsed: False; domain: False").
type $PpauthAcceptedPayload :: PpauthAcceptedPayload().
derive $PpauthAcceptedPayload :: [eq, cmp].
note $PpauthAcceptedPayload :: doc("event ppauth-accepted 'Passkey assertion accepted': The assertion yields a session. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PpauthRefusedPayload :: PpauthRefusedPayload().
derive $PpauthRefusedPayload :: [eq, cmp].
note $PpauthRefusedPayload :: doc("event ppauth-refused 'Passkey assertion refused': The assertion is refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AsrtPresentedPayload :: AsrtPresentedPayload(signer: str).
derive $AsrtPresentedPayload :: [eq, cmp].
note $AsrtPresentedPayload :: doc("event asrt-presented 'Caller identity presented': A caller identity arrives at a component. payload fields: [signer: string]; delivery: none; elapsed: False; domain: False").
type $AsrtAcceptedPayload :: AsrtAcceptedPayload().
derive $AsrtAcceptedPayload :: [eq, cmp].
note $AsrtAcceptedPayload :: doc("event asrt-accepted 'Caller identity accepted': The request goes on under the identity. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AsrtRefusedPayload :: AsrtRefusedPayload().
derive $AsrtRefusedPayload :: [eq, cmp].
note $AsrtRefusedPayload :: doc("event asrt-refused 'Caller identity refused': The request is refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SlUsedPayload :: SlUsedPayload(idleHours: i64, absoluteHours: i64).
derive $SlUsedPayload :: [eq, cmp].
note $SlUsedPayload :: doc("event sl-used 'Session used': A request arrives with the session; the realm sets the idle and the absolute lifetime in hours. payload fields: [idleHours: i64; absoluteHours: i64]; delivery: none; elapsed: False; domain: False").
type $SlSessionValidPayload :: SlSessionValidPayload().
derive $SlSessionValidPayload :: [eq, cmp].
note $SlSessionValidPayload :: doc("event sl-session-valid 'Session still valid': The session is accepted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SlSessionEndedPayload :: SlSessionEndedPayload().
derive $SlSessionEndedPayload :: [eq, cmp].
note $SlSessionEndedPayload :: doc("event sl-session-ended 'Session ended by its lifetime': The session is refused because a lifetime has passed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SfPrimaryPayload :: SfPrimaryPayload(secondRequired: bool).
derive $SfPrimaryPayload :: [eq, cmp].
note $SfPrimaryPayload :: doc("event sf-primary 'First factor verified': The first factor of a sign-in is verified; the realm says whether it asks for a second. payload fields: [secondRequired: bool]; delivery: none; elapsed: False; domain: False").
type $SfSecondPayload :: SfSecondPayload(valid: bool).
derive $SfSecondPayload :: [eq, cmp].
note $SfSecondPayload :: doc("event sf-second 'Second factor presented': A second factor is presented. payload fields: [valid: bool]; delivery: none; elapsed: False; domain: False").
type $SfSessionIssuedPayload :: SfSessionIssuedPayload().
derive $SfSessionIssuedPayload :: [eq, cmp].
note $SfSessionIssuedPayload :: doc("event sf-session-issued 'Session issued': The sign-in yields a session. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SfSecondAskedPayload :: SfSecondAskedPayload().
derive $SfSecondAskedPayload :: [eq, cmp].
note $SfSecondAskedPayload :: doc("event sf-second-asked 'Second factor asked': The person is asked for a second factor. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SfRefusedPayload :: SfRefusedPayload().
derive $SfRefusedPayload :: [eq, cmp].
note $SfRefusedPayload :: doc("event sf-refused 'Second factor refused': The second factor does not verify. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RcRequestedPayload :: RcRequestedPayload(contacts: u64).
derive $RcRequestedPayload :: [eq, cmp].
note $RcRequestedPayload :: doc("event rc-requested 'Recovery requested': A person asks to recover an account; the account has contacts. payload fields: [contacts: u64]; delivery: none; elapsed: False; domain: False").
type $RcCompletionAskedPayload :: RcCompletionAskedPayload().
derive $RcCompletionAskedPayload :: [eq, cmp].
note $RcCompletionAskedPayload :: doc("event rc-completion-asked 'Recovery completion asked': The recovery is asked to complete. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RcSignedInPayload :: RcSignedInPayload().
derive $RcSignedInPayload :: [eq, cmp].
note $RcSignedInPayload :: doc("event rc-signed-in 'Sign-in after recovery': The person signs in after the recovery. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RcNoticePayload :: RcNoticePayload().
derive $RcNoticePayload :: [eq, cmp].
note $RcNoticePayload :: doc("event rc-notice 'Recovery notice sent': Every registered contact of the account is told of the recovery. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RcCompletedPayload :: RcCompletedPayload().
derive $RcCompletedPayload :: [eq, cmp].
note $RcCompletedPayload :: doc("event rc-completed 'Recovery completed': The recovery completes. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RcTooEarlyPayload :: RcTooEarlyPayload().
derive $RcTooEarlyPayload :: [eq, cmp].
note $RcTooEarlyPayload :: doc("event rc-too-early 'Recovery not yet due': The recovery cannot complete yet. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RcSecondFactorAskedPayload :: RcSecondFactorAskedPayload().
derive $RcSecondFactorAskedPayload :: [eq, cmp].
note $RcSecondFactorAskedPayload :: doc("event rc-second-factor-asked 'Second factor asked after recovery': The sign-in asks for the second factor. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RcSessionIssuedPayload :: RcSessionIssuedPayload().
derive $RcSessionIssuedPayload :: [eq, cmp].
note $RcSessionIssuedPayload :: doc("event rc-session-issued 'Session issued after recovery': The sign-in yields a session without a second factor. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CsPresentedPayload :: CsPresentedPayload(guess: str).
derive $CsPresentedPayload :: [eq, cmp].
note $CsPresentedPayload :: doc("event cs-presented 'One-time code presented': A one-time code is presented. payload fields: [guess: string]; delivery: none; elapsed: False; domain: False").
type $CsAcceptedPayload :: CsAcceptedPayload().
derive $CsAcceptedPayload :: [eq, cmp].
note $CsAcceptedPayload :: doc("event cs-accepted 'One-time code accepted': The code is accepted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CsRefusedPayload :: CsRefusedPayload().
derive $CsRefusedPayload :: [eq, cmp].
note $CsRefusedPayload :: doc("event cs-refused 'One-time code refused': The code is refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MfpRequestedPayload :: MfpRequestedPayload().
derive $MfpRequestedPayload :: [eq, cmp].
note $MfpRequestedPayload :: doc("event mfp-requested 'Second-factor prompt requested': A second-factor prompt is to be sent to the account. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MfpTightenedPayload :: MfpTightenedPayload(limit: u64).
derive $MfpTightenedPayload :: [eq, cmp].
note $MfpTightenedPayload :: doc("event mfp-tightened 'Second-factor prompt requested tightened': The realm tightens the limit (D-535). payload fields: [limit: u64]; delivery: none; elapsed: False; domain: False").
type $MfpAcceptedPayload :: MfpAcceptedPayload().
derive $MfpAcceptedPayload :: [eq, cmp].
note $MfpAcceptedPayload :: doc("event mfp-accepted 'Second-factor prompt sent': The request is allowed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MfpRefusedPayload :: MfpRefusedPayload().
derive $MfpRefusedPayload :: [eq, cmp].
note $MfpRefusedPayload :: doc("event mfp-refused 'Second-factor prompt refused': The request is refused because the limit is reached. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LeaRequestedPayload :: LeaRequestedPayload().
derive $LeaRequestedPayload :: [eq, cmp].
note $LeaRequestedPayload :: doc("event lea-requested 'Link requested for an address': A sign-in link is requested for the address. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $LeaTightenedPayload :: LeaTightenedPayload(limit: u64).
derive $LeaTightenedPayload :: [eq, cmp].
note $LeaTightenedPayload :: doc("event lea-tightened 'Link requested for an address tightened': The realm tightens the limit (D-535). payload fields: [limit: u64]; delivery: none; elapsed: False; domain: False").
type $LeaAcceptedPayload :: LeaAcceptedPayload().
derive $LeaAcceptedPayload :: [eq, cmp].
note $LeaAcceptedPayload :: doc("event lea-accepted 'Link sent to the address': The request is allowed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LeaRefusedPayload :: LeaRefusedPayload().
derive $LeaRefusedPayload :: [eq, cmp].
note $LeaRefusedPayload :: doc("event lea-refused 'Link refused for the address': The request is refused because the limit is reached. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LebRequestedPayload :: LebRequestedPayload().
derive $LebRequestedPayload :: [eq, cmp].
note $LebRequestedPayload :: doc("event leb-requested 'Link requested from a browser': A sign-in link is requested from the browser. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $LebTightenedPayload :: LebTightenedPayload(limit: u64).
derive $LebTightenedPayload :: [eq, cmp].
note $LebTightenedPayload :: doc("event leb-tightened 'Link requested from a browser tightened': The realm tightens the limit (D-535). payload fields: [limit: u64]; delivery: none; elapsed: False; domain: False").
type $LebAcceptedPayload :: LebAcceptedPayload().
derive $LebAcceptedPayload :: [eq, cmp].
note $LebAcceptedPayload :: doc("event leb-accepted 'Link sent for the browser': The request is allowed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LebRefusedPayload :: LebRefusedPayload().
derive $LebRefusedPayload :: [eq, cmp].
note $LebRefusedPayload :: doc("event leb-refused 'Link refused for the browser': The request is refused because the limit is reached. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SusRequestedPayload :: SusRequestedPayload().
derive $SusRequestedPayload :: [eq, cmp].
note $SusRequestedPayload :: doc("event sus-requested 'Sign-up requested': A sign-up is requested from the source. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SusTightenedPayload :: SusTightenedPayload(limit: u64).
derive $SusTightenedPayload :: [eq, cmp].
note $SusTightenedPayload :: doc("event sus-tightened 'Sign-up requested tightened': The realm tightens the limit (D-535). payload fields: [limit: u64]; delivery: none; elapsed: False; domain: False").
type $SusAcceptedPayload :: SusAcceptedPayload().
derive $SusAcceptedPayload :: [eq, cmp].
note $SusAcceptedPayload :: doc("event sus-accepted 'Sign-up accepted': The request is allowed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SusRefusedPayload :: SusRefusedPayload().
derive $SusRefusedPayload :: [eq, cmp].
note $SusRefusedPayload :: doc("event sus-refused 'Sign-up refused': The request is refused because the limit is reached. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TclRequestedPayload :: TclRequestedPayload().
derive $TclRequestedPayload :: [eq, cmp].
note $TclRequestedPayload :: doc("event tcl-requested 'Credential request': A client presents its credentials at the token endpoint. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TclTightenedPayload :: TclTightenedPayload(limit: u64).
derive $TclTightenedPayload :: [eq, cmp].
note $TclTightenedPayload :: doc("event tcl-tightened 'Credential request tightened': The realm tightens the limit (D-535). payload fields: [limit: u64]; delivery: none; elapsed: False; domain: False").
type $TclAcceptedPayload :: TclAcceptedPayload().
derive $TclAcceptedPayload :: [eq, cmp].
note $TclAcceptedPayload :: doc("event tcl-accepted 'Credential request accepted': The request is allowed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TclRefusedPayload :: TclRefusedPayload().
derive $TclRefusedPayload :: [eq, cmp].
note $TclRefusedPayload :: doc("event tcl-refused 'Credential request refused': The request is refused because the limit is reached. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RlFailedPayload :: RlFailedPayload().
derive $RlFailedPayload :: [eq, cmp].
note $RlFailedPayload :: doc("event rl-failed 'Password attempt failed': A password attempt in the realm fails. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RlAttemptPayload :: RlAttemptPayload().
derive $RlAttemptPayload :: [eq, cmp].
note $RlAttemptPayload :: doc("event rl-attempt 'Password attempt': A password attempt reaches the realm. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RlTightenedPayload :: RlTightenedPayload(limit: u64).
derive $RlTightenedPayload :: [eq, cmp].
note $RlTightenedPayload :: doc("event rl-tightened 'Rate tightened': The realm tightens the failure rate at which it slows attempts (D-535). payload fields: [limit: u64]; delivery: none; elapsed: False; domain: False").
type $RlSlowedPayload :: RlSlowedPayload().
derive $RlSlowedPayload :: [eq, cmp].
note $RlSlowedPayload :: doc("event rl-slowed 'Password attempt slowed': The attempt is answered at the slowed pace of one a second. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RlImmediatePayload :: RlImmediatePayload().
derive $RlImmediatePayload :: [eq, cmp].
note $RlImmediatePayload :: doc("event rl-immediate 'Password attempt answered at once': The attempt is answered without delay. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $IoOutagePayload :: IoOutagePayload().
derive $IoOutagePayload :: [eq, cmp].
note $IoOutagePayload :: doc("event io-outage 'Identity provider down': An external identity provider stops answering. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $IoSignInPayload :: IoSignInPayload(method: str).
derive $IoSignInPayload :: [eq, cmp].
note $IoSignInPayload :: doc("event io-sign-in 'Sign-in attempted': A person signs in with a method. payload fields: [method: string]; delivery: none; elapsed: False; domain: False").
type $IoSessionIssuedPayload :: IoSessionIssuedPayload().
derive $IoSessionIssuedPayload :: [eq, cmp].
note $IoSessionIssuedPayload :: doc("event io-session-issued 'Session issued': The sign-in yields a session. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $IoUnavailablePayload :: IoUnavailablePayload().
derive $IoUnavailablePayload :: [eq, cmp].
note $IoUnavailablePayload :: doc("event io-unavailable 'Provider unavailable': The sign-in is refused because the provider is down. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $JwTokenPayload :: JwTokenPayload(kid: str, metadataHas: bool).
derive $JwTokenPayload :: [eq, cmp].
note $JwTokenPayload :: doc("event jw-token 'Token with a key id': A token arrives whose header names a signing key. payload fields: [kid: string; metadataHas: bool]; delivery: none; elapsed: False; domain: False").
type $JwVerifiedPayload :: JwVerifiedPayload().
derive $JwVerifiedPayload :: [eq, cmp].
note $JwVerifiedPayload :: doc("event jw-verified 'Token verified': The token verifies with a known key. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $JwRefreshedPayload :: JwRefreshedPayload().
derive $JwRefreshedPayload :: [eq, cmp].
note $JwRefreshedPayload :: doc("event jw-refreshed 'Provider keys refreshed': The provider keys were fetched again from the provider metadata. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $JwRejectedPayload :: JwRejectedPayload().
derive $JwRejectedPayload :: [eq, cmp].
note $JwRejectedPayload :: doc("event jw-rejected 'Token rejected': The key is unknown and the metadata does not hold it. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PoPagePayload :: PoPagePayload(realm: str).
derive $PoPagePayload :: [eq, cmp].
note $PoPagePayload :: doc("event po-page 'Sign-in page requested': The sign-in page is requested at an address that belongs to a realm. payload fields: [realm: string]; delivery: none; elapsed: False; domain: False").
type $PoOfferedPayload :: PoOfferedPayload().
derive $PoOfferedPayload :: [eq, cmp].
note $PoOfferedPayload :: doc("event po-offered 'Providers offered': The page offers the identity providers of a realm. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $FrCreatedPayload :: FrCreatedPayload(asserted: str, defaultRole: str).
derive $FrCreatedPayload :: [eq, cmp].
note $FrCreatedPayload :: doc("event fr-created 'Principal created at a first sign-in': A first federated sign-in creates a principal; the provider asserts a role and the realm names a default role. payload fields: [asserted: string; defaultRole: string]; delivery: none; elapsed: False; domain: False").
type $FrPrincipalCreatedPayload :: FrPrincipalCreatedPayload().
derive $FrPrincipalCreatedPayload :: [eq, cmp].
note $FrPrincipalCreatedPayload :: doc("event fr-principal-created 'Principal created': The principal exists with its role. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TgNoticePayload :: TgNoticePayload().
derive $TgNoticePayload :: [eq, cmp].
note $TgNoticePayload :: doc("event tg-notice 'Grant revocation notice': The verifier is told that a grant was revoked. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TgPresentedPayload :: TgPresentedPayload(grantRevoked: bool).
derive $TgPresentedPayload :: [eq, cmp].
note $TgPresentedPayload :: doc("event tg-presented 'Token presented': A token of a grant is presented; the grant record says whether it was revoked. payload fields: [grantRevoked: bool]; delivery: none; elapsed: False; domain: False").
type $TgAcceptedPayload :: TgAcceptedPayload().
derive $TgAcceptedPayload :: [eq, cmp].
note $TgAcceptedPayload :: doc("event tg-accepted 'Token accepted': The token is accepted. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TgRefusedPayload :: TgRefusedPayload().
derive $TgRefusedPayload :: [eq, cmp].
note $TgRefusedPayload :: doc("event tg-refused 'Token refused': The token is refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SkRotatedPayload :: SkRotatedPayload(newKid: str).
derive $SkRotatedPayload :: [eq, cmp].
note $SkRotatedPayload :: doc("event sk-rotated 'Signing key rotated': A new signing key is brought into use. payload fields: [newKid: string]; delivery: none; elapsed: False; domain: False").
type $SkCompromisedPayload :: SkCompromisedPayload(kid: str, replacement: str).
derive $SkCompromisedPayload :: [eq, cmp].
note $SkCompromisedPayload :: doc("event sk-compromised 'Signing key compromised': A signing key is known to be compromised; a replacement takes its place. payload fields: [kid: string; replacement: string]; delivery: none; elapsed: False; domain: False").
type $SkTokenPayload :: SkTokenPayload(kid: str, expired: bool).
derive $SkTokenPayload :: [eq, cmp].
note $SkTokenPayload :: doc("event sk-token 'Token presented for verification': A token signed with a key is presented. payload fields: [kid: string; expired: bool]; delivery: none; elapsed: False; domain: False").
type $SkAcceptedPayload :: SkAcceptedPayload().
derive $SkAcceptedPayload :: [eq, cmp].
note $SkAcceptedPayload :: doc("event sk-accepted 'Token verified': The token verifies. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SkRefusedPayload :: SkRefusedPayload().
derive $SkRefusedPayload :: [eq, cmp].
note $SkRefusedPayload :: doc("event sk-refused 'Token refused': The token does not verify. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SuRequestedPayload :: SuRequestedPayload(addressExists: bool, kind: str).
derive $SuRequestedPayload :: [eq, cmp].
note $SuRequestedPayload :: doc("event su-requested 'Sign-up or recovery requested': A sign-up or a recovery request names an address. payload fields: [addressExists: bool; kind: string]; delivery: none; elapsed: False; domain: False").
type $SuResponseSentPayload :: SuResponseSentPayload().
derive $SuResponseSentPayload :: [eq, cmp].
note $SuResponseSentPayload :: doc("event su-response-sent 'Response sent': The requester receives the uniform response. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SuAddressTakenPayload :: SuAddressTakenPayload().
derive $SuAddressTakenPayload :: [eq, cmp].
note $SuAddressTakenPayload :: doc("event su-address-taken 'Address taken response': The requester is told that the address already has an account. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SuOwnerNotifiedPayload :: SuOwnerNotifiedPayload().
derive $SuOwnerNotifiedPayload :: [eq, cmp].
note $SuOwnerNotifiedPayload :: doc("event su-owner-notified 'Owner notified': The owner of the address is sent a notice. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $NdSignedInPayload :: NdSignedInPayload(known: bool).
derive $NdSignedInPayload :: [eq, cmp].
note $NdSignedInPayload :: doc("event nd-signed-in 'Sign-in succeeded': A sign-in succeeds; the identity service knows whether the source and the device were used before. payload fields: [known: bool]; delivery: none; elapsed: False; domain: False").
type $NdSessionIssuedPayload :: NdSessionIssuedPayload().
derive $NdSessionIssuedPayload :: [eq, cmp].
note $NdSessionIssuedPayload :: doc("event nd-session-issued 'Session issued': The sign-in yields a session. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $NdNoticeSentPayload :: NdNoticeSentPayload().
derive $NdNoticeSentPayload :: [eq, cmp].
note $NdNoticeSentPayload :: doc("event nd-notice-sent 'New sign-in notice sent': The account owner is told of a sign-in from a new source or device. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SrAuthenticatedPayload :: SrAuthenticatedPayload(sameBrowser: bool).
derive $SrAuthenticatedPayload :: [eq, cmp].
note $SrAuthenticatedPayload :: doc("event sr-authenticated 'Successful authentication': A person authenticates; the flag says whether the session belongs to the browser that authenticated. payload fields: [sameBrowser: bool]; delivery: none; elapsed: False; domain: False").
type $SrPasswordChangedPayload :: SrPasswordChangedPayload(initiator: str).
derive $SrPasswordChangedPayload :: [eq, cmp].
note $SrPasswordChangedPayload :: doc("event sr-password-changed 'Password changed': The password of the account is changed from a session; the initiator says whether this is that session. payload fields: [initiator: string]; delivery: none; elapsed: False; domain: False").
type $SrRecoveredPayload :: SrRecoveredPayload().
derive $SrRecoveredPayload :: [eq, cmp].
note $SrRecoveredPayload :: doc("event sr-recovered 'Account recovered': The account recovery completes. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SrSignedOutPayload :: SrSignedOutPayload().
derive $SrSignedOutPayload :: [eq, cmp].
note $SrSignedOutPayload :: doc("event sr-signed-out 'Signed out': The person signs out. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SrDeactivatedPayload :: SrDeactivatedPayload().
derive $SrDeactivatedPayload :: [eq, cmp].
note $SrDeactivatedPayload :: doc("event sr-deactivated 'Person deactivated': The person is deactivated through provisioning. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SrOwnerRevokedPayload :: SrOwnerRevokedPayload(target: str).
derive $SrOwnerRevokedPayload :: [eq, cmp].
note $SrOwnerRevokedPayload :: doc("event sr-owner-revoked 'Session revoked by its owner': The person revokes one of their own sessions; the target says whether it is this one. payload fields: [target: string]; delivery: none; elapsed: False; domain: False").
type $SrListPayload :: SrListPayload().
derive $SrListPayload :: [eq, cmp].
note $SrListPayload :: doc("event sr-list 'Sessions listed': The person lists their own sessions. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SrSessionValidPayload :: SrSessionValidPayload().
derive $SrSessionValidPayload :: [eq, cmp].
note $SrSessionValidPayload :: doc("event sr-session-valid 'Session answered valid': The identity service answers that the session is valid. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SrSessionInvalidPayload :: SrSessionInvalidPayload().
derive $SrSessionInvalidPayload :: [eq, cmp].
note $SrSessionInvalidPayload :: doc("event sr-session-invalid 'Session answered invalid': The identity service answers that the session is not valid. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SrListedPayload :: SrListedPayload().
derive $SrListedPayload :: [eq, cmp].
note $SrListedPayload :: doc("event sr-listed 'Session listed': The session appears in the list of the person. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SrPublicRequestPayload :: SrPublicRequestPayload(session_id: adt(strata.types.SessionId, [])).
derive $SrPublicRequestPayload :: [eq, cmp].
note $SrPublicRequestPayload :: doc("event sr-public-request 'Request for published content': A reader asks for published content that needs no session. payload fields: [session-id: session-id]; delivery: none; elapsed: False; domain: False").
type $SrPublicServedPayload :: SrPublicServedPayload().
derive $SrPublicServedPayload :: [eq, cmp].
note $SrPublicServedPayload :: doc("event sr-public-served 'Published content served': The gateway serves the published content. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SlIssuedPayload :: SlIssuedPayload().
derive $SlIssuedPayload :: [eq, cmp].
note $SlIssuedPayload :: doc("event sl-issued 'Session issued': The session is signed in: its issue time and its last use are set to now. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PwLockoutEndedPayload :: PwLockoutEndedPayload().
derive $PwLockoutEndedPayload :: [eq, cmp].
note $PwLockoutEndedPayload :: doc("event pw-lockout-ended 'Lockout ended': The lockout of a closed throttle ends. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: True; domain: False").
type $SrExpiredPayload :: SrExpiredPayload(idleMs: u64, ageMs: u64).
derive $SrExpiredPayload :: [eq, cmp].
note $SrExpiredPayload :: doc("event sr-expired 'Session expired': The runtime finds a session past its idle limit (2 hours since it was last used) or its absolute limit (12 hours since sign-in). payload fields: [idleMs: u64; ageMs: u64]; delivery: none; elapsed: False; domain: False").
type $LedgerEntryPostedPayload :: LedgerEntryPostedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), account: adt(strata.types.LedgerAccountId, []), unit: adt(strata.types.LedgerUnit, []), owner: adt(strata.types.LedgerOwner, []), amount: adt(strata.types.LedgerAmount, []), balance: adt(strata.types.LedgerAmount, []), entry_sequence: u64, reason: str).
derive $LedgerEntryPostedPayload :: [eq, cmp].
note $LedgerEntryPostedPayload :: doc("event ledger-entry-posted 'Ledger entry posted': strata_kernel::EventBody::LedgerEntryPosted: an entry was recorded in an account. Recorded in the commit of the entry and published from the outbox after it (RUN-005), so a trigger can subscribe to it (SCH-004). The owner is personal data and is never logged. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; account: ledger-account-id; unit: ledger-unit; owner: ledger-owner (sensitive=personal); amount: ledger-amount; balance: ledger-amount; entry-sequence: u64; reason: string]; delivery: at-least-once; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"ledger.posted\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"unit\"}, {\"field\": \"amount\"}, {\"field\": \"entry-sequence\"}]}").
type $LdgPostRequestedPayload :: LdgPostRequestedPayload(key: str, amount: i64).
derive $LdgPostRequestedPayload :: [eq, cmp].
note $LdgPostRequestedPayload :: doc("event ldg-post-requested 'Posting requested': A posting to the account of the model, with the idempotency key of the poster and an amount. payload fields: [key: string; amount: i64]; delivery: at-least-once; elapsed: False; domain: False").
type $LdgEntryRecordedPayload :: LdgEntryRecordedPayload().
derive $LdgEntryRecordedPayload :: [eq, cmp].
note $LdgEntryRecordedPayload :: doc("event ldg-entry-recorded 'Entry recorded': The posting is committed as the next entry of the account. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LdgPostReplayedPayload :: LdgPostReplayedPayload().
derive $LdgPostReplayedPayload :: [eq, cmp].
note $LdgPostReplayedPayload :: doc("event ldg-post-replayed 'Posting answered from the entry of its key': The key was recorded already: the answer is the first entry and nothing is changed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LdgRefusedFloorPayload :: LdgRefusedFloorPayload().
derive $LdgRefusedFloorPayload :: [eq, cmp].
note $LdgRefusedFloorPayload :: doc("event ldg-refused-floor 'Refused: floor': The posting is refused naming the floor. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LdgRefusedCapPayload :: LdgRefusedCapPayload().
derive $LdgRefusedCapPayload :: [eq, cmp].
note $LdgRefusedCapPayload :: doc("event ldg-refused-cap 'Refused: cap': The posting is refused naming the cap. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LdgAdjustRequestedPayload :: LdgAdjustRequestedPayload(value: i64).
derive $LdgAdjustRequestedPayload :: [eq, cmp].
note $LdgAdjustRequestedPayload :: doc("event ldg-adjust-requested 'Balance set directly': A request to set the balance to a value. No operation does it (LDG-021): the model has no transition for it. payload fields: [value: i64]; delivery: none; elapsed: False; domain: False").
type $LdgReplayRequestedPayload :: LdgReplayRequestedPayload().
derive $LdgReplayRequestedPayload :: [eq, cmp].
note $LdgReplayRequestedPayload :: doc("event ldg-replay-requested 'Journal replayed': The journal of the account is replayed to a balance. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $LdgReplayedPayload :: LdgReplayedPayload().
derive $LdgReplayedPayload :: [eq, cmp].
note $LdgReplayedPayload :: doc("event ldg-replayed 'Journal replay done': The replay produced a balance. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LdgAttemptPayload :: LdgAttemptPayload(poster: str, amount: i64, snapshot: u64, seen: i64).
derive $LdgAttemptPayload :: [eq, cmp].
note $LdgAttemptPayload :: doc("event ldg-attempt 'Posting attempt': A poster commits a posting that it decided on the snapshot of a revision. snapshot is the revision it read, seen the balance it read. The commit is guarded by the revision (B-2). payload fields: [poster: string; amount: i64; snapshot: u64; seen: i64]; delivery: at-least-once; elapsed: False; domain: False").
type $LdgRacePostedPayload :: LdgRacePostedPayload().
derive $LdgRacePostedPayload :: [eq, cmp].
note $LdgRacePostedPayload :: doc("event ldg-race-posted 'Posting committed': The posting is committed as the next entry. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LdgRaceConflictPayload :: LdgRaceConflictPayload().
derive $LdgRaceConflictPayload :: [eq, cmp].
note $LdgRaceConflictPayload :: doc("event ldg-race-conflict 'Commit lost its race': The revision moved since the poster read it: the commit is refused and the posting is decided again on the new state. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LdgRaceRefusedPayload :: LdgRaceRefusedPayload().
derive $LdgRaceRefusedPayload :: [eq, cmp].
note $LdgRaceRefusedPayload :: doc("event ldg-race-refused 'Refused: cap': The posting is refused naming the cap, after it was decided on the current state. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $LdgChangeCommittedPayload :: LdgChangeCommittedPayload().
derive $LdgChangeCommittedPayload :: [eq, cmp].
note $LdgChangeCommittedPayload :: doc("event ldg-change-committed 'Change committed': The transaction of a change that posts to the ledger commits. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $LdgChangeRolledBackPayload :: LdgChangeRolledBackPayload().
derive $LdgChangeRolledBackPayload :: [eq, cmp].
note $LdgChangeRolledBackPayload :: doc("event ldg-change-rolled-back 'Change rolled back': The transaction of a change that posts to the ledger rolls back. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $LdgPostingLatePayload :: LdgPostingLatePayload().
derive $LdgPostingLatePayload :: [eq, cmp].
note $LdgPostingLatePayload :: doc("event ldg-posting-late 'Posting made after the commit': A separate step that records the entry after the change committed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SgRecordChangedPayload :: SgRecordChangedPayload(holds: bool).
derive $SgRecordChangedPayload :: [eq, cmp].
note $SgRecordChangedPayload :: doc("event sg-record-changed 'Record change committed': A committed change to the records of the person. The payload says whether the predicate holds on the state the change leaves. payload fields: [holds: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $SgPredicateChangedPayload :: SgPredicateChangedPayload(holds: bool).
derive $SgPredicateChangedPayload :: [eq, cmp].
note $SgPredicateChangedPayload :: doc("event sg-predicate-changed 'Predicate change reaches the person': The batch of a changed predicate evaluates the person. The payload says whether the new predicate holds. payload fields: [holds: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $SgRolledBackPayload :: SgRolledBackPayload(holds: bool).
derive $SgRolledBackPayload :: [eq, cmp].
note $SgRolledBackPayload :: doc("event sg-rolled-back 'Change rolled back': The transaction of a change rolls back. The payload says what the predicate would have given. payload fields: [holds: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $SgErasedPayload :: SgErasedPayload().
derive $SgErasedPayload :: [eq, cmp].
note $SgErasedPayload :: doc("event sg-erased 'Person erased': The transaction that records the erasure of the person commits. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SgEnteredPayload :: SgEnteredPayload().
derive $SgEnteredPayload :: [eq, cmp].
note $SgEnteredPayload :: doc("event sg-entered 'Entry event': The entry event of a segment was written for the person. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SgExitedPayload :: SgExitedPayload().
derive $SgExitedPayload :: [eq, cmp].
note $SgExitedPayload :: doc("event sg-exited 'Exit event': The exit event of a segment was written for the person. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SgWriteEntryPayload :: SgWriteEntryPayload().
derive $SgWriteEntryPayload :: [eq, cmp].
note $SgWriteEntryPayload :: doc("event sg-write-entry 'Entry event to write': A separate step that writes the entry event after the change committed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SgTimePassesPayload :: SgTimePassesPayload(holds: bool).
derive $SgTimePassesPayload :: [eq, cmp].
note $SgTimePassesPayload :: doc("event sg-time-passes 'Time changes the predicate': The value of a time-dependent predicate changes for the person because time passed, with no change committed. payload fields: [holds: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $SgRefreshDuePayload :: SgRefreshDuePayload().
derive $SgRefreshDuePayload :: [eq, cmp].
note $SgRefreshDuePayload :: doc("event sg-refresh-due 'Refresh job runs': The refresh job of the segment evaluates the person at the time it is given. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SgPredicateRedefinedPayload :: SgPredicateRedefinedPayload(people: u64).
derive $SgPredicateRedefinedPayload :: [eq, cmp].
note $SgPredicateRedefinedPayload :: doc("event sg-predicate-redefined 'Predicate changed': The predicate of the segment changes and its version rises. The payload is the number of persons of the subject type. payload fields: [people: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $SgBatchDuePayload :: SgBatchDuePayload(version: u64).
derive $SgBatchDuePayload :: [eq, cmp].
note $SgBatchDuePayload :: doc("event sg-batch-due 'Batch due': The next batch of a version of the predicate runs. payload fields: [version: u64]; delivery: at-most-once; elapsed: False; domain: False").
type $SgRebuiltPayload :: SgRebuiltPayload().
derive $SgRebuiltPayload :: [eq, cmp].
note $SgRebuiltPayload :: doc("event sg-rebuilt 'Batches ended': Every person of the subject type was evaluated under the current version. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SgBatchDroppedPayload :: SgBatchDroppedPayload().
derive $SgBatchDroppedPayload :: [eq, cmp].
note $SgBatchDroppedPayload :: doc("event sg-batch-dropped 'Batch dropped': A batch of a superseded version wrote nothing. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SgChainEditPayload :: SgChainEditPayload(hop: u64).
derive $SgChainEditPayload :: [eq, cmp].
note $SgChainEditPayload :: doc("event sg-chain-edit 'Edit by a workflow of the segment': A job that a segment event started edits a record that the predicate reads. The payload is the hop count of the edit. payload fields: [hop: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $SgChainJobPayload :: SgChainJobPayload().
derive $SgChainJobPayload :: [eq, cmp].
note $SgChainJobPayload :: doc("event sg-chain-job 'Job created by a segment event': A trigger created a job for an entry or exit event. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SgChainCutPayload :: SgChainCutPayload().
derive $SgChainCutPayload :: [eq, cmp].
note $SgChainCutPayload :: doc("event sg-chain-cut 'Chain cut': The hop limit was passed: the membership is updated and no job is created. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $EvSettingOverrideEndedPayload :: EvSettingOverrideEndedPayload(setting_id: adt(strata.types.SettingId, [])).
derive $EvSettingOverrideEndedPayload :: [eq, cmp].
note $EvSettingOverrideEndedPayload :: doc("event ev-setting-override-ended 'Setting override ended': An override of a setting was removed, the team it belongs to was deleted, or the person it belongs to was erased (PRV-353); the override ends here. payload fields: [setting-id: setting-id]; delivery: none; elapsed: False; domain: False").
type $EvSettingChangeRetentionElapsedPayload :: EvSettingChangeRetentionElapsedPayload(seq: u64).
derive $EvSettingChangeRetentionElapsedPayload :: [eq, cmp].
note $EvSettingChangeRetentionElapsedPayload :: doc("event ev-setting-change-retention-elapsed 'Setting change retention elapsed': The audit retention of the tenant elapsed for a recorded setting change (OPS-329). payload fields: [seq: u64]; delivery: none; elapsed: False; domain: False").
type $SettingChangedPayload :: SettingChangedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str).
derive $SettingChangedPayload :: [eq, cmp].
note $SettingChangedPayload :: doc("event setting-changed 'Setting changed': strata_kernel::EventBody::SettingChanged: an override, a definition or a lock of a setting changed. It names the setting, the level and the subject (the tenant, the team or the principal) and carries no value (SET-040). payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; setting: setting-id; level: setting-level; subject: string]; delivery: none; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"setting.changed\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"setting\"}, {\"field\": \"level\", \"as\": \"setting_level\"}]}").
type $UiSettingNoticeReceivedPayload :: UiSettingNoticeReceivedPayload(setting: str, level: str).
derive $UiSettingNoticeReceivedPayload :: [eq, cmp].
note $UiSettingNoticeReceivedPayload :: doc("event ui-setting-notice-received 'Setting notice received': A notice frame of kind setting arrives on the live connection after a setting changed. setting is the name of the setting and level the level that changed. payload fields: [setting: string; level: string]; delivery: none; elapsed: False; domain: False").
type $StWriteAskedPayload :: StWriteAskedPayload(level: str, subject: str, value: u64, expected: u64).
derive $StWriteAskedPayload :: [eq, cmp].
note $StWriteAskedPayload :: doc("event st-write-asked 'Override write asked': A write of an override: the level (tenant, team or person), the team for the team level, the value (0 removes the override) and the revision the writer expects. payload fields: [level: string; subject: string; value: u64; expected: u64]; delivery: none; elapsed: False; domain: False").
type $StReadAskedPayload :: StReadAskedPayload().
derive $StReadAskedPayload :: [eq, cmp].
note $StReadAskedPayload :: doc("event st-read-asked 'Setting read asked': A read of the setting for the person who holds a person-level override, belongs to both teams and is in the tenant. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StTeamLevelClosedPayload :: StTeamLevelClosedPayload().
derive $StTeamLevelClosedPayload :: [eq, cmp].
note $StTeamLevelClosedPayload :: doc("event st-team-level-closed 'Team level closed': The definition no longer allows overrides at the team level. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StTenantLockSetPayload :: StTenantLockSetPayload().
derive $StTenantLockSetPayload :: [eq, cmp].
note $StTenantLockSetPayload :: doc("event st-tenant-lock-set 'Tenant lock set': The definition is locked by the tenant: the team and person levels are closed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StTenantLockLiftedPayload :: StTenantLockLiftedPayload().
derive $StTenantLockLiftedPayload :: [eq, cmp].
note $StTenantLockLiftedPayload :: doc("event st-tenant-lock-lifted 'Tenant lock lifted': The lock of the definition is lifted. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StCommittedPayload :: StCommittedPayload().
derive $StCommittedPayload :: [eq, cmp].
note $StCommittedPayload :: doc("event st-committed 'Override committed': A write was committed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $StConflictPayload :: StConflictPayload().
derive $StConflictPayload :: [eq, cmp].
note $StConflictPayload :: doc("event st-conflict 'Override write refused with conflict': A write named a revision that was not current and changed nothing. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $StRefusedPayload :: StRefusedPayload().
derive $StRefusedPayload :: [eq, cmp].
note $StRefusedPayload :: doc("event st-refused 'Override write refused': A write at a closed level was refused. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $StAnsweredPayload :: StAnsweredPayload().
derive $StAnsweredPayload :: [eq, cmp].
note $StAnsweredPayload :: doc("event st-answered 'Setting answered': A read was answered with a value and the level it came from. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AgRecordCommittedPayload :: AgRecordCommittedPayload().
derive $AgRecordCommittedPayload :: [eq, cmp].
note $AgRecordCommittedPayload :: doc("event ag-record-committed 'Record committed': A commit changes a record of an object type that the aggregate reads, which raises its revision. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AgAskedPayload :: AgAskedPayload(class: u64, scan: u64).
derive $AgAskedPayload :: [eq, cmp].
note $AgAskedPayload :: doc("event ag-asked 'Aggregate asked': A reader of an audience class asks for the aggregate; scan is the number of records the aggregate would examine. payload fields: [class: u64; scan: u64]; delivery: none; elapsed: False; domain: False").
type $AgComputedPayload :: AgComputedPayload().
derive $AgComputedPayload :: [eq, cmp].
note $AgComputedPayload :: doc("event ag-computed 'Aggregate computed': The aggregate was computed from the records and stored under its key. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AgServedFromCopyPayload :: AgServedFromCopyPayload().
derive $AgServedFromCopyPayload :: [eq, cmp].
note $AgServedFromCopyPayload :: doc("event ag-served-from-copy 'Aggregate served from the copy': The stored result under the current key was served. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AgRefusedBoundPayload :: AgRefusedBoundPayload().
derive $AgRefusedBoundPayload :: [eq, cmp].
note $AgRefusedBoundPayload :: doc("event ag-refused-bound 'Aggregate refused': The aggregate was refused with scan-bound-exceeded and no result. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $AgPartialAnsweredPayload :: AgPartialAnsweredPayload().
derive $AgPartialAnsweredPayload :: [eq, cmp].
note $AgPartialAnsweredPayload :: doc("event ag-partial-answered 'Aggregate answered in part': A result from part of the records was returned. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $MailDeliveredPayload :: MailDeliveredPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), message: adt(strata.types.MessageId, []), recipient: adt(strata.types.PrincipalId, []), category: option(adt(strata.types.MessageCategoryId, [])), reference: option(adt(strata.types.SendReference, []))).
derive $MailDeliveredPayload :: [eq, cmp].
note $MailDeliveredPayload :: doc("event mail-delivered 'Mail delivered': A delivery report said the message reached the mailbox (EML-1567, SCH-1575). The recipient is personal data and is never logged. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; message: message-id; recipient: principal-id (sensitive=personal); category: message-category-id (optional); reference: send-reference (optional)]; delivery: at-least-once; elapsed: False; domain: True; optpayload category,reference; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"mail.delivered\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"category\"}]}").
type $MailBouncedPayload :: MailBouncedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), message: adt(strata.types.MessageId, []), recipient: adt(strata.types.PrincipalId, []), category: option(adt(strata.types.MessageCategoryId, [])), reference: option(adt(strata.types.SendReference, [])), permanent: bool).
derive $MailBouncedPayload :: [eq, cmp].
note $MailBouncedPayload :: doc("event mail-bounced 'Mail bounced': A delivery report said the message bounced (EML-1567, SCH-1575). permanent is true for a hard bounce. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; message: message-id; recipient: principal-id (sensitive=personal); category: message-category-id (optional); reference: send-reference (optional); permanent: bool]; delivery: at-least-once; elapsed: False; domain: True; optpayload category,reference; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"mail.bounced\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"category\"}, {\"field\": \"permanent\"}]}").
type $MailComplainedPayload :: MailComplainedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), message: adt(strata.types.MessageId, []), recipient: adt(strata.types.PrincipalId, []), category: option(adt(strata.types.MessageCategoryId, [])), reference: option(adt(strata.types.SendReference, []))).
derive $MailComplainedPayload :: [eq, cmp].
note $MailComplainedPayload :: doc("event mail-complained 'Mail complained': A delivery report said the recipient marked the message as unwanted (EML-1567, SCH-1575). payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; message: message-id; recipient: principal-id (sensitive=personal); category: message-category-id (optional); reference: send-reference (optional)]; delivery: at-least-once; elapsed: False; domain: True; optpayload category,reference; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"mail.complained\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"category\"}]}").
type $MailUnsubscribedPayload :: MailUnsubscribedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), message: option(adt(strata.types.MessageId, [])), recipient: adt(strata.types.PrincipalId, []), category: str).
derive $MailUnsubscribedPayload :: [eq, cmp].
note $MailUnsubscribedPayload :: doc("event mail-unsubscribed 'Mail unsubscribed': A recipient unsubscribed from a category by the link (EML-1562, SCH-1575). category is a category name or *promotional. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; message: message-id (optional); recipient: principal-id (sensitive=personal); category: string]; delivery: at-least-once; elapsed: False; domain: True; optpayload message; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"mail.unsubscribed\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"category\"}]}").
type $InboxNoticeReadPayload :: InboxNoticeReadPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), principal: adt(strata.types.PrincipalId, []), notice: str, topic: adt(strata.types.InboxTopic, [])).
derive $InboxNoticeReadPayload :: [eq, cmp].
note $InboxNoticeReadPayload :: doc("event inbox-notice-read 'Inbox notice read': A recipient marked a notice read (NTF-1569, SCH-1575). The principal is personal data and is never logged. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; principal: principal-id (sensitive=personal); notice: string; topic: inbox-topic]; delivery: at-least-once; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"inbox.read\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"topic\"}]}").
type $FormSubmittedPayload :: FormSubmittedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), form: adt(strata.types.FormId, []), submission: adt(strata.types.SubmissionId, [])).
derive $FormSubmittedPayload :: [eq, cmp].
note $FormSubmittedPayload :: doc("event form-submitted 'Form submitted': A form was submitted (SCH-1575). The submission is read again through the ordinary authorized path and is not carried here. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; form: form-id; submission: submission-id]; delivery: at-least-once; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"form.submitted\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"form\"}]}").
type $FileScanFinishedPayload :: FileScanFinishedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), file: str, verdict: str).
derive $FileScanFinishedPayload :: [eq, cmp].
note $FileScanFinishedPayload :: doc("event file-scan-finished 'File scan finished': The scan of an uploaded file ended (SCH-1575). verdict is clean, rejected or failed. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; file: string; verdict: string]; delivery: at-least-once; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"file.scan_finished\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"verdict\"}]}").
type $AppEventEmittedPayload :: AppEventEmittedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), kind: adt(strata.types.EventKind, []), payload: adt(strata.types.ValueMap, [])).
derive $AppEventEmittedPayload :: [eq, cmp].
note $AppEventEmittedPayload :: doc("event app-event-emitted 'Declared event emitted': A tenant event of a declared kind (SCH-1576). The payload is delivered only to the roles the kind names and fields marked personal are never logged. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; kind: event-kind; payload: value-map]; delivery: at-least-once; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"app.event\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}, {\"field\": \"kind\"}]}").
type $EvWebhookEndpointRemovedPayload :: EvWebhookEndpointRemovedPayload().
derive $EvWebhookEndpointRemovedPayload :: [eq, cmp].
note $EvWebhookEndpointRemovedPayload :: doc("event ev-webhook-endpoint-removed 'Inbound webhook endpoint removed': The owner removed an inbound webhook endpoint, with both of its secrets (INT-1578). no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $FileScannedPayload :: FileScannedPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), file: adt(strata.types.Hash, []), clean: bool).
derive $FileScannedPayload :: [eq, cmp].
note $FileScannedPayload :: doc("event file-scanned 'File scanned': strata_kernel::EventBody::FileScanned (to be added): the upload scanner recorded a result for a stored file (CMS-260). A trigger can subscribe to it (D-6589). It names the file by its hash and carries no content. payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; file: hash; clean: bool]; delivery: none; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"file.scanned\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}]}").
type $RenditionReadyPayload :: RenditionReadyPayload(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), file: adt(strata.types.Hash, []), rendition: str, result: adt(strata.types.Hash, [])).
derive $RenditionReadyPayload :: [eq, cmp].
note $RenditionReadyPayload :: doc("event rendition-ready 'Rendition ready': strata_kernel::EventBody::RenditionReady (to be added): a rendition of a stored file was produced (CMS-009). A trigger can subscribe to it (D-6589). payload fields: [tenant: tenant-id; seq: u64; revision: state-revision; file: hash; rendition: string; result: hash]; delivery: none; elapsed: False; domain: True; logging: {\"logged\": true, \"service\": \"backend\", \"level\": \"info\", \"name\": \"rendition.ready\", \"tenant\": \"tenant\", \"fields\": [{\"field\": \"seq\"}, {\"field\": \"revision\"}]}").
type $OprRedeemRequestedPayload :: OprRedeemRequestedPayload(person: str, key: str, member: bool).
derive $OprRedeemRequestedPayload :: [eq, cmp].
note $OprRedeemRequestedPayload :: doc("event opr-redeem-requested 'Redemption requested': A person invokes the redeem operation of a promotion with an idempotency key; member says whether the person is in the eligible segment. payload fields: [person: string; key: string; member: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $OprWindowClosedPayload :: OprWindowClosedPayload().
derive $OprWindowClosedPayload :: [eq, cmp].
note $OprWindowClosedPayload :: doc("event opr-window-closed 'Promotion window closed': The time given to decisions passes the end of the promotion window. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OprRedeemCommittedPayload :: OprRedeemCommittedPayload().
derive $OprRedeemCommittedPayload :: [eq, cmp].
note $OprRedeemCommittedPayload :: doc("event opr-redeem-committed 'Redemption committed': The redemption record, the debit of the pool and the credit of the person's count are committed in one transaction. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OprRedeemReplayedPayload :: OprRedeemReplayedPayload().
derive $OprRedeemReplayedPayload :: [eq, cmp].
note $OprRedeemReplayedPayload :: doc("event opr-redeem-replayed 'Redemption answered from its run record': A repeat of an accepted invocation is answered with its recorded result. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OprRefusedConditionPayload :: OprRefusedConditionPayload().
derive $OprRefusedConditionPayload :: [eq, cmp].
note $OprRefusedConditionPayload :: doc("event opr-refused-condition 'Refused: condition': A condition of the operation (segment or window) was false; nothing is changed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OprRefusedLimitPayload :: OprRefusedLimitPayload().
derive $OprRefusedLimitPayload :: [eq, cmp].
note $OprRefusedLimitPayload :: doc("event opr-refused-limit 'Refused: per-person limit': The person already redeemed as often as the promotion allows; nothing is changed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $OprRefusedPoolPayload :: OprRefusedPoolPayload().
derive $OprRefusedPoolPayload :: [eq, cmp].
note $OprRefusedPoolPayload :: doc("event opr-refused-pool 'Refused: pool exhausted': The debit of the pool would pass its floor of zero; nothing is changed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $EvWorkflowStepRunRetentionElapsedPayload :: EvWorkflowStepRunRetentionElapsedPayload(run_id: adt(strata.types.RunId, [])).
derive $EvWorkflowStepRunRetentionElapsedPayload :: [eq, cmp].
note $EvWorkflowStepRunRetentionElapsedPayload :: doc("event ev-workflow-step-run-retention-elapsed 'Workflow step run retention elapsed': Ninety days have passed since the end of the run a step record belongs to. payload fields: [run-id: run-id]; delivery: none; elapsed: False; domain: False").
type $RaStepPayload :: RaStepPayload().
derive $RaStepPayload :: [eq, cmp].
note $RaStepPayload :: doc("event ra-step 'Step of an automation falls due': A job of the next step of a run of the automation is offered to a worker. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RaAuthorityPayload :: RaAuthorityPayload(holds: bool).
derive $RaAuthorityPayload :: [eq, cmp].
note $RaAuthorityPayload :: doc("event ra-authority 'Authority of the definer changed': A change of the definer's roles, of a team it belongs to or of a role it holds committed. The payload says whether the definer may still confer every role of the run-as. payload fields: [holds: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $RaRedefinePayload :: RaRedefinePayload(holds: bool).
derive $RaRedefinePayload :: [eq, cmp].
note $RaRedefinePayload :: doc("event ra-redefine 'Automation defined again': A principal defines the automation again. The payload says whether it may confer every role of the run-as. payload fields: [holds: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $RaRanPayload :: RaRanPayload().
derive $RaRanPayload :: [eq, cmp].
note $RaRanPayload :: doc("event ra-ran 'Step ran': The step ran as the automation principal. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RaParkedPayload :: RaParkedPayload().
derive $RaParkedPayload :: [eq, cmp].
note $RaParkedPayload :: doc("event ra-parked 'Step parked': The step did not run because the automation is suspended; a parked exception record was written. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RaSuspendedPayload :: RaSuspendedPayload().
derive $RaSuspendedPayload :: [eq, cmp].
note $RaSuspendedPayload :: doc("event ra-suspended 'Automation suspended': The automation was suspended in the transaction of the change. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RaRefusedPayload :: RaRefusedPayload().
derive $RaRefusedPayload :: [eq, cmp].
note $RaRefusedPayload :: doc("event ra-refused 'Definition refused': The definition was refused because its run-as names a role the caller may not confer. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WhEventPayload :: WhEventPayload(hop: u64).
derive $WhEventPayload :: [eq, cmp].
note $WhEventPayload :: doc("event wh-event 'Event that starts the automation': A committed event that a trigger of the automation subscribes to. The payload is its hop count. payload fields: [hop: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $WhRunPayload :: WhRunPayload().
derive $WhRunPayload :: [eq, cmp].
note $WhRunPayload :: doc("event wh-run 'Run started': A run of the automation started with the hop count of the event. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $WhDeclinedPayload :: WhDeclinedPayload().
derive $WhDeclinedPayload :: [eq, cmp].
note $WhDeclinedPayload :: doc("event wh-declined 'Run declined at the hop limit': The trigger created no job and wrote a declined exception record with reason hop-limit. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $JqCommitPayload :: JqCommitPayload().
derive $JqCommitPayload :: [eq, cmp].
note $JqCommitPayload :: doc("event jq-commit 'Commit that creates a job': A change commits whose event a trigger subscribes to; it would create one job. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JqDayPayload :: JqDayPayload().
derive $JqDayPayload :: [eq, cmp].
note $JqDayPayload :: doc("event jq-day 'Quota day ends': The daily job quota of the tenant starts again. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JqJobPayload :: JqJobPayload().
derive $JqJobPayload :: [eq, cmp].
note $JqJobPayload :: doc("event jq-job 'Job created': The job was created due as usual. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $JqHeldPayload :: JqHeldPayload().
derive $JqHeldPayload :: [eq, cmp].
note $JqHeldPayload :: doc("event jq-held 'Job held': The job was created due at the start of the next quota day and a held exception record was written; the change committed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $JqRefusedPayload :: JqRefusedPayload().
derive $JqRefusedPayload :: [eq, cmp].
note $JqRefusedPayload :: doc("event jq-refused 'Change refused for the job quota': The change was refused because its job would exceed the quota. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SkAttemptPayload :: SkAttemptPayload().
derive $SkAttemptPayload :: [eq, cmp].
note $SkAttemptPayload :: doc("event sk-attempt 'Attempt of a step': A worker attempts the step; the effect is presented with the step's derived key. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SkAppliedPayload :: SkAppliedPayload().
derive $SkAppliedPayload :: [eq, cmp].
note $SkAppliedPayload :: doc("event sk-applied 'Effect applied': The effect was applied for the first time under its key. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $SkAnsweredPayload :: SkAnsweredPayload().
derive $SkAnsweredPayload :: [eq, cmp].
note $SkAnsweredPayload :: doc("event sk-answered 'Effect answered from its key': The effect had been applied under the key, and the attempt is answered with the recorded result. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CiInvokedPayload :: CiInvokedPayload(capability: str).
derive $CiInvokedPayload :: [eq, cmp].
note $CiInvokedPayload :: doc("event ci-invoked 'Catalogue operation invoked': A caller invokes an operation of the catalogue that runs a contract. The payload says whether the caller holds the capability and a role that the contract requires. payload fields: [capability: string]; delivery: none; elapsed: False; domain: False").
type $CiAppliedPayload :: CiAppliedPayload().
derive $CiAppliedPayload :: [eq, cmp].
note $CiAppliedPayload :: doc("event ci-applied 'Catalogue operation applied': The operation was applied. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CiRefusedPayload :: CiRefusedPayload().
derive $CiRefusedPayload :: [eq, cmp].
note $CiRefusedPayload :: doc("event ci-refused 'Catalogue operation refused': The operation was refused with forbidden and nothing was changed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CchProposedOverlappingPayload :: CchProposedOverlappingPayload().
derive $CchProposedOverlappingPayload :: [eq, cmp].
note $CchProposedOverlappingPayload :: doc("event cch-proposed-overlapping 'Change proposed that reads the renamed field': A change that adds a dependent on the field is proposed from the current revision; its footprint overlaps the rename. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CchProposedDisjointPayload :: CchProposedDisjointPayload().
derive $CchProposedDisjointPayload :: [eq, cmp].
note $CchProposedDisjointPayload :: doc("event cch-proposed-disjoint 'Change proposed that reads another field': A change that adds a dependent on another field is proposed from the current revision; its footprint is disjoint from the rename. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CchRenameCommittedPayload :: CchRenameCommittedPayload().
derive $CchRenameCommittedPayload :: [eq, cmp].
note $CchRenameCommittedPayload :: doc("event cch-rename-committed 'Rename committed': A rename of the field commits and the revision rises. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CchDependentCommittedPayload :: CchDependentCommittedPayload().
derive $CchDependentCommittedPayload :: [eq, cmp].
note $CchDependentCommittedPayload :: doc("event cch-dependent-committed 'Dependent change committed': The proposed change that adds a dependent is submitted to commit. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DspRewriteBPayload :: DspRewriteBPayload().
derive $DspRewriteBPayload :: [eq, cmp].
note $DspRewriteBPayload :: doc("event dsp-rewrite-b 'First dependent rewritten': The rewrite of the first dependent of the split field completes. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DspRewriteCPayload :: DspRewriteCPayload().
derive $DspRewriteCPayload :: [eq, cmp].
note $DspRewriteCPayload :: doc("event dsp-rewrite-c 'Second dependent rewritten': The rewrite of the second dependent of the split field completes. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DspRewriteDPayload :: DspRewriteDPayload().
derive $DspRewriteDPayload :: [eq, cmp].
note $DspRewriteDPayload :: doc("event dsp-rewrite-d 'Joint dependent due': The rewrite of the entity that depends on both dependents is due. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RpnRemovalRequestedPayload :: RpnRemovalRequestedPayload().
derive $RpnRemovalRequestedPayload :: [eq, cmp].
note $RpnRemovalRequestedPayload :: doc("event rpn-removal-requested 'Removal requested': The owner asks to remove the old shape of an entity. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RpnDependentMigratedPayload :: RpnDependentMigratedPayload().
derive $RpnDependentMigratedPayload :: [eq, cmp].
note $RpnDependentMigratedPayload :: doc("event rpn-dependent-migrated 'Dependent migrated': The pinned dependent migrates to the new version and its pin ends. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RpnWindowClosedPayload :: RpnWindowClosedPayload().
derive $RpnWindowClosedPayload :: [eq, cmp].
note $RpnWindowClosedPayload :: doc("event rpn-window-closed 'Deprecation window closed': The deprecation window of the old shape closes. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $NreARenamedPayload :: NreARenamedPayload().
derive $NreARenamedPayload :: [eq, cmp].
note $NreARenamedPayload :: doc("event nre-a-renamed 'Entity renamed': The entity the dependent is bound to is renamed, and its former name is free. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $NreBCreatedPayload :: NreBCreatedPayload().
derive $NreBCreatedPayload :: [eq, cmp].
note $NreBCreatedPayload :: doc("event nre-b-created 'Another entity created': A different entity is created under the former name of the first. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $NreEvaluatedPayload :: NreEvaluatedPayload().
derive $NreEvaluatedPayload :: [eq, cmp].
note $NreEvaluatedPayload :: doc("event nre-evaluated 'Dependent evaluated': The dependent is evaluated and resolves what it is bound to. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SwbMigratedForwardPayload :: SwbMigratedForwardPayload().
derive $SwbMigratedForwardPayload :: [eq, cmp].
note $SwbMigratedForwardPayload :: doc("event swb-migrated-forward 'Dependent migrated forward': The dependent migrates to the new structural version. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SwbElementAddedPayload :: SwbElementAddedPayload().
derive $SwbElementAddedPayload :: [eq, cmp].
note $SwbElementAddedPayload :: doc("event swb-element-added 'Second element written': The dependent writes a second element in the new shape. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SwbSwitchBackRequestedPayload :: SwbSwitchBackRequestedPayload().
derive $SwbSwitchBackRequestedPayload :: [eq, cmp].
note $SwbSwitchBackRequestedPayload :: doc("event swb-switch-back-requested 'Switch back requested': The dependent is asked to go back to the earlier pinned version. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TwrTakeoverPayload :: TwrTakeoverPayload(writer: str).
derive $TwrTakeoverPayload :: [eq, cmp].
note $TwrTakeoverPayload :: doc("event twr-takeover 'A writer takes over the tenant':  payload fields: [writer: string]; delivery: none; elapsed: False; domain: False").
type $TwrLeaseGrantedPayload :: TwrLeaseGrantedPayload(epoch: u32, writer: str).
derive $TwrLeaseGrantedPayload :: [eq, cmp].
note $TwrLeaseGrantedPayload :: doc("event twr-lease-granted 'A lease is granted':  payload fields: [epoch: u32; writer: string]; delivery: none; elapsed: False; domain: False").
type $TwrIntentPayload :: TwrIntentPayload().
derive $TwrIntentPayload :: [eq, cmp].
note $TwrIntentPayload :: doc("event twr-intent 'An intent reaches the tenant's writer':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TwrDecidedPayload :: TwrDecidedPayload(writer: str).
derive $TwrDecidedPayload :: [eq, cmp].
note $TwrDecidedPayload :: doc("event twr-decided 'The writer decided a batch of intents':  payload fields: [writer: string]; delivery: none; elapsed: False; domain: False").
type $TwrAppendPayload :: TwrAppendPayload(epoch: u32, writer: str, count: u32, base: u32).
derive $TwrAppendPayload :: [eq, cmp].
note $TwrAppendPayload :: doc("event twr-append 'The writer appends a batch of intents': One write transaction of a batch: the epoch is the nonce of the generation the batch was decided on, and base the log position (revision) it was decided at. payload fields: [epoch: u32; writer: string; count: u32; base: u32]; delivery: none; elapsed: False; domain: False").
type $TwrAppendedPayload :: TwrAppendedPayload(writer: str, count: u32).
derive $TwrAppendedPayload :: [eq, cmp].
note $TwrAppendedPayload :: doc("event twr-appended 'The log made the batch durable':  payload fields: [writer: string; count: u32]; delivery: none; elapsed: False; domain: False").
type $TwrFencedPayload :: TwrFencedPayload(writer: str, length: u32, epoch: u32).
derive $TwrFencedPayload :: [eq, cmp].
note $TwrFencedPayload :: doc("event twr-fenced 'The log refused a superseded writer's append': The append names a nonce that is no longer the tenant's: another writer rotated it (took the tenant over), and nothing of the batch was written. The refusal names the generation the store found (its length and nonce), as the store's Conflict does. payload fields: [writer: string; length: u32; epoch: u32]; delivery: none; elapsed: False; domain: False").
type $TwrRepliedPayload :: TwrRepliedPayload(writer: str).
derive $TwrRepliedPayload :: [eq, cmp].
note $TwrRepliedPayload :: doc("event twr-replied 'The writer replied to the batch':  payload fields: [writer: string]; delivery: none; elapsed: False; domain: False").
type $TwrRoutePayload :: TwrRoutePayload(writer: str).
derive $TwrRoutePayload :: [eq, cmp].
note $TwrRoutePayload :: doc("event twr-route 'An intent is sent to the lease holder': The tenant's router sends an intent to the writer that holds the lease (TWR-011): only that writer decides it. payload fields: [writer: string]; delivery: none; elapsed: False; domain: False").
type $TwrRecoverPayload :: TwrRecoverPayload(writer: str).
derive $TwrRecoverPayload :: [eq, cmp].
note $TwrRecoverPayload :: doc("event twr-recover 'A new writer asks for the log': A writer that has taken the lease rebuilds the tenant's state by folding the log before it decides anything. payload fields: [writer: string]; delivery: none; elapsed: False; domain: False").
type $TwrLogStatePayload :: TwrLogStatePayload(writer: str, length: u32, epoch: u32, mine: u32).
derive $TwrLogStatePayload :: [eq, cmp].
note $TwrLogStatePayload :: doc("event twr-log-state 'The log's entries, folded': What a load of the tenant gives, abstracted to the number of entries the log holds (length), the nonce of its generation (epoch), and how many of the entries are the asking writer's own (mine): the journal entries of a batch are compared with the batch's own by content, so a writer can tell its entries from another writer's. payload fields: [writer: string; length: u32; epoch: u32; mine: u32]; delivery: none; elapsed: False; domain: False").
type $TwrLogLeasePayload :: TwrLogLeasePayload(epoch: u32).
derive $TwrLogLeasePayload :: [eq, cmp].
note $TwrLogLeasePayload :: doc("event twr-log-lease 'The log is told of a new lease': The lease authority tells the tenant's log the new epoch first; the log refuses appends of older epochs from then on. payload fields: [epoch: u32]; delivery: none; elapsed: False; domain: False").
type $TwrLogFencedPayload :: TwrLogFencedPayload(epoch: u32).
derive $TwrLogFencedPayload :: [eq, cmp].
note $TwrLogFencedPayload :: doc("event twr-log-fenced 'The log has the new lease': The log acknowledges a new epoch; only then is the new writer granted the lease. payload fields: [epoch: u32]; delivery: none; elapsed: False; domain: False").
type $TwrDurablePayload :: TwrDurablePayload(writer: str, count: u32).
derive $TwrDurablePayload :: [eq, cmp].
note $TwrDurablePayload :: doc("event twr-durable 'An entry becomes durable': The log's append of a batch reaches durable storage. payload fields: [writer: string; count: u32]; delivery: none; elapsed: False; domain: False").
type $UiViewReplyPayload :: UiViewReplyPayload(gen: u32, person: u32).
derive $UiViewReplyPayload :: [eq, cmp].
note $UiViewReplyPayload :: doc("event ui-view-reply 'View reply': The reply to a view request: the generation the request was sent in and the person the view was read for (0 for none). payload fields: [gen: u32; person: u32]; delivery: none; elapsed: False; domain: False").
type $RwChangePayload :: RwChangePayload(power: str, path: str).
derive $RwChangePayload :: [eq, cmp].
note $RwChangePayload :: doc("event rw-change 'Role widening proposed': A schema change by the author that adds a power to a role the author holds, on one path. payload fields: [power: string; path: string]; delivery: none; elapsed: False; domain: False").
type $RwAppliedPayload :: RwAppliedPayload().
derive $RwAppliedPayload :: [eq, cmp].
note $RwAppliedPayload :: doc("event rw-applied 'Role widening applied': The kernel accepted the change: the role grants the power. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RwRefusedPayload :: RwRefusedPayload().
derive $RwRefusedPayload :: [eq, cmp].
note $RwRefusedPayload :: doc("event rw-refused 'Role widening refused': The kernel refused the change: its author does not hold the power it adds. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AtRequestPayload :: AtRequestPayload(token: str, scope: str).
derive $AtRequestPayload :: [eq, cmp].
note $AtRequestPayload :: doc("event at-request 'Agent request': A request carrying an agent token: whether the token verifies (valid, expired, forged) and whether the operation is inside ceiling, grants and scope (in, out). payload fields: [token: string; scope: string]; delivery: none; elapsed: False; domain: False").
type $AtRevokePayload :: AtRevokePayload().
derive $AtRevokePayload :: [eq, cmp].
note $AtRevokePayload :: doc("event at-revoke 'Agent token revoked': The token's revocation reaches the gateway. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AtAppliedPayload :: AtAppliedPayload().
derive $AtAppliedPayload :: [eq, cmp].
note $AtAppliedPayload :: doc("event at-applied 'Agent operation applied': The kernel applied the operation as the agent acting for the person. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AtRefusedPayload :: AtRefusedPayload().
derive $AtRefusedPayload :: [eq, cmp].
note $AtRefusedPayload :: doc("event at-refused 'Agent request refused': The gateway or the kernel refused the request. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AtAuditedPayload :: AtAuditedPayload().
derive $AtAuditedPayload :: [eq, cmp].
note $AtAuditedPayload :: doc("event at-audited 'Agent refusal audited': The refusal is in the audit trail with the agent, the person and the reason, and without the token value. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SbScriptOutputPayload :: SbScriptOutputPayload(kind: str).
derive $SbScriptOutputPayload :: [eq, cmp].
note $SbScriptOutputPayload :: doc("event sb-script-output 'Tenant script output': What a tenant script returns to the browser kernel: a valid UI tree, an invalid one, garbage, or an intent inside or outside the person's permission. payload fields: [kind: string]; delivery: none; elapsed: False; domain: False").
type $SbTileRenderedPayload :: SbTileRenderedPayload().
derive $SbTileRenderedPayload :: [eq, cmp].
note $SbTileRenderedPayload :: doc("event sb-tile-rendered 'Script tile rendered': The browser kernel drew the script's tile. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SbTileErrorPayload :: SbTileErrorPayload().
derive $SbTileErrorPayload :: [eq, cmp].
note $SbTileErrorPayload :: doc("event sb-tile-error 'Script tile in error': The script's own tile shows an error. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SbIntentForwardedPayload :: SbIntentForwardedPayload().
derive $SbIntentForwardedPayload :: [eq, cmp].
note $SbIntentForwardedPayload :: doc("event sb-intent-forwarded 'Script intent forwarded': The browser kernel sent the script's intent to the server to be decided as the person. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SbScriptStartedPayload :: SbScriptStartedPayload().
derive $SbScriptStartedPayload :: [eq, cmp].
note $SbScriptStartedPayload :: doc("event sb-script-started 'Script run started': The browser kernel starts a tenant script in the sandbox worker. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SbScriptYieldedPayload :: SbScriptYieldedPayload().
derive $SbScriptYieldedPayload :: [eq, cmp].
note $SbScriptYieldedPayload :: doc("event sb-script-yielded 'Script yielded': The script returned within its limits. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SbScriptTimeoutPayload :: SbScriptTimeoutPayload().
derive $SbScriptTimeoutPayload :: [eq, cmp].
note $SbScriptTimeoutPayload :: doc("event sb-script-timeout 'Script hard timeout': The hard timeout of a script run fired. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SbWorkerTerminatedPayload :: SbWorkerTerminatedPayload().
derive $SbWorkerTerminatedPayload :: [eq, cmp].
note $SbWorkerTerminatedPayload :: doc("event sb-worker-terminated 'Sandbox worker terminated': The browser kernel terminated the sandbox worker of an overrunning script. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AdDecidePayload :: AdDecidePayload(decider: str).
derive $AdDecidePayload :: [eq, cmp].
note $AdDecidePayload :: doc("event ad-decide 'Approval decision asked': A principal decides an approval step: the decision reads the step and its revision. payload fields: [decider: string]; delivery: none; elapsed: False; domain: False").
type $AdWritePayload :: AdWritePayload(expected: u64).
derive $AdWritePayload :: [eq, cmp].
note $AdWritePayload :: doc("event ad-write 'Approval decision written': The write of a decision, carrying the revision its read saw. payload fields: [expected: u64]; delivery: none; elapsed: False; domain: False").
type $SrvJobFailedPayload :: SrvJobFailedPayload().
derive $SrvJobFailedPayload :: [eq, cmp].
note $SrvJobFailedPayload :: doc("event srv-job-failed 'Schedule job failed for good': The open job of a schedule exhausted its attempts or was cancelled. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SrvDefineSchedulePayload :: SrvDefineSchedulePayload().
derive $SrvDefineSchedulePayload :: [eq, cmp].
note $SrvDefineSchedulePayload :: doc("event srv-define-schedule 'Schedule defined again': A define-schedule of the schedule, unchanged or changed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RsSweepPayload :: RsSweepPayload().
derive $RsSweepPayload :: [eq, cmp].
note $RsSweepPayload :: doc("event rs-sweep 'Retention sweep job runs': One job of a tenant's retention chain: it deletes a batch of the records past their period. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RsHoldPlacedPayload :: RsHoldPlacedPayload(count: u64).
derive $RsHoldPlacedPayload :: [eq, cmp].
note $RsHoldPlacedPayload :: doc("event rs-hold-placed 'Hold placed during a sweep': A legal hold or a restriction covers some of the records due. payload fields: [count: u64]; delivery: none; elapsed: False; domain: False").
type $LhHoldPlacedPayload :: LhHoldPlacedPayload().
derive $LhHoldPlacedPayload :: [eq, cmp].
note $LhHoldPlacedPayload :: doc("event lh-hold-placed 'Legal hold placed': A legal hold names a record of the subject. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $LhHoldReleasedPayload :: LhHoldReleasedPayload().
derive $LhHoldReleasedPayload :: [eq, cmp].
note $LhHoldReleasedPayload :: doc("event lh-hold-released 'Legal hold released': The hold on the record is released. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $LhEraseRequestedPayload :: LhEraseRequestedPayload().
derive $LhEraseRequestedPayload :: [eq, cmp].
note $LhEraseRequestedPayload :: doc("event lh-erase-requested 'Erasure of the subject asked': An erasure of the subject that the held record belongs to. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WsrRoundPayload :: WsrRoundPayload().
derive $WsrRoundPayload :: [eq, cmp].
note $WsrRoundPayload :: doc("event wsr-round 'Request round': One round of a multi-round read through the resident store. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WsrCommitPayload :: WsrCommitPayload().
derive $WsrCommitPayload :: [eq, cmp].
note $WsrCommitPayload :: doc("event wsr-commit 'Commit by another handle': Another handle of the tenant commits, raising the generation. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WscCommitPayload :: WscCommitPayload().
derive $WscCommitPayload :: [eq, cmp].
note $WscCommitPayload :: doc("event wsc-commit 'Resident commit': The holder commits a change through the resident store. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WscReceiptPayload :: WscReceiptPayload().
derive $WscReceiptPayload :: [eq, cmp].
note $WscReceiptPayload :: doc("event wsc-receipt 'Commit receipt': The store confirms the commit. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WscReadPayload :: WscReadPayload().
derive $WscReadPayload :: [eq, cmp].
note $WscReadPayload :: doc("event wsc-read 'Resident read': A read of the entry the commit wrote. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WsbAdmitPayload :: WsbAdmitPayload(size: u64).
derive $WsbAdmitPayload :: [eq, cmp].
note $WsbAdmitPayload :: doc("event wsb-admit 'Entry admitted': An entry of the given size is to be made resident. payload fields: [size: u64]; delivery: none; elapsed: False; domain: False").
type $WsbEvictPayload :: WsbEvictPayload(pinned: u64, size: u64).
derive $WsbEvictPayload :: [eq, cmp].
note $WsbEvictPayload :: doc("event wsb-evict 'Victim chosen': The eviction policy names a victim. payload fields: [pinned: u64; size: u64]; delivery: none; elapsed: False; domain: False").
type $TlCommitPayload :: TlCommitPayload(fence: u64).
derive $TlCommitPayload :: [eq, cmp].
note $TlCommitPayload :: doc("event tl-commit 'Tenant file commit': A holder's counter-raising write, with the fence token of its lease. payload fields: [fence: u64]; delivery: none; elapsed: False; domain: False").
type $TlTakeoverPayload :: TlTakeoverPayload().
derive $TlTakeoverPayload :: [eq, cmp].
note $TlTakeoverPayload :: doc("event tl-takeover 'Lease taken over': The directory grants the lease to another holder, which writes a new fence token. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TlRenewedPayload :: TlRenewedPayload().
derive $TlRenewedPayload :: [eq, cmp].
note $TlRenewedPayload :: doc("event tl-renewed 'Lease renewed': The holder's renewal reaches it: the term ends 10 ticks later. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TlReadPayload :: TlReadPayload().
derive $TlReadPayload :: [eq, cmp].
note $TlReadPayload :: doc("event tl-read 'Resident read': A read the holder would answer from resident entries. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $QcRequestPayload :: QcRequestPayload(proc: str).
derive $QcRequestPayload :: [eq, cmp].
note $QcRequestPayload :: doc("event qc-request 'Call admitted': A call reaches a process that counts it against the window. payload fields: [proc: string]; delivery: none; elapsed: False; domain: False").
type $QcWritePayload :: QcWritePayload(proc: str, seen: u64).
derive $QcWritePayload :: [eq, cmp].
note $QcWritePayload :: doc("event qc-write 'Counter written': The process writes the counter it read. payload fields: [proc: string; seen: u64]; delivery: none; elapsed: False; domain: False").
type $FsScanFinishedPayload :: FsScanFinishedPayload(clean: u64).
derive $FsScanFinishedPayload :: [eq, cmp].
note $FsScanFinishedPayload :: doc("event fs-scan-finished 'Scan finished': The upload scanner records its result. payload fields: [clean: u64]; delivery: none; elapsed: False; domain: False").
type $FsDeliveryAskedPayload :: FsDeliveryAskedPayload().
derive $FsDeliveryAskedPayload :: [eq, cmp].
note $FsDeliveryAskedPayload :: doc("event fs-delivery-asked 'File delivery asked': A reader asks for the file. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $LecJobEndedPayload :: LecJobEndedPayload().
derive $LecJobEndedPayload :: [eq, cmp].
note $LecJobEndedPayload :: doc("event lec-job-ended 'Expiry job ended for good': The tenant's chained expiry job failed for good or was cancelled. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $LecExpireAskedPayload :: LecExpireAskedPayload().
derive $LecExpireAskedPayload :: [eq, cmp].
note $LecExpireAskedPayload :: doc("event lec-expire-asked 'Expire or declare-unit': An expire, or a declare-unit of a unit with an expiry. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $HemEmitPayload :: HemEmitPayload(id: u64).
derive $HemEmitPayload :: [eq, cmp].
note $HemEmitPayload :: doc("event hem-emit 'Host emit delivered': An event the Host emits, with its id. payload fields: [id: u64]; delivery: none; elapsed: False; domain: False").
type $SchChangeAskedPayload :: SchChangeAskedPayload(base: u64, overlaps: u64).
derive $SchChangeAskedPayload :: [eq, cmp].
note $SchChangeAskedPayload :: doc("event sch-change-asked 'Schema change asked': A schema change made from a base revision; overlaps is 1 when its footprint overlaps a change committed since. payload fields: [base: u64; overlaps: u64]; delivery: none; elapsed: False; domain: False").
type $AgrCallPayload :: AgrCallPayload().
derive $AgrCallPayload :: [eq, cmp].
note $AgrCallPayload :: doc("event agr-call 'Aggregate run asked': An anonymous aggregate-run from one source address. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $IvSignedInPayload :: IvSignedInPayload(verified: u64).
derive $IvSignedInPayload :: [eq, cmp].
note $IvSignedInPayload :: doc("event iv-signed-in 'Signed in': A sign-in of the invited person; verified is 1 when the method verified the address. payload fields: [verified: u64]; delivery: none; elapsed: False; domain: False").
type $IvRedeemPayload :: IvRedeemPayload().
derive $IvRedeemPayload :: [eq, cmp].
note $IvRedeemPayload :: doc("event iv-redeem 'Invitation redeemed': The invited person redeems the invitation. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $NpNoticePayload :: NpNoticePayload(topic: str).
derive $NpNoticePayload :: [eq, cmp].
note $NpNoticePayload :: doc("event np-notice 'Inbox notice': A notice for the person, with its topic. payload fields: [topic: string]; delivery: none; elapsed: False; domain: False").
type $QhNoticePayload :: QhNoticePayload().
derive $QhNoticePayload :: [eq, cmp].
note $QhNoticePayload :: doc("event qh-notice 'Notice in quiet hours': A notice for a person whose quiet hours end at tick 5. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $QhReleasePayload :: QhReleasePayload().
derive $QhReleasePayload :: [eq, cmp].
note $QhReleasePayload :: doc("event qh-release 'Quiet-hours release': The timer that releases held pushes. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsThemeStepPayload :: DsThemeStepPayload(passes: u64).
derive $DsThemeStepPayload :: [eq, cmp].
note $DsThemeStepPayload :: doc("event ds-theme-step 'Theme step': The owner defines or changes the theme; passes is 1 when the new derived set meets every deployed contrast pair. payload fields: [passes: u64]; delivery: none; elapsed: False; domain: False").
type $DsThemePairDeployedPayload :: DsThemePairDeployedPayload(storedPasses: u64).
derive $DsThemePairDeployedPayload :: [eq, cmp].
note $DsThemePairDeployedPayload :: doc("event ds-theme-pair-deployed 'Contrast pair deployed': A catalogue release adds a contrast pair; storedPasses is 1 when the stored set already meets it. payload fields: [storedPasses: u64]; delivery: none; elapsed: False; domain: False").
type $DsThemeDerivationUpgradedPayload :: DsThemeDerivationUpgradedPayload().
derive $DsThemeDerivationUpgradedPayload :: [eq, cmp].
note $DsThemeDerivationUpgradedPayload :: doc("event ds-theme-derivation-upgraded 'Derivation upgraded': The owner moves the theme to a new derivation version, which derives a new set from the stored seeds. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsThemeStepAcceptedPayload :: DsThemeStepAcceptedPayload().
derive $DsThemeStepAcceptedPayload :: [eq, cmp].
note $DsThemeStepAcceptedPayload :: doc("event ds-theme-step-accepted 'Theme step accepted': A new derived set is stored with its hash. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsThemeRefusedPayload :: DsThemeRefusedPayload().
derive $DsThemeRefusedPayload :: [eq, cmp].
note $DsThemeRefusedPayload :: doc("event ds-theme-refused 'Theme step refused': The step is refused with theme.contrast. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsThemeWarnedPayload :: DsThemeWarnedPayload().
derive $DsThemeWarnedPayload :: [eq, cmp].
note $DsThemeWarnedPayload :: doc("event ds-theme-warned 'Owner warned': The owner is told the stored theme fails a newly deployed pair; nothing is blocked. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsThemeSetRewrittenPayload :: DsThemeSetRewrittenPayload().
derive $DsThemeSetRewrittenPayload :: [eq, cmp].
note $DsThemeSetRewrittenPayload :: doc("event ds-theme-set-rewritten 'Stored set rewritten by a deployment': A deployment changed a stored theme: the defect D-DS-15 forbids. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsDraftWritePayload :: DsDraftWritePayload(expected: u64, agent: u64).
derive $DsDraftWritePayload :: [eq, cmp].
note $DsDraftWritePayload :: doc("event ds-draft-write 'Draft write': An agent writes a draft step, naming the revision it read. payload fields: [expected: u64; agent: u64]; delivery: none; elapsed: False; domain: False").
type $DsDraftWrittenPayload :: DsDraftWrittenPayload().
derive $DsDraftWrittenPayload :: [eq, cmp].
note $DsDraftWrittenPayload :: doc("event ds-draft-written 'Draft written': The write applied and the revision moved on. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsDraftRevisionMovedPayload :: DsDraftRevisionMovedPayload().
derive $DsDraftRevisionMovedPayload :: [eq, cmp].
note $DsDraftRevisionMovedPayload :: doc("event ds-draft-revision-moved 'Draft write refused': Refused with draft.revision-moved. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsDraftDiscardPayload :: DsDraftDiscardPayload().
derive $DsDraftDiscardPayload :: [eq, cmp].
note $DsDraftDiscardPayload :: doc("event ds-draft-discard 'Draft discarded': The builder discards a draft step. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsDraftPublishPayload :: DsDraftPublishPayload(base: u64).
derive $DsDraftPublishPayload :: [eq, cmp].
note $DsDraftPublishPayload :: doc("event ds-draft-publish 'Draft published': The owner publishes the draft, naming the installed version it was planned against. payload fields: [base: u64]; delivery: none; elapsed: False; domain: False").
type $DsDraftPublishedPayload :: DsDraftPublishedPayload().
derive $DsDraftPublishedPayload :: [eq, cmp].
note $DsDraftPublishedPayload :: doc("event ds-draft-published 'Draft installed': The draft is installed as the next product version. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsDraftBaseStalePayload :: DsDraftBaseStalePayload().
derive $DsDraftBaseStalePayload :: [eq, cmp].
note $DsDraftBaseStalePayload :: doc("event ds-draft-base-stale 'Publish refused': Refused with draft.base-stale. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsDraftPublishedOnMovedBasePayload :: DsDraftPublishedOnMovedBasePayload().
derive $DsDraftPublishedOnMovedBasePayload :: [eq, cmp].
note $DsDraftPublishedOnMovedBasePayload :: doc("event ds-draft-published-on-moved-base 'Draft installed over a moved base': The defect DS-132 forbids. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsDraftUpgradeInstalledPayload :: DsDraftUpgradeInstalledPayload().
derive $DsDraftUpgradeInstalledPayload :: [eq, cmp].
note $DsDraftUpgradeInstalledPayload :: doc("event ds-draft-upgrade-installed 'Product upgrade installed': Another upgrade of the product is installed while the draft is open. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsCcRequestPayload :: DsCcRequestPayload(cls: u64).
derive $DsCcRequestPayload :: [eq, cmp].
note $DsCcRequestPayload :: doc("event ds-cc-request 'Class part asked': A reader of an audience class asks for an interface part. payload fields: [cls: u64]; delivery: none; elapsed: False; domain: False").
type $DsCcClassPartServedPayload :: DsCcClassPartServedPayload().
derive $DsCcClassPartServedPayload :: [eq, cmp].
note $DsCcClassPartServedPayload :: doc("event ds-cc-class-part-served 'Class part left the gateway': The unnarrowed class part was sent to a browser: the defect DS-140 forbids. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsCcTeamChangedPayload :: DsCcTeamChangedPayload().
derive $DsCcTeamChangedPayload :: [eq, cmp].
note $DsCcTeamChangedPayload :: doc("event ds-cc-team-changed 'Team changed': A team membership or definition changes. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsCcGenerationNoticePayload :: DsCcGenerationNoticePayload(gen: u64).
derive $DsCcGenerationNoticePayload :: [eq, cmp].
note $DsCcGenerationNoticePayload :: doc("event ds-cc-generation-notice 'Generation notice': The raised access generation reaches the open browser. payload fields: [gen: u64]; delivery: none; elapsed: False; domain: False").
type $DsCcBrowserRefetchedPayload :: DsCcBrowserRefetchedPayload().
derive $DsCcBrowserRefetchedPayload :: [eq, cmp].
note $DsCcBrowserRefetchedPayload :: doc("event ds-cc-browser-refetched 'Browser read the manifest again': The browser purged its parts and read the manifest of the new generation. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsOvUpgradeRequestedPayload :: DsOvUpgradeRequestedPayload(failing: u64).
derive $DsOvUpgradeRequestedPayload :: [eq, cmp].
note $DsOvUpgradeRequestedPayload :: doc("event ds-ov-upgrade-requested 'Upgrade requested': The owner applies an upgrade; failing is the number of overlay entries it breaks. payload fields: [failing: u64]; delivery: none; elapsed: False; domain: False").
type $DsOvUpgradeAppliedPayload :: DsOvUpgradeAppliedPayload().
derive $DsOvUpgradeAppliedPayload :: [eq, cmp].
note $DsOvUpgradeAppliedPayload :: doc("event ds-ov-upgrade-applied 'Upgrade applied': The upgrade is installed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsOvUpgradeHeldPayload :: DsOvUpgradeHeldPayload().
derive $DsOvUpgradeHeldPayload :: [eq, cmp].
note $DsOvUpgradeHeldPayload :: doc("event ds-ov-upgrade-held 'Upgrade held for an overlay': The defect DS-153 forbids. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsOvOwnerNotifyPayload :: DsOvOwnerNotifyPayload().
derive $DsOvOwnerNotifyPayload :: [eq, cmp].
note $DsOvOwnerNotifyPayload :: doc("event ds-ov-owner-notify 'Orphan notice sent': The notice of orphaned overlay entries is sent to the owner and the author. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsOvOwnerNotifiedPayload :: DsOvOwnerNotifiedPayload().
derive $DsOvOwnerNotifiedPayload :: [eq, cmp].
note $DsOvOwnerNotifiedPayload :: doc("event ds-ov-owner-notified 'Owner notified': The owner has the list of orphans. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSiStartPayload :: DsSiStartPayload().
derive $DsSiStartPayload :: [eq, cmp].
note $DsSiStartPayload :: doc("event ds-si-start 'Staged install started': The owner approves a staged install of three stages. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSiStagePayload :: DsSiStagePayload(n: u64).
derive $DsSiStagePayload :: [eq, cmp].
note $DsSiStagePayload :: doc("event ds-si-stage 'Stage due': The job commits stage n. payload fields: [n: u64]; delivery: none; elapsed: False; domain: False").
type $DsSiResumePayload :: DsSiResumePayload().
derive $DsSiResumePayload :: [eq, cmp].
note $DsSiResumePayload :: doc("event ds-si-resume 'Owner resumes': The owner resumes a stopped job with step-up. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSiCompletePayload :: DsSiCompletePayload().
derive $DsSiCompletePayload :: [eq, cmp].
note $DsSiCompletePayload :: doc("event ds-si-complete 'Staged install complete': The last stage committed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSiOtherUpgradePayload :: DsSiOtherUpgradePayload().
derive $DsSiOtherUpgradePayload :: [eq, cmp].
note $DsSiOtherUpgradePayload :: doc("event ds-si-other-upgrade 'Another upgrade requested': Another upgrade of the same product is requested. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSiOtherRefusedPayload :: DsSiOtherRefusedPayload().
derive $DsSiOtherRefusedPayload :: [eq, cmp].
note $DsSiOtherRefusedPayload :: doc("event ds-si-other-refused 'Other upgrade refused': Refused with upgrade.in-progress. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSiOtherAppliedPayload :: DsSiOtherAppliedPayload().
derive $DsSiOtherAppliedPayload :: [eq, cmp].
note $DsSiOtherAppliedPayload :: doc("event ds-si-other-applied 'Other upgrade applied while staging': The defect DS-163 forbids. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSiAbandonPayload :: DsSiAbandonPayload().
derive $DsSiAbandonPayload :: [eq, cmp].
note $DsSiAbandonPayload :: doc("event ds-si-abandon 'Owner abandons': The owner abandons the staged install. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSiAbandonedPayload :: DsSiAbandonedPayload().
derive $DsSiAbandonedPayload :: [eq, cmp].
note $DsSiAbandonedPayload :: doc("event ds-si-abandoned 'Staged install abandoned': Everything the stages created is removed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsDrvRefusedPayload :: DsDrvRefusedPayload(inSeq: u64).
derive $DsDrvRefusedPayload :: [eq, cmp].
note $DsDrvRefusedPayload :: doc("event ds-drv-refused 'Draft write refused': The driver's write or upgrade is refused; inSeq is 1 inside a declared restructure sequence. payload fields: [inSeq: u64]; delivery: none; elapsed: False; domain: False").
type $DsDrvCheckPayload :: DsDrvCheckPayload().
derive $DsDrvCheckPayload :: [eq, cmp].
note $DsDrvCheckPayload :: doc("event ds-drv-check 'Budget check': The driver compares its count of refusals with its budget. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsDrvStoppedPayload :: DsDrvStoppedPayload().
derive $DsDrvStoppedPayload :: [eq, cmp].
note $DsDrvStoppedPayload :: doc("event ds-drv-stopped 'Driver stopped': The driver stops and reports. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsDrvSeqStepPayload :: DsDrvSeqStepPayload(last: u64).
derive $DsDrvSeqStepPayload :: [eq, cmp].
note $DsDrvSeqStepPayload :: doc("event ds-drv-seq-step 'Sequence step': The driver applies the next step of a restructure sequence; last is 1 for the contract step. payload fields: [last: u64]; delivery: none; elapsed: False; domain: False").
type $DsDrvSequenceCompletePayload :: DsDrvSequenceCompletePayload().
derive $DsDrvSequenceCompletePayload :: [eq, cmp].
note $DsDrvSequenceCompletePayload :: doc("event ds-drv-sequence-complete 'Sequence complete': The restructure sequence reached its contract step. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsPubRequestPayload :: DsPubRequestPayload(key: u64).
derive $DsPubRequestPayload :: [eq, cmp].
note $DsPubRequestPayload :: doc("event ds-pub-request 'Publish requested': The owner publishes a revision with an idempotency key. payload fields: [key: u64]; delivery: none; elapsed: False; domain: False").
type $DsPubCommitPayload :: DsPubCommitPayload().
derive $DsPubCommitPayload :: [eq, cmp].
note $DsPubCommitPayload :: doc("event ds-pub-commit 'Publish commits': The planned diff is committed against the current schema version. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsPubSchemaChangedPayload :: DsPubSchemaChangedPayload(alters: u64).
derive $DsPubSchemaChangedPayload :: [eq, cmp].
note $DsPubSchemaChangedPayload :: doc("event ds-pub-schema-changed 'Schema changed': A concurrent schema change commits; alters is 1 when it changes the planned diff. payload fields: [alters: u64]; delivery: none; elapsed: False; domain: False").
type $DsPubAppliedPayload :: DsPubAppliedPayload().
derive $DsPubAppliedPayload :: [eq, cmp].
note $DsPubAppliedPayload :: doc("event ds-pub-applied 'Revision applied': The revision is installed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsPubReplayedPayload :: DsPubReplayedPayload().
derive $DsPubReplayedPayload :: [eq, cmp].
note $DsPubReplayedPayload :: doc("event ds-pub-replayed 'Publish replayed': A repeated request with the same key returns the first result. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsPubBaseMovedPayload :: DsPubBaseMovedPayload().
derive $DsPubBaseMovedPayload :: [eq, cmp].
note $DsPubBaseMovedPayload :: doc("event ds-pub-base-moved 'Publish refused': Refused with product.base-moved. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsPubAppliedChangedDiffPayload :: DsPubAppliedChangedDiffPayload().
derive $DsPubAppliedChangedDiffPayload :: [eq, cmp].
note $DsPubAppliedChangedDiffPayload :: doc("event ds-pub-applied-changed-diff 'Changed diff applied': The defect DS-169 forbids: a diff that changed after the owner approved it was installed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsDsetNextPayload :: DsDsetNextPayload().
derive $DsDsetNextPayload :: [eq, cmp].
note $DsDsetNextPayload :: doc("event ds-dset-next 'Next draft-set step': The draft set applies its next step. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSkFloorNoticePayload :: DsSkFloorNoticePayload().
derive $DsSkFloorNoticePayload :: [eq, cmp].
note $DsSkFloorNoticePayload :: doc("event ds-sk-floor-notice 'Floor notice': The page hears that its audience floor moved (a role change, counted as narrowing). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSkManifestFetchPayload :: DsSkManifestFetchPayload().
derive $DsSkManifestFetchPayload :: [eq, cmp].
note $DsSkManifestFetchPayload :: doc("event ds-sk-manifest-fetch 'Manifest read': The page reads the new manifest. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSkDrawPayload :: DsSkDrawPayload().
derive $DsSkDrawPayload :: [eq, cmp].
note $DsSkDrawPayload :: doc("event ds-sk-draw 'Page drawn': The page draws from the parts it holds. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSkPartPayload :: DsSkPartPayload(m: u64).
derive $DsSkPartPayload :: [eq, cmp].
note $DsSkPartPayload :: doc("event ds-sk-part 'Part arrives': A part arrives that needs catalogue minor m. payload fields: [m: u64]; delivery: none; elapsed: False; domain: False").
type $DsSkReloadNoticePayload :: DsSkReloadNoticePayload().
derive $DsSkReloadNoticePayload :: [eq, cmp].
note $DsSkReloadNoticePayload :: doc("event ds-sk-reload-notice 'Reload notice': The part needs a newer shell; the reload notice is shown. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSkDrawnMismatchPayload :: DsSkDrawnMismatchPayload().
derive $DsSkDrawnMismatchPayload :: [eq, cmp].
note $DsSkDrawnMismatchPayload :: doc("event ds-sk-drawn-mismatch 'Part drawn by a shell that does not know it': The defect DS-173 forbids. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsSkRollbackPayload :: DsSkRollbackPayload().
derive $DsSkRollbackPayload :: [eq, cmp].
note $DsSkRollbackPayload :: doc("event ds-sk-rollback 'Shell rollback': The shell is rolled back and finds an older stored part. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsMjWarningOpenedPayload :: DsMjWarningOpenedPayload().
derive $DsMjWarningOpenedPayload :: [eq, cmp].
note $DsMjWarningOpenedPayload :: doc("event ds-mj-warning-opened 'Warning opened': A builder opens the warning of the coming rendering major. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsMjOwnerMailedPayload :: DsMjOwnerMailedPayload().
derive $DsMjOwnerMailedPayload :: [eq, cmp].
note $DsMjOwnerMailedPayload :: doc("event ds-mj-owner-mailed 'Owner mailed': The owner is mailed the warning. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsMjMoveRequestedPayload :: DsMjMoveRequestedPayload().
derive $DsMjMoveRequestedPayload :: [eq, cmp].
note $DsMjMoveRequestedPayload :: doc("event ds-mj-move-requested 'Move requested': The move to the new major is requested, by the owner or at the end-of-support date. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsMjMovedPayload :: DsMjMovedPayload().
derive $DsMjMovedPayload :: [eq, cmp].
note $DsMjMovedPayload :: doc("event ds-mj-moved 'Tenant moved': The tenant moved to the new rendering major. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsMjMigrationRunPayload :: DsMjMigrationRunPayload().
derive $DsMjMigrationRunPayload :: [eq, cmp].
note $DsMjMigrationRunPayload :: doc("event ds-mj-migration-run 'Major migration run': One major's migration runs. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsPwGesturePayload :: DsPwGesturePayload(rank: u64, ok: u64).
derive $DsPwGesturePayload :: [eq, cmp].
note $DsPwGesturePayload :: doc("event ds-pw-gesture 'Gesture': The person drops a row at a rank; ok is 1 when the server will accept the write. payload fields: [rank: u64; ok: u64]; delivery: none; elapsed: False; domain: False").
type $DsPwWriteSentPayload :: DsPwWriteSentPayload(rank: u64, ok: u64).
derive $DsPwWriteSentPayload :: [eq, cmp].
note $DsPwWriteSentPayload :: doc("event ds-pw-write-sent 'Write sent': The kernel sends the operation the gesture names. payload fields: [rank: u64; ok: u64]; delivery: none; elapsed: False; domain: False").
type $DsPwReceiptPayload :: DsPwReceiptPayload(rank: u64).
derive $DsPwReceiptPayload :: [eq, cmp].
note $DsPwReceiptPayload :: doc("event ds-pw-receipt 'Write receipt': The server accepted the write. payload fields: [rank: u64]; delivery: none; elapsed: False; domain: False").
type $DsPwRefusedPayload :: DsPwRefusedPayload().
derive $DsPwRefusedPayload :: [eq, cmp].
note $DsPwRefusedPayload :: doc("event ds-pw-refused 'Write refused': The server refused the write. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsWzStepPayload :: DsWzStepPayload().
derive $DsWzStepPayload :: [eq, cmp].
note $DsWzStepPayload :: doc("event ds-wz-step 'Wizard step': The person completes a wizard step. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsWzBackPayload :: DsWzBackPayload().
derive $DsWzBackPayload :: [eq, cmp].
note $DsWzBackPayload :: doc("event ds-wz-back 'Wizard back': The person goes back a step; step outputs are kept. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsWzSubmitPayload :: DsWzSubmitPayload().
derive $DsWzSubmitPayload :: [eq, cmp].
note $DsWzSubmitPayload :: doc("event ds-wz-submit 'Wizard submitted': The wizard is submitted. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsWzIdlePayload :: DsWzIdlePayload().
derive $DsWzIdlePayload :: [eq, cmp].
note $DsWzIdlePayload :: doc("event ds-wz-idle 'Session idle': The idle session lifetime passes. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TgTogglePayload :: TgTogglePayload(snap: u64).
derive $TgTogglePayload :: [eq, cmp].
note $TgTogglePayload :: doc("event tg-toggle 'Toggle invoked': A person toggles a reaction, deciding on a snapshot of version snap. payload fields: [snap: u64]; delivery: none; elapsed: False; domain: False").
type $TgConflictPayload :: TgConflictPayload().
derive $TgConflictPayload :: [eq, cmp].
note $TgConflictPayload :: doc("event tg-conflict 'Toggle conflict': The commit found the version moved and refused with a conflict. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TgRetriedPayload :: TgRetriedPayload().
derive $TgRetriedPayload :: [eq, cmp].
note $TgRetriedPayload :: doc("event tg-retried 'Toggle retried': The loser decides again on the current snapshot. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $LdgPostAddPayload :: LdgPostAddPayload(ref: u64).
derive $LdgPostAddPayload :: [eq, cmp].
note $LdgPostAddPayload :: doc("event ldg-post-add 'Addition posted': A posting adds one under a daily cap that counts additions; ref names the posting. payload fields: [ref: u64]; delivery: none; elapsed: False; domain: False").
type $LdgCapRefusedPayload :: LdgCapRefusedPayload().
derive $LdgCapRefusedPayload :: [eq, cmp].
note $LdgCapRefusedPayload :: doc("event ldg-cap-refused 'Addition refused by the cap': The cap of additions for the period is reached. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $LdgReversePayload :: LdgReversePayload(ref: u64).
derive $LdgReversePayload :: [eq, cmp].
note $LdgReversePayload :: doc("event ldg-reverse 'Reversal': A reversal of the posting ref. payload fields: [ref: u64]; delivery: none; elapsed: False; domain: False").
type $LdgReverseRefusedPayload :: LdgReverseRefusedPayload().
derive $LdgReverseRefusedPayload :: [eq, cmp].
note $LdgReverseRefusedPayload :: doc("event ldg-reverse-refused 'Reversal refused': Refused with already-reversed or transaction-not-found. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsCfWritePayload :: DsCfWritePayload(value: u64).
derive $DsCfWritePayload :: [eq, cmp].
note $DsCfWritePayload :: doc("event ds-cf-write 'Input written': A write changes an input of the computed field, on the record or a referenced record. payload fields: [value: u64]; delivery: none; elapsed: False; domain: False").
type $DsCfTickPayload :: DsCfTickPayload(minute: u64, changes: u64).
derive $DsCfTickPayload :: [eq, cmp].
note $DsCfTickPayload :: doc("event ds-cf-tick 'Clock tick': A minute passes; changes is 1 when the time-dependent value would change at this minute. payload fields: [minute: u64; changes: u64]; delivery: none; elapsed: False; domain: False").
type $DsCrjIntervalPayload :: DsCrjIntervalPayload().
derive $DsCrjIntervalPayload :: [eq, cmp].
note $DsCrjIntervalPayload :: doc("event ds-crj-interval 'Refresh interval': The job's interval comes round. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsCrjBatchPayload :: DsCrjBatchPayload(n: u64).
derive $DsCrjBatchPayload :: [eq, cmp].
note $DsCrjBatchPayload :: doc("event ds-crj-batch 'Refresh batch': The job submits refresh-computed from cursor n. payload fields: [n: u64]; delivery: none; elapsed: False; domain: False").
type $DsCrjBatchDonePayload :: DsCrjBatchDonePayload(n: u64).
derive $DsCrjBatchDonePayload :: [eq, cmp].
note $DsCrjBatchDonePayload :: doc("event ds-crj-batch-done 'Refresh batch done': A batch from cursor n finished. payload fields: [n: u64]; delivery: none; elapsed: False; domain: False").
type $DsCrjCompletePayload :: DsCrjCompletePayload().
derive $DsCrjCompletePayload :: [eq, cmp].
note $DsCrjCompletePayload :: doc("event ds-crj-complete 'Refresh pass complete': The cursor reached the end: more is false. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $DsCrjRecordWrittenUnchangedPayload :: DsCrjRecordWrittenUnchangedPayload().
derive $DsCrjRecordWrittenUnchangedPayload :: [eq, cmp].
note $DsCrjRecordWrittenUnchangedPayload :: doc("event ds-crj-record-written-unchanged 'Unchanged value written': The defect QRY-3169 forbids. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigWritePayload :: MigWritePayload(v: u64).
derive $MigWritePayload :: [eq, cmp].
note $MigWritePayload :: doc("event mig-write 'Live write': The product writes value v to the field being restructured. payload fields: [v: u64]; delivery: none; elapsed: False; domain: False").
type $MigCopyBatchPayload :: MigCopyBatchPayload().
derive $MigCopyBatchPayload :: [eq, cmp].
note $MigCopyBatchPayload :: doc("event mig-copy-batch 'Copy batch': The migration job copies a batch from the old field to the new. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigMigrationWritePayload :: MigMigrationWritePayload().
derive $MigMigrationWritePayload :: [eq, cmp].
note $MigMigrationWritePayload :: doc("event mig-migration-write 'Migration write event': The event a migration write emits, of kind migration. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigRecordChangedPayload :: MigRecordChangedPayload().
derive $MigRecordChangedPayload :: [eq, cmp].
note $MigRecordChangedPayload :: doc("event mig-record-changed 'Record changed': The event an ordinary write emits. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigReportPayload :: MigReportPayload().
derive $MigReportPayload :: [eq, cmp].
note $MigReportPayload :: doc("event mig-report 'Copy report': The job reports the copy complete at the current sequence. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigSegmentRewrittenPayload :: MigSegmentRewrittenPayload().
derive $MigSegmentRewrittenPayload :: [eq, cmp].
note $MigSegmentRewrittenPayload :: doc("event mig-segment-rewritten 'Segments rewritten': Segment predicates naming the old field are rewritten. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigRebindPayload :: MigRebindPayload().
derive $MigRebindPayload :: [eq, cmp].
note $MigRebindPayload :: doc("event mig-rebind 'Rebind requested': The owner asks for the rebind commit. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigReboundPayload :: MigReboundPayload().
derive $MigReboundPayload :: [eq, cmp].
note $MigReboundPayload :: doc("event mig-rebound 'Rebound': Readers and writers now use the new field. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigRebindRefusedPayload :: MigRebindRefusedPayload().
derive $MigRebindRefusedPayload :: [eq, cmp].
note $MigRebindRefusedPayload :: doc("event mig-rebind-refused 'Rebind refused': Refused with migration.not-ready. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigReboundEarlyPayload :: MigReboundEarlyPayload().
derive $MigReboundEarlyPayload :: [eq, cmp].
note $MigReboundEarlyPayload :: doc("event mig-rebound-early 'Rebound before the report': The defect MIG-661 forbids. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigContractPayload :: MigContractPayload().
derive $MigContractPayload :: [eq, cmp].
note $MigContractPayload :: doc("event mig-contract 'Contract': The old field is removed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigContractedPayload :: MigContractedPayload().
derive $MigContractedPayload :: [eq, cmp].
note $MigContractedPayload :: doc("event mig-contracted 'Contracted': The old field is gone. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigFreezePayload :: MigFreezePayload().
derive $MigFreezePayload :: [eq, cmp].
note $MigFreezePayload :: doc("event mig-freeze 'Field frozen': The rebind is too large; the old field is frozen instead. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigFrozenRefusedPayload :: MigFrozenRefusedPayload().
derive $MigFrozenRefusedPayload :: [eq, cmp].
note $MigFrozenRefusedPayload :: doc("event mig-frozen-refused 'Frozen write refused': A changed value for a frozen field is refused with field.frozen. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigFrozenChangeAcceptedPayload :: MigFrozenChangeAcceptedPayload().
derive $MigFrozenChangeAcceptedPayload :: [eq, cmp].
note $MigFrozenChangeAcceptedPayload :: doc("event mig-frozen-change-accepted 'Frozen field changed': The defect MIG-662 forbids. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigTriggerFiredPayload :: MigTriggerFiredPayload().
derive $MigTriggerFiredPayload :: [eq, cmp].
note $MigTriggerFiredPayload :: doc("event mig-trigger-fired 'Trigger fired': A tenant trigger ran on a record change. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $MigTriggerFiredOnMigrationPayload :: MigTriggerFiredOnMigrationPayload().
derive $MigTriggerFiredOnMigrationPayload :: [eq, cmp].
note $MigTriggerFiredOnMigrationPayload :: doc("event mig-trigger-fired-on-migration 'Trigger fired on a migration write': The defect MIG-660 forbids. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FbcOptedInPayload :: FbcOptedInPayload().
derive $FbcOptedInPayload :: [eq, cmp].
note $FbcOptedInPayload :: doc("event fbc-opted-in 'Device opted in to offline data': The realm allows keeping data usable offline beyond a session and this device opted in. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FbcChangedPayload :: FbcChangedPayload().
derive $FbcChangedPayload :: [eq, cmp].
note $FbcChangedPayload :: doc("event fbc-changed 'Server change affecting a browser copy': An erasure, correction or restriction of a value the browser holds, or the reader's loss of permission to read it, commits at the server. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FbcNoticePayload :: FbcNoticePayload().
derive $FbcNoticePayload :: [eq, cmp].
note $FbcNoticePayload :: doc("event fbc-notice 'Notice to the browser': The gateway tells a connected browser that keys it holds changed (a frame, a floor or a new erasure epoch). no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $FbcOfflinePayload :: FbcOfflinePayload().
derive $FbcOfflinePayload :: [eq, cmp].
note $FbcOfflinePayload :: doc("event fbc-offline 'Browser goes offline': The browser loses its connection. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FbcOnlinePayload :: FbcOnlinePayload().
derive $FbcOnlinePayload :: [eq, cmp].
note $FbcOnlinePayload :: doc("event fbc-online 'Browser connects': The browser connects again; the first answer carries the current stamp, floor and erasure epochs. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FbcIdleLifetimePassedPayload :: FbcIdleLifetimePassedPayload().
derive $FbcIdleLifetimePassedPayload :: [eq, cmp].
note $FbcIdleLifetimePassedPayload :: doc("event fbc-idle-lifetime-passed 'Idle session lifetime passes': The realm's idle session lifetime passes with no contact: the worker ends the session locally and drops its key unless the device opted in. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FbcDrawPayload :: FbcDrawPayload().
derive $FbcDrawPayload :: [eq, cmp].
note $FbcDrawPayload :: doc("event fbc-draw 'Browser draws the copy': The page draws the cached value. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FbcDrawnPayload :: FbcDrawnPayload().
derive $FbcDrawnPayload :: [eq, cmp].
note $FbcDrawnPayload :: doc("event fbc-drawn 'Copy drawn': The cached value was drawn. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FnpCommitDeferredPayload :: FnpCommitDeferredPayload().
derive $FnpCommitDeferredPayload :: [eq, cmp].
note $FnpCommitDeferredPayload :: doc("event fnp-commit-deferred 'Commit to a followed type deferred': A commit to an object type that a view's policies follow is held for the connection's coalescing window. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FnpHeartbeatDuePayload :: FnpHeartbeatDuePayload().
derive $FnpHeartbeatDuePayload :: [eq, cmp].
note $FnpHeartbeatDuePayload :: doc("event fnp-heartbeat-due 'Heartbeat due': The connection's heartbeat interval passes. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FnpWindowEndPayload :: FnpWindowEndPayload().
derive $FnpWindowEndPayload :: [eq, cmp].
note $FnpWindowEndPayload :: doc("event fnp-window-end 'Coalescing window ends': The connection's coalescing window ends and the deferred types are sent. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FnpFramePayload :: FnpFramePayload().
derive $FnpFramePayload :: [eq, cmp].
note $FnpFramePayload :: doc("event fnp-frame 'Frame sent': A frame on the live connection. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FfsOriginalPayload :: FfsOriginalPayload().
derive $FfsOriginalPayload :: [eq, cmp].
note $FfsOriginalPayload :: doc("event ffs-original 'Original submission arrives': The first submission of a queued write under its idempotency key reaches the gateway. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FfsLookupPayload :: FfsLookupPayload().
derive $FfsLookupPayload :: [eq, cmp].
note $FfsLookupPayload :: doc("event ffs-lookup 'Lookup of the key': The client, which had no answer, asks whether the key committed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FfsLookupNotFoundPayload :: FfsLookupNotFoundPayload().
derive $FfsLookupNotFoundPayload :: [eq, cmp].
note $FfsLookupNotFoundPayload :: doc("event ffs-lookup-not-found 'Key not committed': The lookup answers that the key did not commit; the client resends the write under a new key. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FfsRefusedPayload :: FfsRefusedPayload().
derive $FfsRefusedPayload :: [eq, cmp].
note $FfsRefusedPayload :: doc("event ffs-refused 'Original refused': The original submission is refused because a lookup fenced its key. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FtoServedPayload :: FtoServedPayload().
derive $FtoServedPayload :: [eq, cmp].
note $FtoServedPayload :: doc("event fto-served 'Answer served': The gateway answers a client with the tenant's current epoch tag and ordinal. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FtoSnapshotPayload :: FtoSnapshotPayload().
derive $FtoSnapshotPayload :: [eq, cmp].
note $FtoSnapshotPayload :: doc("event fto-snapshot 'Snapshot taken': A snapshot of the tenant is taken. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FtoRotatedPayload :: FtoRotatedPayload().
derive $FtoRotatedPayload :: [eq, cmp].
note $FtoRotatedPayload :: doc("event fto-rotated 'Epoch nonce rotated': A lease acquisition, re-creation or import rotates the tenant's epoch nonce. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FtoRestoredPayload :: FtoRestoredPayload().
derive $FtoRestoredPayload :: [eq, cmp].
note $FtoRestoredPayload :: doc("event fto-restored 'Tenant restored': The tenant is restored from its snapshot, which rotates the epoch nonce. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FeoReadStartPayload :: FeoReadStartPayload().
derive $FeoReadStartPayload :: [eq, cmp].
note $FeoReadStartPayload :: doc("event feo-read-start 'Read starts': A read that opens a sealed field begins. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FeoReadOpenPayload :: FeoReadOpenPayload().
derive $FeoReadOpenPayload :: [eq, cmp].
note $FeoReadOpenPayload :: doc("event feo-read-open 'Read opens the field': The read's second step: it opens the field (or, under the defect, reads the epochs). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FeoReplyPayload :: FeoReplyPayload().
derive $FeoReplyPayload :: [eq, cmp].
note $FeoReplyPayload :: doc("event feo-reply 'Reply sent': The read answers with the value it opened and its stamp. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FeoKeyDestroyedPayload :: FeoKeyDestroyedPayload().
derive $FeoKeyDestroyedPayload :: [eq, cmp].
note $FeoKeyDestroyedPayload :: doc("event feo-key-destroyed 'Key destroyed': The subject's key is destroyed and the erasure epoch of its types raised (FE-029). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FqNetDownPayload :: FqNetDownPayload().
derive $FqNetDownPayload :: [eq, cmp].
note $FqNetDownPayload :: doc("event fq-net-down 'Network down': The browser loses its connection. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FqNetUpPayload :: FqNetUpPayload().
derive $FqNetUpPayload :: [eq, cmp].
note $FqNetUpPayload :: doc("event fq-net-up 'Network up': The browser connects again. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FqDrainPayload :: FqDrainPayload().
derive $FqDrainPayload :: [eq, cmp].
note $FqDrainPayload :: doc("event fq-drain 'Leader drains the queue': The leader tab looks at the queue and sends what may be sent. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FqSendPayload :: FqSendPayload(key: u32).
derive $FqSendPayload :: [eq, cmp].
note $FqSendPayload :: doc("event fq-send 'Queued write sent': A queued create sent under an idempotency key. payload fields: [key: u32]; delivery: none; elapsed: False; domain: False").
type $FqReplyPayload :: FqReplyPayload(key: u32).
derive $FqReplyPayload :: [eq, cmp].
note $FqReplyPayload :: doc("event fq-reply 'Reply to a queued write': The gateway's answer to a queued write, with the receipt of the committed write. payload fields: [key: u32]; delivery: none; elapsed: False; domain: False").
type $FqRefusedPayload :: FqRefusedPayload().
derive $FqRefusedPayload :: [eq, cmp].
note $FqRefusedPayload :: doc("event fq-refused 'Queued write refused': The gateway refuses a submission under a fenced key. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FqTimeoutPayload :: FqTimeoutPayload().
derive $FqTimeoutPayload :: [eq, cmp].
note $FqTimeoutPayload :: doc("event fq-timeout 'No answer in time': The queued write's deadline passes with no answer. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FqLookupPayload :: FqLookupPayload(key: u32).
derive $FqLookupPayload :: [eq, cmp].
note $FqLookupPayload :: doc("event fq-lookup 'Lookup by key': The client asks whether the write's key committed. payload fields: [key: u32]; delivery: none; elapsed: False; domain: False").
type $FqLookupFoundPayload :: FqLookupFoundPayload().
derive $FqLookupFoundPayload :: [eq, cmp].
note $FqLookupFoundPayload :: doc("event fq-lookup-found 'Key committed': The lookup finds the key committed and returns the receipt. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FqLookupNotFoundPayload :: FqLookupNotFoundPayload().
derive $FqLookupNotFoundPayload :: [eq, cmp].
note $FqLookupNotFoundPayload :: doc("event fq-lookup-not-found 'Key not committed': The lookup finds the key not committed and fences it. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FqReloadedPayload :: FqReloadedPayload().
derive $FqReloadedPayload :: [eq, cmp].
note $FqReloadedPayload :: doc("event fq-reloaded 'Tab reloaded mid-send': The leader tab reloads after sending; what it held in memory is lost, what it wrote to IndexedDB is kept. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FqConfirmedPayload :: FqConfirmedPayload().
derive $FqConfirmedPayload :: [eq, cmp].
note $FqConfirmedPayload :: doc("event fq-confirmed 'Create confirmed': The queued create has its receipt and the real id. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FqDepSendPayload :: FqDepSendPayload().
derive $FqDepSendPayload :: [eq, cmp].
note $FqDepSendPayload :: doc("event fq-dep-send 'Dependent write sent': The queued update that depends on the create is sent. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FtlTabOpenedPayload :: FtlTabOpenedPayload(tab: u32).
derive $FtlTabOpenedPayload :: [eq, cmp].
note $FtlTabOpenedPayload :: doc("event ftl-tab-opened 'Tab opened': A tab of the principal opens and asks for the partition's Web Lock. payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FtlLockRequestPayload :: FtlLockRequestPayload(tab: u32, steal: u32).
derive $FtlLockRequestPayload :: [eq, cmp].
note $FtlLockRequestPayload :: doc("event ftl-lock-request 'Web Lock requested': A tab requests the exclusive lock, or steals it. payload fields: [tab: u32; steal: u32]; delivery: none; elapsed: False; domain: False").
type $FtlGrantedPayload :: FtlGrantedPayload(tab: u32).
derive $FtlGrantedPayload :: [eq, cmp].
note $FtlGrantedPayload :: doc("event ftl-granted 'Web Lock granted': The browser grants the lock to a tab. payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FtlLostPayload :: FtlLostPayload(tab: u32).
derive $FtlLostPayload :: [eq, cmp].
note $FtlLostPayload :: doc("event ftl-lost 'Web Lock lost': The lock was stolen from a tab. payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FtlFreezePayload :: FtlFreezePayload(tab: u32).
derive $FtlFreezePayload :: [eq, cmp].
note $FtlFreezePayload :: doc("event ftl-freeze 'Tab frozen': The browser freezes a tab. payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FtlThawPayload :: FtlThawPayload(tab: u32).
derive $FtlThawPayload :: [eq, cmp].
note $FtlThawPayload :: doc("event ftl-thaw 'Tab thawed': A frozen tab resumes. payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FtlClosePayload :: FtlClosePayload(tab: u32).
derive $FtlClosePayload :: [eq, cmp].
note $FtlClosePayload :: doc("event ftl-close 'Tab closed': A tab closes; the browser releases a lock it held. payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FtlHeartbeatStalePayload :: FtlHeartbeatStalePayload(tab: u32).
derive $FtlHeartbeatStalePayload :: [eq, cmp].
note $FtlHeartbeatStalePayload :: doc("event ftl-heartbeat-stale 'Leader heartbeat stale': A follower's check finds that it has heard no beat of the leader on the principal's BroadcastChannel for longer than the bound. payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FtlSteppedDownPayload :: FtlSteppedDownPayload(tab: u32).
derive $FtlSteppedDownPayload :: [eq, cmp].
note $FtlSteppedDownPayload :: doc("event ftl-stepped-down 'Tab stepped down': A tab that led stops leading and closes its socket. payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FtlLeadingPayload :: FtlLeadingPayload().
derive $FtlLeadingPayload :: [eq, cmp].
note $FtlLeadingPayload :: doc("event ftl-leading 'Tab starts leading': A tab takes the lead and opens the live connection. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FtlNotLeadingPayload :: FtlNotLeadingPayload().
derive $FtlNotLeadingPayload :: [eq, cmp].
note $FtlNotLeadingPayload :: doc("event ftl-not-leading 'Tab stops leading': A leading tab stops acting as leader: it lost the lock, was frozen or closed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FtlDrainDuePayload :: FtlDrainDuePayload().
derive $FtlDrainDuePayload :: [eq, cmp].
note $FtlDrainDuePayload :: doc("event ftl-drain-due 'Leader work due': The point at which the leader drains the queue and writes its heartbeat; a tab that believes it leads acts. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FtlLeaderActsPayload :: FtlLeaderActsPayload(tab: u32).
derive $FtlLeaderActsPayload :: [eq, cmp].
note $FtlLeaderActsPayload :: doc("event ftl-leader-acts 'Tab acts as leader': A tab sends from the queue and writes the heartbeat as the leader. payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FcrSessionReadPayload :: FcrSessionReadPayload(authenticated: u32).
derive $FcrSessionReadPayload :: [eq, cmp].
note $FcrSessionReadPayload :: doc("event fcr-session-read 'Session read': The page reads /api/session. payload fields: [authenticated: u32]; delivery: none; elapsed: False; domain: False").
type $FcrRouteEnteredPayload :: FcrRouteEnteredPayload(guarded: u32).
derive $FcrRouteEnteredPayload :: [eq, cmp].
note $FcrRouteEnteredPayload :: doc("event fcr-route-entered 'Route entered': The person opens a route. payload fields: [guarded: u32]; delivery: none; elapsed: False; domain: False").
type $FcrViewRepliedPayload :: FcrViewRepliedPayload(failed: u32, unauthenticated: u32).
derive $FcrViewRepliedPayload :: [eq, cmp].
note $FcrViewRepliedPayload :: doc("event fcr-view-replied 'View replied': The view request of the route is answered. payload fields: [failed: u32; unauthenticated: u32]; delivery: none; elapsed: False; domain: False").
type $FcrDrewSigninPayload :: FcrDrewSigninPayload().
derive $FcrDrewSigninPayload :: [eq, cmp].
note $FcrDrewSigninPayload :: doc("event fcr-drew-signin 'Sign-in prompt drawn': The page draws 'Sign in to continue' with a link carrying the route as next. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FcrDrewErrorPayload :: FcrDrewErrorPayload().
derive $FcrDrewErrorPayload :: [eq, cmp].
note $FcrDrewErrorPayload :: doc("event fcr-drew-error 'Error drawn': The page draws that the view could not be loaded. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FcrDrewViewPayload :: FcrDrewViewPayload().
derive $FcrDrewViewPayload :: [eq, cmp].
note $FcrDrewViewPayload :: doc("event fcr-drew-view 'View drawn': The page draws the view. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RsiFailedPayload :: RsiFailedPayload().
derive $RsiFailedPayload :: [eq, cmp].
note $RsiFailedPayload :: doc("event rsi-failed 'Password attempt failed': A password attempt in the realm fails. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RsiAttemptPayload :: RsiAttemptPayload().
derive $RsiAttemptPayload :: [eq, cmp].
note $RsiAttemptPayload :: doc("event rsi-attempt 'Password attempt': A password attempt reaches the realm's throttle. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RsiLetThroughPayload :: RsiLetThroughPayload().
derive $RsiLetThroughPayload :: [eq, cmp].
note $RsiLetThroughPayload :: doc("event rsi-let-through 'Attempt let through': The attempt is decided at once. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RsiSlowedPayload :: RsiSlowedPayload().
derive $RsiSlowedPayload :: [eq, cmp].
note $RsiSlowedPayload :: doc("event rsi-slowed 'Attempt slowed': The attempt is refused for now; the caller may retry. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $NarReplacedPayload :: NarReplacedPayload().
derive $NarReplacedPayload :: [eq, cmp].
note $NarReplacedPayload :: doc("event nar-replaced 'Named asset replaced': The name is pointed at a new file. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $NarPurgePayload :: NarPurgePayload().
derive $NarPurgePayload :: [eq, cmp].
note $NarPurgePayload :: doc("event nar-purge 'Redirect purge': The purge of the cached redirect sent to the delivery network. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $NarReadPayload :: NarReadPayload().
derive $NarReadPayload :: [eq, cmp].
note $NarReadPayload :: doc("event nar-read 'Name read': A request for the name's URL at the delivery network. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FswNewBuildWaitingPayload :: FswNewBuildWaitingPayload().
derive $FswNewBuildWaitingPayload :: [eq, cmp].
note $FswNewBuildWaitingPayload :: doc("event fsw-new-build-waiting 'New service worker waiting': A new build's service worker is installed and waits to activate. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FswActivateCheckPayload :: FswActivateCheckPayload().
derive $FswActivateCheckPayload :: [eq, cmp].
note $FswActivateCheckPayload :: doc("event fsw-activate-check 'Activation check': The page checks whether the waiting service worker may activate. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FswDrainStartedPayload :: FswDrainStartedPayload().
derive $FswDrainStartedPayload :: [eq, cmp].
note $FswDrainStartedPayload :: doc("event fsw-drain-started 'Drain started': The leader starts sending the queue. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FswDrainDonePayload :: FswDrainDonePayload().
derive $FswDrainDonePayload :: [eq, cmp].
note $FswDrainDonePayload :: doc("event fsw-drain-done 'Drain done': The leader has an answer for everything it sent. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FswActivatedPayload :: FswActivatedPayload().
derive $FswActivatedPayload :: [eq, cmp].
note $FswActivatedPayload :: doc("event fsw-activated 'Service worker activated': The new build's service worker activates. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FnvRequestedPayload :: FnvRequestedPayload().
derive $FnvRequestedPayload :: [eq, cmp].
note $FnvRequestedPayload :: doc("event fnv-requested 'Navigation requested': The service worker forwards a navigation to the network. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FnvResponsePayload :: FnvResponsePayload().
derive $FnvResponsePayload :: [eq, cmp].
note $FnvResponsePayload :: doc("event fnv-response 'Navigation answered': The network answers the navigation. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FnvTimeoutPayload :: FnvTimeoutPayload().
derive $FnvTimeoutPayload :: [eq, cmp].
note $FnvTimeoutPayload :: doc("event fnv-timeout 'Navigation timeout': The service worker's navigation timeout fires. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FnvPageServedPayload :: FnvPageServedPayload().
derive $FnvPageServedPayload :: [eq, cmp].
note $FnvPageServedPayload :: doc("event fnv-page-served 'Page served': The page from the network is shown. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FnvShellServedPayload :: FnvShellServedPayload().
derive $FnvShellServedPayload :: [eq, cmp].
note $FnvShellServedPayload :: doc("event fnv-shell-served 'Shell served': The cached shell is shown, which starts the kernel offline. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RqJobQueuedPayload :: RqJobQueuedPayload().
derive $RqJobQueuedPayload :: [eq, cmp].
note $RqJobQueuedPayload :: doc("event rq-job-queued 'Outbound job queued': A job that sends mail or calls a webhook is queued in the tenant database. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RqSnapshotPayload :: RqSnapshotPayload().
derive $RqSnapshotPayload :: [eq, cmp].
note $RqSnapshotPayload :: doc("event rq-snapshot 'Backup taken': A backup of the tenant database is taken. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RqWorkerStartPayload :: RqWorkerStartPayload().
derive $RqWorkerStartPayload :: [eq, cmp].
note $RqWorkerStartPayload :: doc("event rq-worker-start 'Worker takes a job': The worker takes the next runnable job. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RqRestorePayload :: RqRestorePayload().
derive $RqRestorePayload :: [eq, cmp].
note $RqRestorePayload :: doc("event rq-restore 'Tenant restored': The tenant database is restored from the backup. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RqDropPayload :: RqDropPayload().
derive $RqDropPayload :: [eq, cmp].
note $RqDropPayload :: doc("event rq-drop 'Held job dropped': The owner drops a held job. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RqReleasePayload :: RqReleasePayload().
derive $RqReleasePayload :: [eq, cmp].
note $RqReleasePayload :: doc("event rq-release 'Held job released': The owner releases a held job. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RqMailSentPayload :: RqMailSentPayload().
derive $RqMailSentPayload :: [eq, cmp].
note $RqMailSentPayload :: doc("event rq-mail-sent 'Mail sent': A job sent its mail outside the platform. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RqCommitEventPayload :: RqCommitEventPayload().
derive $RqCommitEventPayload :: [eq, cmp].
note $RqCommitEventPayload :: doc("event rq-commit-event 'Outbox event committed': A transaction commits an outbox event. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RqPublishPayload :: RqPublishPayload().
derive $RqPublishPayload :: [eq, cmp].
note $RqPublishPayload :: doc("event rq-publish 'Publisher runs': The outbox publisher publishes the next unpublished event. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RqPublishedPayload :: RqPublishedPayload(seq: u64).
derive $RqPublishedPayload :: [eq, cmp].
note $RqPublishedPayload :: doc("event rq-published 'Event published': An outbox event reached the subscribers, with its sequence. payload fields: [seq: u64]; delivery: none; elapsed: False; domain: False").
type $SoSetupPayload :: SoSetupPayload(owners: u64).
derive $SoSetupPayload :: [eq, cmp].
note $SoSetupPayload :: doc("event so-setup 'Owners counted': The tenant starts the scenario with this many active owners. payload fields: [owners: u64]; delivery: none; elapsed: False; domain: False").
type $ScimDeactivateRequestedPayload :: ScimDeactivateRequestedPayload().
derive $ScimDeactivateRequestedPayload :: [eq, cmp].
note $ScimDeactivateRequestedPayload :: doc("event scim-deactivate-requested 'Provider deactivates an owner': The identity provider sets active false on a person who holds the owner role. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $ScimDeleteRequestedPayload :: ScimDeleteRequestedPayload().
derive $ScimDeleteRequestedPayload :: [eq, cmp].
note $ScimDeleteRequestedPayload :: doc("event scim-delete-requested 'Provider deletes an owner': The identity provider deletes a person who holds the owner role. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $OwnerDemoteRequestedPayload :: OwnerDemoteRequestedPayload().
derive $OwnerDemoteRequestedPayload :: [eq, cmp].
note $OwnerDemoteRequestedPayload :: doc("event owner-demote-requested 'Owner role revoked': An administrator revokes the owner role of another owner. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SoCommitPayload :: SoCommitPayload(path: str).
derive $SoCommitPayload :: [eq, cmp].
note $SoCommitPayload :: doc("event so-commit 'Owner change commits': The change that removes an owner reaches its commit. payload fields: [path: string]; delivery: none; elapsed: False; domain: False").
type $SoAppliedPayload :: SoAppliedPayload(path: str).
derive $SoAppliedPayload :: [eq, cmp].
note $SoAppliedPayload :: doc("event so-applied 'Owner change applied': The change removed an owner. payload fields: [path: string]; delivery: none; elapsed: False; domain: False").
type $ScimOwnerRefusedPayload :: ScimOwnerRefusedPayload(path: str).
derive $ScimOwnerRefusedPayload :: [eq, cmp].
note $ScimOwnerRefusedPayload :: doc("event scim-owner-refused 'Refused with LastOwner': The change was refused because no owner would remain. payload fields: [path: string]; delivery: none; elapsed: False; domain: False").
type $FkAttemptPayload :: FkAttemptPayload(member: str, visit: u64).
derive $FkAttemptPayload :: [eq, cmp].
note $FkAttemptPayload :: doc("event fk-attempt 'Fan-out member attempted': A job attempt of one member of a fan-out step, in one visit of the step. payload fields: [member: string; visit: u64]; delivery: none; elapsed: False; domain: False").
type $FkAppliedPayload :: FkAppliedPayload().
derive $FkAppliedPayload :: [eq, cmp].
note $FkAppliedPayload :: doc("event fk-applied 'Member effect applied': The member's effect was applied under its key. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FkAnsweredPayload :: FkAnsweredPayload().
derive $FkAnsweredPayload :: [eq, cmp].
note $FkAnsweredPayload :: doc("event fk-answered 'Member answered from its key': The attempt was answered with the effect recorded under its key. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WsReceiverPayload :: WsReceiverPayload(status: u64).
derive $WsReceiverPayload :: [eq, cmp].
note $WsReceiverPayload :: doc("event ws-receiver 'Receiver answers with': The status the receiver answers every attempt with. payload fields: [status: u64]; delivery: none; elapsed: False; domain: False").
type $WsStepStartPayload :: WsStepStartPayload(wait: bool).
derive $WsStepStartPayload :: [eq, cmp].
note $WsStepStartPayload :: doc("event ws-step-start 'Webhook step starts': A call-webhook step starts; wait says whether it declares the wait for its outcome. payload fields: [wait: bool]; delivery: none; elapsed: False; domain: False").
type $WsSendPayload :: WsSendPayload().
derive $WsSendPayload :: [eq, cmp].
note $WsSendPayload :: doc("event ws-send 'Delivery queued': The step's delivery is queued. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WsAttemptPayload :: WsAttemptPayload().
derive $WsAttemptPayload :: [eq, cmp].
note $WsAttemptPayload :: doc("event ws-attempt 'Delivery attempted': The delivery is attempted. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WsDeliveryDeliveredPayload :: WsDeliveryDeliveredPayload(status: u64).
derive $WsDeliveryDeliveredPayload :: [eq, cmp].
note $WsDeliveryDeliveredPayload :: doc("event ws-delivery-delivered 'Delivery delivered': The receiver answered 2xx. payload fields: [status: u64]; delivery: none; elapsed: False; domain: False").
type $WsDeliveryDeadPayload :: WsDeliveryDeadPayload().
derive $WsDeliveryDeadPayload :: [eq, cmp].
note $WsDeliveryDeadPayload :: doc("event ws-delivery-dead 'Delivery dead': The delivery ended unsuccessfully after its last retry. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WsCompensatePayload :: WsCompensatePayload(step: u64).
derive $WsCompensatePayload :: [eq, cmp].
note $WsCompensatePayload :: doc("event ws-compensate 'Compensate a step': The compensation of a completed step runs. payload fields: [step: u64]; delivery: none; elapsed: False; domain: False").
type $AcctSuspendRequestedPayload :: AcctSuspendRequestedPayload(owner: bool).
derive $AcctSuspendRequestedPayload :: [eq, cmp].
note $AcctSuspendRequestedPayload :: doc("event acct-suspend-requested 'Suspension requested': An administrator suspends a person; owner says whether the person holds the owner role. payload fields: [owner: bool]; delivery: none; elapsed: False; domain: False").
type $AcctReactivateRequestedPayload :: AcctReactivateRequestedPayload().
derive $AcctReactivateRequestedPayload :: [eq, cmp].
note $AcctReactivateRequestedPayload :: doc("event acct-reactivate-requested 'Reactivation requested': An administrator reactivates a suspended person. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AcctStepupDonePayload :: AcctStepupDonePayload().
derive $AcctStepupDonePayload :: [eq, cmp].
note $AcctStepupDonePayload :: doc("event acct-stepup-done 'Administrator stepped up': The administrator authenticated again. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AdminSessionsEndRequestedPayload :: AdminSessionsEndRequestedPayload().
derive $AdminSessionsEndRequestedPayload :: [eq, cmp].
note $AdminSessionsEndRequestedPayload :: doc("event admin-sessions-end-requested 'End sessions requested': An administrator asks to end the person's sessions. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SigninAttemptedPayload :: SigninAttemptedPayload().
derive $SigninAttemptedPayload :: [eq, cmp].
note $SigninAttemptedPayload :: doc("event signin-attempted 'Sign-in attempted': The person signs in. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AsSigninAcceptedPayload :: AsSigninAcceptedPayload().
derive $AsSigninAcceptedPayload :: [eq, cmp].
note $AsSigninAcceptedPayload :: doc("event as-signin-accepted 'Sign-in accepted': The sign-in opened a session. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AsSigninRefusedPayload :: AsSigninRefusedPayload().
derive $AsSigninRefusedPayload :: [eq, cmp].
note $AsSigninRefusedPayload :: doc("event as-signin-refused 'Sign-in refused': The sign-in was refused with AccountSuspended. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AsSessionsEndedPayload :: AsSessionsEndedPayload().
derive $AsSessionsEndedPayload :: [eq, cmp].
note $AsSessionsEndedPayload :: doc("event as-sessions-ended 'Sessions ended by an administrator': The administrator's request ended the person's sessions. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AsStepupRequiredPayload :: AsStepupRequiredPayload().
derive $AsStepupRequiredPayload :: [eq, cmp].
note $AsStepupRequiredPayload :: doc("event as-stepup-required 'Refused with StepUpRequired': The request to end sessions came without a fresh step-up. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AsRefusedLastOwnerPayload :: AsRefusedLastOwnerPayload().
derive $AsRefusedLastOwnerPayload :: [eq, cmp].
note $AsRefusedLastOwnerPayload :: doc("event as-refused-last-owner 'Suspension refused with LastOwner': The suspension would leave no owner. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $IbReceivedPayload :: IbReceivedPayload(key: str, body: str).
derive $IbReceivedPayload :: [eq, cmp].
note $IbReceivedPayload :: doc("event ib-received 'Inbound delivery with body': A verified delivery reaches the endpoint; body stands for the hash of its verified body. payload fields: [key: string; body: string]; delivery: none; elapsed: False; domain: False").
type $IbRunStartedPayload :: IbRunStartedPayload().
derive $IbRunStartedPayload :: [eq, cmp].
note $IbRunStartedPayload :: doc("event ib-run-started 'Run started': The delivery started a run. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $IbRepeatPayload :: IbRepeatPayload().
derive $IbRepeatPayload :: [eq, cmp].
note $IbRepeatPayload :: doc("event ib-repeat 'Answered as a repeat': The delivery repeated a seen event with the same body. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $IbMismatchRefusedPayload :: IbMismatchRefusedPayload().
derive $IbMismatchRefusedPayload :: [eq, cmp].
note $IbMismatchRefusedPayload :: doc("event ib-mismatch-refused 'Refused with idempotency-mismatch': The delivery repeated a seen event id with another body. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RjSetupPayload :: RjSetupPayload(quorum: u64, branches: u64).
derive $RjSetupPayload :: [eq, cmp].
note $RjSetupPayload :: doc("event rj-setup 'Join declared': The join's quorum (all = branch count, any = 1, n of m = n) and its branch count. payload fields: [quorum: u64; branches: u64]; delivery: none; elapsed: False; domain: False").
type $RjBranchDonePayload :: RjBranchDonePayload().
derive $RjBranchDonePayload :: [eq, cmp].
note $RjBranchDonePayload :: doc("event rj-branch-done 'Branch ended': A branch of the split reached the join. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RjContinuedPayload :: RjContinuedPayload().
derive $RjContinuedPayload :: [eq, cmp].
note $RjContinuedPayload :: doc("event rj-continued 'Join continued': The join continued the run. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SgWaitStartPayload :: SgWaitStartPayload().
derive $SgWaitStartPayload :: [eq, cmp].
note $SgWaitStartPayload :: doc("event sg-wait-start 'Wait for signal starts': A wait-for-signal step starts waiting on its correlation key. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SgSignalPayload :: SgSignalPayload().
derive $SgSignalPayload :: [eq, cmp].
note $SgSignalPayload :: doc("event sg-signal 'Signal arrives': A record event or inbound delivery carrying the correlation key arrives. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SgRunClosedPayload :: SgRunClosedPayload().
derive $SgRunClosedPayload :: [eq, cmp].
note $SgRunClosedPayload :: doc("event sg-run-closed 'Run closed': The run ends. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CrChildStartPayload :: CrChildStartPayload().
derive $CrChildStartPayload :: [eq, cmp].
note $CrChildStartPayload :: doc("event cr-child-start 'Child run starts': A call step starts its child run. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CrChildDonePayload :: CrChildDonePayload().
derive $CrChildDonePayload :: [eq, cmp].
note $CrChildDonePayload :: doc("event cr-child-done 'Child run ends': The child run reaches its end. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CrParentCancelPayload :: CrParentCancelPayload().
derive $CrParentCancelPayload :: [eq, cmp].
note $CrParentCancelPayload :: doc("event cr-parent-cancel 'Parent cancelled': The parent run is cancelled. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $HtClaimPayload :: HtClaimPayload(by: str).
derive $HtClaimPayload :: [eq, cmp].
note $HtClaimPayload :: doc("event ht-claim 'Task claimed': A pool member claims the task. payload fields: [by: string]; delivery: none; elapsed: False; domain: False").
type $HtReleasePayload :: HtReleasePayload(by: str).
derive $HtReleasePayload :: [eq, cmp].
note $HtReleasePayload :: doc("event ht-release 'Task released': The claimant releases the task. payload fields: [by: string]; delivery: none; elapsed: False; domain: False").
type $HtReassignPayload :: HtReassignPayload(by: str, to: str).
derive $HtReassignPayload :: [eq, cmp].
note $HtReassignPayload :: doc("event ht-reassign 'Task reassigned': A holder of tasks-reassign reassigns the task. payload fields: [by: string; to: string]; delivery: none; elapsed: False; domain: False").
type $HtDecidePayload :: HtDecidePayload(by: str).
derive $HtDecidePayload :: [eq, cmp].
note $HtDecidePayload :: doc("event ht-decide 'Task decided': A principal decides the task. payload fields: [by: string]; delivery: none; elapsed: False; domain: False").
type $HtRefusedPayload :: HtRefusedPayload().
derive $HtRefusedPayload :: [eq, cmp].
note $HtRefusedPayload :: doc("event ht-refused 'Task action refused': A claim, release, reassignment or decision was refused. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TsFirstDecidedPayload :: TsFirstDecidedPayload(by: str).
derive $TsFirstDecidedPayload :: [eq, cmp].
note $TsFirstDecidedPayload :: doc("event ts-first-decided 'First step decided': The earlier step of the run was decided. payload fields: [by: string]; delivery: none; elapsed: False; domain: False").
type $TsDecidePayload :: TsDecidePayload(by: str).
derive $TsDecidePayload :: [eq, cmp].
note $TsDecidePayload :: doc("event ts-decide 'Second step decided': A principal decides the later step. payload fields: [by: string]; delivery: none; elapsed: False; domain: False").
type $RsRunStartPayload :: RsRunStartPayload().
derive $RsRunStartPayload :: [eq, cmp].
note $RsRunStartPayload :: doc("event rs-run-start 'Run starts its deadline': A run starts a step whose deadline is five working units away. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RsSuspendRequestedPayload :: RsSuspendRequestedPayload().
derive $RsSuspendRequestedPayload :: [eq, cmp].
note $RsSuspendRequestedPayload :: doc("event rs-suspend-requested 'Suspend requested': An owner suspends the run. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RsResumeRequestedPayload :: RsResumeRequestedPayload().
derive $RsResumeRequestedPayload :: [eq, cmp].
note $RsResumeRequestedPayload :: doc("event rs-resume-requested 'Resume requested': An owner resumes the run. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RsDeadlineFiredPayload :: RsDeadlineFiredPayload().
derive $RsDeadlineFiredPayload :: [eq, cmp].
note $RsDeadlineFiredPayload :: doc("event rs-deadline-fired 'Deadline fired': The step's deadline fired. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RsExtendRequestedPayload :: RsExtendRequestedPayload(by: i64).
derive $RsExtendRequestedPayload :: [eq, cmp].
note $RsExtendRequestedPayload :: doc("event rs-extend-requested 'Extend requested': An owner moves the deadline by units (negative = earlier). payload fields: [by: i64]; delivery: none; elapsed: False; domain: False").
type $RvDecidedPayload :: RvDecidedPayload().
derive $RvDecidedPayload :: [eq, cmp].
note $RvDecidedPayload :: doc("event rv-decided 'Decision taken': A decision step is decided; its revoke window opens. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RvWindowClosedPayload :: RvWindowClosedPayload().
derive $RvWindowClosedPayload :: [eq, cmp].
note $RvWindowClosedPayload :: doc("event rv-window-closed 'Revoke window closes': The revoke window of the decision ends. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RvRevokeRequestedPayload :: RvRevokeRequestedPayload().
derive $RvRevokeRequestedPayload :: [eq, cmp].
note $RvRevokeRequestedPayload :: doc("event rv-revoke-requested 'Revoke requested': The decider revokes the decision. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CalClosePayload :: CalClosePayload().
derive $CalClosePayload :: [eq, cmp].
note $CalClosePayload :: doc("event cal-close 'Calendar closes': A non-working period of the calendar starts. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CalOpenPayload :: CalOpenPayload().
derive $CalOpenPayload :: [eq, cmp].
note $CalOpenPayload :: doc("event cal-open 'Calendar opens': A working period of the calendar starts. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CalHolidayAddedPayload :: CalHolidayAddedPayload().
derive $CalHolidayAddedPayload :: [eq, cmp].
note $CalHolidayAddedPayload :: doc("event cal-holiday-added 'Holiday added': A holiday is added to the calendar, making a new version. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CalHolidayStartPayload :: CalHolidayStartPayload().
derive $CalHolidayStartPayload :: [eq, cmp].
note $CalHolidayStartPayload :: doc("event cal-holiday-start 'Holiday begins': The added holiday begins (only if it was added). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CalHolidayEndPayload :: CalHolidayEndPayload().
derive $CalHolidayEndPayload :: [eq, cmp].
note $CalHolidayEndPayload :: doc("event cal-holiday-end 'Holiday ends': The added holiday ends. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SlcStartPayload :: SlcStartPayload().
derive $SlcStartPayload :: [eq, cmp].
note $SlcStartPayload :: doc("event slc-start 'SLA clock starts': The SLA clock starts running. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SlcTickPayload :: SlcTickPayload().
derive $SlcTickPayload :: [eq, cmp].
note $SlcTickPayload :: doc("event slc-tick 'SLA target reached': The clock's breach timer: armed with the working time left to the target whenever the clock runs on an open calendar. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SlcPausePayload :: SlcPausePayload().
derive $SlcPausePayload :: [eq, cmp].
note $SlcPausePayload :: doc("event slc-pause 'SLA clock paused': The clock is paused (waiting on the customer). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SlcResumePayload :: SlcResumePayload().
derive $SlcResumePayload :: [eq, cmp].
note $SlcResumePayload :: doc("event slc-resume 'SLA clock resumed': The clock runs again. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SlcMetPayload :: SlcMetPayload().
derive $SlcMetPayload :: [eq, cmp].
note $SlcMetPayload :: doc("event slc-met 'SLA target reached': The clock accrued its target working time. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WdSetPayload :: WdSetPayload().
derive $WdSetPayload :: [eq, cmp].
note $WdSetPayload :: doc("event wd-set 'Working deadline set': A deadline is set on the calendar at its current version. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $WdDuePayload :: WdDuePayload(version: u64).
derive $WdDuePayload :: [eq, cmp].
note $WdDuePayload :: doc("event wd-due 'Deadline job due': The deadline job falls due; version is the calendar version it was scheduled under. payload fields: [version: u64]; delivery: none; elapsed: False; domain: False").
type $WdFiredPayload :: WdFiredPayload().
derive $WdFiredPayload :: [eq, cmp].
note $WdFiredPayload :: doc("event wd-fired 'Deadline fired': The deadline fired. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AgGrantedPayload :: AgGrantedPayload().
derive $AgGrantedPayload :: [eq, cmp].
note $AgGrantedPayload :: doc("event ag-granted 'Time-bound role granted': A role is assigned with an end instant five ticks later. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AgRevocationDuePayload :: AgRevocationDuePayload().
derive $AgRevocationDuePayload :: [eq, cmp].
note $AgRevocationDuePayload :: doc("event ag-revocation-due 'Scheduled revocation due': The revocation scheduled for the end instant falls due. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AgAccessUsedPayload :: AgAccessUsedPayload().
derive $AgAccessUsedPayload :: [eq, cmp].
note $AgAccessUsedPayload :: doc("event ag-access-used 'Access used': The holder uses the access the role confers. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RsAssignStepPayload :: RsAssignStepPayload(powers: bool).
derive $RsAssignStepPayload :: [eq, cmp].
note $RsAssignStepPayload :: doc("event rs-assign-step 'Assign-role step runs': An assign-role step runs; powers says whether its principal may confer the role. payload fields: [powers: bool]; delivery: none; elapsed: False; domain: False").
type $BgIssueRequestedPayload :: BgIssueRequestedPayload(forbidden: bool).
derive $BgIssueRequestedPayload :: [eq, cmp].
note $BgIssueRequestedPayload :: doc("event bg-issue-requested 'Support grant requested': A support grant is requested; forbidden says whether the tenant forbids platform access. payload fields: [forbidden: bool]; delivery: none; elapsed: False; domain: False").
type $BgExpiredPayload :: BgExpiredPayload().
derive $BgExpiredPayload :: [eq, cmp].
note $BgExpiredPayload :: doc("event bg-expired 'Support grant expires': The support grant reaches its expiry. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $BgReadAttemptedPayload :: BgReadAttemptedPayload().
derive $BgReadAttemptedPayload :: [eq, cmp].
note $BgReadAttemptedPayload :: doc("event bg-read-attempted 'Support read attempted': Platform staff read in the tenant under the grant. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CnCallPayload :: CnCallPayload().
derive $CnCallPayload :: [eq, cmp].
note $CnCallPayload :: doc("event cn-call 'Connector call': The connector step makes its call. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CnResponsePayload :: CnResponsePayload(status: u64, retryAfter: u64).
derive $CnResponsePayload :: [eq, cmp].
note $CnResponsePayload :: doc("event cn-response 'Connector response': The target answers; retryAfter is the Retry-After value in ticks (0 when absent). payload fields: [status: u64; retryAfter: u64]; delivery: none; elapsed: False; domain: False").
type $CnRetryDuePayload :: CnRetryDuePayload().
derive $CnRetryDuePayload :: [eq, cmp].
note $CnRetryDuePayload :: doc("event cn-retry-due 'Retry due': The retry schedule's next attempt falls due. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CnAttemptPayload :: CnAttemptPayload().
derive $CnAttemptPayload :: [eq, cmp].
note $CnAttemptPayload :: doc("event cn-attempt 'Connector attempt': The connector sends an attempt. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PlFetchPayload :: PlFetchPayload().
derive $PlFetchPayload :: [eq, cmp].
note $PlFetchPayload :: doc("event pl-fetch 'Poller fetches a page': The poller fetches the page after its cursor. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PlCommitPayload :: PlCommitPayload().
derive $PlCommitPayload :: [eq, cmp].
note $PlCommitPayload :: doc("event pl-commit 'Poller commits a page': The poller commits the page it fetched. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PlWritePayload :: PlWritePayload().
derive $PlWritePayload :: [eq, cmp].
note $PlWritePayload :: doc("event pl-write 'Poller writes records': The page's records are written (in the defect, after the cursor). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PlRestartPayload :: PlRestartPayload().
derive $PlRestartPayload :: [eq, cmp].
note $PlRestartPayload :: doc("event pl-restart 'Poller restarts': The poller process restarts and loses what it held in memory. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FofReconnectPayload :: FofReconnectPayload().
derive $FofReconnectPayload :: [eq, cmp].
note $FofReconnectPayload :: doc("event fof-reconnect 'Consumer connects': The consumer connects to its durable subscription without a position. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $FofDeliverPayload :: FofDeliverPayload(seq: u64).
derive $FofDeliverPayload :: [eq, cmp].
note $FofDeliverPayload :: doc("event fof-deliver 'Event delivered': The subscription delivers an event to the consumer. payload fields: [seq: u64]; delivery: none; elapsed: False; domain: False").
type $FofAckPayload :: FofAckPayload(seq: u64).
derive $FofAckPayload :: [eq, cmp].
note $FofAckPayload :: doc("event fof-ack 'Event acknowledged': The consumer acknowledges an offset. payload fields: [seq: u64]; delivery: none; elapsed: False; domain: False").
type $RplHumanEditPayload :: RplHumanEditPayload().
derive $RplHumanEditPayload :: [eq, cmp].
note $RplHumanEditPayload :: doc("event rpl-human-edit 'Person edits the record': A person changes the record after the journal entry. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RplEntryPayload :: RplEntryPayload(version: u64, dry: bool).
derive $RplEntryPayload :: [eq, cmp].
note $RplEntryPayload :: doc("event rpl-entry 'Replayed entry': The replay reaches a journal entry of the record; version is the record version it was written at. payload fields: [version: u64; dry: bool]; delivery: none; elapsed: False; domain: False").
type $RhUpdatePayload :: RhUpdatePayload().
derive $RhUpdatePayload :: [eq, cmp].
note $RhUpdatePayload :: doc("event rh-update 'Record updated': The record is updated with a personal value; a revision is appended. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RhErasePayload :: RhErasePayload().
derive $RhErasePayload :: [eq, cmp].
note $RhErasePayload :: doc("event rh-erase 'Subject erased': The subject of the personal field is erased. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RhCorrectPayload :: RhCorrectPayload().
derive $RhCorrectPayload :: [eq, cmp].
note $RhCorrectPayload :: doc("event rh-correct 'Backdated correction': A correction of the value valid at T1 is made later. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RhReadKnownAtT1Payload :: RhReadKnownAtT1Payload().
derive $RhReadKnownAtT1Payload :: [eq, cmp].
note $RhReadKnownAtT1Payload :: doc("event rh-read-known-at-t1 'Read as known at T1': A read of the record as it was known at T1 (transaction time). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SeqCreatePayload :: SeqCreatePayload().
derive $SeqCreatePayload :: [eq, cmp].
note $SeqCreatePayload :: doc("event seq-create 'Create with a sequence number': A create of a record with a sequence field, from a handle. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $SeqCommitPayload :: SeqCommitPayload(n: u64).
derive $SeqCommitPayload :: [eq, cmp].
note $SeqCommitPayload :: doc("event seq-commit 'Create commits': The create reaches its commit with the number it reserved. payload fields: [n: u64]; delivery: none; elapsed: False; domain: False").
type $RetAgePayload :: RetAgePayload().
derive $RetAgePayload :: [eq, cmp].
note $RetAgePayload :: doc("event ret-age 'Record ages': One unit of the record's age passes. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RetSweepSelectPayload :: RetSweepSelectPayload().
derive $RetSweepSelectPayload :: [eq, cmp].
note $RetSweepSelectPayload :: doc("event ret-sweep-select 'Sweep selects': The retention sweep selects its batch. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RetSweepDeletePayload :: RetSweepDeletePayload().
derive $RetSweepDeletePayload :: [eq, cmp].
note $RetSweepDeletePayload :: doc("event ret-sweep-delete 'Sweep deletes': The retention sweep deletes the batch it selected. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RetHoldPlacedPayload :: RetHoldPlacedPayload().
derive $RetHoldPlacedPayload :: [eq, cmp].
note $RetHoldPlacedPayload :: doc("event ret-hold-placed 'Legal hold placed': A legal hold naming the record (or a query that matches it) is placed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AaTruncatePayload :: AaTruncatePayload().
derive $AaTruncatePayload :: [eq, cmp].
note $AaTruncatePayload :: doc("event aa-truncate 'Audit chain truncated': Someone with database access drops the newest audit lines. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $AaVerifyPayload :: AaVerifyPayload().
derive $AaVerifyPayload :: [eq, cmp].
note $AaVerifyPayload :: doc("event aa-verify 'Audit chain verified': The audit chain is verified. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $RsDeadlineDuePayload :: RsDeadlineDuePayload().
derive $RsDeadlineDuePayload :: [eq, cmp].
note $RsDeadlineDuePayload :: doc("event rs-deadline-due 'Deadline due': The run's deadline timer falls due. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TlHolderWritePayload :: TlHolderWritePayload().
derive $TlHolderWritePayload :: [eq, cmp].
note $TlHolderWritePayload :: doc("event tl-holder-write 'Holder decides a write': The lease holder decides a counter-raising write under the fence token it holds. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PvcRequestedPayload :: PvcRequestedPayload().
derive $PvcRequestedPayload :: [eq, cmp].
note $PvcRequestedPayload :: doc("event pvc-requested 'Tenant requested (crash model)':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PvcDbCreatedPayload :: PvcDbCreatedPayload().
derive $PvcDbCreatedPayload :: [eq, cmp].
note $PvcDbCreatedPayload :: doc("event pvc-db-created 'Tenant file created and recorded':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PvcLayoutDonePayload :: PvcLayoutDonePayload().
derive $PvcLayoutDonePayload :: [eq, cmp].
note $PvcLayoutDonePayload :: doc("event pvc-layout-done 'Layout applied and recorded':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PvcTemplateDonePayload :: PvcTemplateDonePayload().
derive $PvcTemplateDonePayload :: [eq, cmp].
note $PvcTemplateDonePayload :: doc("event pvc-template-done 'Template installed and recorded':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PvcActivatePayload :: PvcActivatePayload().
derive $PvcActivatePayload :: [eq, cmp].
note $PvcActivatePayload :: doc("event pvc-activate 'Tenant reported active':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PvcActivatedPayload :: PvcActivatedPayload().
derive $PvcActivatedPayload :: [eq, cmp].
note $PvcActivatedPayload :: doc("event pvc-activated 'Tenant active in the directory':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PvcStepDuePayload :: PvcStepDuePayload().
derive $PvcStepDuePayload :: [eq, cmp].
note $PvcStepDuePayload :: doc("event pvc-step-due 'Next provisioning step due':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PvcWorkerCrashedPayload :: PvcWorkerCrashedPayload(behavior: str, instance: u32).
derive $PvcWorkerCrashedPayload :: [eq, cmp].
note $PvcWorkerCrashedPayload :: doc("event pvc-worker-crashed 'Provisioning worker crashed': The crash notice the Host broadcasts when the control-plane process dies. payload fields: [behavior: string; instance: u32]; delivery: none; elapsed: False; domain: False").
type $HecSendPayload :: HecSendPayload().
derive $HecSendPayload :: [eq, cmp].
note $HecSendPayload :: doc("event hec-send 'Host has an emit to deliver':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $HecEmitPayload :: HecEmitPayload(id: u64).
derive $HecEmitPayload :: [eq, cmp].
note $HecEmitPayload :: doc("event hec-emit 'Host emit delivered (crash model)':  payload fields: [id: u64]; delivery: none; elapsed: False; domain: False").
type $HecApplyPayload :: HecApplyPayload(id: u64).
derive $HecApplyPayload :: [eq, cmp].
note $HecApplyPayload :: doc("event hec-apply 'Consumer applies an emit': The consumer's write: the emit's effect and its id in one durable transaction. payload fields: [id: u64]; delivery: none; elapsed: False; domain: False").
type $HecAckPayload :: HecAckPayload().
derive $HecAckPayload :: [eq, cmp].
note $HecAckPayload :: doc("event hec-ack 'Consumer acknowledges an emit':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $HecRedeliverDuePayload :: HecRedeliverDuePayload().
derive $HecRedeliverDuePayload :: [eq, cmp].
note $HecRedeliverDuePayload :: doc("event hec-redeliver-due 'Host redelivery due':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PvcStartupScanPayload :: PvcStartupScanPayload().
derive $PvcStartupScanPayload :: [eq, cmp].
note $PvcStartupScanPayload :: doc("event pvc-startup-scan 'Restarted control plane scans the directory': On start the Host resumes every control-plane machine whose directory record shows it unfinished. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PvcScanDuePayload :: PvcScanDuePayload().
derive $PvcScanDuePayload :: [eq, cmp].
note $PvcScanDuePayload :: doc("event pvc-scan-due 'Control plane back up': The Host's timer: the restarted control-plane process is up. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $HecAckDuePayload :: HecAckDuePayload().
derive $HecAckDuePayload :: [eq, cmp].
note $HecAckDuePayload :: doc("event hec-ack-due 'Consumer's acknowledgement due': The consumer's own timer: its write is durable and it sends the acknowledgement. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TwrAppendFailedPayload :: TwrAppendFailedPayload(writer: str).
derive $TwrAppendFailedPayload :: [eq, cmp].
note $TwrAppendFailedPayload :: doc("event twr-append-failed 'The log reports that an append failed': The database refused or lost the transaction of an append; the batch may or may not have been written (a commit whose acknowledgement was lost). payload fields: [writer: string]; delivery: none; elapsed: False; domain: False").
type $TwrFailedPayload :: TwrFailedPayload(writer: str).
derive $TwrFailedPayload :: [eq, cmp].
note $TwrFailedPayload :: doc("event twr-failed 'The writer answers a batch as not written': Each intent of the batch is answered as failed: it is not in the log and may be retried. payload fields: [writer: string]; delivery: none; elapsed: False; domain: False").
type $TwrKickPayload :: TwrKickPayload(writer: str).
derive $TwrKickPayload :: [eq, cmp].
note $TwrKickPayload :: doc("event twr-kick 'The writer looks at its queue': Sent by a writer to itself when it becomes ready, so that intents that arrived while it was busy are decided as one batch. payload fields: [writer: string]; delivery: none; elapsed: False; domain: False").
type $TwrTailPayload :: TwrTailPayload(count: u32).
derive $TwrTailPayload :: [eq, cmp].
note $TwrTailPayload :: doc("event twr-tail 'A durable batch reaches the followers': The log ships each durable batch to the tenant's followers in log order. payload fields: [count: u32]; delivery: none; elapsed: False; domain: False").
type $TwrReadPayload :: TwrReadPayload(rev: u32).
derive $TwrReadPayload :: [eq, cmp].
note $TwrReadPayload :: doc("event twr-read 'A read that names a revision': A client reads at or after a revision it has seen (the revision of a reply it received). payload fields: [rev: u32]; delivery: none; elapsed: False; domain: False").
type $TwrReadAnsweredPayload :: TwrReadAnsweredPayload(rev: u32).
derive $TwrReadAnsweredPayload :: [eq, cmp].
note $TwrReadAnsweredPayload :: doc("event twr-read-answered 'The follower answers a read': The answer carries the revision the follower had applied. payload fields: [rev: u32]; delivery: none; elapsed: False; domain: False").
type $TwrConflictPayload :: TwrConflictPayload(writer: str, length: u32, epoch: u32).
derive $TwrConflictPayload :: [eq, cmp].
note $TwrConflictPayload :: doc("event twr-conflict 'The log refused an append at a stale position': The append was decided at a position (revision and generation counter) that is no longer the log's length: another commit landed since, under the same nonce. Nothing of it was written (the store's generation check). The refusal names what the store found: its length and nonce. payload fields: [writer: string; length: u32; epoch: u32]; delivery: none; elapsed: False; domain: False").
type $TwrYieldOverPayload :: TwrYieldOverPayload(writer: str).
derive $TwrYieldOverPayload :: [eq, cmp].
note $TwrYieldOverPayload :: doc("event twr-yield-over 'A fenced writer stops leaving the tenant to the other writer': YIELD (500 ms) after a writer was fenced: from then on its next batch takes the tenant back by rotating the nonce. (A later fence does not restart it in the model.) payload fields: [writer: string]; delivery: none; elapsed: False; domain: False").
type $TwrNotCommittedPayload :: TwrNotCommittedPayload(writer: str).
derive $TwrNotCommittedPayload :: [eq, cmp].
note $TwrNotCommittedPayload :: doc("event twr-not-committed 'The writer answers intents as not committed': A batch fenced off for the third time is answered as not committed, for the caller to send again; nothing of it is in the log. There is no redirect. payload fields: [writer: string]; delivery: none; elapsed: False; domain: False").
type $FstSignInPayload :: FstSignInPayload(tab: u32, person: u32).
derive $FstSignInPayload :: [eq, cmp].
note $FstSignInPayload :: doc("event fst-sign-in 'The person signs in in a tab': A tab of the browser posts a sign-in; the person is a number standing for a principal. payload fields: [tab: u32; person: u32]; delivery: none; elapsed: False; domain: False").
type $FstSignedInPayload :: FstSignedInPayload(tab: u32, session: u32, person: u32).
derive $FstSignedInPayload :: [eq, cmp].
note $FstSignedInPayload :: doc("event fst-signed-in 'The sign-in reply reaches the tab': The gateway set the browser's cookie to the new session and answers the tab that asked with it and its request token (here, the session's number). payload fields: [tab: u32; session: u32; person: u32]; delivery: none; elapsed: False; domain: False").
type $FstSignOutPayload :: FstSignOutPayload(tab: u32).
derive $FstSignOutPayload :: [eq, cmp].
note $FstSignOutPayload :: doc("event fst-sign-out 'The person signs out in a tab':  payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FstSignedOutPayload :: FstSignedOutPayload(tab: u32).
derive $FstSignedOutPayload :: [eq, cmp].
note $FstSignedOutPayload :: doc("event fst-signed-out 'The sign-out reply reaches the tab':  payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FstSessionEndedPayload :: FstSessionEndedPayload(session: u32).
derive $FstSessionEndedPayload :: [eq, cmp].
note $FstSessionEndedPayload :: doc("event fst-session-ended 'A session's sockets hear that it ended': The session frame the backend sends on every socket of a session that ended (crates/backend/src/ws.rs), to every tab of the browser. payload fields: [session: u32]; delivery: none; elapsed: False; domain: False").
type $FstSocketClosedPayload :: FstSocketClosedPayload(session: u32).
derive $FstSocketClosedPayload :: [eq, cmp].
note $FstSocketClosedPayload :: doc("event fst-socket-closed 'A session's sockets are closed': After the frame the backend closes each socket of the ended session; a tab whose socket closes reconnects, is refused, and reads the session (web/src/kernel/update.js ws_closed). payload fields: [session: u32]; delivery: none; elapsed: False; domain: False").
type $FstSavePayload :: FstSavePayload(tab: u32).
derive $FstSavePayload :: [eq, cmp].
note $FstSavePayload :: doc("event fst-save 'The person saves in a tab':  payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FstWritePayload :: FstWritePayload(tab: u32, token: u32, person: u32).
derive $FstWritePayload :: [eq, cmp].
note $FstWritePayload :: doc("event fst-write 'A tab sends a write': With the browser's cookie (whatever session it holds now) and the request token the tab holds, for the person the tab shows. payload fields: [tab: u32; token: u32; person: u32]; delivery: none; elapsed: False; domain: False").
type $FstWriteRefusedPayload :: FstWriteRefusedPayload(tab: u32).
derive $FstWriteRefusedPayload :: [eq, cmp].
note $FstWriteRefusedPayload :: doc("event fst-write-refused 'A write is refused for its request token':  payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FstSessionReadPayload :: FstSessionReadPayload(tab: u32).
derive $FstSessionReadPayload :: [eq, cmp].
note $FstSessionReadPayload :: doc("event fst-session-read 'A tab reads the session':  payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FstSessionIsPayload :: FstSessionIsPayload(tab: u32, session: u32, person: u32).
derive $FstSessionIsPayload :: [eq, cmp].
note $FstSessionIsPayload :: doc("event fst-session-is 'The session reply reaches the tab': The session the browser's cookie names now, its token and person (0 for none). payload fields: [tab: u32; session: u32; person: u32]; delivery: none; elapsed: False; domain: False").
type $FstTabSignedOutPayload :: FstTabSignedOutPayload(tab: u32).
derive $FstTabSignedOutPayload :: [eq, cmp].
note $FstTabSignedOutPayload :: doc("event fst-tab-signed-out 'A tab falls back to signed out':  payload fields: [tab: u32]; delivery: none; elapsed: False; domain: False").
type $FstTabShowsPayload :: FstTabShowsPayload(tab: u32, person: u32).
derive $FstTabShowsPayload :: [eq, cmp].
note $FstTabShowsPayload :: doc("event fst-tab-shows 'A tab shows the person the cookie names':  payload fields: [tab: u32; person: u32]; delivery: none; elapsed: False; domain: False").
type $LdCommitPayload :: LdCommitPayload(proc: str).
derive $LdCommitPayload :: [eq, cmp].
note $LdCommitPayload :: doc("event ld-commit 'A request commits a write through a process': A write of the tenant, routed to process proc, goes to the tenant writer. payload fields: [proc: string]; delivery: none; elapsed: False; domain: False").
type $LdAppendPayload :: LdAppendPayload(proc: str).
derive $LdAppendPayload :: [eq, cmp].
note $LdAppendPayload :: doc("event ld-append 'The writer appends to the tenant log':  payload fields: [proc: string]; delivery: none; elapsed: False; domain: False").
type $LdHintPayload :: LdHintPayload(seq: u32).
derive $LdHintPayload :: [eq, cmp].
note $LdHintPayload :: doc("event ld-hint 'The log of the tenant advanced': A wake-up for every process that has subscribers of the tenant (for example a database notification). It carries no data and may be lost. payload fields: [seq: u32]; delivery: none; elapsed: False; domain: False").
type $LdTickPayload :: LdTickPayload(proc: str).
derive $LdTickPayload :: [eq, cmp].
note $LdTickPayload :: doc("event ld-tick 'A process looks at the log on its own': The periodic read of each subscribed tenant's log head, which makes a lost hint late, not lost. payload fields: [proc: string]; delivery: none; elapsed: False; domain: False").
type $LdDeliveredPayload :: LdDeliveredPayload(proc: str, seq: u32).
derive $LdDeliveredPayload :: [eq, cmp].
note $LdDeliveredPayload :: doc("event ld-delivered 'A process tells its subscribers of the log up to an entry':  payload fields: [proc: string; seq: u32]; delivery: none; elapsed: False; domain: False").
type $LdReconnectPayload :: LdReconnectPayload(to: str).
derive $LdReconnectPayload :: [eq, cmp].
note $LdReconnectPayload :: doc("event ld-reconnect 'The subscriber connects to another process': Its process stopped or was replaced; the client reconnects, to whichever process the load balancer picks. payload fields: [to: string]; delivery: none; elapsed: False; domain: False").
type $LdResumePayload :: LdResumePayload(proc: str, from: u32).
derive $LdResumePayload :: [eq, cmp].
note $LdResumePayload :: doc("event ld-resume 'A subscriber resumes on a process from the last entry it heard':  payload fields: [proc: string; from: u32]; delivery: none; elapsed: False; domain: False").
type $DfrPublishPayload :: DfrPublishPayload(author: u32, base: u32, content: u32, widens: u32, approved: u32, staged: u32).
derive $DfrPublishPayload :: [eq, cmp].
note $DfrPublishPayload :: doc("event dfr-publish 'An author publishes a staged candidate': base is the revision the draft was made against; content stands for the candidate's content hash; widens is 1 when the impact report says someone gains access, approved 1 when an owner approved that; staged is 1 when the candidate was staged (compiled, checked, with its impact report). payload fields: [author: u32; base: u32; content: u32; widens: u32; approved: u32; staged: u32]; delivery: none; elapsed: False; domain: False").
type $DfrRollbackPayload :: DfrRollbackPayload(author: u32, base: u32, to: u32, reversible: u32).
derive $DfrRollbackPayload :: [eq, cmp].
note $DfrRollbackPayload :: doc("event dfr-rollback 'An author rolls back to an earlier revision': Publishes the immutable candidate of revision to as a new revision; reversible is what staging said of the changes since. payload fields: [author: u32; base: u32; to: u32; reversible: u32]; delivery: none; elapsed: False; domain: False").
type $DfrDirectPayload :: DfrDirectPayload(author: u32).
derive $DfrDirectPayload :: [eq, cmp].
note $DfrDirectPayload :: doc("event dfr-direct 'A definition change is attempted outside the pipeline': A schema or interface change sent straight to the tenant, not as a staged candidate. payload fields: [author: u32]; delivery: none; elapsed: False; domain: False").
type $DfrRefusedPayload :: DfrRefusedPayload(author: u32, reason: u32).
derive $DfrRefusedPayload :: [eq, cmp].
note $DfrRefusedPayload :: doc("event dfr-refused 'A publish is refused': reason: 1 the base is no longer live (rebase and stage again), 2 it widens access without an owner's approval, 3 it was not staged, 4 not through the pipeline, 5 the change cannot be undone. payload fields: [author: u32; reason: u32]; delivery: none; elapsed: False; domain: False").
type $DfrAdvancedPayload :: DfrAdvancedPayload(rev: u32).
derive $DfrAdvancedPayload :: [eq, cmp].
note $DfrAdvancedPayload :: doc("event dfr-advanced 'The live revision moved': An entry of the tenant log, delivered to clients by live delivery (D-LIVE-1); it may be lost on the way to a client. payload fields: [rev: u32]; delivery: none; elapsed: False; domain: False").
type $DfrFetchPayload :: DfrFetchPayload(client: u32).
derive $DfrFetchPayload :: [eq, cmp].
note $DfrFetchPayload :: doc("event dfr-fetch 'A client reads the interface of the live revision':  payload fields: [client: u32]; delivery: none; elapsed: False; domain: False").
type $DfrManifestPayload :: DfrManifestPayload(client: u32, rev: u32).
derive $DfrManifestPayload :: [eq, cmp].
note $DfrManifestPayload :: doc("event dfr-manifest 'The interface of the live revision reaches the client':  payload fields: [client: u32; rev: u32]; delivery: none; elapsed: False; domain: False").
type $DfrHeartbeatPayload :: DfrHeartbeatPayload(client: u32).
derive $DfrHeartbeatPayload :: [eq, cmp].
note $DfrHeartbeatPayload :: doc("event dfr-heartbeat 'A client's heartbeat is due':  payload fields: [client: u32]; delivery: none; elapsed: False; domain: False").
type $DfrHeartbeatQPayload :: DfrHeartbeatQPayload(client: u32).
derive $DfrHeartbeatQPayload :: [eq, cmp].
note $DfrHeartbeatQPayload :: doc("event dfr-heartbeat-q 'A client asks for the log head':  payload fields: [client: u32]; delivery: none; elapsed: False; domain: False").
type $DfrPongPayload :: DfrPongPayload(client: u32, rev: u32).
derive $DfrPongPayload :: [eq, cmp].
note $DfrPongPayload :: doc("event dfr-pong 'The log head reaches the client, with the live revision':  payload fields: [client: u32; rev: u32]; delivery: none; elapsed: False; domain: False").
type $DfrSavePayload :: DfrSavePayload(client: u32).
derive $DfrSavePayload :: [eq, cmp].
note $DfrSavePayload :: doc("event dfr-save 'The person saves in a client':  payload fields: [client: u32]; delivery: none; elapsed: False; domain: False").
type $DfrWritePayload :: DfrWritePayload(client: u32, rev: u32).
derive $DfrWritePayload :: [eq, cmp].
note $DfrWritePayload :: doc("event dfr-write 'A client sends a write, naming the revision it was decided on':  payload fields: [client: u32; rev: u32]; delivery: none; elapsed: False; domain: False").
type $DfrWriteRefusedPayload :: DfrWriteRefusedPayload(client: u32).
derive $DfrWriteRefusedPayload :: [eq, cmp].
note $DfrWriteRefusedPayload :: doc("event dfr-write-refused 'A write is refused because the definition moved':  payload fields: [client: u32]; delivery: none; elapsed: False; domain: False").
type $DfrPreviewPayload :: DfrPreviewPayload(client: u32, rev: u32).
derive $DfrPreviewPayload :: [eq, cmp].
note $DfrPreviewPayload :: doc("event dfr-preview 'A client previews a candidate': The session reads the candidate's revision instead of the live one. payload fields: [client: u32; rev: u32]; delivery: none; elapsed: False; domain: False").
type $CmMoveRequestedPayload :: CmMoveRequestedPayload(targetBackend: str).
derive $CmMoveRequestedPayload :: [eq, cmp].
note $CmMoveRequestedPayload :: doc("event cm-move-requested 'Cell move requested': An operator asks to move the tenant to a cell; the payload names the backend of the target cell. payload fields: [targetBackend: string]; delivery: none; elapsed: False; domain: False").
type $CmWriteRequestedPayload :: CmWriteRequestedPayload().
derive $CmWriteRequestedPayload :: [eq, cmp].
note $CmWriteRequestedPayload :: doc("event cm-write-requested 'Write requested': A client sends a write for the tenant; the gateway routes it by the directory. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CmSourceWritePayload :: CmSourceWritePayload().
derive $CmSourceWritePayload :: [eq, cmp].
note $CmSourceWritePayload :: doc("event cm-source-write 'Write at the source cell': A write routed to the source cell, in flight until it arrives. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CmTargetWritePayload :: CmTargetWritePayload().
derive $CmTargetWritePayload :: [eq, cmp].
note $CmTargetWritePayload :: doc("event cm-target-write 'Write at the target cell': A write routed to the target cell after the switch. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CmWriteDeferredPayload :: CmWriteDeferredPayload().
derive $CmWriteDeferredPayload :: [eq, cmp].
note $CmWriteDeferredPayload :: doc("event cm-write-deferred 'Write deferred': The gateway answers a write during the cutover with a retryable refusal. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CmWriteRefusedPayload :: CmWriteRefusedPayload().
derive $CmWriteRefusedPayload :: [eq, cmp].
note $CmWriteRefusedPayload :: doc("event cm-write-refused 'Write refused by a cell': A cell that is not serving the tenant (fenced, or not yet activated) refuses a write and acknowledges nothing. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CmExportRequestedPayload :: CmExportRequestedPayload().
derive $CmExportRequestedPayload :: [eq, cmp].
note $CmExportRequestedPayload :: doc("event cm-export-requested 'Export requested': The coordinator asks the source for a transfer image of the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $CmExportedPayload :: CmExportedPayload(upTo: u64).
derive $CmExportedPayload :: [eq, cmp].
note $CmExportedPayload :: doc("event cm-exported 'Transfer image written': The source wrote a consistent export of the tenant at a journal position. payload fields: [upTo: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $CmImportedPayload :: CmImportedPayload(upTo: u64).
derive $CmImportedPayload :: [eq, cmp].
note $CmImportedPayload :: doc("event cm-imported 'Transfer image imported': The target imported the export. payload fields: [upTo: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $CmImportRefusedPayload :: CmImportRefusedPayload().
derive $CmImportRefusedPayload :: [eq, cmp].
note $CmImportRefusedPayload :: doc("event cm-import-refused 'Import refused': The target refused the import, for want of capacity. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $CmFencePayload :: CmFencePayload(gen: u64).
derive $CmFencePayload :: [eq, cmp].
note $CmFencePayload :: doc("event cm-fence 'Fence the source': The directory granted a new writer generation; the source must commit nothing under the old one. payload fields: [gen: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $CmFencedPayload :: CmFencedPayload(upTo: u64).
derive $CmFencedPayload :: [eq, cmp].
note $CmFencedPayload :: doc("event cm-fenced 'Source fenced': The source stopped committing and reports its last journal position. payload fields: [upTo: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $CmCatchUpPayload :: CmCatchUpPayload(from: u64, upTo: u64).
derive $CmCatchUpPayload :: [eq, cmp].
note $CmCatchUpPayload :: doc("event cm-catch-up 'Catch-up batch': The journal entries of the source from one position up to another, for the target to apply by position. payload fields: [from: u64; upTo: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $CmCaughtUpPayload :: CmCaughtUpPayload(upTo: u64).
derive $CmCaughtUpPayload :: [eq, cmp].
note $CmCaughtUpPayload :: doc("event cm-caught-up 'Target caught up': The target applied the entries up to a position. payload fields: [upTo: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $CmActivatePayload :: CmActivatePayload().
derive $CmActivatePayload :: [eq, cmp].
note $CmActivatePayload :: doc("event cm-activate 'Activate the target': The directory names the target as the cell of the tenant; the target starts accepting writes. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $CmSwitchedPayload :: CmSwitchedPayload().
derive $CmSwitchedPayload :: [eq, cmp].
note $CmSwitchedPayload :: doc("event cm-switched 'Directory switched': The directory switched the tenant to the target cell: the commit point of the move. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CmUnfencePayload :: CmUnfencePayload(gen: u64).
derive $CmUnfencePayload :: [eq, cmp].
note $CmUnfencePayload :: doc("event cm-unfence 'Unfence the source': The rollback grants the source a new writer generation and it serves again. payload fields: [gen: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $CmUnfencedPayload :: CmUnfencedPayload().
derive $CmUnfencedPayload :: [eq, cmp].
note $CmUnfencedPayload :: doc("event cm-unfenced 'Source serving again': The source accepts writes again under the new generation. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $CmDiscardPayload :: CmDiscardPayload().
derive $CmDiscardPayload :: [eq, cmp].
note $CmDiscardPayload :: doc("event cm-discard 'Discard the target copy': The rollback removes what the target imported. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $CmMoveRolledBackPayload :: CmMoveRolledBackPayload().
derive $CmMoveRolledBackPayload :: [eq, cmp].
note $CmMoveRolledBackPayload :: doc("event cm-move-rolled-back 'Move rolled back': The move ended without a switch; the source serves. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $CmMoverCrashedPayload :: CmMoverCrashedPayload().
derive $CmMoverCrashedPayload :: [eq, cmp].
note $CmMoverCrashedPayload :: doc("event cm-mover-crashed 'Move coordinator stopped': The process that runs the move stops. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CmMoverRestartedPayload :: CmMoverRestartedPayload().
derive $CmMoverRestartedPayload :: [eq, cmp].
note $CmMoverRestartedPayload :: doc("event cm-mover-restarted 'Move coordinator restarted': A coordinator starts, reads the move record from the control directory and resumes it. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CmTargetFilledPayload :: CmTargetFilledPayload().
derive $CmTargetFilledPayload :: [eq, cmp].
note $CmTargetFilledPayload :: doc("event cm-target-filled 'Target cell filled': The target cell runs out of room, for example because its other tenants grew. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $CmCopyDamagedPayload :: CmCopyDamagedPayload().
derive $CmCopyDamagedPayload :: [eq, cmp].
note $CmCopyDamagedPayload :: doc("event cm-copy-damaged 'Target copy damaged': The state the target holds no longer equals what was exported. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TsrWritePayload :: TsrWritePayload().
derive $TsrWritePayload :: [eq, cmp].
note $TsrWritePayload :: doc("event tsr-write 'Tenant write': A write to the tenant being restored. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TsrNeighbourWritePayload :: TsrNeighbourWritePayload().
derive $TsrNeighbourWritePayload :: [eq, cmp].
note $TsrNeighbourWritePayload :: doc("event tsr-neighbour-write 'Write to another tenant of the cell': A write to another tenant whose file is on the same volume. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $TsrSegmentPayload :: TsrSegmentPayload(from: u64, upTo: u64).
derive $TsrSegmentPayload :: [eq, cmp].
note $TsrSegmentPayload :: doc("event tsr-segment 'Log segment shipped': A segment of the write-ahead log of the tenant file, covering the positions after from up to upTo, reaches the archive. payload fields: [from: u64; upTo: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $TsrSnapshotPayload :: TsrSnapshotPayload().
derive $TsrSnapshotPayload :: [eq, cmp].
note $TsrSnapshotPayload :: doc("event tsr-snapshot 'New archive generation': The shipper found a gap and wrote a new snapshot of the tenant file, starting a new generation. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $TsrRestoreRequestedPayload :: TsrRestoreRequestedPayload(point: u64).
derive $TsrRestoreRequestedPayload :: [eq, cmp].
note $TsrRestoreRequestedPayload :: doc("event tsr-restore-requested 'Restore requested': An operator asks to restore the tenant to a journal position. payload fields: [point: u64]; delivery: none; elapsed: False; domain: False").
type $TsrRestoreRefusedPayload :: TsrRestoreRefusedPayload().
derive $TsrRestoreRefusedPayload :: [eq, cmp].
note $TsrRestoreRefusedPayload :: doc("event tsr-restore-refused 'Restore refused': The point is not restorable from the archive; the refusal names the nearest restorable points. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TsrSideBuiltPayload :: TsrSideBuiltPayload().
derive $TsrSideBuiltPayload :: [eq, cmp].
note $TsrSideBuiltPayload :: doc("event tsr-side-built 'Side file built': The side file was rebuilt from the generation snapshot and the log up to the point, and its hash equals the journal hash at the point. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $TsrVerifyPayload :: TsrVerifyPayload().
derive $TsrVerifyPayload :: [eq, cmp].
note $TsrVerifyPayload :: doc("event tsr-verify 'Verify the side file': The hash of the side file is compared with the hash the journal records at the point. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $TsrSwapPayload :: TsrSwapPayload().
derive $TsrSwapPayload :: [eq, cmp].
note $TsrSwapPayload :: doc("event tsr-swap 'Swap the restored file in': The cutover swaps the side file in place of the live file. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $TsrRestoredPayload :: TsrRestoredPayload().
derive $TsrRestoredPayload :: [eq, cmp].
note $TsrRestoredPayload :: doc("event tsr-restored 'Tenant restored': The restored file serves the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $TsrWriteRefusedPayload :: TsrWriteRefusedPayload().
derive $TsrWriteRefusedPayload :: [eq, cmp].
note $TsrWriteRefusedPayload :: doc("event tsr-write-refused 'Write refused during the swap': The tenant is fenced for the swap; the write is refused and acknowledged to no one. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PgrWritePayload :: PgrWritePayload().
derive $PgrWritePayload :: [eq, cmp].
note $PgrWritePayload :: doc("event pgr-write 'Tenant write': A write to the tenant being restored. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PgrNeighbourWritePayload :: PgrNeighbourWritePayload().
derive $PgrNeighbourWritePayload :: [eq, cmp].
note $PgrNeighbourWritePayload :: doc("event pgr-neighbour-write 'Write to another tenant of the instance': A write to another tenant held by the same PostgreSQL server. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PgrRestoreRequestedPayload :: PgrRestoreRequestedPayload(point: u64).
derive $PgrRestoreRequestedPayload :: [eq, cmp].
note $PgrRestoreRequestedPayload :: doc("event pgr-restore-requested 'Restore requested': An operator asks to restore the tenant to a journal position. payload fields: [point: u64]; delivery: none; elapsed: False; domain: False").
type $PgrSideRecoveredPayload :: PgrSideRecoveredPayload(point: u64).
derive $PgrSideRecoveredPayload :: [eq, cmp].
note $PgrSideRecoveredPayload :: doc("event pgr-side-recovered 'Side instance recovered': The instance backup was recovered into a side instance; the payload is the journal position of the tenant it reached. payload fields: [point: u64]; delivery: none; elapsed: False; domain: False").
type $PgrRecoveryTimedOutPayload :: PgrRecoveryTimedOutPayload().
derive $PgrRecoveryTimedOutPayload :: [eq, cmp].
note $PgrRecoveryTimedOutPayload :: doc("event pgr-recovery-timed-out 'Side recovery deadline passed': The side instance did not report its recovery within the deadline. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: True; domain: False").
type $PgrSwapPayload :: PgrSwapPayload().
derive $PgrSwapPayload :: [eq, cmp].
note $PgrSwapPayload :: doc("event pgr-swap 'Swap the extracted tenant in': The cutover imports the extracted tenant in place of the live one. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $PgrRestoredPayload :: PgrRestoredPayload().
derive $PgrRestoredPayload :: [eq, cmp].
note $PgrRestoredPayload :: doc("event pgr-restored 'Tenant restored': The restored state serves the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PgrRestoreRefusedPayload :: PgrRestoreRefusedPayload().
derive $PgrRestoreRefusedPayload :: [eq, cmp].
note $PgrRestoreRefusedPayload :: doc("event pgr-restore-refused 'Restore refused': The side instance did not reach the requested point; nothing changes. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $PgrSideDestroyPayload :: PgrSideDestroyPayload().
derive $PgrSideDestroyPayload :: [eq, cmp].
note $PgrSideDestroyPayload :: doc("event pgr-side-destroy 'Destroy the side instance': The side instance and its storage are deleted. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $PgrWriteRefusedPayload :: PgrWriteRefusedPayload().
derive $PgrWriteRefusedPayload :: [eq, cmp].
note $PgrWriteRefusedPayload :: doc("event pgr-write-refused 'Write refused during the swap': The tenant is fenced for the swap; the write is refused and acknowledged to no one. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $BkeTenantPlacedPayload :: BkeTenantPlacedPayload(backend: str).
derive $BkeTenantPlacedPayload :: [eq, cmp].
note $BkeTenantPlacedPayload :: doc("event bke-tenant-placed 'Tenant placed': The tenant is placed on a cell of the given backend. payload fields: [backend: string]; delivery: none; elapsed: False; domain: False").
type $BkeInstanceBackupTakenPayload :: BkeInstanceBackupTakenPayload().
derive $BkeInstanceBackupTakenPayload :: [eq, cmp].
note $BkeInstanceBackupTakenPayload :: doc("event bke-instance-backup-taken 'Instance backup taken': An instance-level backup or snapshot of a PostgreSQL cell now holds the tenant; it does not use the tenant key. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $BkeKeyedCopyWrittenPayload :: BkeKeyedCopyWrittenPayload().
derive $BkeKeyedCopyWrittenPayload :: [eq, cmp].
note $BkeKeyedCopyWrittenPayload :: doc("event bke-keyed-copy-written 'Copy under the tenant key written': A shipped log segment of a SQLite cell or a logical export of a PostgreSQL cell, encrypted under the data key of the tenant. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $BkeSideInstanceMadePayload :: BkeSideInstanceMadePayload().
derive $BkeSideInstanceMadePayload :: [eq, cmp].
note $BkeSideInstanceMadePayload :: doc("event bke-side-instance-made 'Side instance made': A restore of another tenant of the cell recovered the instance into a side instance, which holds this tenant too. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $BkeSideInstanceDestroyedPayload :: BkeSideInstanceDestroyedPayload().
derive $BkeSideInstanceDestroyedPayload :: [eq, cmp].
note $BkeSideInstanceDestroyedPayload :: doc("event bke-side-instance-destroyed 'Side instance destroyed': The side instance was destroyed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $BkeBackupExpiredPayload :: BkeBackupExpiredPayload().
derive $BkeBackupExpiredPayload :: [eq, cmp].
note $BkeBackupExpiredPayload :: doc("event bke-backup-expired 'Instance backup expired': An instance-level backup that holds the tenant reached the end of its retention and was removed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $BkeEraseRequestedPayload :: BkeEraseRequestedPayload().
derive $BkeEraseRequestedPayload :: [eq, cmp].
note $BkeEraseRequestedPayload :: doc("event bke-erase-requested 'Erasure of the tenant requested': The tenant is deleted and its data key destroyed. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $BkeReceiptIssuedPayload :: BkeReceiptIssuedPayload().
derive $BkeReceiptIssuedPayload :: [eq, cmp].
note $BkeReceiptIssuedPayload :: doc("event bke-receipt-issued 'Erasure receipt issued': The erasure receipt states that no readable copy of the tenant remains. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $BkeReceiptDeferredPayload :: BkeReceiptDeferredPayload().
derive $BkeReceiptDeferredPayload :: [eq, cmp].
note $BkeReceiptDeferredPayload :: doc("event bke-receipt-deferred 'Erasure receipt deferred': The receipt is held until the last copy outside the key expires, and its date is stated. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RtsRequestPayload :: RtsRequestPayload().
derive $RtsRequestPayload :: [eq, cmp].
note $RtsRequestPayload :: doc("event rts-request 'Request for the tenant': A client sends a write for the tenant to the gateway. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RtsBlueWritePayload :: RtsBlueWritePayload().
derive $RtsBlueWritePayload :: [eq, cmp].
note $RtsBlueWritePayload :: doc("event rts-blue-write 'Write routed to the old colour': The gateway routes a write of the tenant to the colour of release N. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RtsGreenWritePayload :: RtsGreenWritePayload().
derive $RtsGreenWritePayload :: [eq, cmp].
note $RtsGreenWritePayload :: doc("event rts-green-write 'Write routed to the new colour': The gateway routes a write of the tenant to the colour of release N+1. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RtsReadinessPayload :: RtsReadinessPayload(deps: bool).
derive $RtsReadinessPayload :: [eq, cmp].
note $RtsReadinessPayload :: doc("event rts-readiness 'Readiness of the new colour': The new colour reports its readiness for the tenant: deps is true only when the store of the cell of the tenant, the control directory and the key service answered a real round trip and the layout of the tenant is one it reads (REL-6331). payload fields: [deps: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $RtsSwitchRequestedPayload :: RtsSwitchRequestedPayload().
derive $RtsSwitchRequestedPayload :: [eq, cmp].
note $RtsSwitchRequestedPayload :: doc("event rts-switch-requested 'Switch of the tenant requested': The release controller asks to switch the writer of the tenant to the new colour. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RtsSwitchRefusedPayload :: RtsSwitchRefusedPayload().
derive $RtsSwitchRefusedPayload :: [eq, cmp].
note $RtsSwitchRefusedPayload :: doc("event rts-switch-refused 'Switch refused': The switch was refused because the new colour is not ready for the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RtsHoldPayload :: RtsHoldPayload().
derive $RtsHoldPayload :: [eq, cmp].
note $RtsHoldPayload :: doc("event rts-hold 'Hold the requests of the tenant': The gateway holds new requests of the tenant until the switch ends. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RtsFencePayload :: RtsFencePayload(gen: u64).
derive $RtsFencePayload :: [eq, cmp].
note $RtsFencePayload :: doc("event rts-fence 'Fence the old colour': The directory granted the tenant a new writer generation; the old colour commits nothing under the old one and reports when it has drained. payload fields: [gen: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $RtsDrainedPayload :: RtsDrainedPayload().
derive $RtsDrainedPayload :: [eq, cmp].
note $RtsDrainedPayload :: doc("event rts-drained 'Old colour drained': The old colour has finished or handed back every write it held for the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RtsHandbackPayload :: RtsHandbackPayload().
derive $RtsHandbackPayload :: [eq, cmp].
note $RtsHandbackPayload :: doc("event rts-handback 'Write handed back': A fenced colour returns an uncommitted write to the gateway instead of refusing it. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RtsActivatePayload :: RtsActivatePayload(gen: u64).
derive $RtsActivatePayload :: [eq, cmp].
note $RtsActivatePayload :: doc("event rts-activate 'Activate the new colour': The directory names the new colour as the writer of the tenant under the new generation. payload fields: [gen: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $RtsUnfencePayload :: RtsUnfencePayload(gen: u64).
derive $RtsUnfencePayload :: [eq, cmp].
note $RtsUnfencePayload :: doc("event rts-unfence 'Unfence the old colour': The directory names the old colour as the writer again, under a new generation. payload fields: [gen: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $RtsReleasePayload :: RtsReleasePayload(colour: str).
derive $RtsReleasePayload :: [eq, cmp].
note $RtsReleasePayload :: doc("event rts-release 'Release the held requests': The gateway releases the requests it held to the colour that now writes for the tenant. payload fields: [colour: string]; delivery: at-least-once; elapsed: False; domain: False").
type $RtsFlushPayload :: RtsFlushPayload(n: u64, colour: str).
derive $RtsFlushPayload :: [eq, cmp].
note $RtsFlushPayload :: doc("event rts-flush 'Held requests delivered': The held requests of the tenant reach the colour that writes for it. payload fields: [n: u64; colour: string]; delivery: at-least-once; elapsed: False; domain: False").
type $RtsRefusedPayload :: RtsRefusedPayload().
derive $RtsRefusedPayload :: [eq, cmp].
note $RtsRefusedPayload :: doc("event rts-refused 'Write refused': A write of the tenant was refused. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RtsSwitchedPayload :: RtsSwitchedPayload().
derive $RtsSwitchedPayload :: [eq, cmp].
note $RtsSwitchedPayload :: doc("event rts-switched 'Tenant switched': The writer of the tenant is the new colour. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RtsSwitchRolledBackPayload :: RtsSwitchRolledBackPayload().
derive $RtsSwitchRolledBackPayload :: [eq, cmp].
note $RtsSwitchRolledBackPayload :: doc("event rts-switch-rolled-back 'Switch rolled back': The switch was abandoned and the old colour writes for the tenant again. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RtsControllerCrashedPayload :: RtsControllerCrashedPayload().
derive $RtsControllerCrashedPayload :: [eq, cmp].
note $RtsControllerCrashedPayload :: doc("event rts-controller-crashed 'Release controller stopped': The release controller stopped during the switch. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RtsControllerRestartedPayload :: RtsControllerRestartedPayload().
derive $RtsControllerRestartedPayload :: [eq, cmp].
note $RtsControllerRestartedPayload :: doc("event rts-controller-restarted 'Release controller restarted': The release controller restarted and reads the switch record. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $MwStepStartedPayload :: MwStepStartedPayload().
derive $MwStepStartedPayload :: [eq, cmp].
note $MwStepStartedPayload :: doc("event mw-step-started 'Migration step started': The release controller starts the expanding migration step of a release, after the new colour is verified (REL-5851). no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $MwExpandPayload :: MwExpandPayload(tenant: str, backend: str).
derive $MwExpandPayload :: [eq, cmp].
note $MwExpandPayload :: doc("event mw-expand 'Expand one tenant': The migration runner applies the expanding steps to one tenant: on a SQLite cell on the cell host, one transaction per tenant file; on a PostgreSQL cell as a migration job against the server of the cell, one transaction per tenant schema. payload fields: [tenant: string; backend: string]; delivery: at-least-once; elapsed: False; domain: False").
type $MwExpandedPayload :: MwExpandedPayload(tenant: str).
derive $MwExpandedPayload :: [eq, cmp].
note $MwExpandedPayload :: doc("event mw-expanded 'Tenant expanded': The expanding steps committed for the tenant. payload fields: [tenant: string]; delivery: at-least-once; elapsed: False; domain: False").
type $MwExpandFailedPayload :: MwExpandFailedPayload(tenant: str).
derive $MwExpandFailedPayload :: [eq, cmp].
note $MwExpandFailedPayload :: doc("event mw-expand-failed 'Tenant expansion failed': The expanding steps failed for the tenant and their transaction rolled back. payload fields: [tenant: string]; delivery: at-least-once; elapsed: False; domain: False").
type $MwLayoutBrokenPayload :: MwLayoutBrokenPayload(tenant: str).
derive $MwLayoutBrokenPayload :: [eq, cmp].
note $MwLayoutBrokenPayload :: doc("event mw-layout-broken 'A layout step fails for a tenant': A step of the layout change cannot be applied to the data of this tenant. payload fields: [tenant: string]; delivery: at-least-once; elapsed: False; domain: False").
type $MwCanaryHealthyPayload :: MwCanaryHealthyPayload().
derive $MwCanaryHealthyPayload :: [eq, cmp].
note $MwCanaryHealthyPayload :: doc("event mw-canary-healthy 'Canary criteria held': The canary tenants ran on the new colour for the soak of the release record without breaching its criteria. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $MwStepCompletedPayload :: MwStepCompletedPayload().
derive $MwStepCompletedPayload :: [eq, cmp].
note $MwStepCompletedPayload :: doc("event mw-step-completed 'Migration step completed': Every wave expanded and switched. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $MwStepStoppedPayload :: MwStepStoppedPayload().
derive $MwStepStoppedPayload :: [eq, cmp].
note $MwStepStoppedPayload :: doc("event mw-step-stopped 'Migration step stopped': A wave exceeded its failure limit; no later wave starts. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SfExpandedPayload :: SfExpandedPayload().
derive $SfExpandedPayload :: [eq, cmp].
note $SfExpandedPayload :: doc("event sf-expanded 'Layout expanded': The expanding step of release N+1 committed for the tenant: the new column exists beside the old one. Its readable-by is release N. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SfSwitchPayload :: SfSwitchPayload().
derive $SfSwitchPayload :: [eq, cmp].
note $SfSwitchPayload :: doc("event sf-switch 'Writer switched to the new colour': The writer of the tenant is the colour of release N+1. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SfRollbackPayload :: SfRollbackPayload().
derive $SfRollbackPayload :: [eq, cmp].
note $SfRollbackPayload :: doc("event sf-rollback 'Switch back to release N': The release controller switches the writer of the tenant back to the colour of release N. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SfWritePayload :: SfWritePayload(val: u64, x: u64).
derive $SfWritePayload :: [eq, cmp].
note $SfWritePayload :: doc("event sf-write 'Write of the record': A write of the record: val is the value of the field that changes representation, x the value of a field only release N+1 knows (an additive field). payload fields: [val: u64; x: u64]; delivery: at-least-once; elapsed: False; domain: False").
type $SfReadPayload :: SfReadPayload(by: str).
derive $SfReadPayload :: [eq, cmp].
note $SfReadPayload :: doc("event sf-read 'Read of the record': A read of the record served by the colour named. payload fields: [by: string]; delivery: at-least-once; elapsed: False; domain: False").
type $SfRetireNPayload :: SfRetireNPayload().
derive $SfRetireNPayload :: [eq, cmp].
note $SfRetireNPayload :: doc("event sf-retire-n 'Release N retired': The warm window of release N ended (REL-569): N no longer runs and is no longer a rollback target. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SfRaiseWriteVersionPayload :: SfRaiseWriteVersionPayload().
derive $SfRaiseWriteVersionPayload :: [eq, cmp].
note $SfRaiseWriteVersionPayload :: doc("event sf-raise-write-version 'Raise the write version': The release controller asks to raise the write version of the record kind to 2 in the control directory. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SfWriteVersionRefusedPayload :: SfWriteVersionRefusedPayload().
derive $SfWriteVersionRefusedPayload :: [eq, cmp].
note $SfWriteVersionRefusedPayload :: doc("event sf-write-version-refused 'Write version not raised': A binary that does not read the new version is live or a rollback target. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SfBackfillPayload :: SfBackfillPayload().
derive $SfBackfillPayload :: [eq, cmp].
note $SfBackfillPayload :: doc("event sf-backfill 'Migrate phase': A migration run re-encodes the stored records of the tenant in the write version. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SfContractPayload :: SfContractPayload().
derive $SfContractPayload :: [eq, cmp].
note $SfContractPayload :: doc("event sf-contract 'Contract requested': The contracting step (dropping the old column) is requested, in a release of its own (REL-574). no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SfContractedPayload :: SfContractedPayload().
derive $SfContractedPayload :: [eq, cmp].
note $SfContractedPayload :: doc("event sf-contracted 'Contracted': The old representation was removed. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SfContractRefusedPayload :: SfContractRefusedPayload().
derive $SfContractRefusedPayload :: [eq, cmp].
note $SfContractRefusedPayload :: doc("event sf-contract-refused 'Contract refused': A record is still in the old format, or a binary that reads only the old representation is live or a rollback target. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SfRollbackRefusedPayload :: SfRollbackRefusedPayload().
derive $SfRollbackRefusedPayload :: [eq, cmp].
note $SfRollbackRefusedPayload :: doc("event sf-rollback-refused 'Switch back refused': The older binary refused to serve the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JqRowCorruptedPayload :: JqRowCorruptedPayload().
derive $JqRowCorruptedPayload :: [eq, cmp].
note $JqRowCorruptedPayload :: doc("event jq-row-corrupted 'A job row cannot be decoded': Job j1 of the tenant is stored in bytes no reader can decode. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JqRowNewerPayload :: JqRowNewerPayload().
derive $JqRowNewerPayload :: [eq, cmp].
note $JqRowNewerPayload :: doc("event jq-row-newer 'A job row is in a newer format': Job j3 of the tenant is stored in a format version above what this worker reads. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JqPollPayload :: JqPollPayload().
derive $JqPollPayload :: [eq, cmp].
note $JqPollPayload :: doc("event jq-poll 'Worker polls the queue': The automation worker takes the next due job of the tenant in queue order. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JqQuarantinedPayload :: JqQuarantinedPayload().
derive $JqQuarantinedPayload :: [eq, cmp].
note $JqQuarantinedPayload :: doc("event jq-quarantined 'Job quarantined': A job that could not be decoded was moved to quarantine, with its raw bytes and the reason, and an alarm raised. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JqParkedPayload :: JqParkedPayload().
derive $JqParkedPayload :: [eq, cmp].
note $JqParkedPayload :: doc("event jq-parked 'Job left for a newer reader': A job in a newer format than the worker reads is left in the queue unleased, with an alarm. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JqDecoderFixedPayload :: JqDecoderFixedPayload().
derive $JqDecoderFixedPayload :: [eq, cmp].
note $JqDecoderFixedPayload :: doc("event jq-decoder-fixed 'Decoder fixed': A release that decodes the quarantined row is live. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JqQuarantineReleasedPayload :: JqQuarantineReleasedPayload().
derive $JqQuarantineReleasedPayload :: [eq, cmp].
note $JqQuarantineReleasedPayload :: doc("event jq-quarantine-released 'Quarantined job released': An operator releases the quarantined job back to the queue. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JqReaderUpgradedPayload :: JqReaderUpgradedPayload().
derive $JqReaderUpgradedPayload :: [eq, cmp].
note $JqReaderUpgradedPayload :: doc("event jq-reader-upgraded 'Worker reads the newer format': The worker of a release that reads the newer format takes over. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JuKernelDecidesDifferentlyPayload :: JuKernelDecidesDifferentlyPayload().
derive $JuKernelDecidesDifferentlyPayload :: [eq, cmp].
note $JuKernelDecidesDifferentlyPayload :: doc("event ju-kernel-decides-differently 'New kernel decides an intent differently': The kernel of the new release decides one intent of the journal of the tenant differently from the kernel that recorded it (a fix or a change of behaviour). no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JuEntryDamagedPayload :: JuEntryDamagedPayload().
derive $JuEntryDamagedPayload :: [eq, cmp].
note $JuEntryDamagedPayload :: doc("event ju-entry-damaged 'A recorded change is damaged': A recorded change of the journal of the tenant is damaged. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JuUpgradeRequestedPayload :: JuUpgradeRequestedPayload().
derive $JuUpgradeRequestedPayload :: [eq, cmp].
note $JuUpgradeRequestedPayload :: doc("event ju-upgrade-requested 'Serve under the new kernel': The release asks to serve the tenant under its kernel version. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JuServedByNewPayload :: JuServedByNewPayload().
derive $JuServedByNewPayload :: [eq, cmp].
note $JuServedByNewPayload :: doc("event ju-served-by-new 'Served by the new kernel': The tenant is served under the new kernel version. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JuServeRefusedPayload :: JuServeRefusedPayload().
derive $JuServeRefusedPayload :: [eq, cmp].
note $JuServeRefusedPayload :: doc("event ju-serve-refused 'New kernel refused': The journal of the tenant did not reproduce its recorded hash under the new release. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JuDifferentialRunPayload :: JuDifferentialRunPayload().
derive $JuDifferentialRunPayload :: [eq, cmp].
note $JuDifferentialRunPayload :: doc("event ju-differential-run 'Differential re-decision': A background job re-decides the journal intents of the tenant under the new kernel, off the serving path. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JuDivergenceReportedPayload :: JuDivergenceReportedPayload().
derive $JuDivergenceReportedPayload :: [eq, cmp].
note $JuDivergenceReportedPayload :: doc("event ju-divergence-reported 'Divergence reported': The re-decision of an intent under the new kernel differs from the recorded change; reported with the entry, never applied. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RtsRequestRefusedPayload :: RtsRequestRefusedPayload().
derive $RtsRequestRefusedPayload :: [eq, cmp].
note $RtsRequestRefusedPayload :: doc("event rts-request-refused 'Request refused': The gateway answered a request of the tenant with a refusal (an answer to retry counts). no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $SfNPredatesPreservationPayload :: SfNPredatesPreservationPayload().
derive $SfNPredatesPreservationPayload :: [eq, cmp].
note $SfNPredatesPreservationPayload :: doc("event sf-n-predates-preservation 'Release N drops unknown fields': Release N was built before D-6332: it decodes stored values into closed structures and drops the fields it does not know when it writes them back. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $JqDiscardRequestedPayload :: JqDiscardRequestedPayload().
derive $JqDiscardRequestedPayload :: [eq, cmp].
note $JqDiscardRequestedPayload :: doc("event jq-discard-requested 'Operator discards a quarantined job': An operator discards a quarantined job; the discard is recorded in the platform audit store (SCH-6332). no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $StbSqCommitPayload :: StbSqCommitPayload().
derive $StbSqCommitPayload :: [eq, cmp].
note $StbSqCommitPayload :: doc("event stb-sq-commit 'Commit on a SQLite cell': The tenant writer commits a batch to the tenant file of a SQLite cell (bound to the SQLite library's commit). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbPgCommitPayload :: StbPgCommitPayload().
derive $StbPgCommitPayload :: [eq, cmp].
note $StbPgCommitPayload :: doc("event stb-pg-commit 'Commit on a PostgreSQL cell': The tenant writer commits a batch to the tenant database of a PostgreSQL cell (bound to the PostgreSQL library's replicated commit). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbPgCommittedPayload :: StbPgCommittedPayload(count: i64, warning: bool).
derive $StbPgCommittedPayload :: [eq, cmp].
note $StbPgCommittedPayload :: doc("event stb-pg-committed 'Commit returned on a PostgreSQL cell': The PostgreSQL server returned COMMIT to the cell process: the highest commit position returned, and whether it came with the WARNING that the commit might not have been replicated (a cancelled wait for the standby). payload fields: [count: i64; warning: bool]; delivery: none; elapsed: False; domain: False").
type $StbDirCommitPayload :: StbDirCommitPayload().
derive $StbDirCommitPayload :: [eq, cmp].
note $StbDirCommitPayload :: doc("event stb-dir-commit 'Control directory change': The control plane commits a change of a placement or writer generation to the control directory. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbDirCommittedPayload :: StbDirCommittedPayload(count: i64, warning: bool).
derive $StbDirCommittedPayload :: [eq, cmp].
note $StbDirCommittedPayload :: doc("event stb-dir-committed 'Control directory change returned': The control directory returned the change to the control plane: the highest commit position returned, and whether it came with the WARNING that it might not have been replicated. payload fields: [count: i64; warning: bool]; delivery: none; elapsed: False; domain: False").
type $StbWritePayload :: StbWritePayload(backend: str).
derive $StbWritePayload :: [eq, cmp].
note $StbWritePayload :: doc("event stb-write 'Tenant write': A write of the tenant reaches its writer on a cell of the given backend. payload fields: [backend: string]; delivery: none; elapsed: False; domain: False").
type $StbMoveCutoverPayload :: StbMoveCutoverPayload(targetBackend: str).
derive $StbMoveCutoverPayload :: [eq, cmp].
note $StbMoveCutoverPayload :: doc("event stb-move-cutover 'Move cutover': The hashes of a move matched with the source fenced: the coordinator commits the switch of the placement to the target cell. payload fields: [targetBackend: string]; delivery: none; elapsed: False; domain: False").
type $StbMoveWritePayload :: StbMoveWritePayload().
derive $StbMoveWritePayload :: [eq, cmp].
note $StbMoveWritePayload :: doc("event stb-move-write 'Write during or after a move': A write of the moving tenant reaches the gateway. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbCellInstanceReplacedPayload :: StbCellInstanceReplacedPayload().
derive $StbCellInstanceReplacedPayload :: [eq, cmp].
note $StbCellInstanceReplacedPayload :: doc("event stb-cell-instance-replaced 'SQLite cell instance replaced': The instance serving a SQLite cell is replaced and its volume moves to the replacement (D-8311). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbPgSessionsOpenPayload :: StbPgSessionsOpenPayload(level: str).
derive $StbPgSessionsOpenPayload :: [eq, cmp].
note $StbPgSessionsOpenPayload :: doc("event stb-pg-sessions-open 'Tenant sessions open': The processes of a PostgreSQL cell open their sessions to the tenant database at the given isolation level. payload fields: [level: string]; delivery: none; elapsed: False; domain: False").
type $StbPgStaleAppendPayload :: StbPgStaleAppendPayload().
derive $StbPgStaleAppendPayload :: [eq, cmp].
note $StbPgStaleAppendPayload :: doc("event stb-pg-stale-append 'Stale writer appends': The writer that holds the tenant commits a batch: it reads the writer generation and appends to the journal. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbPgTakeoverRequestedPayload :: StbPgTakeoverRequestedPayload().
derive $StbPgTakeoverRequestedPayload :: [eq, cmp].
note $StbPgTakeoverRequestedPayload :: doc("event stb-pg-takeover-requested 'Takeover requested': Another process is to take the tenant's writer (a colour switch, D-6331). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbPgJobCompletePayload :: StbPgJobCompletePayload().
derive $StbPgJobCompletePayload :: [eq, cmp].
note $StbPgJobCompletePayload :: doc("event stb-pg-job-complete 'Late job completion (PostgreSQL)': The worker of a job records its outcome: it reads the lease token and writes the outcome. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbPgLeaseExpiredPayload :: StbPgLeaseExpiredPayload().
derive $StbPgLeaseExpiredPayload :: [eq, cmp].
note $StbPgLeaseExpiredPayload :: doc("event stb-pg-lease-expired 'Lease expired (PostgreSQL)': The lease authority re-grants the job: it reads whether an outcome is recorded and writes a new lease token (SCH-010). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbSqJobCompletePayload :: StbSqJobCompletePayload().
derive $StbSqJobCompletePayload :: [eq, cmp].
note $StbSqJobCompletePayload :: doc("event stb-sq-job-complete 'Late job completion (SQLite)': The worker of a job records its outcome on a SQLite cell. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbSqLeaseExpiredPayload :: StbSqLeaseExpiredPayload().
derive $StbSqLeaseExpiredPayload :: [eq, cmp].
note $StbSqLeaseExpiredPayload :: doc("event stb-sq-lease-expired 'Lease expired (SQLite)': The lease authority re-grants the job on a SQLite cell. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbExpandRequestedPayload :: StbExpandRequestedPayload(backend: str).
derive $StbExpandRequestedPayload :: [eq, cmp].
note $StbExpandRequestedPayload :: doc("event stb-expand-requested 'Expanding step of a tenant': The migration step reaches a tenant of a cell of the given backend (MIG-6331). payload fields: [backend: string]; delivery: none; elapsed: False; domain: False").
type $StbHoldPayload :: StbHoldPayload().
derive $StbHoldPayload :: [eq, cmp].
note $StbHoldPayload :: doc("event stb-hold 'Hold the tenant's writes': The gateway holds the tenant's writes and the writer is fenced and drained (the hold of REL-6332). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbReleasePayload :: StbReleasePayload().
derive $StbReleasePayload :: [eq, cmp].
note $StbReleasePayload :: doc("event stb-release 'Release the tenant's writes': The gateway releases the held writes to the writer the directory names. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbTenantWritePayload :: StbTenantWritePayload().
derive $StbTenantWritePayload :: [eq, cmp].
note $StbTenantWritePayload :: doc("event stb-tenant-write 'Write of the tenant': A write of the tenant reaches the gateway during the migration step. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbTenantReadPayload :: StbTenantReadPayload(who: str).
derive $StbTenantReadPayload :: [eq, cmp].
note $StbTenantReadPayload :: doc("event stb-tenant-read 'Read of the tenant': A request reads the tenant's tables in a transaction (ACCESS SHARE). payload fields: [who: string]; delivery: none; elapsed: False; domain: False").
type $StbArchiveWritePayload :: StbArchiveWritePayload().
derive $StbArchiveWritePayload :: [eq, cmp].
note $StbArchiveWritePayload :: doc("event stb-archive-write 'Write shipped to the archive': A commit of the tenant on a SQLite cell, which the streaming tool ships to the backup archive. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbZoneLostPayload :: StbZoneLostPayload().
derive $StbZoneLostPayload :: [eq, cmp].
note $StbZoneLostPayload :: doc("event stb-zone-lost 'Zone of the cell lost': The zone of a SQLite cell is lost with its volume; the tenant is restored in another zone from the archive (OPS-3122). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbArchiveConfiguredPayload :: StbArchiveConfiguredPayload().
derive $StbArchiveConfiguredPayload :: [eq, cmp].
note $StbArchiveConfiguredPayload :: doc("event stb-archive-configured 'Archive streaming configured': The streaming of a tenant file to the archive starts (D-8305: pages stay encrypted under the tenant data key). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbTenantErasedPayload :: StbTenantErasedPayload().
derive $StbTenantErasedPayload :: [eq, cmp].
note $StbTenantErasedPayload :: doc("event stb-tenant-erased 'Tenant erased': The erasure of the tenant is carried out (D-25). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbExportRequestedPayload :: StbExportRequestedPayload(backend: str).
derive $StbExportRequestedPayload :: [eq, cmp].
note $StbExportRequestedPayload :: doc("event stb-export-requested 'Tenant export': A tenant export (D-8310) starts on a cell of the given backend: it reads the journal position for the manifest, then the state. payload fields: [backend: string]; delivery: none; elapsed: False; domain: False").
type $StbTenantPlacedPayload :: StbTenantPlacedPayload().
derive $StbTenantPlacedPayload :: [eq, cmp].
note $StbTenantPlacedPayload :: doc("event stb-tenant-placed 'Tenant placed on a PostgreSQL cell': The control plane places a tenant on a PostgreSQL cell: its database is created and the serving colour opens its pool. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbColourSwitchPayload :: StbColourSwitchPayload().
derive $StbColourSwitchPayload :: [eq, cmp].
note $StbColourSwitchPayload :: doc("event stb-colour-switch 'Writer switch of the tenant': The tenant's writer switches colour (D-6331). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbTenantRemovedPayload :: StbTenantRemovedPayload().
derive $StbTenantRemovedPayload :: [eq, cmp].
note $StbTenantRemovedPayload :: doc("event stb-tenant-removed 'Tenant database removed': The tenant leaves the cell (a move after its retention, an erasure, the end of a restore window): its database is dropped. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbTenantOpenedPayload :: StbTenantOpenedPayload().
derive $StbTenantOpenedPayload :: [eq, cmp].
note $StbTenantOpenedPayload :: doc("event stb-tenant-opened 'Tenant opened by a cell process': A process of a SQLite cell opens the tenant: the key service unwraps its data key, which the process holds in memory (D-8305, STO-019). no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbKeyDroppedPayload :: StbKeyDroppedPayload().
derive $StbKeyDroppedPayload :: [eq, cmp].
note $StbKeyDroppedPayload :: doc("event stb-key-dropped 'Fenced processes dropped the tenant key': Every process that held the unwrapped data key of the erased tenant has been fenced and has dropped the key. no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $StbCopyReadPayload :: StbCopyReadPayload(who: str).
derive $StbCopyReadPayload :: [eq, cmp].
note $StbCopyReadPayload :: doc("event stb-copy-read 'A copy of the tenant file is read': A process tries to read a copy of the tenant file: holder is the process that opened the tenant before the erasure, reading the live file. payload fields: [who: string]; delivery: none; elapsed: False; domain: False").
type $RcfOverlapRefusedPayload :: RcfOverlapRefusedPayload(kind: str).
derive $RcfOverlapRefusedPayload :: [eq, cmp].
note $RcfOverlapRefusedPayload :: doc("event rcf-overlap-refused 'A request is refused because of a rotation inside its overlap window': The outcome RCF-004 forbids: a request, token, connection or delivery made with a key, credential or secret that its rotation still promises to honour is refused. kind names the rotation (signing-key, database-credential, data-key, idp-client-secret, webhook-secret, provider-change). payload fields: [kind: string]; delivery: none; elapsed: False; domain: False").
type $RcfSourceChangedPayload :: RcfSourceChangedPayload(rev: u32, wellFormed: bool, refsResolve: bool).
derive $RcfSourceChangedPayload :: [eq, cmp].
note $RcfSourceChangedPayload :: doc("event rcf-source-changed 'The configuration source holds a new revision': A process sees a new revision, by its watch on mounted files or its poll of the secret store. wellFormed is false when the revision fails validation (a malformed or unknown field, a value out of range, a change to a start-only setting); refsResolve is false when it names a secret the source does not hold. payload fields: [rev: u32; wellFormed: bool; refsResolve: bool]; delivery: none; elapsed: False; domain: False").
type $RcfRequestStartPayload :: RcfRequestStartPayload(req: u32).
derive $RcfRequestStartPayload :: [eq, cmp].
note $RcfRequestStartPayload :: doc("event rcf-request-start 'A request starts': A request begins; it pins the configuration snapshot that is applied at that moment. payload fields: [req: u32]; delivery: none; elapsed: False; domain: False").
type $RcfRequestEndPayload :: RcfRequestEndPayload(req: u32).
derive $RcfRequestEndPayload :: [eq, cmp].
note $RcfRequestEndPayload :: doc("event rcf-request-end 'A request finishes':  payload fields: [req: u32]; delivery: none; elapsed: False; domain: False").
type $RcfReloadAppliedPayload :: RcfReloadAppliedPayload(rev: u32).
derive $RcfReloadAppliedPayload :: [eq, cmp].
note $RcfReloadAppliedPayload :: doc("event rcf-reload-applied 'A configuration revision is applied':  payload fields: [rev: u32]; delivery: none; elapsed: False; domain: False").
type $RcfReloadRefusedPayload :: RcfReloadRefusedPayload(rev: u32).
derive $RcfReloadRefusedPayload :: [eq, cmp].
note $RcfReloadRefusedPayload :: doc("event rcf-reload-refused 'A configuration revision is refused and the alarm raised': The alarm config.reload.refused: the revision, the source and the reason, never a secret value. payload fields: [rev: u32]; delivery: none; elapsed: False; domain: False").
type $RcfRequestServedPayload :: RcfRequestServedPayload(rev: u32).
derive $RcfRequestServedPayload :: [eq, cmp].
note $RcfRequestServedPayload :: doc("event rcf-request-served 'A request is answered under a configuration revision':  payload fields: [rev: u32]; delivery: none; elapsed: False; domain: False").
type $RcfSkPublishPayload :: RcfSkPublishPayload(kid: u32).
derive $RcfSkPublishPayload :: [eq, cmp].
note $RcfSkPublishPayload :: doc("event rcf-sk-publish 'A new signing key is published': The key is added to the published key set (GET /.well-known/jwks.json) and verifies from now on; it does not sign yet. payload fields: [kid: u32]; delivery: none; elapsed: False; domain: False").
type $RcfSkActivatePayload :: RcfSkActivatePayload(kid: u32).
derive $RcfSkActivatePayload :: [eq, cmp].
note $RcfSkActivatePayload :: doc("event rcf-sk-activate 'A published signing key starts to sign': Allowed once the key has been published for at least the longest time a relying party may cache the key set. payload fields: [kid: u32]; delivery: none; elapsed: False; domain: False").
type $RcfSkRetirePayload :: RcfSkRetirePayload(kid: u32, tokensExpired: bool).
derive $RcfSkRetirePayload :: [eq, cmp].
note $RcfSkRetirePayload :: doc("event rcf-sk-retire 'The previous signing key is removed from the key set': tokensExpired: the longest token lifetime plus the clock skew has passed since the key last signed. payload fields: [kid: u32; tokensExpired: bool]; delivery: none; elapsed: False; domain: False").
type $RcfJwksRefreshPayload :: RcfJwksRefreshPayload(verifier: str).
derive $RcfJwksRefreshPayload :: [eq, cmp].
note $RcfJwksRefreshPayload :: doc("event rcf-jwks-refresh 'A relying party refreshes its copy of the key set':  payload fields: [verifier: string]; delivery: none; elapsed: False; domain: False").
type $RcfSkSignPayload :: RcfSkSignPayload(req: u32).
derive $RcfSkSignPayload :: [eq, cmp].
note $RcfSkSignPayload :: doc("event rcf-sk-sign 'The identity service signs a token':  payload fields: [req: u32]; delivery: none; elapsed: False; domain: False").
type $RcfSkTokenPayload :: RcfSkTokenPayload(kid: u32, expired: bool).
derive $RcfSkTokenPayload :: [eq, cmp].
note $RcfSkTokenPayload :: doc("event rcf-sk-token 'A token is presented to a relying party':  payload fields: [kid: u32; expired: bool]; delivery: none; elapsed: False; domain: False").
type $RcfSkAcceptedPayload :: RcfSkAcceptedPayload(kid: u32).
derive $RcfSkAcceptedPayload :: [eq, cmp].
note $RcfSkAcceptedPayload :: doc("event rcf-sk-accepted 'The relying party accepts the token':  payload fields: [kid: u32]; delivery: none; elapsed: False; domain: False").
type $RcfSkRefusedPayload :: RcfSkRefusedPayload(kid: u32).
derive $RcfSkRefusedPayload :: [eq, cmp].
note $RcfSkRefusedPayload :: doc("event rcf-sk-refused 'The relying party refuses the token':  payload fields: [kid: u32]; delivery: none; elapsed: False; domain: False").
type $RcfDbRotatePayload :: RcfDbRotatePayload(pw: u32).
derive $RcfDbRotatePayload :: [eq, cmp].
note $RcfDbRotatePayload :: doc("event rcf-db-rotate 'The database credential is rotated': The rotation job (AWS Secrets Manager rotation, or the Kubernetes rotation job) sets a new password on the user that is not in use and makes it the current one in the secret. payload fields: [pw: u32]; delivery: none; elapsed: False; domain: False").
type $RcfDbReloadPayload :: RcfDbReloadPayload(proc: str).
derive $RcfDbReloadPayload :: [eq, cmp].
note $RcfDbReloadPayload :: doc("event rcf-db-reload 'A process applies the current database secret': The pool takes the new credential for every connection it opens from now on; open connections are recycled as they come back idle or reach their lifetime. payload fields: [proc: string]; delivery: none; elapsed: False; domain: False").
type $RcfDbQueryPayload :: RcfDbQueryPayload(fresh: bool).
derive $RcfDbQueryPayload :: [eq, cmp].
note $RcfDbQueryPayload :: doc("event rcf-db-query 'A request uses the pool': fresh: the pool opens a new connection for it (an open connection is already authenticated and stays valid). payload fields: [fresh: bool]; delivery: none; elapsed: False; domain: False").
type $RcfDbServedPayload :: RcfDbServedPayload(user: str).
derive $RcfDbServedPayload :: [eq, cmp].
note $RcfDbServedPayload :: doc("event rcf-db-served 'The request gets a connection':  payload fields: [user: string]; delivery: none; elapsed: False; domain: False").
type $RcfDbRotationDeferredPayload :: RcfDbRotationDeferredPayload(pw: u32).
derive $RcfDbRotationDeferredPayload :: [eq, cmp].
note $RcfDbRotationDeferredPayload :: doc("event rcf-db-rotation-deferred 'A rotation is deferred until every process uses the current credential':  payload fields: [pw: u32]; delivery: none; elapsed: False; domain: False").
type $RcfKeyIntroducePayload :: RcfKeyIntroducePayload(kid: u32).
derive $RcfKeyIntroducePayload :: [eq, cmp].
note $RcfKeyIntroducePayload :: doc("event rcf-key-introduce 'A new key is added to the key ring': Held for opening; not used to seal yet. payload fields: [kid: u32]; delivery: none; elapsed: False; domain: False").
type $RcfKeyReloadPayload :: RcfKeyReloadPayload(proc: str).
derive $RcfKeyReloadPayload :: [eq, cmp].
note $RcfKeyReloadPayload :: doc("event rcf-key-reload 'A process applies the key ring':  payload fields: [proc: string]; delivery: none; elapsed: False; domain: False").
type $RcfKeyActivatePayload :: RcfKeyActivatePayload(kid: u32).
derive $RcfKeyActivatePayload :: [eq, cmp].
note $RcfKeyActivatePayload :: doc("event rcf-key-activate 'A held key becomes the key that seals':  payload fields: [kid: u32]; delivery: none; elapsed: False; domain: False").
type $RcfKeySealPayload :: RcfKeySealPayload(proc: str).
derive $RcfKeySealPayload :: [eq, cmp].
note $RcfKeySealPayload :: doc("event rcf-key-seal 'A process seals a value':  payload fields: [proc: string]; delivery: none; elapsed: False; domain: False").
type $RcfKeyOpenPayload :: RcfKeyOpenPayload(proc: str).
derive $RcfKeyOpenPayload :: [eq, cmp].
note $RcfKeyOpenPayload :: doc("event rcf-key-open 'A process opens the value sealed last':  payload fields: [proc: string]; delivery: none; elapsed: False; domain: False").
type $RcfKeyRewrapPayload :: RcfKeyRewrapPayload(n: u32).
derive $RcfKeyRewrapPayload :: [eq, cmp].
note $RcfKeyRewrapPayload :: doc("event rcf-key-rewrap 'The background job re-wraps values under the active key':  payload fields: [n: u32]; delivery: none; elapsed: False; domain: False").
type $RcfKeyRetirePayload :: RcfKeyRetirePayload(kid: u32).
derive $RcfKeyRetirePayload :: [eq, cmp].
note $RcfKeyRetirePayload :: doc("event rcf-key-retire 'A key is retired': Retired: removed from the ring; it neither seals nor opens. payload fields: [kid: u32]; delivery: none; elapsed: False; domain: False").
type $RcfKeyOpenedPayload :: RcfKeyOpenedPayload(kid: u32).
derive $RcfKeyOpenedPayload :: [eq, cmp].
note $RcfKeyOpenedPayload :: doc("event rcf-key-opened 'A value is opened':  payload fields: [kid: u32]; delivery: none; elapsed: False; domain: False").
type $RcfKeyRefusedPayload :: RcfKeyRefusedPayload(kid: u32).
derive $RcfKeyRefusedPayload :: [eq, cmp].
note $RcfKeyRefusedPayload :: doc("event rcf-key-refused 'A value is refused':  payload fields: [kid: u32]; delivery: none; elapsed: False; domain: False").
type $RcfKeyDeferredPayload :: RcfKeyDeferredPayload(kid: u32).
derive $RcfKeyDeferredPayload :: [eq, cmp].
note $RcfKeyDeferredPayload :: doc("event rcf-key-deferred 'A key step is deferred': An activation waits until every process holds the key; a retirement waits until no value is sealed under the key and every process seals under a later one. payload fields: [kid: u32]; delivery: none; elapsed: False; domain: False").
type $RcfIdpReloadPayload :: RcfIdpReloadPayload(corpPresent: bool, corpIssuer: str, corpClient: str, corpSecret: u32, acmePresent: bool).
derive $RcfIdpReloadPayload :: [eq, cmp].
note $RcfIdpReloadPayload :: doc("event rcf-idp-reload 'A process applies a revision of the identity provider entries of a tenant': The entries of the tenant: provider corp (its issuer, client id and the client secret version it uses) and provider acme (issuer okta, client c9), each present or removed. payload fields: [corpPresent: bool; corpIssuer: string; corpClient: string; corpSecret: u32; acmePresent: bool]; delivery: none; elapsed: False; domain: False").
type $RcfIdpSecretAddedPayload :: RcfIdpSecretAddedPayload(secret: u32).
derive $RcfIdpSecretAddedPayload :: [eq, cmp].
note $RcfIdpSecretAddedPayload :: doc("event rcf-idp-secret-added 'A second client secret is created at the identity provider': Okta keeps two client secrets of an application active at once; Keycloak keeps the rotated secret valid for a set time under its client secret rotation policy. payload fields: [secret: u32]; delivery: none; elapsed: False; domain: False").
type $RcfIdpRetireOldPayload :: RcfIdpRetireOldPayload(secret: u32).
derive $RcfIdpRetireOldPayload :: [eq, cmp].
note $RcfIdpRetireOldPayload :: doc("event rcf-idp-retire-old 'The old client secret is revoked at the identity provider': The rotation job revokes it, only after every process uses the new one. payload fields: [secret: u32]; delivery: none; elapsed: False; domain: False").
type $RcfSigninStartPayload :: RcfSigninStartPayload(user: str, provider: str).
derive $RcfSigninStartPayload :: [eq, cmp].
note $RcfSigninStartPayload :: doc("event rcf-signin-start 'A person starts a sign-in with a provider':  payload fields: [user: string; provider: string]; delivery: none; elapsed: False; domain: False").
type $RcfSigninCallbackPayload :: RcfSigninCallbackPayload(user: str, issuer: str, sub: str).
derive $RcfSigninCallbackPayload :: [eq, cmp].
note $RcfSigninCallbackPayload :: doc("event rcf-signin-callback 'The provider sends the person back with a code': issuer and sub are those of the identity token the code is redeemed for. payload fields: [user: string; issuer: string; sub: string]; delivery: none; elapsed: False; domain: False").
type $RcfSigninAcceptedPayload :: RcfSigninAcceptedPayload(user: str).
derive $RcfSigninAcceptedPayload :: [eq, cmp].
note $RcfSigninAcceptedPayload :: doc("event rcf-signin-accepted 'The sign-in completes':  payload fields: [user: string]; delivery: none; elapsed: False; domain: False").
type $RcfSigninRestartPayload :: RcfSigninRestartPayload(user: str).
derive $RcfSigninRestartPayload :: [eq, cmp].
note $RcfSigninRestartPayload :: doc("event rcf-signin-restart 'The person is asked to start the sign-in again': The provider entry the sign-in started under was removed, or its issuer or client changed: the callback is not redeemed. payload fields: [user: string]; delivery: none; elapsed: False; domain: False").
type $RcfSigninRefusedPayload :: RcfSigninRefusedPayload(user: str).
derive $RcfSigninRefusedPayload :: [eq, cmp].
note $RcfSigninRefusedPayload :: doc("event rcf-signin-refused 'The sign-in is refused':  payload fields: [user: string]; delivery: none; elapsed: False; domain: False").
type $RcfWhRotatePayload :: RcfWhRotatePayload(secret: u32).
derive $RcfWhRotatePayload :: [eq, cmp].
note $RcfWhRotatePayload :: doc("event rcf-wh-rotate 'The secret of an inbound webhook endpoint is rotated':  payload fields: [secret: u32]; delivery: none; elapsed: False; domain: False").
type $RcfWhOverlapEndsPayload :: RcfWhOverlapEndsPayload(secret: u32).
derive $RcfWhOverlapEndsPayload :: [eq, cmp].
note $RcfWhOverlapEndsPayload :: doc("event rcf-wh-overlap-ends 'The overlap of a webhook secret rotation ends':  payload fields: [secret: u32]; delivery: none; elapsed: False; domain: False").
type $RcfWhDeliveryPayload :: RcfWhDeliveryPayload(secret: u32).
derive $RcfWhDeliveryPayload :: [eq, cmp].
note $RcfWhDeliveryPayload :: doc("event rcf-wh-delivery 'A signed inbound delivery arrives': secret: the secret the sender signed with. payload fields: [secret: u32]; delivery: none; elapsed: False; domain: False").
type $RcfWhAcceptedPayload :: RcfWhAcceptedPayload(secret: u32).
derive $RcfWhAcceptedPayload :: [eq, cmp].
note $RcfWhAcceptedPayload :: doc("event rcf-wh-accepted 'The delivery is accepted':  payload fields: [secret: u32]; delivery: none; elapsed: False; domain: False").
type $RcfWhRefusedPayload :: RcfWhRefusedPayload(secret: u32).
derive $RcfWhRefusedPayload :: [eq, cmp].
note $RcfWhRefusedPayload :: doc("event rcf-wh-refused 'The delivery is refused':  payload fields: [secret: u32]; delivery: none; elapsed: False; domain: False").
type $RlpBuiltPayload :: RlpBuiltPayload(release_id: adt(strata.types.ReleaseId, []), commit: str).
derive $RlpBuiltPayload :: [eq, cmp].
note $RlpBuiltPayload :: doc("event rlp-built 'Release images built': The release pipeline built the component images of a release from a commit, in the pinned build environment, and reports their digests with the commit. A commit of \"-\" is a build from a tree that is not a commit. payload fields: [release-id: release-id; commit: string]; delivery: none; elapsed: False; domain: False").
type $RlpGatePassedPayload :: RlpGatePassedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpGatePassedPayload :: [eq, cmp].
note $RlpGatePassedPayload :: doc("event rlp-gate-passed 'Gate passed on the release commit': The specification gate (gate.json) passed on the commit of the release, and its run identifier is recorded in the release record. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpGateFailedPayload :: RlpGateFailedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpGateFailedPayload :: [eq, cmp].
note $RlpGateFailedPayload :: doc("event rlp-gate-failed 'Gate failed on the release commit': The specification gate failed on the commit of the release. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpSignRequestedPayload :: RlpSignRequestedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpSignRequestedPayload :: [eq, cmp].
note $RlpSignRequestedPayload :: doc("event rlp-sign-requested 'Signature requested': The release pipeline asks to sign the images of the release and attach their bill of materials and build provenance. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpPublishAckedPayload :: RlpPublishAckedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpPublishAckedPayload :: [eq, cmp].
note $RlpPublishAckedPayload :: doc("event rlp-publish-acked 'Registry acknowledged the images': The image registry of the environment acknowledges that it holds every image of the release by digest, with its signature. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpPromotedPayload :: RlpPromotedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpPromotedPayload :: [eq, cmp].
note $RlpPromotedPayload :: doc("event rlp-promoted 'Release promoted': The release record carries its stage gate and its two approvals (release-promotion-flow), and the release controller promotes it to production. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpImagePushedPayload :: RlpImagePushedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpImagePushedPayload :: [eq, cmp].
note $RlpImagePushedPayload :: doc("event rlp-image-pushed 'An image is pushed outside the pipeline': A principal with push rights publishes an image to the registry under a tag of the release, without the release pipeline: a build from a workstation, unsigned and with no gate result. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpDeployRequestedPayload :: RlpDeployRequestedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpDeployRequestedPayload :: [eq, cmp].
note $RlpDeployRequestedPayload :: doc("event rlp-deploy-requested 'Deployment of the new colour requested': The release controller asks to start the new colour of the release from the digests of its record. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpHealthPassedPayload :: RlpHealthPassedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpHealthPassedPayload :: [eq, cmp].
note $RlpHealthPassedPayload :: doc("event rlp-health-passed 'New colour verified': The new colour passes its health checks and its verification against production dependencies. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpHealthFailedPayload :: RlpHealthFailedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpHealthFailedPayload :: [eq, cmp].
note $RlpHealthFailedPayload :: doc("event rlp-health-failed 'New colour failed verification': The new colour fails its health checks or its verification against production dependencies. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpMigrateRequestedPayload :: RlpMigrateRequestedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpMigrateRequestedPayload :: [eq, cmp].
note $RlpMigrateRequestedPayload :: doc("event rlp-migrate-requested 'Migration step requested': The release controller asks to run the migration step of the release (the expanding phase of its layout change) as a migration job. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpMigrationDonePayload :: RlpMigrationDonePayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpMigrationDonePayload :: [eq, cmp].
note $RlpMigrationDonePayload :: doc("event rlp-migration-done 'Migration step completed': Every tenant ran the migration step of the release. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpMigrationFailedPayload :: RlpMigrationFailedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpMigrationFailedPayload :: [eq, cmp].
note $RlpMigrationFailedPayload :: doc("event rlp-migration-failed 'Migration step failed': The migration step of the release failed: its wave stopped at the failure limit of D-700. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpSwitchRequestedPayload :: RlpSwitchRequestedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpSwitchRequestedPayload :: [eq, cmp].
note $RlpSwitchRequestedPayload :: doc("event rlp-switch-requested 'Colour switch requested': The release controller asks the traffic switch to send public traffic to the new colour. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpPreviousProtectedPayload :: RlpPreviousProtectedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpPreviousProtectedPayload :: [eq, cmp].
note $RlpPreviousProtectedPayload :: doc("event rlp-previous-protected 'Previous image protected': The registry acknowledges the keep mark (the tag release-<id>) on the image of the previous release, which its retention rule never selects. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpRetentionSweptPayload :: RlpRetentionSweptPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpRetentionSweptPayload :: [eq, cmp].
note $RlpRetentionSweptPayload :: doc("event rlp-retention-swept 'Registry retention ran': The retention rule of the image registry runs and deletes the images it selects. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpCriterionBreachedPayload :: RlpCriterionBreachedPayload(release_id: adt(strata.types.ReleaseId, [])).
derive $RlpCriterionBreachedPayload :: [eq, cmp].
note $RlpCriterionBreachedPayload :: doc("event rlp-criterion-breached 'Release criterion breached': A criterion named in the release record (error rate, latency, probes) is breached while the new colour takes real traffic. payload fields: [release-id: release-id]; delivery: none; elapsed: False; domain: False").
type $RlpSwitchBackRequestedPayload :: RlpSwitchBackRequestedPayload().
derive $RlpSwitchBackRequestedPayload :: [eq, cmp].
note $RlpSwitchBackRequestedPayload :: doc("event rlp-switch-back-requested 'Switch back requested': The release controller, seeing a breached criterion, asks for a switch back. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RlpBuildRefusedPayload :: RlpBuildRefusedPayload().
derive $RlpBuildRefusedPayload :: [eq, cmp].
note $RlpBuildRefusedPayload :: doc("event rlp-build-refused 'Build refused': The release controller refuses a build that names no commit. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RlpSignRefusedPayload :: RlpSignRefusedPayload().
derive $RlpSignRefusedPayload :: [eq, cmp].
note $RlpSignRefusedPayload :: doc("event rlp-sign-refused 'Signature refused': The release pipeline refuses to sign images whose commit has no passing gate result. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RlpPromotionRefusedPayload :: RlpPromotionRefusedPayload().
derive $RlpPromotionRefusedPayload :: [eq, cmp].
note $RlpPromotionRefusedPayload :: doc("event rlp-promotion-refused 'Promotion refused': The release controller refuses to promote a release whose images the registry of production has not acknowledged. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RlpDeployRefusedPayload :: RlpDeployRefusedPayload().
derive $RlpDeployRefusedPayload :: [eq, cmp].
note $RlpDeployRefusedPayload :: doc("event rlp-deploy-refused 'Deployment refused': The release controller refuses to deploy a release that is not promoted or whose images are not in the registry. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RlpForeignImageReportedPayload :: RlpForeignImageReportedPayload().
derive $RlpForeignImageReportedPayload :: [eq, cmp].
note $RlpForeignImageReportedPayload :: doc("event rlp-foreign-image-reported 'Image outside the pipeline reported': The registry reports an image that the release pipeline did not publish. The release record keeps naming its own digests. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RlpGreenStartedPayload :: RlpGreenStartedPayload().
derive $RlpGreenStartedPayload :: [eq, cmp].
note $RlpGreenStartedPayload :: doc("event rlp-green-started 'New colour started': The new colour of the release starts beside the live colour. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RlpPreviousStoppedPayload :: RlpPreviousStoppedPayload().
derive $RlpPreviousStoppedPayload :: [eq, cmp].
note $RlpPreviousStoppedPayload :: doc("event rlp-previous-stopped 'Live colour stopped': The live colour is stopped before the new colour serves. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RlpGreenVerifiedPayload :: RlpGreenVerifiedPayload().
derive $RlpGreenVerifiedPayload :: [eq, cmp].
note $RlpGreenVerifiedPayload :: doc("event rlp-green-verified 'New colour marked verified': The release record names the new colour as verified. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RlpGreenWithdrawnPayload :: RlpGreenWithdrawnPayload().
derive $RlpGreenWithdrawnPayload :: [eq, cmp].
note $RlpGreenWithdrawnPayload :: doc("event rlp-green-withdrawn 'New colour withdrawn': The new colour is withdrawn; the live colour keeps serving and the release stops. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RlpMigrationRefusedPayload :: RlpMigrationRefusedPayload().
derive $RlpMigrationRefusedPayload :: [eq, cmp].
note $RlpMigrationRefusedPayload :: doc("event rlp-migration-refused 'Migration step refused': The release controller refuses to run the migration step before the new colour is verified. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RlpMigrationStartedPayload :: RlpMigrationStartedPayload().
derive $RlpMigrationStartedPayload :: [eq, cmp].
note $RlpMigrationStartedPayload :: doc("event rlp-migration-started 'Migration step started': The migration step of the release starts as a migration job. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RlpSwitchRefusedPayload :: RlpSwitchRefusedPayload().
derive $RlpSwitchRefusedPayload :: [eq, cmp].
note $RlpSwitchRefusedPayload :: doc("event rlp-switch-refused 'Colour switch refused': The release controller refuses a colour switch for a colour that is not verified or whose migration step did not complete. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RlpTrafficNewPayload :: RlpTrafficNewPayload().
derive $RlpTrafficNewPayload :: [eq, cmp].
note $RlpTrafficNewPayload :: doc("event rlp-traffic-new 'Traffic on the new colour': Public traffic goes to the new colour of the release. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RlpTrafficPreviousPayload :: RlpTrafficPreviousPayload().
derive $RlpTrafficPreviousPayload :: [eq, cmp].
note $RlpTrafficPreviousPayload :: doc("event rlp-traffic-previous 'Traffic back on the previous colour': A switch back sends public traffic to the previous colour, from the image the previous release record names. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RlpSwitchBackFailedPayload :: RlpSwitchBackFailedPayload().
derive $RlpSwitchBackFailedPayload :: [eq, cmp].
note $RlpSwitchBackFailedPayload :: doc("event rlp-switch-back-failed 'Switch back impossible': A switch back cannot run because the image of the previous release is gone. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $RlpRetentionKeptPayload :: RlpRetentionKeptPayload().
derive $RlpRetentionKeptPayload :: [eq, cmp].
note $RlpRetentionKeptPayload :: doc("event rlp-retention-kept 'Release images kept': The retention rule keeps every image that the live and the previous release records name. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $RlpReleaseStoppedPayload :: RlpReleaseStoppedPayload().
derive $RlpReleaseStoppedPayload :: [eq, cmp].
note $RlpReleaseStoppedPayload :: doc("event rlp-release-stopped 'Release stopped': The release stops before it is signed: its gate failed. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DbRequestPayload :: DbRequestPayload(tenant: u64, needsApproval: bool).
derive $DbRequestPayload :: [eq, cmp].
note $DbRequestPayload :: doc("event db-request 'Binding requested': A tenant owner asks to bind a host. tenant is the tenant; needsApproval says whether the operator must approve the host first. payload fields: [tenant: u64; needsApproval: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $DbApprovePayload :: DbApprovePayload().
derive $DbApprovePayload :: [eq, cmp].
note $DbApprovePayload :: doc("event db-approve 'Binding approved': An operator approves a host that waits for approval. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbProofResultPayload :: DbProofResultPayload(ok: bool).
derive $DbProofResultPayload :: [eq, cmp].
note $DbProofResultPayload :: doc("event db-proof-result 'Proof looked up': The DnsProof port looked up the proof record; ok says whether the token of the binding was found where the binding names it. payload fields: [ok: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $DbRecheckPayload :: DbRecheckPayload(ok: bool).
derive $DbRecheckPayload :: [eq, cmp].
note $DbRecheckPayload :: doc("event db-recheck 'Proof looked up again': The daily lookup of the proof record and of the target of an active binding; ok says whether both still hold. payload fields: [ok: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $DbCaaResultPayload :: DbCaaResultPayload(permits: bool).
derive $DbCaaResultPayload :: [eq, cmp].
note $DbCaaResultPayload :: doc("event db-caa-result 'Certificate authority record looked up': The CAA records of the host and its parents were read; permits says whether they allow the issuer of the platform to issue. payload fields: [permits: bool]; delivery: at-least-once; elapsed: False; domain: False").
type $DbIssueResultPayload :: DbIssueResultPayload(outcome: str).
derive $DbIssueResultPayload :: [eq, cmp].
note $DbIssueResultPayload :: doc("event db-issue-result 'Issuance answered': The CertIssuer port answered an order: outcome is issued, limited (the authority's own rate limit) or failed. payload fields: [outcome: string]; delivery: at-least-once; elapsed: False; domain: False").
type $DbEdgeReadyPayload :: DbEdgeReadyPayload().
derive $DbEdgeReadyPayload :: [eq, cmp].
note $DbEdgeReadyPayload :: doc("event db-edge-ready 'Edge activated': The edge confirmed that it holds the certificate and routes the host. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbHitPayload :: DbHitPayload().
derive $DbHitPayload :: [eq, cmp].
note $DbHitPayload :: doc("event db-hit 'Request to the host': A reader's request reaches the edge with the host name in its server name and Host header. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbRemovePayload :: DbRemovePayload().
derive $DbRemovePayload :: [eq, cmp].
note $DbRemovePayload :: doc("event db-remove 'Removal requested': The owner removes the binding. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbEdgeDownPayload :: DbEdgeDownPayload().
derive $DbEdgeDownPayload :: [eq, cmp].
note $DbEdgeDownPayload :: doc("event db-edge-down 'Edge unavailable': The content delivery network stops answering for the host. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbEdgeUpPayload :: DbEdgeUpPayload().
derive $DbEdgeUpPayload :: [eq, cmp].
note $DbEdgeUpPayload :: doc("event db-edge-up 'Edge available': The content delivery network answers again and rebuilds its host table from the directory. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbProofWindowPayload :: DbProofWindowPayload().
derive $DbProofWindowPayload :: [eq, cmp].
note $DbProofWindowPayload :: doc("event db-proof-window 'Proof window ended': The window the owner has to publish the proof record ended. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbIssueTimeoutPayload :: DbIssueTimeoutPayload().
derive $DbIssueTimeoutPayload :: [eq, cmp].
note $DbIssueTimeoutPayload :: doc("event db-issue-timeout 'Issuer did not answer': No answer came for an order within the timeout. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbIssueRetryPayload :: DbIssueRetryPayload().
derive $DbIssueRetryPayload :: [eq, cmp].
note $DbIssueRetryPayload :: doc("event db-issue-retry 'Order sent again': The backoff after a refused or unanswered order ended. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbRenewDuePayload :: DbRenewDuePayload().
derive $DbRenewDuePayload :: [eq, cmp].
note $DbRenewDuePayload :: doc("event db-renew-due 'Renewal due': 30 days remain on the certificate. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbAlarmDuePayload :: DbAlarmDuePayload().
derive $DbAlarmDuePayload :: [eq, cmp].
note $DbAlarmDuePayload :: doc("event db-alarm-due 'Renewal alarm due': 14 days remain on a certificate that is not renewed. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbCertExpiredPayload :: DbCertExpiredPayload().
derive $DbCertExpiredPayload :: [eq, cmp].
note $DbCertExpiredPayload :: doc("event db-cert-expired 'Certificate expired': The certificate passed its last day. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbPurgeRetryPayload :: DbPurgeRetryPayload().
derive $DbPurgeRetryPayload :: [eq, cmp].
note $DbPurgeRetryPayload :: doc("event db-purge-retry 'Removal at the edge asked again': The edge did not confirm removal within a tick. no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbEdgeRemovedPayload :: DbEdgeRemovedPayload().
derive $DbEdgeRemovedPayload :: [eq, cmp].
note $DbEdgeRemovedPayload :: doc("event db-edge-removed 'Edge removal confirmed': The edge dropped the host, its certificate and every copy stored under the host (EDG-008). no payload fields declared (empty payload struct, as generated); delivery: at-least-once; elapsed: False; domain: False").
type $DbServedPayload :: DbServedPayload().
derive $DbServedPayload :: [eq, cmp].
note $DbServedPayload :: doc("event db-served 'Request served': The edge served the site of the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DbRefusedPayload :: DbRefusedPayload().
derive $DbRefusedPayload :: [eq, cmp].
note $DbRefusedPayload :: doc("event db-refused 'Request refused': The host is not served: the answer is the not-found page, with no tenant database contact (EDG-011). no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DbUnavailablePayload :: DbUnavailablePayload().
derive $DbUnavailablePayload :: [eq, cmp].
note $DbUnavailablePayload :: doc("event db-unavailable 'Request not served': The edge could not serve: it is down or the certificate expired. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DbConflictPayload :: DbConflictPayload().
derive $DbConflictPayload :: [eq, cmp].
note $DbConflictPayload :: doc("event db-conflict 'Binding refused': The host is held by another tenant. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DbActivatedPayload :: DbActivatedPayload().
derive $DbActivatedPayload :: [eq, cmp].
note $DbActivatedPayload :: doc("event db-activated 'Binding active': The host serves the site of the tenant. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DbCertRenewedPayload :: DbCertRenewedPayload().
derive $DbCertRenewedPayload :: [eq, cmp].
note $DbCertRenewedPayload :: doc("event db-cert-renewed 'Certificate renewed': A new certificate replaced the old one before it expired. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DbAlarmRaisedPayload :: DbAlarmRaisedPayload().
derive $DbAlarmRaisedPayload :: [eq, cmp].
note $DbAlarmRaisedPayload :: doc("event db-alarm-raised 'Alarm raised': An operator is alerted: a certificate or an order is not progressing. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DbAlarmClearedPayload :: DbAlarmClearedPayload().
derive $DbAlarmClearedPayload :: [eq, cmp].
note $DbAlarmClearedPayload :: doc("event db-alarm-cleared 'Alarm cleared': The condition that raised the alarm ended. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DbProofWarningPayload :: DbProofWarningPayload().
derive $DbProofWarningPayload :: [eq, cmp].
note $DbProofWarningPayload :: doc("event db-proof-warning 'Proof not found': A daily lookup did not find the proof record or the target; the binding keeps serving until the limit of failed lookups. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DbProofLostPayload :: DbProofLostPayload().
derive $DbProofLostPayload :: [eq, cmp].
note $DbProofLostPayload :: doc("event db-proof-lost 'Proof lost': The proof record or the target of the host failed its lookup on three days running (EDG-252). no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DbRemovalDonePayload :: DbRemovalDonePayload().
derive $DbRemovalDonePayload :: [eq, cmp].
note $DbRemovalDonePayload :: doc("event db-removal-done 'Binding removed': The host is unbound, its edge copies are purged and its certificate is dropped. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DbEdgeResyncedPayload :: DbEdgeResyncedPayload().
derive $DbEdgeResyncedPayload :: [eq, cmp].
note $DbEdgeResyncedPayload :: doc("event db-edge-resynced 'Edge resynchronised': The edge rebuilt its host table after an outage. no payload fields declared (empty payload struct, as generated); delivery: at-most-once; elapsed: False; domain: False").
type $DbRenewResultPayload :: DbRenewResultPayload(outcome: str).
derive $DbRenewResultPayload :: [eq, cmp].
note $DbRenewResultPayload :: doc("event db-renew-result 'Renewal answered': The CertIssuer port answered a renewal order of a certificate already held, or an order for a host whose certificate expired: outcome is issued, limited or failed. payload fields: [outcome: string]; delivery: at-least-once; elapsed: False; domain: False").
type $PerfConfigPayload :: PerfConfigPayload(m: u32).
derive $PerfConfigPayload :: [eq, cmp].
note $PerfConfigPayload :: doc("event perf-config 'perf-config':  payload fields: [m: u32]; delivery: none; elapsed: False; domain: False").
type $PerfStartPayload :: PerfStartPayload(client: str).
derive $PerfStartPayload :: [eq, cmp].
note $PerfStartPayload :: doc("event perf-start 'perf-start':  payload fields: [client: string]; delivery: none; elapsed: False; domain: False").
type $PerfTicketPayload :: PerfTicketPayload().
derive $PerfTicketPayload :: [eq, cmp].
note $PerfTicketPayload :: doc("event perf-ticket 'perf-ticket':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PerfTicketIssuedPayload :: PerfTicketIssuedPayload(request: u32).
derive $PerfTicketIssuedPayload :: [eq, cmp].
note $PerfTicketIssuedPayload :: doc("event perf-ticket-issued 'perf-ticket-issued':  payload fields: [request: u32]; delivery: none; elapsed: False; domain: False").
type $PerfSeqPayload :: PerfSeqPayload(seq: u32).
derive $PerfSeqPayload :: [eq, cmp].
note $PerfSeqPayload :: doc("event perf-seq 'perf-seq':  payload fields: [seq: u32]; delivery: none; elapsed: False; domain: False").
type $PerfFlushedPayload :: PerfFlushedPayload(upto: u32).
derive $PerfFlushedPayload :: [eq, cmp].
note $PerfFlushedPayload :: doc("event perf-flushed 'perf-flushed':  payload fields: [upto: u32]; delivery: none; elapsed: False; domain: False").
type $PerfHandledPayload :: PerfHandledPayload().
derive $PerfHandledPayload :: [eq, cmp].
note $PerfHandledPayload :: doc("event perf-handled 'perf-handled':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PerfWriterFreePayload :: PerfWriterFreePayload().
derive $PerfWriterFreePayload :: [eq, cmp].
note $PerfWriterFreePayload :: doc("event perf-writer-free 'perf-writer-free':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PerfStepDonePayload :: PerfStepDonePayload().
derive $PerfStepDonePayload :: [eq, cmp].
note $PerfStepDonePayload :: doc("event perf-step-done 'perf-step-done':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PerfAppendPayload :: PerfAppendPayload().
derive $PerfAppendPayload :: [eq, cmp].
note $PerfAppendPayload :: doc("event perf-append 'perf-append':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PerfLogCpuDonePayload :: PerfLogCpuDonePayload().
derive $PerfLogCpuDonePayload :: [eq, cmp].
note $PerfLogCpuDonePayload :: doc("event perf-log-cpu-done 'perf-log-cpu-done':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PerfLogFlushedPayload :: PerfLogFlushedPayload().
derive $PerfLogFlushedPayload :: [eq, cmp].
note $PerfLogFlushedPayload :: doc("event perf-log-flushed 'perf-log-flushed':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PerfDeadlinePayload :: PerfDeadlinePayload().
derive $PerfDeadlinePayload :: [eq, cmp].
note $PerfDeadlinePayload :: doc("event perf-deadline 'perf-deadline':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PerfEndedPayload :: PerfEndedPayload().
derive $PerfEndedPayload :: [eq, cmp].
note $PerfEndedPayload :: doc("event perf-ended 'perf-ended':  no payload fields declared (empty payload struct, as generated); delivery: none; elapsed: False; domain: False").
type $PerfReqPayload :: PerfReqPayload(request: u32).
derive $PerfReqPayload :: [eq, cmp].
note $PerfReqPayload :: doc("event perf-req 'perf-req':  payload fields: [request: u32]; delivery: none; elapsed: False; domain: False").
type $PerfOkPayload :: PerfOkPayload(request: u32).
derive $PerfOkPayload :: [eq, cmp].
note $PerfOkPayload :: doc("event perf-ok 'perf-ok':  payload fields: [request: u32]; delivery: none; elapsed: False; domain: False").
type $PerfTimeoutPayload :: PerfTimeoutPayload(request: u32).
derive $PerfTimeoutPayload :: [eq, cmp].
note $PerfTimeoutPayload :: doc("event perf-timeout 'perf-timeout':  payload fields: [request: u32]; delivery: none; elapsed: False; domain: False").
