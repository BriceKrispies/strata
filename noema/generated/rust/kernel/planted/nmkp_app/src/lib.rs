#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
pub use nmkp_std::*;
pub use nmkp_std_array::*;
pub use nmkp_std_char::*;
pub use nmkp_std_cmp::*;
pub use nmkp_std_eq::*;
pub use nmkp_std_int::*;
pub use nmkp_std_set::*;
pub use nmkp_std_str_cyc_1::*;
pub use nmkp_std_str_cyc_2::*;
pub use nmkp_std_str_cyc_3::*;
pub use nmkp_std_str_cyc_4::*;
pub use nmkp_std_utf8::*;
pub use nmkp_strata_kernel_aggregates_cyc::*;
pub use nmkp_strata_kernel_automation::*;
pub use nmkp_strata_kernel_debug::*;
pub use nmkp_strata_kernel_expr_cyc::*;
pub use nmkp_strata_kernel_intent::*;
pub use nmkp_strata_kernel_json::*;
pub use nmkp_strata_kernel_limits::*;
pub use nmkp_strata_kernel_model::*;
pub use nmkp_strata_kernel_model_core::*;
pub use nmkp_strata_kernel_query_plan::*;
pub use nmkp_strata_kernel_read::*;
pub use nmkp_strata_kernel_schema::*;
pub use nmkp_strata_kernel_scoped::*;
pub use nmkp_strata_kernel_state::*;
pub use nmkp_strata_kernel_types::*;
pub use nmkp_strata_kernel_world::*;
pub use nmkp_strata_types::*;

pub fn nm_export_world__World__aggregate(mut a0: Tstrata_kernel_world_World, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
return k_strata_kernel_world_World_aggregate_6bc9652f_u(a0, a1, a2);
}


/// The guards of a root call (WG-6874): the host sets the fuel before each call of the program.
pub use nmkp_rt::{__nm_guard_begin, __nm_guard_left, __nm_lazy_sweep};
