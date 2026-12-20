#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
pub use nma_std::*;
pub use nma_std_array::*;
pub use nma_std_char_cyc_1::*;
pub use nma_std_char_cyc_2::*;
pub use nma_std_char_cyc_3::*;
pub use nma_std_char_cyc_4::*;
pub use nma_std_cmp::*;
pub use nma_std_crypto::*;
pub use nma_std_eq::*;
pub use nma_std_f64::*;
pub use nma_std_int::*;
pub use nma_std_json::*;
pub use nma_std_set::*;
pub use nma_std_utf8::*;
pub use nma_strata_kernel::*;
pub use nma_strata_kernel_automation::*;
pub use nma_strata_kernel_bulk::*;
pub use nma_strata_kernel_canon::*;
pub use nma_strata_kernel_debug::*;
pub use nma_strata_kernel_expr_cyc::*;
pub use nma_strata_kernel_intent::*;
pub use nma_strata_kernel_json::*;
pub use nma_strata_kernel_json_str::*;
pub use nma_strata_kernel_json_types_1::*;
pub use nma_strata_kernel_json_types_2::*;
pub use nma_strata_kernel_ledger::*;
pub use nma_strata_kernel_ledger_expiry::*;
pub use nma_strata_kernel_limits::*;
pub use nma_strata_kernel_model::*;
pub use nma_strata_kernel_model_core::*;
pub use nma_strata_kernel_query_plan_cyc::*;
pub use nma_strata_kernel_schema::*;
pub use nma_strata_kernel_scoped::*;
pub use nma_strata_kernel_segments::*;
pub use nma_strata_kernel_state::*;
pub use nma_strata_kernel_subject_export::*;
pub use nma_strata_kernel_summary::*;
pub use nma_strata_kernel_types::*;
pub use nma_strata_storage_api::*;
pub use nma_strata_types::*;

pub fn nm_export_Commit__of(mut a0: Tstrata_types_Intent, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_TransitionResult, mut a3: Tstd_Option_e0e5a386) -> Tstrata_storage_api_Commit {
return k_strata_storage_api_Commit_of_13ef331e_u(a0, a1, a2, a3);
}

pub fn nm_export_PrincipalRemoval__is_empty(mut a0: Tstrata_storage_api_PrincipalRemoval) -> u8 {
return k_strata_storage_api_PrincipalRemoval_is_e_456cc326(a0);
}

pub fn nm_export_archive__refusal(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RetentionRule) -> Tstd_Option_ac72a09a {
return k_strata_storage_api_archive_refusal_d4d573f3_u(a0, a1, a2);
}

pub fn nm_export_archive__schema_refusal(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstd_Tuple2_cec3d85d>>, mut a2: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a {
return k_strata_storage_api_archive_schema_refusa_a7146653_u(a0, a1, a2);
}

pub fn nm_export_audit_chain__audit_link(mut a0: Arc<str>, mut a1: Tstrata_storage_api_AuditEntry) -> Arc<str> {
return k_strata_storage_api_audit_chain_audit_lin_5c7bc0fb_u(a0, a1);
}

pub fn nm_export_audit_chain__verify_audit_chain(mut a0: Arc<Vec<Tstrata_storage_api_audit_chain_ChainedAuditEntry>>, mut a1: Tstd_Option_4d7b0abf) -> Tstrata_storage_api_audit_chain_AuditChainReport {
return k_strata_storage_api_audit_chain_verify_au_e7502a5f_u(a0, a1);
}

pub fn nm_export_bulk__Progress__batches(mut a0: Tstrata_storage_api_bulk_Progress) -> u64 {
return k_strata_storage_api_bulk_Progress_batches_e267de4b(a0);
}

pub fn nm_export_bulk__batch_key(mut a0: Arc<str>, mut a1: u64) -> Arc<str> {
return k_strata_storage_api_bulk_batch_key_7ce58e87_u(a0, a1);
}

pub fn nm_export_bulk__commits_of(mut a0: Arc<Vec<Tstrata_types_Intent>>, mut a1: Tstrata_types_Context, mut a2: Arc<Vec<Tstrata_types_TransitionResult>>, mut a3: Tstrata_storage_api_generation_Generation, mut a4: Arc<str>, mut a5: Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>> {
return k_strata_storage_api_bulk_commits_of_c9ae2f8c_u(a0, a1, a2, a3, a4, a5);
}

pub fn nm_export_bulk__job_scope(mut a0: Arc<str>) -> Arc<str> {
return k_strata_storage_api_bulk_job_scope_dba7a9bc(a0);
}

pub fn nm_export_changed_objects(mut a0: Tstrata_types_StateDelta) -> Tstd_Set_ea0251ef {
return k_strata_storage_api_changed_objects_ae2d4448(a0);
}

pub fn nm_export_conformance__spec_cases(mut a0: Arc<str>) -> Arc<Vec<Arc<str>>> {
return k_strata_storage_api_conformance_spec_case_6c1ec84d(a0);
}

pub fn nm_export_covering__read_asking(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6 {
return k_strata_storage_api_covering_read_asking_b5dea699_u(a0, a1, a2, a3);
}

pub fn nm_export_covering__read_asking_with_stats(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Tstd_Option_bb81b09c, mut a4: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6 {
return k_strata_storage_api_covering_read_asking__33d0a9c5_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_generation__Generation__first(mut a0: u128) -> Tstrata_storage_api_generation_Generation {
return k_strata_storage_api_generation_Generation_97b7051e(a0);
}

pub fn nm_export_generation__Generation__nonce_hex(mut a0: Tstrata_storage_api_generation_Generation) -> Arc<str> {
return k_strata_storage_api_generation_Generation_cf74b15c(a0);
}

pub fn nm_export_generation__Generation__parse_nonce(mut a0: Arc<str>) -> Tstd_Option_73fb89cd {
return k_strata_storage_api_generation_Generation_176b75ab(a0);
}

pub fn nm_export_generation__Generation__raised(mut a0: Tstrata_storage_api_generation_Generation) -> Tstrata_storage_api_generation_Generation {
return k_strata_storage_api_generation_Generation_4dc71da0(a0);
}

pub fn nm_export_generation__Generation__rotated(mut a0: Tstrata_storage_api_generation_Generation, mut a1: u128) -> Tstrata_storage_api_generation_Generation {
return k_strata_storage_api_generation_Generation_2e351ec7_u(a0, a1);
}

pub fn nm_export_idempotency_retention(mut a0: Tstrata_types_Intent, mut a1: Tstrata_types_Context) -> i64 {
return k_strata_storage_api_idempotency_retention_3b3613fe_u(a0, a1);
}

pub fn nm_export_idempotency_scope(mut a0: Tstrata_types_Principal) -> Arc<str> {
return k_strata_storage_api_idempotency_scope_234837e8(a0);
}

pub fn nm_export_idempotency_scope_for(mut a0: Tstrata_types_Intent, mut a1: Tstrata_types_Context) -> Arc<str> {
return k_strata_storage_api_idempotency_scope_for_45c69413_u(a0, a1);
}

pub fn nm_export_jobs__ExceptionKind__parse(mut a0: Arc<str>) -> Tstd_Option_1758e262 {
return k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19(a0);
}

pub fn nm_export_jobs__ExceptionKind__settled_by_owner(mut a0: Tstrata_storage_api_jobs_ExceptionKind) -> u8 {
return k_strata_storage_api_jobs_ExceptionKind_se_95efbb07(a0);
}

pub fn nm_export_jobs__JobState__ended(mut a0: Tstrata_storage_api_jobs_JobState) -> u8 {
return k_strata_storage_api_jobs_JobState_ended_2eb71388(a0);
}

pub fn nm_export_jobs__JobState__parse(mut a0: Arc<str>) -> Tstd_Option_05a0cbd6 {
return k_strata_storage_api_jobs_JobState_parse_d45ed91f(a0);
}

pub fn nm_export_jobs__RunState__ended(mut a0: Tstrata_storage_api_jobs_RunState) -> u8 {
return k_strata_storage_api_jobs_RunState_ended_11cdc029(a0);
}

pub fn nm_export_jobs__RunState__parse(mut a0: Arc<str>) -> Tstd_Option_ae842b6e {
return k_strata_storage_api_jobs_RunState_parse_2d902f1a(a0);
}

pub fn nm_export_jobs__apply_cancel(mut a0: Tstrata_storage_api_jobs_Job, mut a1: Arc<str>, mut a2: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_JobChange {
return k_strata_storage_api_jobs_apply_cancel_54c2c6b7_u(a0, a1, a2);
}

pub fn nm_export_jobs__apply_lease(mut a0: Tstrata_storage_api_jobs_Job, mut a1: Arc<str>, mut a2: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Lease {
return k_strata_storage_api_jobs_apply_lease_12ea6629_u(a0, a1, a2);
}

pub fn nm_export_jobs__apply_report(mut a0: Tstrata_storage_api_jobs_Job, mut a1: u64, mut a2: Tstrata_storage_api_jobs_JobReport, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_3f5a2dfb {
return k_strata_storage_api_jobs_apply_report_2facb42d_u(a0, a1, a2, a3);
}

pub fn nm_export_jobs__apply_retry(mut a0: Tstrata_storage_api_jobs_Job, mut a1: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_JobChange {
return k_strata_storage_api_jobs_apply_retry_20ab5837_u(a0, a1);
}

pub fn nm_export_jobs__awaits_decision(mut a0: Tstrata_storage_api_jobs_StepRecord) -> u8 {
return k_strata_storage_api_jobs_awaits_decision_601e1f52(a0);
}

pub fn nm_export_jobs__clip_error(mut a0: Arc<str>) -> Arc<str> {
return k_strata_storage_api_jobs_clip_error_c00d0455(a0);
}

pub fn nm_export_jobs__decision_conflict(mut a0: u8) -> Tstrata_storage_api_StoreError {
return k_strata_storage_api_jobs_decision_conflic_fb4e7e63(a0);
}

pub fn nm_export_jobs__exception_expired(mut a0: Tstrata_storage_api_jobs_ExceptionRecord, mut a1: Tstrata_types_Timestamp, mut a2: Tstrata_storage_api_schedules_AutomationRetention) -> u8 {
return k_strata_storage_api_jobs_exception_expire_45155aac_u(a0, a1, a2);
}

pub fn nm_export_jobs__job_expired(mut a0: Tstrata_storage_api_jobs_Job, mut a1: Tstrata_types_Timestamp, mut a2: Tstrata_storage_api_schedules_AutomationRetention) -> u8 {
return k_strata_storage_api_jobs_job_expired_cff905b9_u(a0, a1, a2);
}

pub fn nm_export_jobs__job_problem(mut a0: Tstrata_storage_api_jobs_NewJob) -> Tstd_Option_ac72a09a {
return k_strata_storage_api_jobs_job_problem_5bb71361(a0);
}

pub fn nm_export_jobs__leasable(mut a0: Tstrata_storage_api_jobs_Job, mut a1: Tstrata_types_Timestamp) -> u8 {
return k_strata_storage_api_jobs_leasable_43b77076_u(a0, a1);
}

pub fn nm_export_jobs__new_job(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_storage_api_jobs_NewJob, mut a2: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Job {
return k_strata_storage_api_jobs_new_job_fb4e8a8e_u(a0, a1, a2);
}

pub fn nm_export_jobs__report_fails_job(mut a0: Tstrata_storage_api_jobs_Job, mut a1: Tstrata_storage_api_jobs_JobReport) -> u8 {
return k_strata_storage_api_jobs_report_fails_job_e7dd9474_u(a0, a1);
}

pub fn nm_export_jobs__retry_delay_ms(mut a0: Tstrata_storage_api_jobs_RetryPolicy, mut a1: u32) -> i64 {
return k_strata_storage_api_jobs_retry_delay_ms_a79e0e96_u(a0, a1);
}

pub fn nm_export_jobs__run_expired(mut a0: Tstrata_storage_api_jobs_RunRecord, mut a1: Tstrata_types_Timestamp, mut a2: Tstrata_storage_api_schedules_AutomationRetention) -> u8 {
return k_strata_storage_api_jobs_run_expired_2fb4720c_u(a0, a1, a2);
}

pub fn nm_export_jobs__settle_problem(mut a0: Tstrata_storage_api_jobs_ExceptionRecord, mut a1: u8) -> Tstd_Option_ac72a09a {
return k_strata_storage_api_jobs_settle_problem_9ce2732a_u(a0, a1);
}

pub fn nm_export_jobs__trigger_intake(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_TransitionResult, mut a2: Tstrata_types_Timestamp) -> Tstd_Tuple2_84c4f15d {
return k_strata_storage_api_jobs_trigger_intake_01072c8e_u(a0, a1, a2);
}

pub fn nm_export_ledger_audit__lines(mut a0: Tstrata_types_Intent, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_StateDelta) -> Arc<Vec<Tstrata_storage_api_AuditEntry>> {
return k_strata_storage_api_ledger_audit_lines_5f5a750f_u(a0, a1, a2);
}

pub fn nm_export_ledger_audit__verification_line(mut a0: Tstrata_types_Context, mut a1: Arc<str>, mut a2: u64, mut a3: u64, mut a4: Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry {
return k_strata_storage_api_ledger_audit_verifica_1169a75f_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_partial_state(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstrata_types_State {
return k_strata_storage_api_partial_state_54a8de21_u(a0, a1);
}

pub fn nm_export_resident__HeldHeader__state(mut a0: Tstrata_storage_api_resident_HeldHeader, mut a1: Tstrata_types_TenantId, mut a2: Tstrata_types_StateRevision, mut a3: u64, mut a4: u64) -> Tstrata_types_TenantState {
return k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_resident__invalidated_by(mut a0: Tstrata_types_StateDelta) -> Tstrata_storage_api_resident_Invalidated {
return k_strata_storage_api_resident_invalidated__79b35f85(a0);
}

pub fn nm_export_schedules__AutomationPurged__total(mut a0: Tstrata_storage_api_schedules_AutomationPurged) -> u64 {
return k_strata_storage_api_schedules_AutomationP_46c31a4a(a0);
}

pub fn nm_export_schedules__Schedule__has_open_job(mut a0: Tstrata_storage_api_schedules_Schedule) -> u8 {
return k_strata_storage_api_schedules_Schedule_ha_2ea458eb(a0);
}

pub fn nm_export_schedules__apply_completion(mut a0: Tstrata_storage_api_schedules_Schedule, mut a1: Tstrata_storage_api_schedules_ScheduleAdvance) -> Tstd_Tuple2_0a296f27 {
return k_strata_storage_api_schedules_apply_compl_fd9c626c_u(a0, a1);
}

pub fn nm_export_schedules__apply_set(mut a0: Tstd_Option_5fc6fa5f, mut a1: Tstrata_storage_api_schedules_ScheduleSet, mut a2: Tstrata_types_Timestamp) -> Tstrata_storage_api_schedules_SetOutcome {
return k_strata_storage_api_schedules_apply_set_5b78727f_u(a0, a1, a2);
}

pub fn nm_export_schedules__job_key(mut a0: Arc<str>, mut a1: u64) -> Arc<str> {
return k_strata_storage_api_schedules_job_key_b6995867_u(a0, a1);
}

pub fn nm_export_schedules__new_schedule_job(mut a0: Arc<str>, mut a1: u64, mut a2: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob {
return k_strata_storage_api_schedules_new_schedul_b96f0cf5_u(a0, a1, a2);
}

pub fn nm_export_scope__CommitScope__keys(mut a0: Tstrata_storage_api_scope_CommitScope) -> Tstd_Set_284063f7 {
return k_strata_storage_api_scope_CommitScope_key_9c58810c(a0);
}

pub fn nm_export_scope__commit_written_keys(mut a0: Tstrata_storage_api_Commit) -> Tstd_Set_284063f7 {
return k_strata_storage_api_scope_commit_written__a974304d(a0);
}

pub fn nm_export_scope__conflict(mut a0: Tstrata_storage_api_Commit, mut a1: Tstd_Option_41bef1c5, mut a2: Tstd_Option_e0e5a386) -> Tstrata_storage_api_StoreError {
return k_strata_storage_api_scope_conflict_4f6d1129_u(a0, a1, a2);
}

pub fn nm_export_scope__conflicts(mut a0: Tstd_Set_284063f7, mut a1: Tstd_Set_284063f7) -> u8 {
return k_strata_storage_api_scope_conflicts_3637d806_u(a0, a1);
}

pub fn nm_export_scope__idempotency_key(mut a0: Arc<str>, mut a1: Arc<str>) -> Arc<str> {
return k_strata_storage_api_scope_idempotency_key_0824a7c6_u(a0, a1);
}

pub fn nm_export_scope__written_keys(mut a0: Tstrata_types_StateDelta) -> Tstd_Set_284063f7 {
return k_strata_storage_api_scope_written_keys_c2bb42ee(a0);
}

pub fn nm_export_sealed__blind_value(mut a0: Arc<str>) -> Tstrata_types_Value {
return k_strata_storage_api_sealed_blind_value_de578cf7(a0);
}

pub fn nm_export_sealed__format_token(mut a0: Arc<str>, mut a1: Arc<str>, mut a2: Arc<str>) -> Arc<str> {
return k_strata_storage_api_sealed_format_token_7f0b63ac_u(a0, a1, a2);
}

pub fn nm_export_sealed__index_values(mut a0: Tstrata_types_Value) -> Tstd_Option_1153bb03 {
return k_strata_storage_api_sealed_index_values_a15a129f(a0);
}

pub fn nm_export_sealed__is_sealed(mut a0: Tstrata_types_Value) -> u8 {
return k_strata_storage_api_sealed_is_sealed_eea74843(a0);
}

pub fn nm_export_segment_jobs__batch_job(mut a0: Tstrata_kernel_segments_Batch, mut a1: Arc<str>, mut a2: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob {
return k_strata_storage_api_segment_jobs_batch_jo_54e48517_u(a0, a1, a2);
}

pub fn nm_export_segment_jobs__batch_key(mut a0: Tstrata_kernel_segments_Batch, mut a1: Arc<str>) -> Arc<str> {
return k_strata_storage_api_segment_jobs_batch_ke_7e494f92_u(a0, a1);
}

pub fn nm_export_segment_jobs__day_start(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
return k_strata_storage_api_segment_jobs_day_star_0fcc8f6a(a0);
}

pub fn nm_export_segment_jobs__events_job(mut a0: Arc<str>, mut a1: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob {
return k_strata_storage_api_segment_jobs_events_j_8c86b8a5_u(a0, a1);
}

pub fn nm_export_segment_jobs__interval_ms(mut a0: Tstrata_kernel_segments_Segment) -> Tstd_Option_960e8fd3 {
return k_strata_storage_api_segment_jobs_interval_15c393ab(a0);
}

pub fn nm_export_segment_jobs__next_day(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
return k_strata_storage_api_segment_jobs_next_day_d71adf15(a0);
}

pub fn nm_export_segment_jobs__next_refresh(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_Timestamp) -> Tstd_Option_b2614e51 {
return k_strata_storage_api_segment_jobs_next_ref_eef21de9_u(a0, a1);
}

pub fn nm_export_segment_jobs__of_write(mut a0: Tstrata_kernel_segments_SegmentWrite, mut a1: Arc<str>, mut a2: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_storage_api_jobs_NewJob>> {
return k_strata_storage_api_segment_jobs_of_write_2606143f_u(a0, a1, a2);
}

pub fn nm_export_segment_jobs__refresh_job(mut a0: Tstrata_types_SegmentId, mut a1: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob {
return k_strata_storage_api_segment_jobs_refresh__b1d78b14_u(a0, a1);
}

pub fn nm_export_segments__write_conflict(mut a0: u8) -> Tstrata_storage_api_StoreError {
return k_strata_storage_api_segments_write_confli_d1681dd4(a0);
}

pub fn nm_export_throttle_refund(mut a0: Tstrata_storage_api_ThrottleRow, mut a1: u32) -> Tstrata_storage_api_ThrottleRow {
return k_strata_storage_api_throttle_refund_d8df7d51_u(a0, a1);
}

pub fn nm_export_throttle_step(mut a0: Tstd_Option_ff6573ca, mut a1: Tstrata_storage_api_ThrottleRule, mut a2: i64) -> Tstrata_types_Result_cc42cb09 {
return k_strata_storage_api_throttle_step_e906042c_u(a0, a1, a2);
}

pub fn nm_export_valid_idempotency_key(mut a0: Arc<str>) -> u8 {
return k_strata_storage_api_valid_idempotency_key_8c511f26(a0);
}

pub fn nm_export_writer__expired(mut a0: u8) -> Tstrata_storage_api_ExecuteError {
return k_strata_storage_api_writer_expired_d9d1dbe0(a0);
}

pub fn nm_export_writer__fenced_error(mut a0: u8) -> Tstrata_storage_api_ExecuteError {
return k_strata_storage_api_writer_fenced_error_d7b46ad5(a0);
}

pub fn nm_export_writer__is_fenced(mut a0: Tstrata_storage_api_ExecuteError) -> u8 {
return k_strata_storage_api_writer_is_fenced_2cd687c1(a0);
}

pub fn nm_export_writer__outcome_unknown(mut a0: u8) -> Tstrata_storage_api_ExecuteError {
return k_strata_storage_api_writer_outcome_unknow_ae9e0301(a0);
}


/// The guards of a root call (WG-6874): the host sets the fuel before each call of the program.
pub use nma_rt::{__nm_guard_begin, __nm_guard_left, __nm_lazy_sweep};
