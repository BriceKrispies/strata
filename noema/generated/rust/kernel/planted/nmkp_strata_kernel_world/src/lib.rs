#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_2::*;
use nmkp_std_char_cyc_3::*;
use nmkp_std_char_cyc_4::*;
use nmkp_std_char_cyc_5::*;
use nmkp_std_char_cyc_6::*;
use nmkp_std_char_cyc_7::*;
use nmkp_std_char_cyc_8::*;
use nmkp_std_cmp::*;
use nmkp_std_crypto::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_fn::*;
use nmkp_strata_kernel_activation::*;
use nmkp_strata_kernel_agents_cyc_1::*;
use nmkp_strata_kernel_agents_cyc_2::*;
use nmkp_strata_kernel_agents_cyc_3::*;
use nmkp_strata_kernel_agents_cyc_4::*;
use nmkp_strata_kernel_agents_cyc_5::*;
use nmkp_strata_kernel_agents_cyc_6::*;
use nmkp_strata_kernel_agents_cyc_7::*;
use nmkp_strata_kernel_append_only::*;
use nmkp_strata_kernel_approvals::*;
use nmkp_strata_kernel_automation::*;
use nmkp_strata_kernel_blocks::*;
use nmkp_strata_kernel_canon::*;
use nmkp_strata_kernel_capabilities::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_kernel_debug_cyc_2::*;
use nmkp_strata_kernel_declared_types::*;
use nmkp_strata_kernel_intent::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_ledger_chain::*;
use nmkp_strata_kernel_ledger_policy::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_kernel_normalise::*;
use nmkp_strata_kernel_products::*;
use nmkp_strata_kernel_query_plan::*;
use nmkp_strata_kernel_search::*;
use nmkp_strata_kernel_segments::*;
use nmkp_strata_kernel_state::*;
use nmkp_strata_kernel_templates::*;
use nmkp_strata_kernel_types::*;
use nmkp_strata_kernel_ui::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

#[derive(Clone)]
pub struct Tstrata_kernel_world_World {
pub f_0: Tstd_Map_5d3037b4,
}

impl Tstrata_kernel_world_World {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_world_World { f_0: Tstd_Map_5d3037b4 { f_0: Arc::new(Vec::new()) } } }
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f(mut a0: Tstrata_kernel_world_World) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> { k_strata_kernel_world_World_aggregate_6bc9652f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>>) };
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f_l_0(mut cp_6: Tstrata_kernel_world_World, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> {
return { let __c0 = cp_6; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3a3c1d24 { k_strata_kernel_world_World_aggregate_6bc9652f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>) };
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f_l_1(mut cp_2: Tstrata_kernel_world_World, mut cp_5: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut t_3: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_4: Tstrata_types_State = Tstrata_types_State::__nm_zero();
t_3 = a0.f_0.clone();
t_4 = k_strata_kernel_world_World_state_187bb2af_u(cp_2, t_3);
return k_strata_kernel_aggregates_run_aae142fb_u(t_4, cp_5, a0);
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f_u(mut a0: Tstrata_kernel_world_World, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut t_0: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_1: Tstrata_types_State = Tstrata_types_State::__nm_zero();
t_0 = a2.f_0.clone();
t_1 = k_strata_kernel_world_World_state_187bb2af_u(a0, t_0);
return k_strata_kernel_aggregates_run_aae142fb_u(t_1, a1, a2);
}

pub fn k_strata_kernel_world_World_state_187bb2af_u(mut a0: Tstrata_kernel_world_World, mut a1: Tstrata_types_TenantId) -> Tstrata_types_State {
let mut t_0: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_5d3037b4 = Tstd_Map_5d3037b4::__nm_zero();
let mut t_2: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_4: Tstrata_types_State = Tstrata_types_State::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { k_strata_types_TenantId_cmp_d2fee46c(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>) };
t_1 = a0.f_0.clone();
t_2 = k_std_map_get_ed2bccf9_u(t_0, t_1, a1.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_4 = k_strata_kernel_state_State_absent_aac29a6d(a1);
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
r_4 = k_strata_kernel_state_State_complete_22d8e89c(v_3);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

