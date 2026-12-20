#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
pub use nmv_std::*;
pub use nmv_std_array::*;
pub use nmv_std_char_cyc_1::*;
pub use nmv_std_char_cyc_2::*;
pub use nmv_std_char_cyc_3::*;
pub use nmv_std_char_cyc_4::*;
pub use nmv_std_char_cyc_5::*;
pub use nmv_std_char_cyc_6::*;
pub use nmv_std_char_cyc_7::*;
pub use nmv_std_char_cyc_8::*;
pub use nmv_std_char_cyc_9::*;
pub use nmv_std_cmp::*;
pub use nmv_std_crypto::*;
pub use nmv_std_eq::*;
pub use nmv_std_f64::*;
pub use nmv_std_int::*;
pub use nmv_std_json::*;
pub use nmv_std_set::*;
pub use nmv_std_utf8::*;
pub use nmv_strata_fn::*;
pub use nmv_strata_kernel_activation::*;
pub use nmv_strata_kernel_agents_cyc_1::*;
pub use nmv_strata_kernel_agents_cyc_2::*;
pub use nmv_strata_kernel_agents_cyc_3::*;
pub use nmv_strata_kernel_agents_cyc_4::*;
pub use nmv_strata_kernel_agents_cyc_5::*;
pub use nmv_strata_kernel_agents_cyc_6::*;
pub use nmv_strata_kernel_agents_cyc_7::*;
pub use nmv_strata_kernel_aggregates::*;
pub use nmv_strata_kernel_append_only::*;
pub use nmv_strata_kernel_approvals::*;
pub use nmv_strata_kernel_automation::*;
pub use nmv_strata_kernel_blocks::*;
pub use nmv_strata_kernel_canon::*;
pub use nmv_strata_kernel_capabilities::*;
pub use nmv_strata_kernel_debug_cyc_1::*;
pub use nmv_strata_kernel_debug_cyc_2::*;
pub use nmv_strata_kernel_declared_types::*;
pub use nmv_strata_kernel_intent::*;
pub use nmv_strata_kernel_json::*;
pub use nmv_strata_kernel_ledger_chain::*;
pub use nmv_strata_kernel_ledger_policy::*;
pub use nmv_strata_kernel_limits::*;
pub use nmv_strata_kernel_model::*;
pub use nmv_strata_kernel_normalise::*;
pub use nmv_strata_kernel_products::*;
pub use nmv_strata_kernel_query_plan::*;
pub use nmv_strata_kernel_search::*;
pub use nmv_strata_kernel_segments::*;
pub use nmv_strata_kernel_state::*;
pub use nmv_strata_kernel_templates::*;
pub use nmv_strata_kernel_types::*;
pub use nmv_strata_kernel_ui::*;
pub use nmv_strata_kernel_world::*;
pub use nmv_strata_types_1::*;
pub use nmv_strata_types_2::*;
pub use nmv_strata_types_3::*;
pub use nmv_strata_verification_drt::*;
pub use nmv_strata_verification_evidence::*;
pub use nmv_strata_verification_invariants::*;
pub use nmv_strata_verification_lean::*;
pub use nmv_strata_verification_lean_diff_cyc_1::*;
pub use nmv_strata_verification_lean_diff_cyc_2::*;
pub use nmv_strata_verification_obligations::*;

pub fn nm_export_drt__render_cases(mut a0: Arc<Vec<Tstrata_verification_drt_Case>>) -> Arc<str> {
return k_strata_verification_drt_render_cases_852b2b2e(a0);
}

pub fn nm_export_invariants__check_tenant(mut a0: Tstrata_types_TenantState) -> Arc<Vec<Tstrata_verification_invariants_InvariantResult>> {
return k_strata_verification_invariants_check_ten_4d769c2c(a0);
}

pub fn nm_export_invariants__check_world(mut a0: Tstrata_kernel_world_World) -> Arc<Vec<Tstrata_verification_invariants_InvariantResult>> {
return k_strata_verification_invariants_check_wor_2be0ea66(a0);
}

pub fn nm_export_lean__parse_audit(mut a0: Arc<str>) -> Arc<Vec<Tstrata_verification_lean_Checked>> {
return k_strata_verification_lean_parse_audit_352fc21d(a0);
}

pub fn nm_export_lean__record_fixture(mut a0: u8) -> Arc<Vec<Tstd_Tuple2_8ea368e9>> {
return k_strata_verification_lean_record_fixture_05bda5bb(a0);
}

pub fn nm_export_lean__scenarios(mut a0: u64, mut a1: Big) -> Arc<str> {
return k_strata_verification_lean_scenarios_64e98561_u(a0, a1);
}

pub fn nm_export_lean_diff__check_coverage(mut a0: Tstd_Map_8540dcbe, mut a1: Arc<str>) -> Tstrata_types_Result_6525f067 {
return k_strata_verification_lean_diff_check_cove_3437e15d_u(a0, a1);
}

pub fn nm_export_lean_diff__generate_store_reads(mut a0: u64) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
return k_strata_verification_lean_diff_generate_s_366b9318(a0);
}

pub fn nm_export_lean_diff__lean_error_names(mut a0: Arc<str>) -> Tstrata_types_Result_e190b6db {
return k_strata_verification_lean_diff_lean_error_1a0d4d8d(a0);
}

pub fn nm_export_lean_diff__lean_intents(mut a0: Arc<str>) -> Tstrata_types_Result_e190b6db {
return k_strata_verification_lean_diff_lean_inten_63c335e4(a0);
}

pub fn nm_export_lean_diff__render(mut a0: Arc<str>, mut a1: Arc<Vec<Arc<Vec<Tstrata_verification_lean_diff_Op>>>>) -> Arc<str> {
return k_strata_verification_lean_diff_render_f9de1619_u(a0, a1);
}

pub fn nm_export_lean_diff__with_cursor_moves(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
return k_strata_verification_lean_diff_with_curso_cd68cd61_u(a0, a1);
}

pub fn nm_export_lean_diff__with_mine_aggregates(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
return k_strata_verification_lean_diff_with_mine__92a42215_u(a0, a1);
}

pub fn nm_export_lean_diff__with_query_changes(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
return k_strata_verification_lean_diff_with_query_63b756a5_u(a0, a1);
}

pub fn nm_export_obligations__all(mut a0: u8) -> Arc<Vec<Tstrata_verification_obligations_Obligation>> {
return k_strata_verification_obligations_all_c2fd3b5e(a0);
}


/// The guards of a root call (WG-6874): the host sets the fuel before each call of the program.
pub use nmv_rt::{__nm_guard_begin, __nm_guard_left, __nm_lazy_sweep};
