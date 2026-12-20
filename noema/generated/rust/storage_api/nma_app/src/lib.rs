#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
pub use nma_std::*;
pub use nma_std_array::*;
pub use nma_std_char::*;
pub use nma_std_cmp::*;
pub use nma_std_crypto::*;
pub use nma_std_eq::*;
pub use nma_std_int::*;
pub use nma_std_set::*;
pub use nma_std_str_cyc_1::*;
pub use nma_std_str_cyc_2::*;
pub use nma_std_str_cyc_3::*;
pub use nma_std_str_cyc_4::*;
pub use nma_std_utf8::*;
pub use nma_strata_kernel_automation::*;
pub use nma_strata_kernel_canon::*;
pub use nma_strata_kernel_debug::*;
pub use nma_strata_kernel_expr_cyc::*;
pub use nma_strata_kernel_intent::*;
pub use nma_strata_kernel_json::*;
pub use nma_strata_kernel_limits::*;
pub use nma_strata_kernel_model::*;
pub use nma_strata_kernel_model_core::*;
pub use nma_strata_kernel_query_plan_cyc::*;
pub use nma_strata_kernel_schema::*;
pub use nma_strata_kernel_scoped::*;
pub use nma_strata_kernel_state::*;
pub use nma_strata_kernel_types::*;
pub use nma_strata_storage_api::*;
pub use nma_strata_types::*;

pub fn nm_export_PrincipalRemoval__is_empty(mut a0: Tstrata_storage_api_PrincipalRemoval) -> u8 {
return k_strata_storage_api_PrincipalRemoval_is_e_456cc326(a0);
}

pub fn nm_export_audit_chain__verify_audit_chain(mut a0: Arc<Vec<Tstrata_storage_api_audit_chain_ChainedAuditEntry>>, mut a1: Tstd_Option_4d7b0abf) -> Tstrata_storage_api_audit_chain_AuditChainReport {
return k_strata_storage_api_audit_chain_verify_au_e7502a5f_u(a0, a1);
}

pub fn nm_export_covering__read_asking(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6 {
return k_strata_storage_api_covering_read_asking_b5dea699_u(a0, a1, a2, a3);
}

pub fn nm_export_generation__Generation__nonce_hex(mut a0: Tstrata_storage_api_generation_Generation) -> Arc<str> {
return k_strata_storage_api_generation_Generation_cf74b15c(a0);
}

pub fn nm_export_jobs__ExceptionKind__as_str(mut a0: Tstrata_storage_api_jobs_ExceptionKind) -> Arc<str> {
return k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1(a0);
}

pub fn nm_export_jobs__ExceptionKind__parse(mut a0: Arc<str>) -> Tstd_Option_1758e262 {
return k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19(a0);
}

pub fn nm_export_jobs__JobState__as_str(mut a0: Tstrata_storage_api_jobs_JobState) -> Arc<str> {
return k_strata_storage_api_jobs_JobState_as_str_9bd116a9(a0);
}

pub fn nm_export_jobs__JobState__parse(mut a0: Arc<str>) -> Tstd_Option_05a0cbd6 {
return k_strata_storage_api_jobs_JobState_parse_d45ed91f(a0);
}

pub fn nm_export_jobs__RunState__as_str(mut a0: Tstrata_storage_api_jobs_RunState) -> Arc<str> {
return k_strata_storage_api_jobs_RunState_as_str_44d1b433(a0);
}

pub fn nm_export_jobs__RunState__parse(mut a0: Arc<str>) -> Tstd_Option_ae842b6e {
return k_strata_storage_api_jobs_RunState_parse_2d902f1a(a0);
}

pub fn nm_export_ledger_audit__verification_line(mut a0: Tstrata_types_Context, mut a1: Arc<str>, mut a2: u64, mut a3: u64, mut a4: Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry {
return k_strata_storage_api_ledger_audit_verifica_1169a75f_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_resident__HeldHeader__state(mut a0: Tstrata_storage_api_resident_HeldHeader, mut a1: Tstrata_types_TenantId, mut a2: Tstrata_types_StateRevision, mut a3: u64, mut a4: u64) -> Tstrata_types_TenantState {
return k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u(a0, a1, a2, a3, a4);
}

pub fn nm_export_sealed__index_values(mut a0: Tstrata_types_Value) -> Tstd_Option_1153bb03 {
return k_strata_storage_api_sealed_index_values_a15a129f(a0);
}

pub fn nm_export_segment_jobs__day_start(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
return k_strata_storage_api_segment_jobs_day_star_0fcc8f6a(a0);
}

pub fn nm_export_segment_jobs__next_day(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
return k_strata_storage_api_segment_jobs_next_day_d71adf15(a0);
}

pub fn nm_export_writer__is_fenced(mut a0: Tstrata_storage_api_ExecuteError) -> u8 {
return k_strata_storage_api_writer_is_fenced_2cd687c1(a0);
}


/// The guards of a root call (WG-6874): the host sets the fuel before each call of the program.
pub use nma_rt::{__nm_guard_begin, __nm_guard_left, __nm_lazy_sweep};
