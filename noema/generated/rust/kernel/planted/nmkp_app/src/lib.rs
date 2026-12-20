#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
pub use nmkp_std::*;
pub use nmkp_std_array::*;
pub use nmkp_std_char_cyc_1::*;
pub use nmkp_std_char_cyc_2::*;
pub use nmkp_std_char_cyc_3::*;
pub use nmkp_std_char_cyc_4::*;
pub use nmkp_std_char_cyc_5::*;
pub use nmkp_std_char_cyc_6::*;
pub use nmkp_std_char_cyc_7::*;
pub use nmkp_std_char_cyc_8::*;
pub use nmkp_std_cmp::*;
pub use nmkp_std_crypto::*;
pub use nmkp_std_eq::*;
pub use nmkp_std_f64::*;
pub use nmkp_std_int::*;
pub use nmkp_std_json::*;
pub use nmkp_std_set::*;
pub use nmkp_std_utf8::*;
pub use nmkp_strata_fn::*;
pub use nmkp_strata_kernel_activation::*;
pub use nmkp_strata_kernel_agents_cyc_1::*;
pub use nmkp_strata_kernel_agents_cyc_2::*;
pub use nmkp_strata_kernel_agents_cyc_3::*;
pub use nmkp_strata_kernel_agents_cyc_4::*;
pub use nmkp_strata_kernel_agents_cyc_5::*;
pub use nmkp_strata_kernel_agents_cyc_6::*;
pub use nmkp_strata_kernel_agents_cyc_7::*;
pub use nmkp_strata_kernel_append_only::*;
pub use nmkp_strata_kernel_approvals::*;
pub use nmkp_strata_kernel_automation::*;
pub use nmkp_strata_kernel_blocks::*;
pub use nmkp_strata_kernel_bulk::*;
pub use nmkp_strata_kernel_canon::*;
pub use nmkp_strata_kernel_capabilities::*;
pub use nmkp_strata_kernel_debug_cyc_1::*;
pub use nmkp_strata_kernel_debug_cyc_2::*;
pub use nmkp_strata_kernel_declared_types::*;
pub use nmkp_strata_kernel_intent::*;
pub use nmkp_strata_kernel_json::*;
pub use nmkp_strata_kernel_ledger_chain::*;
pub use nmkp_strata_kernel_ledger_policy::*;
pub use nmkp_strata_kernel_limits::*;
pub use nmkp_strata_kernel_model::*;
pub use nmkp_strata_kernel_normalise::*;
pub use nmkp_strata_kernel_products::*;
pub use nmkp_strata_kernel_query_plan::*;
pub use nmkp_strata_kernel_search::*;
pub use nmkp_strata_kernel_segments::*;
pub use nmkp_strata_kernel_state::*;
pub use nmkp_strata_kernel_templates::*;
pub use nmkp_strata_kernel_types::*;
pub use nmkp_strata_kernel_ui::*;
pub use nmkp_strata_kernel_world::*;
pub use nmkp_strata_types_1::*;
pub use nmkp_strata_types_2::*;
pub use nmkp_strata_types_3::*;

pub fn nm_export_aggregates__run(mut a0: Tstrata_types_State, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
return k_strata_kernel_aggregates_run_aae142fb_u(a0, a1, a2);
}

pub fn nm_export_bulk__decide_batch(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context, mut a2: Tstrata_kernel_bulk_BatchSpec, mut a3: Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0 {
return k_strata_kernel_bulk_decide_batch_3c887d13_u(a0, a1, a2, a3);
}

pub fn nm_export_world__World__aggregate(mut a0: Tstrata_kernel_world_World, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
return k_strata_kernel_world_World_aggregate_6bc9652f_u(a0, a1, a2);
}


/// The guards of a root call (WG-6874): the host sets the fuel before each call of the program.
pub use nmkp_rt::{__nm_guard_begin, __nm_guard_left, __nm_lazy_sweep};
