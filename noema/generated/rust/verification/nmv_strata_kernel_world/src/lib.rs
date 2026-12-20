#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc_1::*;
use nmv_std_char_cyc_2::*;
use nmv_std_char_cyc_3::*;
use nmv_std_char_cyc_4::*;
use nmv_std_char_cyc_5::*;
use nmv_std_char_cyc_6::*;
use nmv_std_char_cyc_7::*;
use nmv_std_char_cyc_8::*;
use nmv_std_cmp::*;
use nmv_std_crypto::*;
use nmv_std_eq::*;
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_fn::*;
use nmv_strata_kernel_activation::*;
use nmv_strata_kernel_agents_cyc_1::*;
use nmv_strata_kernel_agents_cyc_2::*;
use nmv_strata_kernel_agents_cyc_3::*;
use nmv_strata_kernel_agents_cyc_4::*;
use nmv_strata_kernel_agents_cyc_5::*;
use nmv_strata_kernel_agents_cyc_6::*;
use nmv_strata_kernel_agents_cyc_7::*;
use nmv_strata_kernel_aggregates::*;
use nmv_strata_kernel_append_only::*;
use nmv_strata_kernel_approvals::*;
use nmv_strata_kernel_automation::*;
use nmv_strata_kernel_blocks::*;
use nmv_strata_kernel_canon::*;
use nmv_strata_kernel_capabilities::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_debug_cyc_2::*;
use nmv_strata_kernel_declared_types::*;
use nmv_strata_kernel_intent::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_ledger_chain::*;
use nmv_strata_kernel_ledger_policy::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_normalise::*;
use nmv_strata_kernel_products::*;
use nmv_strata_kernel_query_plan::*;
use nmv_strata_kernel_search::*;
use nmv_strata_kernel_segments::*;
use nmv_strata_kernel_state::*;
use nmv_strata_kernel_templates::*;
use nmv_strata_kernel_types::*;
use nmv_strata_kernel_ui::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;
use nmv_strata_types_3::*;

#[derive(Clone)]
pub struct Tstd_Tuple2_6c8374cd {
pub f_0: Tstrata_kernel_world_World,
pub f_1: Arc<Vec<Tstd_Tuple2_8ea368e9>>,
}

impl Tstd_Tuple2_6c8374cd {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_6c8374cd { f_0: Tstrata_kernel_world_World { f_0: Tstd_Map_5d3037b4 { f_0: Arc::new(Vec::new()) } }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_f320c89e {
pub f_0: Tstrata_kernel_world_World,
pub f_1: Tstrata_types_TransitionResult,
}

impl Tstd_Tuple2_f320c89e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_f320c89e { f_0: Tstrata_kernel_world_World { f_0: Tstd_Map_5d3037b4 { f_0: Arc::new(Vec::new()) } }, f_1: Tstrata_types_TransitionResult { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_world_World {
pub f_0: Tstd_Map_5d3037b4,
}

impl Tstrata_kernel_world_World {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_world_World { f_0: Tstd_Map_5d3037b4 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_d1e0ddb8 {
C0(Tstd_Tuple2_f320c89e),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_d1e0ddb8 { pub v: Arc<__nm_Tstrata_types_Result_d1e0ddb8> }

impl Tstrata_types_Result_d1e0ddb8 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_d1e0ddb8 { v: Arc::new(__nm_Tstrata_types_Result_d1e0ddb8::C0(Tstd_Tuple2_f320c89e { f_0: Tstrata_kernel_world_World { f_0: Tstd_Map_5d3037b4 { f_0: Arc::new(Vec::new()) } }, f_1: Tstrata_types_TransitionResult { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } } })) } }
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

pub fn k_strata_kernel_world_World_step_40a55319_u(mut a0: Tstrata_kernel_world_World, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_d1e0ddb8 {
let mut t_0: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_1: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut x_2: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_3: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_5d3037b4 = Tstd_Map_5d3037b4::__nm_zero();
let mut t_6: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_7: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_8: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut x_9: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_5d3037b4 = Tstd_Map_5d3037b4::__nm_zero();
let mut t_13: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_14: Tstd_Map_5d3037b4 = Tstd_Map_5d3037b4::__nm_zero();
let mut t_15: Tstrata_kernel_world_World = Tstrata_kernel_world_World::__nm_zero();
let mut t_16: Tstd_Tuple2_f320c89e = Tstd_Tuple2_f320c89e::__nm_zero();
let mut v_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_18: Tstrata_types_Result_d1e0ddb8 = Tstrata_types_Result_d1e0ddb8::__nm_zero();
let mut v_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_20: Tstrata_types_Result_d1e0ddb8 = Tstrata_types_Result_d1e0ddb8::__nm_zero();
t_0 = a2.f_0.clone();
t_1 = k_strata_kernel_world_World_state_187bb2af_u(a0.clone(), t_0);
x_2 = k_strata_kernel_transition_transition_3bc2a4c6_u(t_1, a1, a2.clone());
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_3 = __f0.clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { k_strata_types_TenantId_cmp_d2fee46c(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>) };
t_5 = a0.f_0.clone();
t_6 = a2.f_0.clone();
x_7 = k_std_map_get_ed2bccf9_u(t_4, t_5, t_6);
t_8 = v_3.f_0.clone();
x_9 = k_strata_kernel_transition_apply_delta_42a1018f_u(x_7, t_8);
{ let __nm_s = x_9;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { k_strata_types_TenantId_cmp_d2fee46c(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>) };
t_12 = a0.f_0.clone();
t_13 = a2.f_0.clone();
t_14 = k_std_map_insert_e7fd6dff_u(t_11, t_12, t_13, v_10);
t_15 = Tstrata_kernel_world_World { f_0: t_14 };
t_16 = Tstd_Tuple2_f320c89e { f_0: t_15, f_1: v_3 };
r_18 = Tstrata_types_Result_d1e0ddb8 { v: Arc::new(__nm_Tstrata_types_Result_d1e0ddb8::C0(t_16)) };
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_17 = __f0.clone();
r_18 = Tstrata_types_Result_d1e0ddb8 { v: Arc::new(__nm_Tstrata_types_Result_d1e0ddb8::C1(v_17)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_18;
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_19 = __f0.clone();
r_20 = Tstrata_types_Result_d1e0ddb8 { v: Arc::new(__nm_Tstrata_types_Result_d1e0ddb8::C1(v_19)) };
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

