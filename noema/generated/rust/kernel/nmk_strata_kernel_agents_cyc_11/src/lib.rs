#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_char_cyc_4::*;
use nmk_std_char_cyc_5::*;
use nmk_std_char_cyc_6::*;
use nmk_std_char_cyc_7::*;
use nmk_std_char_cyc_8::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_f64::*;
use nmk_std_int::*;
use nmk_std_json::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_fn::*;
use nmk_strata_kernel_activation::*;
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_10::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_agents_cyc_3::*;
use nmk_strata_kernel_agents_cyc_4::*;
use nmk_strata_kernel_agents_cyc_5::*;
use nmk_strata_kernel_agents_cyc_6::*;
use nmk_strata_kernel_agents_cyc_7::*;
use nmk_strata_kernel_agents_cyc_8::*;
use nmk_strata_kernel_agents_cyc_9::*;
use nmk_strata_kernel_append_only::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_agents_visible_operations_713587f8(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<Vec<Tstd_Tuple2_075b27df>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<Vec<Tstd_Tuple2_075b27df>> { k_strata_kernel_agents_visible_operations_713587f8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<Vec<Tstd_Tuple2_075b27df>>>) };
}

pub fn k_strata_kernel_agents_visible_operations_713587f8_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<Vec<Tstd_Tuple2_075b27df>> {
let mut t_2: Big = Big::default();
let mut t_3: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_5: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_9: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_10: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_11: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut t_14: Tstd_Tuple2_91c38160 = Tstd_Tuple2_91c38160::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_19: Tstd_Option_f2a84d40 = Tstd_Option_f2a84d40::__nm_zero();
let mut v_20: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut r_21: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut x_22: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_23: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_27: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_31: Tstd_Tuple2_075b27df = Tstd_Tuple2_075b27df::__nm_zero();
let mut r_32: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut r_33: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut r_34: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
t_2 = Big::S(0i64);
t_3 = cp_1.f_6.clone();
t_4 = cp_1.f_5.clone();
t_5 = k_strata_kernel_agents_admin_powers_9aa32daf_u(t_3, t_4, a0.clone());
t_6 = k_std_set_size_09cafd70(t_5);
t_7 = __nm_blt(t_2, t_6);
if (t_7) != 0 {
r_34 = Arc::new(Vec::<Tstd_Tuple2_075b27df>::new());
} else {
t_8 = cp_1.f_5.clone();
t_9 = t_8.f_12.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_33 = Arc::new(Vec::<Tstd_Tuple2_075b27df>::new());
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_10 = __f0.clone();
t_11 = k_std_map_entries_b25383ff(v_10);
t_12 = Arc::new(Vec::<Tstd_Tuple2_075b27df>::new());
t_13 = t_12;
t_15 = 0u64;
t_16 = (t_11.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.agents.visible_operations");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_11[__nm_ix(t_15)].clone();
t_18 = t_14.f_1.clone();
t_19 = t_18.f_7.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_f2a84d40::C0 => {
r_21 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
v_20 = __f0.clone();
r_21 = v_20;
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
t_23 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
t_24 = k_strata_types_AgentPolicy_eq_8cc71127_u(x_22.clone(), t_23);
t_25 = ((t_24) ^ (1u8));
t_26 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a0.clone())) };
t_27 = t_14.f_1.clone();
t_28 = k_strata_kernel_agents_may_invoke_d72525f1_u(cp_1.clone(), t_26, t_27);
t_29 = ((t_25) & (t_28));
if (t_29) != 0 {
t_30 = t_14.f_0.clone();
t_31 = Tstd_Tuple2_075b27df { f_0: t_30, f_1: x_22 };
r_32 = { let mut __t = t_13; let __v = t_31; __nm_push("strata.kernel.agents.visible_operations", &mut __t, __v); __t };
} else {
r_32 = t_13;
}
t_13 = r_32;
t_15 = (t_15).wrapping_add(1u64);
}
r_33 = t_13;
}
_ => {
__nm_trap();
}
}
}
r_34 = r_33;
}
return r_34;
}

pub fn k_strata_kernel_aggregates_needs_703c5eda(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_aggregates_needs_703c5eda_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_aggregates_needs_703c5eda_l_0(mut cp_2: Tstrata_types_TenantSchema, mut a0: Tstrata_types_AggregateRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_1: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_4: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_5: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_6: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>);
let mut t_12: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_13: u8 = 0u8;
let mut x_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_16: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_17: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_18: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_20: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_21: u32 = 0u32;
let mut t_22: u32 = 0u32;
let mut t_23: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_29: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_StateNeed>);
let mut t_30: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
let mut r_34: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_37: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_38: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_39: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_40: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_1 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_3 = cp_2.f_8.clone();
t_4 = a0.f_0.clone();
x_5 = k_std_map_get_44a7418e_u(t_1, t_3, t_4);
{ let __nm_s = x_5;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_40 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_6 = __f0.clone();
t_11 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> u8 { k_strata_kernel_aggregates_needs_703c5eda_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>) };
t_12 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_6.clone());
t_13 = k_std_array_any_bec6bf04_u(t_11, t_12);
if (t_13) != 0 {
x_14 = k_strata_kernel_summary_served_key_98acb0bd_u(cp_2.clone(), a0.clone());
{ let __nm_s = x_14;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
x_15 = v_6.f_1.clone();
x_16 = a0.f_2.clone();
t_17 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C0) };
t_18 = k_strata_kernel_query_plan_filter_access_441a7a56_u(cp_2, v_6, x_16, t_17);
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_FilterAccess::C0 => {
t_19 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_20 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_21 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_22 = (t_21).wrapping_add(1u32);
t_23 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(x_15, t_20, t_22)) };
r_34 = { let mut __t = t_19; let __v = t_23; __nm_push("strata.kernel.aggregates.needs", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C1 => {
r_34 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_29 = { let __c0 = x_15; let __c1 = v_24; (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_StateNeed { k_strata_kernel_aggregates_needs_703c5eda_l_26(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_StateNeed>) };
t_30 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_31 = 0u64;
t_32 = (v_25.len() as u64);
'l_L_33: loop {
__nm_tick("strata.kernel.aggregates.needs");
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
{ let __v = (&*(t_29.clone()))(v_25[__nm_ix(t_31)].clone()); __nm_push("strata.kernel.aggregates.needs", &mut t_30, __v); }
t_31 = (t_31).wrapping_add(1u64);
}
r_34 = t_30;
}
_ => {
__nm_trap();
}
}
}
r_38 = r_34;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_35 = __f0.clone();
t_36 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_37 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(v_35)) };
r_38 = { let mut __t = t_36; let __v = t_37; __nm_push("strata.kernel.aggregates.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_38;
} else {
r_39 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
return r_40;
}

pub fn k_strata_kernel_aggregates_needs_703c5eda_l_26(mut cp_27: Tstrata_types_ObjectTypeId, mut cp_28: Tstrata_types_FieldId, mut a0: Tstrata_types_Value) -> Tstrata_types_StateNeed {
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(cp_27, cp_28, a0)) };
}

pub fn k_strata_kernel_aggregates_needs_703c5eda_l_7(mut cp_9: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_AggregateDef) -> u8 {
let mut t_8: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_10: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
t_8 = a0.f_0.clone();
t_10 = cp_9.f_1.clone();
return k_strata_types_AggregateId_eq_ff20ac64_u(t_8, t_10);
}

pub fn k_strata_kernel_aggregates_run_aae142fb(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> { k_strata_kernel_aggregates_run_aae142fb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_0(mut cp_322: Tstrata_types_State, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> {
return { let __c0 = cp_322; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3a3c1d24 { k_strata_kernel_aggregates_run_aae142fb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1(mut cp_2: Tstrata_types_State, mut cp_19: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut t_3: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_4: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_9: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_12: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_13: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_14: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_17: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_18: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_20: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_21: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_22: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_23: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_24: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_28: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_29: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_33: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_35: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_36: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_37: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_41: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_42: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_43: u8 = 0u8;
let mut r_44: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_45: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_46: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_47: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_55: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_56: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_58: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_59: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_64: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_65: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut r_68: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_69: Arc<str> = Arc::<str>::from("");
let mut r_70: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_71: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_72: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_74: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_75: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_81: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_82: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_83: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_84: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_86: u64 = 0u64;
let mut t_87: u64 = 0u64;
let mut t_89: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_90: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_91: u8 = 0u8;
let mut t_92: u8 = 0u8;
let mut t_93: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_106: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_107: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_108: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_109: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut t_110: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_111: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_112: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_113: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_114: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_115: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_116: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_117: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_118: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_119: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_120: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_121: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_122: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_123: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_124: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_125: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_126: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_127: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_128: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_129: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_130: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_131: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_132: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_133: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut t_134: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut t_135: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_136: u64 = 0u64;
let mut t_137: u64 = 0u64;
let mut v_139: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_140: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_141: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_142: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_143: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_144: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_150: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_151: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_152: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_153: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_154: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_155: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut v_156: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_157: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_158: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut r_159: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_160: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut r_161: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut v_162: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_163: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut v_164: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_165: u32 = 0u32;
let mut t_166: Big = Big::default();
let mut t_167: u32 = 0u32;
let mut t_168: Big = Big::default();
let mut t_169: u8 = 0u8;
let mut t_170: u32 = 0u32;
let mut t_171: u32 = 0u32;
let mut r_172: Big = Big::default();
let mut x_173: Big = Big::default();
let mut t_174: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_175: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_176: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_177: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_178: u32 = 0u32;
let mut t_179: u32 = 0u32;
let mut t_180: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_181: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_182: u32 = 0u32;
let mut t_183: Big = Big::default();
let mut t_184: Big = Big::default();
let mut t_185: u8 = 0u8;
let mut t_186: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: u32 = 0u32;
let mut t_200: Big = Big::default();
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut t_203: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_204: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_205: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_206: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_207: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_208: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_209: u32 = 0u32;
let mut t_210: u32 = 0u32;
let mut t_211: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_212: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_213: u32 = 0u32;
let mut t_214: Big = Big::default();
let mut t_215: Big = Big::default();
let mut t_216: u8 = 0u8;
let mut t_217: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: u32 = 0u32;
let mut t_231: Big = Big::default();
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_235: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_236: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_237: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_238: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_239: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_240: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_241: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_242: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_243: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_244: u64 = 0u64;
let mut t_245: u64 = 0u64;
let mut v_247: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_248: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_249: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_250: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_251: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_252: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_253: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_254: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_255: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_256: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_257: u32 = 0u32;
let mut t_258: Big = Big::default();
let mut t_259: Big = Big::default();
let mut t_260: u8 = 0u8;
let mut t_261: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Big = Big::default();
let mut t_271: Arc<str> = Arc::<str>::from("");
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: u32 = 0u32;
let mut t_278: Big = Big::default();
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_287: Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>);
let mut t_288: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut r_289: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_290: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_291: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut r_292: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_293: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_294: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_295: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_296: Big = Big::default();
let mut t_297: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_298: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_299: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_300: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_301: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_302: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_303: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_304: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_305: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_306: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_307: Arc<str> = Arc::<str>::from("");
let mut t_308: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_314: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_315: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_316: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_317: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_318: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_319: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_320: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_321: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
t_3 = cp_2.f_0.clone();
t_4 = a0.f_0.clone();
t_5 = k_strata_types_TenantId_eq_dc38ce95_u(t_3, t_4);
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, Arc::<str>::from("snapshot is of another tenant"));
r_321 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_8)) };
} else {
t_9 = cp_2.f_1.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_10 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_11 = k_strata_kernel_intent_DomainError_new_996df661_u(t_10, Arc::<str>::from("no such tenant"));
r_320 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_11)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_12 = __f0.clone();
t_13 = v_12.f_0.clone();
t_14 = a0.f_0.clone();
t_15 = k_strata_types_TenantId_eq_dc38ce95_u(t_13, t_14);
if (t_15) != 0 {
t_16 = cp_2.f_2.clone();
x_17 = Tstrata_kernel_rules_Lookup { f_0: v_12.clone(), f_1: t_16 };
x_18 = v_12.f_5.clone();
x_20 = cp_19.f_0.clone();
x_21 = a0.f_1.clone();
x_22 = a0.f_3.clone();
x_23 = cp_19.f_2.clone();
t_24 = a0.f_1.clone();
x_25 = k_strata_kernel_rules_roles_of_b70b3808_u(v_12.clone(), t_24);
t_26 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_27 = x_18.f_8.clone();
t_28 = k_std_map_get_44a7418e_u(t_26, t_27, x_20.clone());
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
t_29 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
t_30 = x_20.f_0.clone();
t_31 = __nm_cat(&*(Arc::<str>::from("no query ")), &*(t_30));
t_32 = k_strata_kernel_intent_DomainError_new_996df661_u(t_29, t_31);
r_316 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_32)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_33 = __f0.clone();
t_34 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_33.clone());
t_35 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
t_36 = t_35;
t_38 = 0u64;
t_39 = (t_34.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_34[__nm_ix(t_38)].clone();
{ let __nm_s = t_36.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_41 = t_37.f_0.clone();
t_42 = cp_19.f_1.clone();
t_43 = k_strata_types_AggregateId_eq_ff20ac64_u(t_41, t_42);
if (t_43) != 0 {
r_44 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_37)) };
} else {
r_44 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}
r_46 = r_44;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_45 = __f0.clone();
r_46 = t_36;
}
_ => {
__nm_trap();
}
}
}
t_36 = r_46;
t_38 = (t_38).wrapping_add(1u64);
}
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_47 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
t_48 = x_20.f_0.clone();
t_49 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_48));
t_50 = __nm_cat(&*(t_49), &*(Arc::<str>::from(" declares no aggregate ")));
t_51 = cp_19.f_1.clone();
t_52 = t_51.f_0.clone();
t_53 = __nm_cat(&*(t_50), &*(t_52));
t_54 = k_strata_kernel_intent_DomainError_new_996df661_u(t_47, t_53);
r_315 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_54)) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_55 = __f0.clone();
t_56 = cp_19.f_2.clone();
t_57 = k_std_map_keys_28cb092c(t_56);
t_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_59 = t_58;
t_61 = 0u64;
t_62 = (t_57.len() as u64);
'l_L_63: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_61) >= (t_62)) as u8)) != 0 {
break 'l_L_63;
} else {
}
t_60 = t_57[__nm_ix(t_61)].clone();
{ let __nm_s = t_59.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_64 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_65 = v_33.f_3.clone();
t_66 = k_std_set_has_d3ea80de_u(t_64, t_65, t_60.clone());
t_67 = ((t_66) ^ (1u8));
if (t_67) != 0 {
r_68 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_60)) };
} else {
r_68 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_70 = r_68;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_69 = __f0.clone();
r_70 = t_59;
}
_ => {
__nm_trap();
}
}
}
t_59 = r_70;
t_61 = (t_61).wrapping_add(1u64);
}
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_71 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_72 = x_18.f_1.clone();
t_73 = v_33.f_1.clone();
t_74 = k_std_map_get_72d7be2b_u(t_71, t_72, t_73);
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_75 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_76 = v_33.f_1.clone();
t_77 = t_76.f_0.clone();
t_78 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_77));
t_79 = k_strata_kernel_intent_DomainError_new_996df661_u(t_75, t_78);
r_306 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_79)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_80 = __f0.clone();
t_81 = cp_19.f_3.clone();
t_82 = k_std_map_keys_4df52101(t_81);
t_83 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_84 = t_83;
t_86 = 0u64;
t_87 = (t_82.len() as u64);
'l_L_88: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = t_82[__nm_ix(t_86)].clone();
{ let __nm_s = t_84.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_89 = k_strata_types_FieldId_eq_929a38f5(t_85.clone());
t_90 = k_strata_kernel_aggregates_declared_of_bb9a615b(v_33.clone());
t_91 = k_std_array_any_5fb98682_u(t_89, t_90);
t_92 = ((t_91) ^ (1u8));
if (t_92) != 0 {
t_93 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_94 = x_20.f_0.clone();
t_95 = __nm_cat(&*(Arc::<str>::from("aggregate-filter:")), &*(t_94));
t_96 = __nm_cat(&*(t_95), &*(Arc::<str>::from(".")));
t_97 = t_85.f_0.clone();
t_98 = __nm_cat(&*(t_96), &*(t_97));
t_99 = x_20.f_0.clone();
t_100 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_99));
t_101 = __nm_cat(&*(t_100), &*(Arc::<str>::from(" does not declare ")));
t_102 = t_85.f_0.clone();
t_103 = __nm_cat(&*(t_101), &*(t_102));
t_104 = __nm_cat(&*(t_103), &*(Arc::<str>::from(" as a field to filter on")));
t_105 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_93, t_98, t_104);
r_106 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_105)) };
} else {
r_106 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_108 = r_106;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_107 = __f0.clone();
r_108 = t_84;
}
_ => {
__nm_trap();
}
}
}
t_84 = r_108;
t_86 = (t_86).wrapping_add(1u64);
}
{ let __nm_s = t_84;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_109 = k_strata_kernel_summary_answer_94a35133_u(cp_2, cp_19.clone(), a0);
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstd_Option_a43afa2c::C0 => {
t_110 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_111 = cp_19.f_3.clone();
t_112 = k_std_map_keys_4df52101(t_111);
t_113 = v_55.f_2.clone();
{ let __nm_s = t_113;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_116 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_114 = __f0.clone();
t_115 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_116 = { let mut __t = t_115; let __v = v_114; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_117 = k_std_array_concat_02eb6597_u(t_112, r_116);
t_118 = v_55.f_3.clone();
{ let __nm_s = t_118;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_121 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_119 = __f0.clone();
t_120 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_121 = { let mut __t = t_120; let __v = v_119; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_122 = k_std_array_concat_02eb6597_u(t_117, r_121);
t_123 = v_55.f_4.clone();
{ let __nm_s = t_123;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_126 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_124 = __f0.clone();
t_125 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_126 = { let mut __t = t_125; let __v = v_124; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_127 = k_std_array_concat_02eb6597_u(t_122, r_126);
t_128 = k_std_set_of_array_9490bc44_u(t_110, t_127);
t_129 = k_std_set_elements_78e553b6(t_128);
t_130 = k_std_map_empty_7d07b3a5();
t_131 = Arc::new(Vec::<Tstd_Tuple2_a2ca5eaf>::new());
t_132 = Tstd_Tuple2_a62a8eea { f_0: t_130, f_1: t_131 };
t_133 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_132)) };
t_134 = t_133;
t_136 = 0u64;
t_137 = (t_129.len() as u64);
'l_L_138: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_136) >= (t_137)) as u8)) != 0 {
break 'l_L_138;
} else {
}
t_135 = t_129[__nm_ix(t_136)].clone();
{ let __nm_s = t_134.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
v_139 = __f0.clone();
t_140 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_141 = v_80.f_2.clone();
t_142 = k_std_map_get_57f6cd71_u(t_140, t_141, t_135.clone());
{ let __nm_s = t_142;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_143 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C5) };
t_144 = v_80.f_0.clone();
t_145 = t_144.f_0.clone();
t_146 = __nm_cat(&*(t_145), &*(Arc::<str>::from(" has no field ")));
t_147 = t_135.f_0.clone();
t_148 = __nm_cat(&*(t_146), &*(t_147));
t_149 = k_strata_kernel_intent_DomainError_new_996df661_u(t_143, t_148);
r_161 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C1(t_149)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_150 = __f0.clone();
x_151 = v_150.f_2.clone();
x_152 = v_150.f_6.clone();
t_153 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_154 = v_139.f_0.clone();
t_155 = k_std_map_insert_2ccd6ed1_u(t_153, t_154, t_135.clone(), x_151);
{ let __nm_s = x_152;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_159 = v_139.f_1.clone();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_156 = __f0.clone();
t_157 = v_139.f_1.clone();
t_158 = Tstd_Tuple2_a2ca5eaf { f_0: t_135, f_1: v_156 };
r_159 = { let mut __t = t_157; let __v = t_158; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_160 = Tstd_Tuple2_a62a8eea { f_0: t_155, f_1: r_159 };
r_161 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_160)) };
}
_ => {
__nm_trap();
}
}
}
r_163 = r_161;
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
v_162 = __f0.clone();
r_163 = t_134;
}
_ => {
__nm_trap();
}
}
}
t_134 = r_163;
t_136 = (t_136).wrapping_add(1u64);
}
{ let __nm_s = t_134;
match &*__nm_s.v {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
v_164 = __f0.clone();
t_165 = v_55.f_7.clone();
t_166 = __nm_bofu(((t_165) as u128));
t_167 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_168 = __nm_bofu(((t_167) as u128));
t_169 = __nm_blt(t_166, t_168);
if (t_169) != 0 {
t_170 = v_55.f_7.clone();
r_172 = __nm_bofu(((t_170) as u128));
} else {
t_171 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
r_172 = __nm_bofu(((t_171) as u128));
}
x_173 = r_172;
t_174 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_21.clone())) };
t_175 = k_strata_kernel_query_plan_filter_access_441a7a56_u(x_18.clone(), v_33.clone(), x_23.clone(), t_174);
{ let __nm_s = t_175;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_FilterAccess::C0 => {
t_176 = v_33.f_1.clone();
t_177 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_178 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_179 = (t_178).wrapping_add(1u32);
t_180 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_17.clone(), t_176, t_177, t_179);
{ let __nm_s = t_180;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_181 = __f0.clone();
t_182 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_183 = __nm_bofu(((t_182) as u128));
t_184 = __nm_bofu((((v_181.len() as u64)) as u128));
t_185 = __nm_blt(t_183, t_184);
if (t_185) != 0 {
t_186 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_187 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_188 = v_55.f_0.clone();
t_189 = t_188.f_0.clone();
t_190 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_189));
t_191 = __nm_cat(&*(t_190), &*(Arc::<str>::from(" of query ")));
t_192 = x_20.f_0.clone();
t_193 = __nm_cat(&*(t_191), &*(t_192));
t_194 = __nm_cat(&*(t_193), &*(Arc::<str>::from(" reads ")));
t_195 = v_33.f_1.clone();
t_196 = t_195.f_0.clone();
t_197 = __nm_cat(&*(t_194), &*(t_196));
t_198 = __nm_cat(&*(t_197), &*(Arc::<str>::from(", which holds more records than the scan window of ")));
t_199 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_200 = __nm_bofu(((t_199) as u128));
t_201 = __nm_bdec(t_200);
t_202 = __nm_cat(&*(t_198), &*(t_201));
t_203 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_186, t_187, t_202);
r_204 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_203)) };
} else {
r_204 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_181)) };
}
r_206 = r_204;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_205 = __f0.clone();
r_206 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_205)) };
}
_ => {
__nm_trap();
}
}
}
r_292 = r_206;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C1 => {
t_207 = v_33.f_1.clone();
t_208 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_209 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_210 = (t_209).wrapping_add(1u32);
t_211 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_17.clone(), t_207, t_208, t_210);
{ let __nm_s = t_211;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_212 = __f0.clone();
t_213 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_214 = __nm_bofu(((t_213) as u128));
t_215 = __nm_bofu((((v_212.len() as u64)) as u128));
t_216 = __nm_blt(t_214, t_215);
if (t_216) != 0 {
t_217 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_218 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_219 = v_55.f_0.clone();
t_220 = t_219.f_0.clone();
t_221 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_220));
t_222 = __nm_cat(&*(t_221), &*(Arc::<str>::from(" of query ")));
t_223 = x_20.f_0.clone();
t_224 = __nm_cat(&*(t_222), &*(t_223));
t_225 = __nm_cat(&*(t_224), &*(Arc::<str>::from(" reads ")));
t_226 = v_33.f_1.clone();
t_227 = t_226.f_0.clone();
t_228 = __nm_cat(&*(t_225), &*(t_227));
t_229 = __nm_cat(&*(t_228), &*(Arc::<str>::from(", which holds more records than the scan window of ")));
t_230 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_231 = __nm_bofu(((t_230) as u128));
t_232 = __nm_bdec(t_231);
t_233 = __nm_cat(&*(t_229), &*(t_232));
t_234 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_217, t_218, t_233);
r_235 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_234)) };
} else {
r_235 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_212)) };
}
r_237 = r_235;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_236 = __f0.clone();
r_237 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_236)) };
}
_ => {
__nm_trap();
}
}
}
r_292 = r_237;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
v_238 = __f0.clone();
v_239 = __f1.clone();
t_240 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_241 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_240)) };
t_242 = t_241;
t_244 = 0u64;
t_245 = (v_239.len() as u64);
'l_L_246: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_244) >= (t_245)) as u8)) != 0 {
break 'l_L_246;
} else {
}
t_243 = v_239[__nm_ix(t_244)].clone();
{ let __nm_s = t_242.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_247 = __f0.clone();
t_248 = v_33.f_1.clone();
t_249 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(x_17.clone(), t_248, v_238.clone(), t_243);
{ let __nm_s = t_249;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_250 = __f0.clone();
t_251 = k_std_array_concat_4edfa6b5_u(v_247, v_250);
r_253 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_251)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_252 = __f0.clone();
r_253 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_252)) };
}
_ => {
__nm_trap();
}
}
}
r_255 = r_253;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_254 = __f0.clone();
r_255 = t_242;
}
_ => {
__nm_trap();
}
}
}
t_242 = r_255;
t_244 = (t_244).wrapping_add(1u64);
}
{ let __nm_s = t_242;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_256 = __f0.clone();
t_257 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_258 = __nm_bofu(((t_257) as u128));
t_259 = __nm_bofu((((v_256.len() as u64)) as u128));
t_260 = __nm_blt(t_258, t_259);
if (t_260) != 0 {
t_261 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_262 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_263 = v_55.f_0.clone();
t_264 = t_263.f_0.clone();
t_265 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_264));
t_266 = __nm_cat(&*(t_265), &*(Arc::<str>::from(" of query ")));
t_267 = x_20.f_0.clone();
t_268 = __nm_cat(&*(t_266), &*(t_267));
t_269 = __nm_cat(&*(t_268), &*(Arc::<str>::from(" matches ")));
t_270 = __nm_bofu((((v_256.len() as u64)) as u128));
t_271 = __nm_bdec(t_270);
t_272 = __nm_cat(&*(t_269), &*(t_271));
t_273 = __nm_cat(&*(t_272), &*(Arc::<str>::from(" records through the index of ")));
t_274 = v_238.f_0.clone();
t_275 = __nm_cat(&*(t_273), &*(t_274));
t_276 = __nm_cat(&*(t_275), &*(Arc::<str>::from(", more than the scan window of ")));
t_277 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_278 = __nm_bofu(((t_277) as u128));
t_279 = __nm_bdec(t_278);
t_280 = __nm_cat(&*(t_276), &*(t_279));
t_281 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_261, t_262, t_280);
r_289 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_281)) };
} else {
t_287 = { (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { k_strata_kernel_aggregates_run_aae142fb_l_282(_a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>) };
t_288 = k_std_array_sort_35bf9234_u(t_287, v_256);
r_289 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_288)) };
}
r_291 = r_289;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_290 = __f0.clone();
r_291 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_290)) };
}
_ => {
__nm_trap();
}
}
}
r_292 = r_291;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_292;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_293 = __f0.clone();
t_294 = v_164.f_1.clone();
t_295 = v_164.f_0.clone();
t_296 = Big::S(0i64);
t_297 = Arc::new(Vec::<Tstrata_types_Record>::new());
r_299 = k_strata_kernel_aggregates_run_loop0_16b6b066_u(v_293, x_173, t_294, t_295, v_55, v_33, x_25, x_23, x_22, x_21, x_20, x_18, x_17, v_12, cp_19, t_296, t_297);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_298 = __f0.clone();
r_299 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_298)) };
}
_ => {
__nm_trap();
}
}
}
r_301 = r_299;
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
v_300 = __f0.clone();
r_301 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_300)) };
}
_ => {
__nm_trap();
}
}
}
r_303 = r_301;
}
__nm_Tstd_Option_a43afa2c::C1(__f0) => {
v_302 = __f0.clone();
r_303 = v_302;
}
_ => {
__nm_trap();
}
}
}
r_305 = r_303;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_304 = __f0.clone();
r_305 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_304)) };
}
_ => {
__nm_trap();
}
}
}
r_306 = r_305;
}
_ => {
__nm_trap();
}
}
}
r_314 = r_306;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_307 = __f0.clone();
t_308 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_309 = x_20.f_0.clone();
t_310 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_309));
t_311 = __nm_cat(&*(t_310), &*(Arc::<str>::from(" has no parameter ")));
t_312 = __nm_cat(&*(t_311), &*(v_307));
t_313 = k_strata_kernel_intent_DomainError_new_996df661_u(t_308, t_312);
r_314 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_313)) };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_314;
}
_ => {
__nm_trap();
}
}
}
r_316 = r_315;
}
_ => {
__nm_trap();
}
}
}
r_319 = r_316;
} else {
t_317 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_318 = k_strata_kernel_intent_DomainError_new_996df661_u(t_317, Arc::<str>::from("no such tenant"));
r_319 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_318)) };
}
r_320 = r_319;
}
_ => {
__nm_trap();
}
}
}
r_321 = r_320;
}
return r_321;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_282(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Ordering { k_strata_kernel_aggregates_run_aae142fb_l_283(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_283(mut cp_284: Tstrata_types_Record, mut a0: Tstrata_types_Record) -> Tstd_Ordering {
let mut t_285: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_286: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
t_285 = cp_284.f_0.clone();
t_286 = a0.f_0.clone();
return k_strata_types_RecordId_cmp_56318dd7_u(t_285, t_286);
}

pub fn k_strata_kernel_aggregates_section_aggrega_402e7555(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Option_414b82b7>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Option_414b82b7> { k_strata_kernel_aggregates_section_aggrega_402e7555_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Option_414b82b7>>) };
}

pub fn k_strata_kernel_aggregates_section_aggrega_402e7555_l_0(mut cp_21: Tstrata_types_TenantSchema, mut a0: Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Option_414b82b7> {
return { let __c0 = cp_21; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Tstd_Option_414b82b7 { k_strata_kernel_aggregates_section_aggrega_402e7555_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Option_414b82b7>) };
}

pub fn k_strata_kernel_aggregates_section_aggrega_402e7555_l_1(mut cp_3: Tstrata_types_TenantSchema, mut cp_5: Tstrata_types_QueryId, mut a0: Tstrata_types_AggregateId) -> Tstd_Option_414b82b7 {
let mut t_2: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut x_6: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_7: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_9: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_10: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_11: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_16: u8 = 0u8;
let mut r_17: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_18: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_19: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut r_20: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
t_2 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_4 = cp_3.f_8.clone();
x_6 = k_std_map_get_44a7418e_u(t_2, t_4, cp_5);
{ let __nm_s = x_6;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_20 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_7);
t_9 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.aggregates.section_aggregate");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_15 = t_11.f_0.clone();
t_16 = k_strata_types_AggregateId_eq_ff20ac64_u(t_15, a0.clone());
if (t_16) != 0 {
r_17 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_11)) };
} else {
r_17 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}
r_19 = r_17;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_18 = __f0.clone();
r_19 = t_10;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_19;
t_12 = (t_12).wrapping_add(1u64);
}
r_20 = t_10;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

pub fn k_strata_kernel_approvals_decide_893f247b(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>> { k_strata_kernel_approvals_decide_893f247b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>>>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_0(mut cp_56: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>> {
return { let __c0 = a0; let __c1 = cp_56; (Arc::new(move |_a0: Tstd_Set_a4e5261e| -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>> { k_strata_kernel_approvals_decide_893f247b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_1(mut cp_54: Tstrata_types_Principal, mut cp_55: Tstrata_types_TenantState, mut a0: Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>> {
return { let __c0 = cp_54; let __c1 = cp_55; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_1e1b3699| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>> { k_strata_kernel_approvals_decide_893f247b_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_2(mut cp_51: Tstrata_types_Principal, mut cp_52: Tstrata_types_TenantState, mut cp_53: Tstd_Set_a4e5261e, mut a0: Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>> {
return { let __c0 = cp_51; let __c1 = cp_52; let __c2 = cp_53; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af> { k_strata_kernel_approvals_decide_893f247b_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_3(mut cp_47: Tstrata_types_Principal, mut cp_48: Tstrata_types_TenantState, mut cp_49: Tstd_Set_a4e5261e, mut cp_50: Tstd_Option_1e1b3699, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af> {
return { let __c0 = cp_47; let __c1 = cp_48; let __c2 = cp_49; let __c3 = cp_50; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_22bac7af { k_strata_kernel_approvals_decide_893f247b_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_4(mut cp_5: Tstrata_types_Principal, mut cp_10: Tstrata_types_TenantState, mut cp_16: Tstd_Set_a4e5261e, mut cp_30: Tstd_Option_1e1b3699, mut cp_34: Tstrata_types_Timestamp, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af {
let mut t_6: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut t_7: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_17: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut x_20: u8 = 0u8;
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_23: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut v_31: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_32: u8 = 0u8;
let mut t_33: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut t_35: i64 = 0i64;
let mut t_36: i64 = 0i64;
let mut t_37: u8 = 0u8;
let mut t_38: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut r_39: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_40: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_41: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_42: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut v_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut r_45: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_46: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
{ let __nm_s = cp_5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_6 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C0) };
r_46 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_6)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_7 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C0) };
r_46 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_7)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_8 = __f0.clone();
t_9 = k_strata_kernel_automation_automation_name_41922c09(v_8.clone());
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
x_11 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_10.clone(), cp_5.clone());
t_12 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_13 = k_strata_kernel_types_owner_role_01c29659(0u8);
x_14 = k_std_set_has_4580e789_u(t_12, x_11.clone(), t_13);
t_15 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_17 = k_std_set_inter_a80d9909_u(t_15, x_11, cp_16.clone());
t_18 = k_std_set_size_906a4d9b(t_17);
t_19 = Big::S(0i64);
x_20 = __nm_beq(t_18, t_19);
t_21 = k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363(0u8);
t_22 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_21)) };
t_23 = k_std_set_singleton_448112f6(t_22);
t_24 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_10, cp_5, t_23);
t_25 = ((t_24) ^ (1u8));
if (t_25) != 0 {
t_26 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C1) };
r_42 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_26)) };
} else {
t_27 = ((x_14) ^ (1u8));
t_28 = ((t_27) & (x_20));
if (t_28) != 0 {
t_29 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C2(cp_16)) };
r_41 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_29)) };
} else {
{ let __nm_s = cp_30;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_32 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_31 = __f0.clone();
r_32 = k_strata_types_PrincipalId_eq_f32e258b_u(v_31, v_8.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_32) != 0 {
t_33 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C3) };
r_40 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_33)) };
} else {
t_35 = a0.f_0.clone();
t_36 = cp_34.f_0.clone();
t_37 = (((t_35) > (t_36)) as u8);
if (t_37) != 0 {
t_38 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C4) };
r_39 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_38)) };
} else {
r_39 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C0(v_8)) };
}
r_40 = r_39;
}
r_41 = r_40;
}
r_42 = r_41;
}
r_45 = r_42;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_43 = __f0.clone();
t_44 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C0) };
r_45 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_44)) };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
return r_46;
}

pub fn k_strata_kernel_approvals_policy_roles_48489d3e(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Option_c3522f9c> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Tstd_Option_c3522f9c { k_strata_kernel_approvals_policy_roles_48489d3e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Option_c3522f9c>) };
}

pub fn k_strata_kernel_approvals_policy_roles_48489d3e_l_0(mut cp_2: Tstrata_types_TenantSchema, mut a0: Tstrata_types_PolicyId) -> Tstd_Option_c3522f9c {
let mut t_1: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut x_4: Tstd_Option_827ff9e5 = Tstd_Option_827ff9e5::__nm_zero();
let mut v_5: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_8: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_3 = cp_2.f_6.clone();
x_4 = k_std_map_get_6d22c7d4_u(t_1, t_3, a0);
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstd_Option_827ff9e5::C0 => {
r_8 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C0) };
}
__nm_Tstd_Option_827ff9e5::C1(__f0) => {
v_5 = __f0.clone();
t_6 = v_5.f_1.clone();
t_7 = k_std_set_singleton_da42c43d(t_6);
r_8 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C1(t_7)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_dependencies_DependencyGra_3bfc424f(mut a0: Tstrata_kernel_dependencies_DependencyGraph) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Tstd_Set_af8caed9 { k_strata_kernel_dependencies_DependencyGra_3bfc424f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9>) };
}

pub fn k_strata_kernel_dependencies_DependencyGra_3bfc424f_l_0(mut cp_1: Tstrata_kernel_dependencies_DependencyGraph, mut a0: Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9 {
let mut t_2: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_4: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_5: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_6: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_15: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_18: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut r_19: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = k_std_map_entries_1e9d8282(t_2);
t_4 = k_std_set_empty_d71be67b();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.readers_of");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = t_6.f_1.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_12 = k_std_Tuple2_cmp_04ec56b6(t_11);
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = (&*(t_12))(t_13);
t_15 = t_10.f_1.clone();
t_16 = k_std_set_has_fc4c0a4e_u(t_14, t_15, a0.clone());
if (t_16) != 0 {
t_17 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_18 = t_6.f_0.clone();
r_19 = k_std_set_insert_a9d5ad60_u(t_17, t_5, t_18);
} else {
r_19 = t_5;
}
t_5 = r_19;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>> { k_strata_kernel_erasure_erase_archived_3fddb9a2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>>>) };
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2_l_0(mut cp_13: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209> { k_strata_kernel_erasure_erase_archived_3fddb9a2_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>>) };
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2_l_1(mut cp_11: Tstrata_types_ObjectTypeDef, mut cp_12: Tstrata_types_Record, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Option_f8e46209 { k_strata_kernel_erasure_erase_archived_3fddb9a2_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_f8e46209>) };
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2_l_2(mut cp_3: Tstrata_types_ObjectTypeDef, mut cp_4: Tstrata_types_Record, mut cp_5: Tstrata_types_PrincipalId, mut a0: Tstrata_types_Timestamp) -> Tstd_Option_f8e46209 {
let mut t_6: Tstd_Tuple2_0b3ecc69 = Tstd_Tuple2_0b3ecc69::__nm_zero();
let mut t_7: Tstd_Option_1f42cbea = Tstd_Option_1f42cbea::__nm_zero();
let mut v_8: Tstrata_kernel_erasure_Erased = Tstrata_kernel_erasure_Erased::__nm_zero();
let mut t_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_10: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_6 = k_strata_kernel_erasure_erase_record_8cf12002_u(cp_3, cp_4, cp_5, a0);
t_7 = t_6.f_0.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_1f42cbea::C0 => {
r_10 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
__nm_Tstd_Option_1f42cbea::C1(__f0) => {
v_8 = __f0.clone();
t_9 = v_8.f_0.clone();
r_10 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_kernel_erasure_needs_89af55e5(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_erasure_needs_89af55e5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_erasure_needs_89af55e5_l_0(mut cp_43: Tstrata_types_TenantSchema, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_4: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_5: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_14: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_18: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_22: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_23: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_24: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut v_26: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_33: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_34: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_37: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_39: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_40: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_41: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_42: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_45: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_47: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_48: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_49: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
let mut t_53: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_54: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_55: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut t_60: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_61: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_65: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_66: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_67: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_68: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_69: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_70: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_71: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_72: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_73: u64 = 0u64;
let mut t_74: u64 = 0u64;
let mut t_76: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_77: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_78: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut t_83: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_84: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_88: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_89: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_92: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_94: u8 = 0u8;
let mut r_95: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_96: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_97: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_98: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_99: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_100: u64 = 0u64;
let mut t_101: u64 = 0u64;
let mut t_103: u8 = 0u8;
let mut t_104: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_106: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_108: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_109: u8 = 0u8;
let mut t_110: u8 = 0u8;
let mut t_111: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_112: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_113: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_114: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_115: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_116: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_117: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_118: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_119: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_120: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_121: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_122: u64 = 0u64;
let mut v_123: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_124: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_125: Arc<str> = Arc::<str>::from("");
let mut v_126: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_127: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_128: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_129: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_130: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_131: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_132: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_133: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_134: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_135: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_136: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_137: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_138: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_139: u64 = 0u64;
let mut v_140: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_141: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_142: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_144: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
v_11 = __f3.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
v_26 = __f2.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_27 = __f0.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_28 = __f0.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
v_33 = __f2.clone();
v_34 = __f3.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
v_37 = __f2.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
v_41 = __f3.clone();
v_42 = __f4.clone();
t_44 = k_strata_kernel_erasure_declared_c3d6dc98(cp_43.clone());
t_45 = k_strata_kernel_erasure_scan_from_40f6aad5_u(t_44, v_39.clone());
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
t_46 = k_strata_kernel_erasure_declared_c3d6dc98(cp_43);
t_47 = k_std_set_empty_e303dcfe();
t_48 = t_47;
t_50 = 0u64;
t_51 = (t_46.len() as u64);
'l_L_52: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_50) >= (t_51)) as u8)) != 0 {
break 'l_L_52;
} else {
}
t_49 = t_46[__nm_ix(t_50)].clone();
t_53 = t_49.f_1.clone();
t_54 = k_std_set_elements_78e553b6(t_53);
t_55 = t_48;
t_57 = 0u64;
t_58 = (t_54.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = t_54[__nm_ix(t_57)].clone();
t_60 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_61 = t_49.f_0.clone();
t_62 = t_61.f_0.clone();
t_63 = v_38.f_0.clone();
t_64 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_63)) };
t_65 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_62, t_56, t_64)) };
t_55 = k_std_set_insert_cc1161f9_u(t_60, t_55, t_65);
t_57 = (t_57).wrapping_add(1u64);
}
t_48 = t_55;
t_50 = (t_50).wrapping_add(1u64);
}
r_117 = t_48;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_66 = __f0.clone();
t_67 = k_strata_kernel_erasure_declared_c3d6dc98(cp_43.clone());
t_68 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_69 = k_strata_kernel_erasure_declared_c3d6dc98(cp_43);
t_70 = k_std_set_empty_e303dcfe();
t_71 = t_70;
t_73 = 0u64;
t_74 = (t_69.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
t_72 = t_69[__nm_ix(t_73)].clone();
t_76 = t_72.f_1.clone();
t_77 = k_std_set_elements_78e553b6(t_76);
t_78 = t_71;
t_80 = 0u64;
t_81 = (t_77.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = t_77[__nm_ix(t_80)].clone();
t_83 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_84 = t_72.f_0.clone();
t_85 = t_84.f_0.clone();
t_86 = v_38.f_0.clone();
t_87 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_86)) };
t_88 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_85, t_79, t_87)) };
t_78 = k_std_set_insert_cc1161f9_u(t_83, t_78, t_88);
t_80 = (t_80).wrapping_add(1u64);
}
t_71 = t_78;
t_73 = (t_73).wrapping_add(1u64);
}
t_89 = v_66.f_0.clone();
t_90 = t_89.f_0.clone();
{ let __nm_s = v_39;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_94 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_91 = __f0.clone();
t_92 = v_66.f_0.clone();
t_93 = t_92.f_0.clone();
r_94 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_91, t_93);
}
_ => {
__nm_trap();
}
}
}
if (r_94) != 0 {
r_95 = v_40;
} else {
r_95 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
t_96 = k_strata_kernel_erasure_page_need_035fb04c_u(t_90, r_95);
t_97 = k_std_set_insert_cc1161f9_u(t_68, t_71, t_96);
t_98 = t_97;
t_100 = 0u64;
t_101 = (t_67.len() as u64);
'l_L_102: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_100) >= (t_101)) as u8)) != 0 {
break 'l_L_102;
} else {
}
t_99 = t_67[__nm_ix(t_100)].clone();
t_103 = t_99.f_3.clone();
t_104 = t_99.f_0.clone();
t_105 = t_104.f_0.clone();
t_106 = v_66.f_0.clone();
t_107 = t_106.f_0.clone();
t_108 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_105, t_107);
{ let __nm_s = t_108;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_109 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_109 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_110 = ((t_103) & (r_109));
if (t_110) != 0 {
t_111 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_112 = t_99.f_0.clone();
t_113 = t_112.f_0.clone();
t_114 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_115 = k_strata_kernel_erasure_page_need_035fb04c_u(t_113, t_114);
r_116 = k_std_set_insert_cc1161f9_u(t_111, t_98, t_115);
} else {
r_116 = t_98;
}
t_98 = r_116;
t_100 = (t_100).wrapping_add(1u64);
}
r_117 = t_98;
}
_ => {
__nm_trap();
}
}
}
r_144 = k_std_set_elements_51b64cf8(r_117);
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_118 = __f0.clone();
v_119 = __f1.clone();
v_120 = __f2.clone();
v_121 = __f3.clone();
v_122 = __f4.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_123 = __f0.clone();
v_124 = __f1.clone();
v_125 = __f2.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_126 = __f0.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_127 = __f0.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_132 = __f0.clone();
v_133 = __f1.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
v_136 = __f2.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_137 = __f0.clone();
v_138 = __f1.clone();
v_139 = __f2.clone();
v_140 = __f3.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
v_143 = __f2.clone();
r_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
_ => {
__nm_trap();
}
}
}
return r_144;
}

pub fn k_strata_kernel_evolution_PinBook_pin_at_64ed42ef(mut a0: Tstrata_kernel_evolution_PinBook) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook> { k_strata_kernel_evolution_PinBook_pin_at_64ed42ef_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook>>) };
}

pub fn k_strata_kernel_evolution_PinBook_pin_at_64ed42ef_l_0(mut cp_7: Tstrata_kernel_evolution_PinBook, mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook> {
return { let __c0 = cp_7; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_59c400e5| -> Tstrata_kernel_evolution_PinBook { k_strata_kernel_evolution_PinBook_pin_at_64ed42ef_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook>) };
}

pub fn k_strata_kernel_evolution_PinBook_pin_at_64ed42ef_l_1(mut cp_2: Tstrata_kernel_evolution_PinBook, mut cp_5: Tstrata_kernel_dependencies_DependentId, mut a0: Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook {
let mut t_3: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_6: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
t_3 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_4 = cp_2.f_1.clone();
t_6 = k_std_map_insert_e3fee5f9_u(t_3, t_4, cp_5, a0);
return Tstrata_kernel_evolution_PinBook { f_1: t_6, ..cp_2 };
}

pub fn k_strata_kernel_evolution_PinBook_pin_f7786a8c(mut a0: Tstrata_kernel_evolution_PinBook) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook> { k_strata_kernel_evolution_PinBook_pin_f7786a8c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook>>) };
}

pub fn k_strata_kernel_evolution_PinBook_pin_f7786a8c_l_0(mut cp_30: Tstrata_kernel_evolution_PinBook, mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook> {
return { let __c0 = cp_30; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Tstrata_kernel_evolution_PinBook { k_strata_kernel_evolution_PinBook_pin_f7786a8c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook>) };
}

pub fn k_strata_kernel_evolution_PinBook_pin_f7786a8c_l_1(mut cp_2: Tstrata_kernel_evolution_PinBook, mut cp_6: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook {
let mut x_3: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_7: Tstd_Option_4c40ffcd = Tstd_Option_4c40ffcd::__nm_zero();
let mut v_8: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_13: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_14: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_18: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8c5ecf16> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Tstd_Tuple2_8c5ecf16 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8c5ecf16>);
let mut t_19: Arc<Vec<Tstd_Tuple2_8c5ecf16>> = Arc::new(Vec::new());
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut r_23: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut x_24: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_25: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_28: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_29: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
x_3 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a0);
t_4 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_5 = x_3.f_0.clone();
t_7 = k_std_map_get_38f59e90_u(t_4, t_5, cp_6.clone());
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_4c40ffcd::C0 => {
r_23 = k_std_map_empty_8547e1e9();
}
__nm_Tstd_Option_4c40ffcd::C1(__f0) => {
v_8 = __f0.clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_10 = k_std_Tuple2_cmp_04ec56b6(t_9);
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_12 = (&*(t_10))(t_11);
t_13 = v_8.f_1.clone();
t_14 = k_std_set_elements_e635f88a(t_13);
t_18 = { let __c0 = cp_2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Tstd_Tuple2_8c5ecf16 { k_strata_kernel_evolution_PinBook_pin_f7786a8c_l_15(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8c5ecf16>) };
t_19 = Arc::new(Vec::<Tstd_Tuple2_8c5ecf16>::new());
t_20 = 0u64;
t_21 = (t_14.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.evolution.PinBook.pin");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
{ let __v = (&*(t_18.clone()))(t_14[__nm_ix(t_20)].clone()); __nm_push("strata.kernel.evolution.PinBook.pin", &mut t_19, __v); }
t_20 = (t_20).wrapping_add(1u64);
}
r_23 = k_std_map_of_entries_65a26e5d_u(t_12, t_19);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_25 = cp_2.f_0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_27 = cp_2.f_1.clone();
t_28 = k_std_map_insert_e3fee5f9_u(t_26, t_27, cp_6, x_24);
t_29 = cp_2.f_2.clone();
return Tstrata_kernel_evolution_PinBook { f_0: t_25, f_1: t_28, f_2: t_29 };
}

pub fn k_strata_kernel_evolution_PinBook_pin_f7786a8c_l_15(mut cp_16: Tstrata_kernel_evolution_PinBook, mut a0: Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8c5ecf16 {
let mut t_17: u64 = 0u64;
t_17 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(cp_16, a0.clone());
return Tstd_Tuple2_8c5ecf16 { f_0: a0, f_1: t_17 };
}

pub fn k_strata_kernel_evolution_Touch_overlaps_546de260(mut a0: Tstrata_kernel_evolution_Touch) -> Arc<dyn Fn(Tstrata_kernel_evolution_Touch) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_evolution_Touch| -> u8 { k_strata_kernel_evolution_Touch_overlaps_546de260_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_evolution_Touch) -> u8>) };
}

pub fn k_strata_kernel_evolution_Touch_overlaps_546de260_l_0(mut cp_1: Tstrata_kernel_evolution_Touch, mut a0: Tstrata_kernel_evolution_Touch) -> u8 {
let mut t_2: Big = Big::default();
let mut t_3: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_4: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_5: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_7: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_8: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_9: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_16: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_17: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_18: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_19: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_24: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_25: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_27: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_28: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_29: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut t_32: Big = Big::default();
let mut t_33: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_34: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_35: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_36: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_41: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_42: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_43: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_50: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_51: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_52: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_53: u8 = 0u8;
let mut t_58: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_59: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_60: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_61: u8 = 0u8;
let mut r_62: u8 = 0u8;
let mut r_63: u8 = 0u8;
let mut r_64: u8 = 0u8;
let mut r_65: u8 = 0u8;
let mut r_66: u8 = 0u8;
let mut r_67: u8 = 0u8;
let mut r_68: u8 = 0u8;
t_2 = Big::S(0i64);
t_3 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_4 = k_std_Tuple2_cmp_04ec56b6(t_3);
t_5 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_6 = (&*(t_4))(t_5);
t_7 = cp_1.f_0.clone();
t_8 = a0.f_0.clone();
t_9 = k_std_set_inter_84826825_u(t_6, t_7, t_8);
t_10 = k_std_set_size_5167944a(t_9);
t_11 = __nm_blt(t_2, t_10);
if (t_11) != 0 {
r_68 = 1u8;
} else {
t_12 = Big::S(0i64);
t_13 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_14 = k_std_Tuple2_cmp_04ec56b6(t_13);
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_16 = (&*(t_14))(t_15);
t_17 = cp_1.f_0.clone();
t_18 = a0.f_3.clone();
t_19 = k_std_set_inter_84826825_u(t_16, t_17, t_18);
t_20 = k_std_set_size_5167944a(t_19);
t_21 = __nm_blt(t_12, t_20);
if (t_21) != 0 {
r_67 = 1u8;
} else {
t_22 = Big::S(0i64);
t_23 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_24 = k_std_Tuple2_cmp_04ec56b6(t_23);
t_25 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_26 = (&*(t_24))(t_25);
t_27 = cp_1.f_3.clone();
t_28 = a0.f_0.clone();
t_29 = k_std_set_inter_84826825_u(t_26, t_27, t_28);
t_30 = k_std_set_size_5167944a(t_29);
t_31 = __nm_blt(t_22, t_30);
if (t_31) != 0 {
r_66 = 1u8;
} else {
t_32 = Big::S(0i64);
t_33 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_34 = cp_1.f_1.clone();
t_35 = a0.f_1.clone();
t_36 = k_std_set_inter_dbadedf4_u(t_33, t_34, t_35);
t_37 = k_std_set_size_6b6855a1(t_36);
t_38 = __nm_blt(t_32, t_37);
if (t_38) != 0 {
r_65 = 1u8;
} else {
t_39 = Big::S(0i64);
t_40 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_41 = cp_1.f_2.clone();
t_42 = a0.f_2.clone();
t_43 = k_std_set_inter_0cc153b5_u(t_40, t_41, t_42);
t_44 = k_std_set_size_103f45ab(t_43);
t_45 = __nm_blt(t_39, t_44);
if (t_45) != 0 {
r_64 = 1u8;
} else {
t_50 = { let __c0 = cp_1.f_1.clone(); (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_Touch_overlaps_546de260_l_46(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_51 = a0.f_0.clone();
t_52 = k_std_set_elements_e635f88a(t_51);
t_53 = k_std_array_any_d95f9cce_u(t_50, t_52);
if (t_53) != 0 {
r_63 = 1u8;
} else {
t_58 = { let __c0 = a0.f_1.clone(); (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_Touch_overlaps_546de260_l_54(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_59 = cp_1.f_0.clone();
t_60 = k_std_set_elements_e635f88a(t_59);
t_61 = k_std_array_any_d95f9cce_u(t_58, t_60);
if (t_61) != 0 {
r_62 = 1u8;
} else {
r_62 = 0u8;
}
r_63 = r_62;
}
r_64 = r_63;
}
r_65 = r_64;
}
r_66 = r_65;
}
r_67 = r_66;
}
r_68 = r_67;
}
return r_68;
}

pub fn k_strata_kernel_evolution_Touch_overlaps_546de260_l_46(mut cp_48: Tstd_Set_ea0251ef, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_47: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_47 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_49 = a0.f_0.clone();
return k_std_set_has_8a7a6b7d_u(t_47, cp_48, t_49);
}

pub fn k_strata_kernel_evolution_Touch_overlaps_546de260_l_54(mut cp_56: Tstd_Set_ea0251ef, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_55: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_55 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_57 = a0.f_0.clone();
return k_std_set_has_8a7a6b7d_u(t_55, cp_56, t_57);
}

pub fn k_strata_kernel_evolution_footprints_6ec2ac2e(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_SchemaChange>>| -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>> { k_strata_kernel_evolution_footprints_6ec2ac2e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>>>) };
}

pub fn k_strata_kernel_evolution_footprints_6ec2ac2e_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>> {
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_Footprint>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple3_dba5dd4e = Tstd_Tuple3_dba5dd4e::__nm_zero();
let mut t_4: Tstd_Tuple3_dba5dd4e = Tstd_Tuple3_dba5dd4e::__nm_zero();
let mut t_5: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_11: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut t_12: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_13: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_kernel_dependencies_Footprint>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_kernel_dependencies_Footprint>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut r_20: u8 = 0u8;
let mut r_21: Tstd_Tuple3_dba5dd4e = Tstd_Tuple3_dba5dd4e::__nm_zero();
t_2 = Arc::new(Vec::<Tstrata_kernel_dependencies_Footprint>::new());
t_3 = Tstd_Tuple3_dba5dd4e { f_0: cp_1, f_1: t_2, f_2: 0u8 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (a0.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.evolution.footprints");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = a0[__nm_ix(t_6)].clone();
t_9 = t_4.f_2.clone();
if (t_9) != 0 {
r_21 = t_4;
} else {
t_10 = t_4.f_0.clone();
x_11 = k_strata_kernel_dependencies_footprint_f71459f1_u(t_5.clone(), t_10);
t_12 = t_4.f_0.clone();
x_13 = k_strata_kernel_transition_apply_change_fec3a354_u(t_12, t_5);
t_14 = x_13.f_1.clone();
t_15 = t_4.f_1.clone();
t_16 = { let mut __t = t_15; let __v = x_11; __nm_push("strata.kernel.evolution.footprints", &mut __t, __v); __t };
t_17 = x_13.f_0.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_18 = __f0.clone();
r_20 = 0u8;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_19 = __f0.clone();
r_20 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_21 = Tstd_Tuple3_dba5dd4e { f_0: t_14, f_1: t_16, f_2: r_20 };
}
t_4 = r_21;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4.f_1.clone();
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da(mut a0: Tstrata_kernel_evolution_PinBook) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee>> { k_strata_kernel_evolution_project_record_2a5c76da_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee>>>) };
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_l_0(mut cp_110: Tstrata_kernel_evolution_PinBook, mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee>> {
return { let __c0 = cp_110; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee> { k_strata_kernel_evolution_project_record_2a5c76da_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee>>) };
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_l_1(mut cp_108: Tstrata_kernel_evolution_PinBook, mut cp_109: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee> {
return { let __c0 = cp_108; let __c1 = a0; let __c2 = cp_109; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_bf4937ee { k_strata_kernel_evolution_project_record_2a5c76da_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee>) };
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_l_2(mut cp_3: Tstrata_kernel_evolution_PinBook, mut cp_4: Tstrata_types_Record, mut cp_5: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee {
let mut t_6: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut t_7: Arc<Vec<Tstd_Tuple2_d518395d>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut t_9: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut t_10: Tstd_Tuple2_d518395d = Tstd_Tuple2_d518395d::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_15: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut v_16: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u64 = 0u64;
let mut t_22: Big = Big::default();
let mut t_23: u64 = 0u64;
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_31: Arc<dyn Fn(Big) -> Big> = (Arc::new(|_p0: Big| -> Big { __nm_trap() }) as Arc<dyn Fn(Big) -> Big>);
let mut t_32: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_34: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_35: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_36: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_37: Big = Big::default();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut v_41: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_42: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_43: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_45: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_46: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_47: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_48: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_49: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut t_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_51: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_52: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_55: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut v_68: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut t_69: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_70: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_71: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_72: u8 = 0u8;
let mut r_73: u8 = 0u8;
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_85: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_86: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut r_88: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_89: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_90: u8 = 0u8;
let mut t_91: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_93: u64 = 0u64;
let mut t_94: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_95: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_96: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_97: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_98: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_99: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_100: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_101: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_102: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut v_103: Arc<str> = Arc::<str>::from("");
let mut r_104: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut r_105: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut v_106: Arc<str> = Arc::<str>::from("");
let mut r_107: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
t_6 = k_strata_kernel_evolution_PinBook_behind_999bc9a3_u(cp_3.clone(), cp_5.clone());
t_7 = k_std_map_entries_ef1a3783(t_6);
t_8 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(cp_4.clone())) };
t_9 = t_8;
t_11 = 0u64;
t_12 = (t_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.evolution.project_record");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_7[__nm_ix(t_11)].clone();
t_14 = t_10.f_0.clone();
t_15 = t_10.f_1.clone();
{ let __nm_s = t_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf4937ee::C0(__f0) => {
v_16 = __f0.clone();
t_17 = t_14.f_0.clone();
t_18 = cp_4.f_1.clone();
t_19 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_17, t_18);
t_20 = ((t_19) ^ (1u8));
if (t_20) != 0 {
r_105 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(v_16)) };
} else {
t_21 = t_15.f_1.clone();
t_22 = __nm_bofu(((t_21) as u128));
t_23 = t_15.f_0.clone();
t_24 = __nm_bofu(((t_23) as u128));
t_25 = __nm_bsub(t_22, t_24);
t_31 = { let __c0 = t_15.f_1.clone(); (Arc::new(move |_a0: Big| -> Big { k_strata_kernel_evolution_project_record_2a5c76da_l_26(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> Big>) };
t_32 = k_std_array_tabulate_29d1614a_u(t_25, t_31);
t_33 = t_14.f_1.clone();
t_34 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_4.clone(), t_33);
t_35 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_34)) };
t_36 = t_35;
t_38 = 0u64;
t_39 = (t_32.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.evolution.project_record");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_32[__nm_ix(t_38)].clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_41 = __f0.clone();
t_42 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_43 = k_std_Tuple2_cmp_04ec56b6(t_42);
t_44 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_45 = (&*(t_43))(t_44);
t_46 = k_std_Tuple2_cmp_9a099497(t_45);
t_47 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_48 = (&*(t_46))(t_47);
t_49 = cp_3.f_2.clone();
t_50 = t_14.f_0.clone();
t_51 = t_14.f_1.clone();
t_52 = Tstd_Tuple2_8f02d251 { f_0: t_50, f_1: t_51 };
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_37.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.project_record", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_53 = ((__nm_btos(t_37.clone())) as u64);
t_54 = Tstd_Tuple2_8c5ecf16 { f_0: t_52, f_1: t_53 };
t_55 = k_std_map_get_c5c3c554_u(t_48, t_49, t_54);
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_598fb299::C0 => {
t_56 = k_strata_kernel_dependencies_DependentId_d_e324a192(cp_5.clone());
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(": no projection of ")));
t_58 = t_14.f_0.clone();
t_59 = t_58.f_0.clone();
t_60 = __nm_cat(&*(t_57), &*(t_59));
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(".")));
t_62 = t_14.f_1.clone();
t_63 = t_62.f_0.clone();
t_64 = __nm_cat(&*(t_61), &*(t_63));
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from(" to version ")));
t_66 = __nm_bdec(t_37);
t_67 = __nm_cat(&*(t_65), &*(t_66));
r_86 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_67)) };
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
v_68 = __f0.clone();
t_69 = v_68.f_2.clone();
{ let __nm_s = t_69;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_73 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_70 = __f0.clone();
t_71 = k_strata_types_Timestamp_cmp_e930263a_u(v_70, a0.clone());
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_72 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_72 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_72 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
}
_ => {
__nm_trap();
}
}
}
if (r_73) != 0 {
t_74 = k_strata_kernel_dependencies_DependentId_d_e324a192(cp_5.clone());
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from(": the deprecation window of ")));
t_76 = t_14.f_0.clone();
t_77 = t_76.f_0.clone();
t_78 = __nm_cat(&*(t_75), &*(t_77));
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(".")));
t_80 = t_14.f_1.clone();
t_81 = t_80.f_0.clone();
t_82 = __nm_cat(&*(t_79), &*(t_81));
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(" closed; the dependent is refused (MIG-598)")));
r_85 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_83)) };
} else {
t_84 = v_68.f_1.clone();
r_85 = k_strata_kernel_evolution_recode_6acddfe3_u(t_84, v_41, a0.clone());
}
r_86 = r_85;
}
_ => {
__nm_trap();
}
}
}
r_88 = r_86;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_87 = __f0.clone();
r_88 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
t_36 = r_88;
t_38 = (t_38).wrapping_add(1u64);
}
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_89 = __f0.clone();
t_90 = k_strata_kernel_types_Value_is_null_1f043704(v_89.clone());
if (t_90) != 0 {
r_102 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(v_16)) };
} else {
t_91 = v_16.f_0.clone();
t_92 = v_16.f_1.clone();
t_93 = v_16.f_2.clone();
t_94 = v_16.f_3.clone();
t_95 = v_16.f_4.clone();
t_96 = v_16.f_5.clone();
t_97 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_98 = v_16.f_6.clone();
t_99 = t_14.f_1.clone();
t_100 = k_std_map_insert_a112722b_u(t_97, t_98, t_99, v_89);
t_101 = Tstrata_types_Record { f_0: t_91, f_1: t_92, f_2: t_93, f_3: t_94, f_4: t_95, f_5: t_96, f_6: t_100 };
r_102 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(t_101)) };
}
r_104 = r_102;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_103 = __f0.clone();
r_104 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C1(v_103)) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_104;
}
r_107 = r_105;
}
__nm_Tstrata_types_Result_bf4937ee::C1(__f0) => {
v_106 = __f0.clone();
r_107 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_107;
t_11 = (t_11).wrapping_add(1u64);
}
return t_9;
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_l_26(mut cp_27: u64, mut a0: Big) -> Big {
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
t_28 = __nm_bofu(((cp_27) as u128));
t_29 = Big::S(1i64);
t_30 = __nm_bsub(t_28, t_29);
return __nm_bsub(t_30, a0);
}

pub fn k_strata_kernel_evolution_rebase_f0bb5111(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_SchemaChange>>| -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase>> { k_strata_kernel_evolution_rebase_f0bb5111_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase>>>) };
}

pub fn k_strata_kernel_evolution_rebase_f0bb5111_l_0(mut cp_48: Tstrata_types_TenantSchema, mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase>> {
return { let __c0 = cp_48; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase> { k_strata_kernel_evolution_rebase_f0bb5111_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase>>) };
}

pub fn k_strata_kernel_evolution_rebase_f0bb5111_l_1(mut cp_46: Tstrata_types_TenantSchema, mut cp_47: Arc<Vec<Tstrata_types_SchemaChange>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase> {
return { let __c0 = cp_46; let __c1 = cp_47; let __c2 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_SchemaChange>>| -> Tstrata_kernel_evolution_Rebase { k_strata_kernel_evolution_rebase_f0bb5111_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase>) };
}

pub fn k_strata_kernel_evolution_rebase_f0bb5111_l_2(mut cp_3: Tstrata_types_TenantSchema, mut cp_5: Arc<Vec<Tstrata_types_SchemaChange>>, mut cp_7: Tstrata_types_TenantSchema, mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase {
let mut x_4: Tstrata_types_Result_c073088e = Tstrata_types_Result_c073088e::__nm_zero();
let mut x_6: Tstrata_types_Result_c073088e = Tstrata_types_Result_c073088e::__nm_zero();
let mut x_8: Tstrata_types_Result_c073088e = Tstrata_types_Result_c073088e::__nm_zero();
let mut v_9: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_10: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut t_12: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_13: Tstrata_kernel_evolution_Touch = Tstrata_kernel_evolution_Touch::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut t_15: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_16: Tstrata_kernel_evolution_Touch = Tstrata_kernel_evolution_Touch::__nm_zero();
let mut t_17: u8 = 0u8;
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut r_19: u8 = 0u8;
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut r_21: u8 = 0u8;
let mut x_22: u8 = 0u8;
let mut v_23: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut v_25: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut v_28: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut v_31: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut r_33: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_34: Tstrata_kernel_evolution_Rebase = Tstrata_kernel_evolution_Rebase::__nm_zero();
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut v_36: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut r_38: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut v_39: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut r_41: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut v_42: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_43: Arc<str> = Arc::<str>::from("");
let mut r_44: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_45: Tstrata_kernel_evolution_Rebase = Tstrata_kernel_evolution_Rebase::__nm_zero();
x_4 = k_strata_kernel_evolution_assess_on_133d72a0_u(cp_3.clone(), a0.clone());
x_6 = k_strata_kernel_evolution_assess_on_133d72a0_u(cp_3, cp_5);
x_8 = k_strata_kernel_evolution_assess_on_133d72a0_u(cp_7, a0);
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = x_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_10 = __f0.clone();
t_11 = v_9.f_0.clone();
t_12 = v_9.f_1.clone();
t_13 = k_strata_kernel_evolution_Touch_of_70ecbf44_u(t_11, t_12);
t_14 = v_10.f_0.clone();
t_15 = v_10.f_1.clone();
t_16 = k_strata_kernel_evolution_Touch_of_70ecbf44_u(t_14, t_15);
t_17 = k_strata_kernel_evolution_Touch_overlaps_546de260_u(t_13, t_16);
r_19 = ((t_17) ^ (1u8));
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_18 = __f0.clone();
r_19 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_20 = __f0.clone();
r_21 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_23 = __f0.clone();
if (x_22) != 0 {
t_24 = v_23.f_0.clone();
r_34 = Tstrata_kernel_evolution_Rebase { v: Arc::new(__nm_Tstrata_kernel_evolution_Rebase::C0(t_24)) };
} else {
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_25 = __f0.clone();
r_27 = v_25.f_0.clone();
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_26 = __f0.clone();
r_27 = Arc::new(Vec::<Tstrata_kernel_dependencies_Assessment>::new());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_28 = __f0.clone();
r_30 = v_28.f_0.clone();
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_29 = __f0.clone();
r_30 = Arc::new(Vec::<Tstrata_kernel_dependencies_Assessment>::new());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_31 = __f0.clone();
r_33 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_32 = __f0.clone();
r_33 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_32)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = Tstrata_kernel_evolution_Rebase { v: Arc::new(__nm_Tstrata_kernel_evolution_Rebase::C1(r_27, r_30, r_33)) };
}
r_45 = r_34;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_35 = __f0.clone();
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_36 = __f0.clone();
r_38 = v_36.f_0.clone();
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_37 = __f0.clone();
r_38 = Arc::new(Vec::<Tstrata_kernel_dependencies_Assessment>::new());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_39 = __f0.clone();
r_41 = v_39.f_0.clone();
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_40 = __f0.clone();
r_41 = Arc::new(Vec::<Tstrata_kernel_dependencies_Assessment>::new());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_42 = __f0.clone();
r_44 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_43 = __f0.clone();
r_44 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_43)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = Tstrata_kernel_evolution_Rebase { v: Arc::new(__nm_Tstrata_kernel_evolution_Rebase::C1(r_38, r_41, r_44)) };
}
_ => {
__nm_trap();
}
}
}
return r_45;
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129(mut a0: Tstrata_kernel_evolution_PinBook) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>>> { k_strata_kernel_evolution_switch_back_fc89d129_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>>>>) };
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_l_0(mut cp_162: Tstrata_kernel_evolution_PinBook, mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>>> {
return { let __c0 = cp_162; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>> { k_strata_kernel_evolution_switch_back_fc89d129_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>>>) };
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_l_1(mut cp_160: Tstrata_kernel_evolution_PinBook, mut cp_161: Tstrata_kernel_dependencies_DependentId, mut a0: Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>> {
return { let __c0 = cp_160; let __c1 = a0; let __c2 = cp_161; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>> { k_strata_kernel_evolution_switch_back_fc89d129_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>>) };
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_l_2(mut cp_157: Tstrata_kernel_evolution_PinBook, mut cp_158: Tstd_Tuple2_8f02d251, mut cp_159: Tstrata_kernel_dependencies_DependentId, mut a0: u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>> {
return { let __c0 = cp_157; let __c1 = cp_158; let __c2 = a0; let __c3 = cp_159; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4> { k_strata_kernel_evolution_switch_back_fc89d129_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>>) };
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_l_3(mut cp_153: Tstrata_kernel_evolution_PinBook, mut cp_154: Tstd_Tuple2_8f02d251, mut cp_155: u64, mut cp_156: Tstrata_kernel_dependencies_DependentId, mut a0: Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4> {
return { let __c0 = cp_153; let __c1 = cp_154; let __c2 = cp_155; let __c3 = a0; let __c4 = cp_156; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Tuple2_9a28deb4 { k_strata_kernel_evolution_switch_back_fc89d129_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4>) };
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_l_4(mut cp_5: Tstrata_kernel_evolution_PinBook, mut cp_6: Tstd_Tuple2_8f02d251, mut cp_14: u64, mut cp_23: Arc<Vec<Tstrata_types_Value>>, mut cp_109: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4 {
let mut x_7: u64 = 0u64;
let mut t_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut x_13: Arc<str> = Arc::<str>::from("");
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Big = Big::default();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_24: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_25: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_26: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut v_30: u8 = 0u8;
let mut v_31: u8 = 0u8;
let mut v_32: i64 = 0i64;
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut v_34: i64 = 0i64;
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_36: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_37: u8 = 0u8;
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_43: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_44: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_45: Big = Big::default();
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut v_49: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut x_54: u64 = 0u64;
let mut x_55: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_56: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_57: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_58: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_59: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_60: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_61: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_62: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_63: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut t_64: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Big = Big::default();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut v_70: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut t_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_72: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_73: Arc<str> = Arc::<str>::from("");
let mut r_74: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_75: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_81: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_82: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_83: Big = Big::default();
let mut t_84: u64 = 0u64;
let mut t_85: u64 = 0u64;
let mut v_87: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut x_90: u64 = 0u64;
let mut x_91: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_92: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_93: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_94: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_95: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_96: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_97: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_98: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_99: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut t_100: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
let mut r_101: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_102: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut t_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_104: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_105: Arc<str> = Arc::<str>::from("");
let mut r_106: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_107: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_108: u8 = 0u8;
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Big = Big::default();
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut r_124: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_125: Arc<str> = Arc::<str>::from("");
let mut r_126: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_127: Arc<str> = Arc::<str>::from("");
let mut r_128: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_129: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_130: Arc<str> = Arc::<str>::from("");
let mut r_131: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_132: u8 = 0u8;
let mut t_133: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_134: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_135: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_136: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_137: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_138: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_139: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_140: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_141: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_142: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_143: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_144: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_145: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_146: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_147: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut t_148: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut v_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_151: Tstd_Tuple2_9a28deb4 = Tstd_Tuple2_9a28deb4::__nm_zero();
let mut r_152: Tstd_Tuple2_9a28deb4 = Tstd_Tuple2_9a28deb4::__nm_zero();
x_7 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(cp_5.clone(), cp_6.clone());
t_8 = cp_6.f_0.clone();
t_9 = t_8.f_0.clone();
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(".")));
t_11 = cp_6.f_1.clone();
t_12 = t_11.f_0.clone();
x_13 = __nm_cat(&*(t_10), &*(t_12));
t_15 = (((cp_14) < (x_7)) as u8);
t_16 = ((t_15) ^ (1u8));
if (t_16) != 0 {
t_17 = __nm_cat(&*(x_13), &*(Arc::<str>::from(" is at version ")));
t_18 = __nm_bofu(((x_7) as u128));
t_19 = __nm_bdec(t_18);
t_20 = __nm_cat(&*(t_17), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from("; nothing to switch back to")));
t_22 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_21)) };
r_152 = Tstd_Tuple2_9a28deb4 { f_0: t_22, f_1: cp_5 };
} else {
t_24 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_25 = t_24;
t_27 = 0u64;
t_28 = (cp_23.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.evolution.switch_back");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = cp_23[__nm_ix(t_27)].clone();
{ let __nm_s = t_25.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_30 = __f0.clone();
{ let __nm_s = t_26.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_37 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_31 = __f0.clone();
r_37 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_32 = __f0.clone();
r_37 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_33 = __f0.clone();
r_37 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_34 = __f0.clone();
r_37 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_35 = __f0.clone();
r_37 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_36 = __f0.clone();
r_37 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_37) != 0 {
r_129 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
} else {
t_38 = Big::S(0i64);
t_39 = __nm_bofu(((x_7) as u128));
t_40 = __nm_bofu(((cp_14) as u128));
t_41 = __nm_bsub(t_39, t_40);
t_42 = k_std_array_range_b5e8a0dd_u(t_38, t_41);
t_43 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_26.clone())) };
t_44 = t_43;
t_46 = 0u64;
t_47 = (t_42.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.evolution.switch_back");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = t_42[__nm_ix(t_46)].clone();
{ let __nm_s = t_44.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_49 = __f0.clone();
t_50 = __nm_bofu(((x_7) as u128));
t_51 = Big::S(1i64);
t_52 = __nm_bsub(t_50, t_51);
t_53 = __nm_bsub(t_52, t_45);
if (((__nm_blt(t_53.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_53.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.switch_back", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_54 = ((__nm_btos(t_53)) as u64);
x_55 = Tstd_Tuple2_8c5ecf16 { f_0: cp_6.clone(), f_1: x_54 };
t_56 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_57 = k_std_Tuple2_cmp_04ec56b6(t_56);
t_58 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_59 = (&*(t_57))(t_58);
t_60 = k_std_Tuple2_cmp_9a099497(t_59);
t_61 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_62 = (&*(t_60))(t_61);
t_63 = cp_5.f_2.clone();
t_64 = k_std_map_get_c5c3c554_u(t_62, t_63, x_55);
{ let __nm_s = t_64;
match &*__nm_s.v {
__nm_Tstd_Option_598fb299::C0 => {
t_65 = __nm_cat(&*(Arc::<str>::from("no projection of ")), &*(x_13.clone()));
t_66 = __nm_cat(&*(t_65), &*(Arc::<str>::from(" to version ")));
t_67 = __nm_bofu(((x_54) as u128));
t_68 = __nm_bdec(t_67);
t_69 = __nm_cat(&*(t_66), &*(t_68));
r_72 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_69)) };
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
v_70 = __f0.clone();
t_71 = v_70.f_1.clone();
r_72 = k_strata_kernel_evolution_recode_6acddfe3_u(t_71, v_49, a0.clone());
}
_ => {
__nm_trap();
}
}
}
r_74 = r_72;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_73 = __f0.clone();
r_74 = t_44;
}
_ => {
__nm_trap();
}
}
}
t_44 = r_74;
t_46 = (t_46).wrapping_add(1u64);
}
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_75 = __f0.clone();
t_76 = Big::S(0i64);
t_77 = __nm_bofu(((x_7) as u128));
t_78 = __nm_bofu(((cp_14) as u128));
t_79 = __nm_bsub(t_77, t_78);
t_80 = k_std_array_range_b5e8a0dd_u(t_76, t_79);
t_81 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(v_75.clone())) };
t_82 = t_81;
t_84 = 0u64;
t_85 = (t_80.len() as u64);
'l_L_86: loop {
__nm_tick("strata.kernel.evolution.switch_back");
if ((((t_84) >= (t_85)) as u8)) != 0 {
break 'l_L_86;
} else {
}
t_83 = t_80[__nm_ix(t_84)].clone();
{ let __nm_s = t_82.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_87 = __f0.clone();
t_88 = __nm_bofu(((cp_14) as u128));
t_89 = __nm_badd(t_88, t_83);
if (((__nm_blt(t_89.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_89.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.switch_back", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_90 = ((__nm_btos(t_89)) as u64);
x_91 = Tstd_Tuple2_8c5ecf16 { f_0: cp_6.clone(), f_1: x_90 };
t_92 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_93 = k_std_Tuple2_cmp_04ec56b6(t_92);
t_94 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_95 = (&*(t_93))(t_94);
t_96 = k_std_Tuple2_cmp_9a099497(t_95);
t_97 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_98 = (&*(t_96))(t_97);
t_99 = cp_5.f_2.clone();
t_100 = k_std_map_get_c5c3c554_u(t_98, t_99, x_91);
{ let __nm_s = t_100;
match &*__nm_s.v {
__nm_Tstd_Option_598fb299::C0 => {
__nm_fail("strata.kernel.evolution.switch_back", &*(Arc::<str>::from("projection missing although the backward pass found it")));
r_104 = r_101;
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
v_102 = __f0.clone();
t_103 = v_102.f_0.clone();
r_104 = k_strata_kernel_evolution_recode_6acddfe3_u(t_103, v_87, a0.clone());
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_105 = __f0.clone();
r_106 = t_82;
}
_ => {
__nm_trap();
}
}
}
t_82 = r_106;
t_84 = (t_84).wrapping_add(1u64);
}
{ let __nm_s = t_82;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_107 = __f0.clone();
t_108 = k_strata_types_Value_eq_f48447d0_u(v_107, t_26.clone());
if (t_108) != 0 {
r_124 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
} else {
t_110 = k_strata_kernel_dependencies_DependentId_d_e324a192(cp_109.clone());
t_111 = __nm_cat(&*(t_110), &*(Arc::<str>::from(": ")));
t_112 = k_strata_kernel_debug_types_Value_e585e563(t_26);
t_113 = __nm_cat(&*(t_111), &*(t_112));
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" reads as ")));
t_115 = k_strata_kernel_debug_types_Value_e585e563(v_75);
t_116 = __nm_cat(&*(t_114), &*(t_115));
t_117 = __nm_cat(&*(t_116), &*(Arc::<str>::from(" in version ")));
t_118 = __nm_bofu(((cp_14) as u128));
t_119 = __nm_bdec(t_118);
t_120 = __nm_cat(&*(t_117), &*(t_119));
t_121 = __nm_cat(&*(t_120), &*(Arc::<str>::from(" of ")));
t_122 = __nm_cat(&*(t_121), &*(x_13.clone()));
t_123 = __nm_cat(&*(t_122), &*(Arc::<str>::from(", which is not it; the switch back would lose data (MIG-607)")));
r_124 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_123)) };
}
r_126 = r_124;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_125 = __f0.clone();
r_126 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_125)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_126;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_127 = __f0.clone();
r_128 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_127)) };
}
_ => {
__nm_trap();
}
}
}
r_129 = r_128;
}
r_131 = r_129;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_130 = __f0.clone();
r_131 = t_25;
}
_ => {
__nm_trap();
}
}
}
t_25 = r_131;
t_27 = (t_27).wrapping_add(1u64);
}
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_132 = __f0.clone();
t_133 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_134 = cp_5.f_0.clone();
t_135 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_136 = cp_5.f_1.clone();
t_137 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_138 = k_std_Tuple2_cmp_04ec56b6(t_137);
t_139 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_140 = (&*(t_138))(t_139);
t_141 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_142 = cp_5.f_1.clone();
t_143 = k_std_map_empty_8547e1e9();
t_144 = k_std_map_get_or_543c7d50_u(t_141, t_142, cp_109.clone(), t_143);
t_145 = k_std_map_insert_34d28360_u(t_140, t_144, cp_6, cp_14);
t_146 = k_std_map_insert_e3fee5f9_u(t_135, t_136, cp_109, t_145);
t_147 = cp_5.f_2.clone();
t_148 = Tstrata_kernel_evolution_PinBook { f_0: t_134, f_1: t_146, f_2: t_147 };
r_151 = Tstd_Tuple2_9a28deb4 { f_0: t_133, f_1: t_148 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_149 = __f0.clone();
t_150 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_149)) };
r_151 = Tstd_Tuple2_9a28deb4 { f_0: t_150, f_1: cp_5 };
}
_ => {
__nm_trap();
}
}
}
r_152 = r_151;
}
return r_152;
}

pub fn k_strata_kernel_holds_needs_of_f44f386c(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Option_2fb2b9a5> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Tstd_Option_2fb2b9a5 { k_strata_kernel_holds_needs_of_f44f386c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Option_2fb2b9a5>) };
}

pub fn k_strata_kernel_holds_needs_of_f44f386c_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_HeldOperationId) -> Tstd_Option_2fb2b9a5 {
let mut t_2: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_3: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Option_e85340a8 = Tstd_Option_e85340a8::__nm_zero();
let mut v_6: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_7: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_8: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut r_9: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut r_10: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
t_2 = cp_1.f_23.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_10 = Tstd_Option_2fb2b9a5 { v: Arc::new(__nm_Tstd_Option_2fb2b9a5::C0) };
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_3 = __f0.clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_5 = k_std_map_get_6b3d96d6_u(t_4, v_3, a0);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_e85340a8::C0 => {
r_9 = Tstd_Option_2fb2b9a5 { v: Arc::new(__nm_Tstd_Option_2fb2b9a5::C0) };
}
__nm_Tstd_Option_e85340a8::C1(__f0) => {
v_6 = __f0.clone();
t_7 = v_6.f_3.clone();
t_8 = k_strata_kernel_holds_intent_of_c57e0e9d(t_7);
r_9 = Tstd_Option_2fb2b9a5 { v: Arc::new(__nm_Tstd_Option_2fb2b9a5::C1(t_8)) };
}
_ => {
__nm_trap();
}
}
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_kernel_holds_pending_for_0743032f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>>> { k_strata_kernel_holds_pending_for_0743032f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>>>>) };
}

pub fn k_strata_kernel_holds_pending_for_0743032f_l_0(mut cp_36: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>>> {
return { let __c0 = cp_36; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<Vec<Tstrata_types_HeldOperation>> { k_strata_kernel_holds_pending_for_0743032f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>>>) };
}

pub fn k_strata_kernel_holds_pending_for_0743032f_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_32: Tstrata_types_PrincipalId, mut a0: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>> {
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_5: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_33: Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8> = (Arc::new(|_p0: Tstrata_types_HeldOperation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>);
let mut t_34: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut r_35: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
t_3 = cp_2.f_5.clone();
t_4 = t_3.f_23.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_35 = Arc::new(Vec::<Tstrata_types_HeldOperation>::new());
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_5 = __f0.clone();
t_33 = { let __c0 = a0; let __c1 = cp_2; let __c2 = cp_32; (Arc::new(move |_a0: Tstrata_types_HeldOperation| -> u8 { k_strata_kernel_holds_pending_for_0743032f_l_6(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>) };
t_34 = k_std_map_values_074bcf29(v_5);
r_35 = k_std_array_filter_006e2f36_u(t_33, t_34);
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

pub fn k_strata_kernel_holds_pending_for_0743032f_l_6(mut cp_10: Tstrata_types_Timestamp, mut cp_15: Tstrata_types_TenantState, mut cp_16: Tstrata_types_PrincipalId, mut a0: Tstrata_types_HeldOperation) -> u8 {
let mut t_7: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_8: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_11: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_17: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_18: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_21: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_28: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_29: u8 = 0u8;
let mut r_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
t_7 = a0.f_10.clone();
t_8 = Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C0) };
t_9 = k_strata_types_HoldState_eq_953db6cf_u(t_7, t_8);
t_11 = a0.f_7.clone();
t_12 = k_strata_types_Timestamp_cmp_e930263a_u(cp_10, t_11);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_13 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_13 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_14 = ((t_9) & (r_13));
t_17 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(cp_16.clone())) };
t_18 = a0.f_2.clone();
t_19 = t_18.f_0.clone();
t_20 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_19)) };
t_21 = k_std_set_singleton_448112f6(t_20);
t_22 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_15, t_17, t_21);
t_23 = ((t_14) & (t_22));
t_24 = a0.f_4.clone();
t_25 = k_strata_types_PrincipalId_eq_f32e258b_u(t_24, cp_16.clone());
t_26 = ((t_25) ^ (1u8));
t_27 = a0.f_5.clone();
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_30 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_28 = __f0.clone();
t_29 = k_strata_types_PrincipalId_eq_f32e258b_u(v_28, cp_16);
r_30 = ((t_29) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
t_31 = ((t_26) & (r_30));
return ((t_23) & (t_31));
}

pub fn k_strata_kernel_json_map_0033c8be_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_c971934e) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_05976207>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_05976207 = Tstd_Tuple2_05976207::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_1310d60f(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_01bc2135_u(mut a0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_a25d6b91) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_54c62a41 = Tstd_Tuple2_54c62a41::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_df1ad85a(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_189afe0a_u(mut a0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json>, mut a2: Tstd_Map_b4c7e4e8) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_2e9cfd43>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_2e9cfd43 = Tstd_Tuple2_2e9cfd43::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_120b7e2e(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_23c976a1_u(mut a0: Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_190c4ff7) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_1a9a23c6>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_1a9a23c6 = Tstd_Tuple2_1a9a23c6::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_97213535(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_28a7cdd7_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_RoleDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_d57eb5a3) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_243d0800 = Tstd_Tuple2_243d0800::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_26f318e7(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_34efe6c3_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_AutomationDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_2d8a65c3) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_cd9fd621 = Tstd_Tuple2_cd9fd621::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_1ebcd521(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_3f8495b9_u(mut a0: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_HoldRule) -> Tstrata_types_Json>, mut a2: Tstd_Map_b34b1416) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_01560dd5 = Tstd_Tuple2_01560dd5::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_2fe3e1f8(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_45c71280_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_ca3cda9c) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_ce2945c9 = Tstd_Tuple2_ce2945c9::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_f6179a58(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_4b928bc1_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_8000f1a8) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_bb2985d5>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_bb2985d5 = Tstd_Tuple2_bb2985d5::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_f3fd00aa(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_5c74390c_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_SummaryState) -> Tstrata_types_Json>, mut a2: Tstd_Map_e0bd5aa4) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_10cbc939>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_10cbc939 = Tstd_Tuple2_10cbc939::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_e213f3bc(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_5e2b9c74_u(mut a0: Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_PolicyDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_c09b7cca) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_a242547d>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_a242547d = Tstd_Tuple2_a242547d::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_07ada26e(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_64dee312_u(mut a0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json>, mut a2: Tstd_Map_4bb70482) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_f2b70a2f>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_f2b70a2f = Tstd_Tuple2_f2b70a2f::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_0156a372(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_6bf8ce4b_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_TokenDecl) -> Tstrata_types_Json>, mut a2: Tstd_Map_19a9c94d) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_f132b38e = Tstd_Tuple2_f132b38e::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_b3d51411(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_6fc1ca34_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(u64) -> Tstrata_types_Json>, mut a2: Tstd_Map_e27ac76d) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_b1f478a3>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_b1f478a3 = Tstd_Tuple2_b1f478a3::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u64 = 0u64;
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_25629316(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_7be6a3c4_u(mut a0: Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_InstalledProduct) -> Tstrata_types_Json>, mut a2: Tstd_Map_876041ad) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_e24709cc>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_e24709cc = Tstd_Tuple2_e24709cc::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_eae4229a(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_8b013ffe_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Json>, mut a2: Tstd_Map_928d38c4) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_9239d91d>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_9239d91d = Tstd_Tuple2_9239d91d::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_8d0dbad6(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_8c8a3c50_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstrata_types_Json>, mut a2: Tstd_Map_37b1562c) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_2dbfe524>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_2dbfe524 = Tstd_Tuple2_2dbfe524::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_51111d9c(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_99aa09fc_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_Json>, mut a2: Tstd_Map_918c0c4a) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_3eabed40(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_a2e5e392_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_UiElement) -> Tstrata_types_Json>, mut a2: Tstd_Map_074347ad) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_c6eef0b2(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_a4422f35_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json>, mut a2: Tstd_Map_5d3037b4) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_cd5cfc42>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_cd5cfc42 = Tstd_Tuple2_cd5cfc42::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_304afdd2(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_a5a64abc_u(mut a0: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_CapabilityDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_d4f4b733) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_50e573b2 = Tstd_Tuple2_50e573b2::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_8f7f0b54(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_a6fa6410_u(mut a0: Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_InvitationDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_ba2d27d0) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_b2b1ccab>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_b2b1ccab = Tstd_Tuple2_b2b1ccab::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_d55b8157(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_b29fcc43_u(mut a0: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Arc<Vec<Tstrata_types_Permission>>) -> Tstrata_types_Json>, mut a2: Tstd_Map_31574068) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_d72919e0 = Tstd_Tuple2_d72919e0::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_36f3a1b3(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_b6153c7a_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_SettingOverride) -> Tstrata_types_Json>, mut a2: Tstd_Map_dc9deafb) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_34a61b54>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_34a61b54 = Tstd_Tuple2_34a61b54::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_a41bd126(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_b7d19481_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_4319e4a8) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_91c38160 = Tstd_Tuple2_91c38160::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_b25383ff(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_c262ea03_u(mut a0: Arc<dyn Fn(Tstrata_types_ViewId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_2cf67cf9) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_d585d050>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_d585d050 = Tstd_Tuple2_d585d050::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_54e8a46d(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_cbc92e82_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Tstrata_types_Json>, mut a2: Tstd_Map_b6eb4a85) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_36398dd8>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_36398dd8 = Tstd_Tuple2_36398dd8::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_UiFieldDisplay = Tstrata_types_UiFieldDisplay::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_00560616(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_d0e81648_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a2: Tstd_Map_f7883c28) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_6e086e87(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_d1a28214_u(mut a0: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_HeldOperation) -> Tstrata_types_Json>, mut a2: Tstd_Map_1df81b76) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_e6fda874 = Tstd_Tuple2_e6fda874::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_8e3646ce(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_d7103070_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_Json>, mut a2: Tstd_Map_19741f96) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_e2bdb017(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_dd8c1396_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstrata_types_Json>, mut a2: Tstd_Map_6a04d885) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_ca22d448 = Tstd_Tuple2_ca22d448::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_220faf6d(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_de3851fc(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Json>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>| -> Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json> { k_strata_kernel_json_map_de3851fc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json>>) };
}

pub fn k_strata_kernel_json_map_de3851fc_l_0(mut cp_17: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Json>, mut a0: Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json> {
return { let __c0 = cp_17; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_b6bfd7da| -> Tstrata_types_Json { k_strata_kernel_json_map_de3851fc_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json>) };
}

pub fn k_strata_kernel_json_map_de3851fc_l_1(mut cp_10: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Json>, mut cp_14: Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>, mut a0: Tstd_Map_b6bfd7da) -> Tstrata_types_Json {
let mut t_2: Arc<Vec<Tstd_Tuple2_6f32a235>> = Arc::new(Vec::new());
let mut t_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Tuple2_6f32a235 = Tstd_Tuple2_6f32a235::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_2 = k_std_map_entries_3e431efe(a0);
t_3 = k_std_map_empty_0cbb3f3c();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = t_5.f_0.clone();
t_12 = (&*(cp_10.clone()))(t_11);
t_13 = k_strata_kernel_json_key_6b191010(t_12);
t_15 = t_5.f_1.clone();
t_16 = (&*(cp_14.clone()))(t_15);
t_4 = k_std_map_insert_a965dc39_u(t_9, t_4, t_13, t_16);
t_6 = (t_6).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_4)) };
}

pub fn k_strata_kernel_json_map_e003f43c_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_Json>, mut a2: Tstd_Map_6067714f) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_07461b06 = Tstd_Tuple2_07461b06::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_c50de35e(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_e33d6657_u(mut a0: Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_SeparationDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_f76c967d) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_88be949b = Tstd_Tuple2_88be949b::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_a313cfc4(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_ef3e82d1_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_MailTemplateDecl) -> Tstrata_types_Json>, mut a2: Tstd_Map_89c59361) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_e0dbabe7 = Tstd_Tuple2_e0dbabe7::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_7e9dbede(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_f46d41b6_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>, mut a2: Tstd_Map_53439446) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_53c3aff2(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_f72190cb_u(mut a0: Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_24ea284f) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_34121954(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_fec35c16_u(mut a0: Arc<dyn Fn(Tstrata_types_QueryId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_QueryDef) -> Tstrata_types_Json>, mut a2: Tstd_Map_83000ed9) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_81d8a9a3 = Tstd_Tuple2_81d8a9a3::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_0d6dd72b(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_types_AutomationDef_647acb02(mut a0: Tstrata_types_AutomationDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_StepName| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_Json>);
let mut t_25: Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_AutomationStepDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Tstrata_types_Json>);
let mut t_26: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_30: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_35: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_36: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut v_42: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_43: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_47: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut v_48: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut t_49: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_50: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_51: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_WorkflowId_7f9b853d(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_RunAs_9877328b(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("run_as"), t_11);
t_13 = a0.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_types_Expr_91450e05(v_14);
r_17 = k_std_map_insert_a965dc39_u(t_15, x_12, Arc::<str>::from("run_key"), t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_json_types_StepName_c4c26f95(t_20);
x_22 = k_std_map_insert_a965dc39_u(t_19, x_18, Arc::<str>::from("start"), t_21);
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_24 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Tstrata_types_Json { k_strata_kernel_json_types_StepName_c4c26f95(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Tstrata_types_Json>) };
t_25 = { (Arc::new(move |_a0: Tstrata_types_AutomationStepDef| -> Tstrata_types_Json { k_strata_kernel_json_types_AutomationStepD_28ecec1f(_a0) }) as Arc<dyn Fn(Tstrata_types_AutomationStepDef) -> Tstrata_types_Json>) };
t_26 = a0.f_5.clone();
t_27 = k_strata_kernel_json_map_f72190cb_u(t_24, t_25, t_26);
x_28 = k_std_map_insert_a965dc39_u(t_23, x_22, Arc::<str>::from("steps"), t_27);
t_29 = a0.f_6.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_33 = x_28;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_30 = __f0.clone();
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_30);
r_33 = k_std_map_insert_a965dc39_u(t_31, x_28, Arc::<str>::from("defined_by"), t_32);
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
t_35 = a0.f_7.clone();
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_39 = x_34;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_36 = __f0.clone();
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_json_types_Timestamp_85bf3549(v_36);
r_39 = k_std_map_insert_a965dc39_u(t_37, x_34, Arc::<str>::from("defined_at"), t_38);
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
t_41 = a0.f_8.clone();
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
r_45 = x_40;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_44 = k_strata_kernel_json_types_RoleId_1a2b3752(v_42);
r_45 = k_std_map_insert_a965dc39_u(t_43, x_40, Arc::<str>::from("suspended_for"), t_44);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
t_47 = a0.f_9.clone();
{ let __nm_s = t_47;
match &*__nm_s.v {
__nm_Tstd_Option_7689685b::C0 => {
r_51 = x_46;
}
__nm_Tstd_Option_7689685b::C1(__f0) => {
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_types_AutomationState_a74923f7(v_48);
r_51 = k_std_map_insert_a965dc39_u(t_49, x_46, Arc::<str>::from("state"), t_50);
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_52)) };
}

pub fn k_strata_kernel_json_types_AutomationState_a74923f7(mut a0: Tstrata_types_AutomationState) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationState::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("draft"))) };
}
__nm_Tstrata_types_AutomationState::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("active"))) };
}
__nm_Tstrata_types_AutomationState::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("suspended"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_AutomationStepD_28ecec1f(mut a0: Tstrata_types_AutomationStepDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut v_6: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Tstd_Option_8bec8ae4 = Tstd_Option_8bec8ae4::__nm_zero();
let mut v_12: Tstrata_types_StepRetry = Tstrata_types_StepRetry::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut v_18: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut v_24: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_AutomationStep_ab59c4a5(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("action"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_aee9d329::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_StepName_c4c26f95(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("next"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = a0.f_2.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_15 = x_10;
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_StepRetry_d12ab9b3(v_12);
r_15 = k_std_map_insert_a965dc39_u(t_13, x_10, Arc::<str>::from("retry"), t_14);
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
t_17 = a0.f_3.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_21 = x_16;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = k_strata_kernel_json_types_DurationMs_3a466b6a(v_18);
r_21 = k_std_map_insert_a965dc39_u(t_19, x_16, Arc::<str>::from("timeout"), t_20);
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
t_23 = a0.f_4.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_aee9d329::C0 => {
r_27 = x_22;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_24 = __f0.clone();
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_types_StepName_c4c26f95(v_24);
r_27 = k_std_map_insert_a965dc39_u(t_25, x_22, Arc::<str>::from("compensate"), t_26);
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_28)) };
}

pub fn k_strata_kernel_json_types_AutomationStep_ab59c4a5(mut a0: Tstrata_types_AutomationStep) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_8: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_10: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_29: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_36: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_39: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_40: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_42: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_45: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_54: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_55: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_56: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_57: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_58: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_59: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_60: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_61: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_62: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_63: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_64: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_65: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_66: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_67: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_68: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_69: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_70: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_71: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_72: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_73: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_74: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_75: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_76: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_77: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_78: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_80: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_81: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_82: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_83: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_85: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_86: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_87: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_88: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_89: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_90: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_91: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_92: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_93: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_96: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_97: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_98: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_99: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_100: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_101: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_102: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_103: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_104: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_105: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_106: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_107: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_108: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_109: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_110: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_112: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_113: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_114: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_115: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_116: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_117: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_118: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_119: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_120: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_122: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_123: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_124: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_125: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_126: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_127: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_128: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_129: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_130: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_131: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_132: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_133: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_134: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_135: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_136: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_137: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_138: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_139: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_140: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_141: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_142: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_143: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_144: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_145: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_146: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_147: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_148: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_149: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_150: Tstrata_types_SendRecipient = Tstrata_types_SendRecipient::__nm_zero();
let mut t_151: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_152: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_153: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_154: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_155: Tstrata_types_SendReference = Tstrata_types_SendReference::__nm_zero();
let mut t_156: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_157: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_158: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_159: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_162: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_163: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_164: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_165: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_166: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_167: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_168: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_169: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_170: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_171: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_172: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_173: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_174: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_175: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_176: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_177: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_178: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_179: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_180: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_181: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_182: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_183: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_184: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_185: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_186: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_187: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_188: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_189: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_190: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_191: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_192: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_193: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_194: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_195: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_196: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_197: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_198: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_199: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_200: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_201: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_202: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_203: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_204: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_205: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_206: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_207: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_208: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_209: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_210: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_211: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_212: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_213: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_214: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_215: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_216: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_217: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_218: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_219: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_220: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_221: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_222: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_223: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_224: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_225: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_226: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_227: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_228: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_229: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_230: u32 = 0u32;
let mut v_231: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_232: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_233: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_234: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_235: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_236: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_237: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_238: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_239: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_240: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_241: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_242: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_243: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_244: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_245: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_246: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_247: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_248: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_249: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_250: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_251: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_252: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_253: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_254: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_255: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_256: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_257: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_258: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_259: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_260: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_261: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_262: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_263: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_264: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_265: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_266: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_267: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_268: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_269: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_270: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_271: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_272: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_273: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_274: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_275: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_276: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_277: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_278: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_279: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_280: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_281: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_282: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = k_std_map_empty_0cbb3f3c();
x_4 = k_std_map_empty_0cbb3f3c();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_0);
x_7 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("object"), t_6);
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_11 = k_strata_kernel_json_map_4ec21cea_u(t_9, t_10, v_1);
x_12 = k_std_map_insert_a965dc39_u(t_8, x_7, Arc::<str>::from("fields"), t_11);
t_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
t_14 = k_std_map_insert_a965dc39_u(t_2, t_3, Arc::<str>::from("CreateRecord"), t_13);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_14)) };
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
v_17 = __f2.clone();
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = k_std_map_empty_0cbb3f3c();
x_20 = k_std_map_empty_0cbb3f3c();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_15);
x_23 = k_std_map_insert_a965dc39_u(t_21, x_20, Arc::<str>::from("object"), t_22);
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = k_strata_kernel_json_types_Expr_91450e05(v_16);
x_26 = k_std_map_insert_a965dc39_u(t_24, x_23, Arc::<str>::from("record"), t_25);
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_29 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_30 = k_strata_kernel_json_map_4ec21cea_u(t_28, t_29, v_17);
x_31 = k_std_map_insert_a965dc39_u(t_27, x_26, Arc::<str>::from("fields"), t_30);
t_32 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_31)) };
t_33 = k_std_map_insert_a965dc39_u(t_18, t_19, Arc::<str>::from("UpdateRecord"), t_32);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_33)) };
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
t_36 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_37 = k_std_map_empty_0cbb3f3c();
x_38 = k_std_map_empty_0cbb3f3c();
t_39 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_34);
x_41 = k_std_map_insert_a965dc39_u(t_39, x_38, Arc::<str>::from("object"), t_40);
t_42 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_43 = k_strata_kernel_json_types_Expr_91450e05(v_35);
x_44 = k_std_map_insert_a965dc39_u(t_42, x_41, Arc::<str>::from("record"), t_43);
t_45 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_44)) };
t_46 = k_std_map_insert_a965dc39_u(t_36, t_37, Arc::<str>::from("DeleteRecord"), t_45);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_46)) };
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
v_50 = __f3.clone();
t_51 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_52 = k_std_map_empty_0cbb3f3c();
x_53 = k_std_map_empty_0cbb3f3c();
t_54 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_55 = k_strata_kernel_json_types_Expr_91450e05(v_47);
x_56 = k_std_map_insert_a965dc39_u(t_54, x_53, Arc::<str>::from("owner"), t_55);
t_57 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_58 = k_strata_kernel_json_types_LedgerUnit_249374ef(v_48);
x_59 = k_std_map_insert_a965dc39_u(t_57, x_56, Arc::<str>::from("unit"), t_58);
t_60 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_61 = k_strata_kernel_json_types_Expr_91450e05(v_49);
x_62 = k_std_map_insert_a965dc39_u(t_60, x_59, Arc::<str>::from("amount"), t_61);
t_63 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_json_str_a5e0b490(v_50);
x_65 = k_std_map_insert_a965dc39_u(t_63, x_62, Arc::<str>::from("reason"), t_64);
t_66 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_65)) };
t_67 = k_std_map_insert_a965dc39_u(t_51, t_52, Arc::<str>::from("PostLedger"), t_66);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_67)) };
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
v_70 = __f2.clone();
v_71 = __f3.clone();
v_72 = __f4.clone();
t_73 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_74 = k_std_map_empty_0cbb3f3c();
x_75 = k_std_map_empty_0cbb3f3c();
t_76 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_77 = k_strata_kernel_json_types_TemplateId_9996230d(v_68);
x_78 = k_std_map_insert_a965dc39_u(t_76, x_75, Arc::<str>::from("template"), t_77);
{ let __nm_s = v_69;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_82 = x_78;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_79 = __f0.clone();
t_80 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_81 = k_strata_kernel_json_types_Expr_91450e05(v_79);
r_82 = k_std_map_insert_a965dc39_u(t_80, x_78, Arc::<str>::from("to"), t_81);
}
_ => {
__nm_trap();
}
}
}
x_83 = r_82;
{ let __nm_s = v_70;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_87 = x_83;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_84 = __f0.clone();
t_85 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_86 = k_strata_kernel_json_types_Expr_91450e05(v_84);
r_87 = k_std_map_insert_a965dc39_u(t_85, x_83, Arc::<str>::from("address"), t_86);
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
{ let __nm_s = v_71;
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_92 = x_88;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_89 = __f0.clone();
t_90 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_91 = k_strata_kernel_json_types_SegmentId_66a4f0ce(v_89);
r_92 = k_std_map_insert_a965dc39_u(t_90, x_88, Arc::<str>::from("segment"), t_91);
}
_ => {
__nm_trap();
}
}
}
x_93 = r_92;
{ let __nm_s = v_72;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_97 = x_93;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_94 = __f0.clone();
t_95 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_96 = k_strata_kernel_json_str_a5e0b490(v_94);
r_97 = k_std_map_insert_a965dc39_u(t_95, x_93, Arc::<str>::from("category"), t_96);
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
t_99 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_98)) };
t_100 = k_std_map_insert_a965dc39_u(t_73, t_74, Arc::<str>::from("SendMail"), t_99);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_100)) };
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
v_103 = __f2.clone();
v_104 = __f3.clone();
t_105 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_106 = k_std_map_empty_0cbb3f3c();
x_107 = k_std_map_empty_0cbb3f3c();
t_108 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_109 = k_strata_kernel_json_types_TemplateId_9996230d(v_101);
x_110 = k_std_map_insert_a965dc39_u(t_108, x_107, Arc::<str>::from("template"), t_109);
{ let __nm_s = v_102;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_114 = x_110;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_111 = __f0.clone();
t_112 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_113 = k_strata_kernel_json_types_Expr_91450e05(v_111);
r_114 = k_std_map_insert_a965dc39_u(t_112, x_110, Arc::<str>::from("to"), t_113);
}
_ => {
__nm_trap();
}
}
}
x_115 = r_114;
{ let __nm_s = v_103;
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_119 = x_115;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_116 = __f0.clone();
t_117 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_118 = k_strata_kernel_json_types_SegmentId_66a4f0ce(v_116);
r_119 = k_std_map_insert_a965dc39_u(t_117, x_115, Arc::<str>::from("segment"), t_118);
}
_ => {
__nm_trap();
}
}
}
x_120 = r_119;
{ let __nm_s = v_104;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_124 = x_120;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_121 = __f0.clone();
t_122 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_123 = k_strata_kernel_json_types_Expr_91450e05(v_121);
r_124 = k_std_map_insert_a965dc39_u(t_122, x_120, Arc::<str>::from("record"), t_123);
}
_ => {
__nm_trap();
}
}
}
x_125 = r_124;
t_126 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_125)) };
t_127 = k_std_map_insert_a965dc39_u(t_105, t_106, Arc::<str>::from("CreateNotice"), t_126);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_127)) };
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
v_130 = __f2.clone();
v_131 = __f3.clone();
v_132 = __f4.clone();
v_133 = __f5.clone();
v_134 = __f6.clone();
t_135 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_136 = k_std_map_empty_0cbb3f3c();
x_137 = k_std_map_empty_0cbb3f3c();
t_138 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_139 = k_strata_kernel_json_types_MessageCategory_7cb9df28(v_128);
x_140 = k_std_map_insert_a965dc39_u(t_138, x_137, Arc::<str>::from("category"), t_139);
t_141 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_142 = k_strata_kernel_json_types_TemplateId_9996230d(v_129);
x_143 = k_std_map_insert_a965dc39_u(t_141, x_140, Arc::<str>::from("template"), t_142);
t_144 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_145 = k_strata_kernel_json_types_Timestamp_85bf3549(v_130);
x_146 = k_std_map_insert_a965dc39_u(t_144, x_143, Arc::<str>::from("since"), t_145);
t_147 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_148 = k_strata_kernel_json_types_Timestamp_85bf3549(v_131);
x_149 = k_std_map_insert_a965dc39_u(t_147, x_146, Arc::<str>::from("until"), t_148);
{ let __nm_s = v_132;
match &*__nm_s.v {
__nm_Tstd_Option_ba93b7cf::C0 => {
r_153 = x_149;
}
__nm_Tstd_Option_ba93b7cf::C1(__f0) => {
v_150 = __f0.clone();
t_151 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_152 = k_strata_kernel_json_types_SendRecipient_25820faa(v_150);
r_153 = k_std_map_insert_a965dc39_u(t_151, x_149, Arc::<str>::from("recipient"), t_152);
}
_ => {
__nm_trap();
}
}
}
x_154 = r_153;
{ let __nm_s = v_133;
match &*__nm_s.v {
__nm_Tstd_Option_d7e13fc9::C0 => {
r_158 = x_154;
}
__nm_Tstd_Option_d7e13fc9::C1(__f0) => {
v_155 = __f0.clone();
t_156 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_157 = k_strata_kernel_json_types_SendReference_89a97ea2(v_155);
r_158 = k_std_map_insert_a965dc39_u(t_156, x_154, Arc::<str>::from("reference"), t_157);
}
_ => {
__nm_trap();
}
}
}
x_159 = r_158;
{ let __nm_s = v_134;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_163 = x_159;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_160 = __f0.clone();
t_161 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_162 = k_strata_kernel_json_str_a5e0b490(v_160);
r_163 = k_std_map_insert_a965dc39_u(t_161, x_159, Arc::<str>::from("idempotency_key"), t_162);
}
_ => {
__nm_trap();
}
}
}
x_164 = r_163;
t_165 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_164)) };
t_166 = k_std_map_insert_a965dc39_u(t_135, t_136, Arc::<str>::from("SendDigest"), t_165);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_166)) };
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_167 = __f0.clone();
v_168 = __f1.clone();
t_169 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_170 = k_std_map_empty_0cbb3f3c();
x_171 = k_std_map_empty_0cbb3f3c();
t_172 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_173 = k_strata_kernel_json_types_Identifier_9170008b(v_167);
x_174 = k_std_map_insert_a965dc39_u(t_172, x_171, Arc::<str>::from("subscription"), t_173);
t_175 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_176 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_177 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_178 = k_strata_kernel_json_map_19039ce1_u(t_176, t_177, v_168);
x_179 = k_std_map_insert_a965dc39_u(t_175, x_174, Arc::<str>::from("body"), t_178);
t_180 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_179)) };
t_181 = k_std_map_insert_a965dc39_u(t_169, t_170, Arc::<str>::from("CallWebhook"), t_180);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_181)) };
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_182 = __f0.clone();
t_183 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_184 = k_std_map_empty_0cbb3f3c();
x_185 = k_std_map_empty_0cbb3f3c();
t_186 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_187 = k_strata_kernel_json_types_DurationMs_3a466b6a(v_182);
x_188 = k_std_map_insert_a965dc39_u(t_186, x_185, Arc::<str>::from("duration"), t_187);
t_189 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_188)) };
t_190 = k_std_map_insert_a965dc39_u(t_183, t_184, Arc::<str>::from("WaitFor"), t_189);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_190)) };
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_191 = __f0.clone();
t_192 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_193 = k_std_map_empty_0cbb3f3c();
x_194 = k_std_map_empty_0cbb3f3c();
t_195 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_196 = k_strata_kernel_json_types_Expr_91450e05(v_191);
x_197 = k_std_map_insert_a965dc39_u(t_195, x_194, Arc::<str>::from("at"), t_196);
t_198 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_197)) };
t_199 = k_std_map_insert_a965dc39_u(t_192, t_193, Arc::<str>::from("WaitUntil"), t_198);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_199)) };
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_200 = __f0.clone();
v_201 = __f1.clone();
v_202 = __f2.clone();
v_203 = __f3.clone();
v_204 = __f4.clone();
t_205 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_206 = k_std_map_empty_0cbb3f3c();
x_207 = k_std_map_empty_0cbb3f3c();
t_208 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_209 = k_strata_kernel_json_types_Expr_91450e05(v_200);
x_210 = k_std_map_insert_a965dc39_u(t_208, x_207, Arc::<str>::from("condition"), t_209);
{ let __nm_s = v_201;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_214 = x_210;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_211 = __f0.clone();
t_212 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_213 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_211);
r_214 = k_std_map_insert_a965dc39_u(t_212, x_210, Arc::<str>::from("object"), t_213);
}
_ => {
__nm_trap();
}
}
}
x_215 = r_214;
{ let __nm_s = v_202;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_219 = x_215;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_216 = __f0.clone();
t_217 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_218 = k_strata_kernel_json_types_Expr_91450e05(v_216);
r_219 = k_std_map_insert_a965dc39_u(t_217, x_215, Arc::<str>::from("record"), t_218);
}
_ => {
__nm_trap();
}
}
}
x_220 = r_219;
t_221 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_222 = k_strata_kernel_json_types_StepName_c4c26f95(v_203);
x_223 = k_std_map_insert_a965dc39_u(t_221, x_220, Arc::<str>::from("then"), t_222);
t_224 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_225 = k_strata_kernel_json_types_StepName_c4c26f95(v_204);
x_226 = k_std_map_insert_a965dc39_u(t_224, x_223, Arc::<str>::from("else"), t_225);
t_227 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_226)) };
t_228 = k_std_map_insert_a965dc39_u(t_205, t_206, Arc::<str>::from("Branch"), t_227);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_228)) };
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_229 = __f0.clone();
v_230 = __f1.clone();
v_231 = __f2.clone();
t_232 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_233 = k_std_map_empty_0cbb3f3c();
x_234 = k_std_map_empty_0cbb3f3c();
t_235 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_236 = k_strata_kernel_json_types_SegmentId_66a4f0ce(v_229);
x_237 = k_std_map_insert_a965dc39_u(t_235, x_234, Arc::<str>::from("segment"), t_236);
t_238 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_239 = k_strata_kernel_json_u32_b573195b(v_230);
x_240 = k_std_map_insert_a965dc39_u(t_238, x_237, Arc::<str>::from("batch"), t_239);
t_241 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_242 = k_strata_kernel_json_types_StepName_c4c26f95(v_231);
x_243 = k_std_map_insert_a965dc39_u(t_241, x_240, Arc::<str>::from("each"), t_242);
t_244 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_243)) };
t_245 = k_std_map_insert_a965dc39_u(t_232, t_233, Arc::<str>::from("FanOut"), t_244);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_245)) };
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_246 = __f0.clone();
v_247 = __f1.clone();
v_248 = __f2.clone();
v_249 = __f3.clone();
t_250 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_251 = k_std_map_empty_0cbb3f3c();
x_252 = k_std_map_empty_0cbb3f3c();
t_253 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_254 = k_strata_kernel_json_types_PolicyId_29f515d4(v_246);
x_255 = k_std_map_insert_a965dc39_u(t_253, x_252, Arc::<str>::from("policy"), t_254);
t_256 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_257 = k_strata_kernel_json_types_DurationMs_3a466b6a(v_247);
x_258 = k_std_map_insert_a965dc39_u(t_256, x_255, Arc::<str>::from("timeout"), t_257);
t_259 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_260 = k_strata_kernel_json_types_StepName_c4c26f95(v_248);
x_261 = k_std_map_insert_a965dc39_u(t_259, x_258, Arc::<str>::from("approved"), t_260);
t_262 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_263 = k_strata_kernel_json_types_StepName_c4c26f95(v_249);
x_264 = k_std_map_insert_a965dc39_u(t_262, x_261, Arc::<str>::from("refused"), t_263);
t_265 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_264)) };
t_266 = k_std_map_insert_a965dc39_u(t_250, t_251, Arc::<str>::from("RequestApproval"), t_265);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_266)) };
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("End"))) };
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_267 = __f0.clone();
v_268 = __f1.clone();
t_269 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_270 = k_std_map_empty_0cbb3f3c();
x_271 = k_std_map_empty_0cbb3f3c();
t_272 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_273 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(v_267);
x_274 = k_std_map_insert_a965dc39_u(t_272, x_271, Arc::<str>::from("operation"), t_273);
t_275 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_276 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_277 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_278 = k_strata_kernel_json_map_19039ce1_u(t_276, t_277, v_268);
x_279 = k_std_map_insert_a965dc39_u(t_275, x_274, Arc::<str>::from("inputs"), t_278);
t_280 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_279)) };
t_281 = k_std_map_insert_a965dc39_u(t_269, t_270, Arc::<str>::from("InvokeOperation"), t_280);
r_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_281)) };
}
_ => {
__nm_trap();
}
}
}
return r_282;
}

pub fn k_strata_kernel_json_types_CapabilityDef_10567c1d(mut a0: Tstrata_types_CapabilityDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_CapabilityName_a23e3d7f(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("name"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("description"), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_CapabilityName_a23e3d7f(mut a0: Tstrata_types_CapabilityName) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb(mut a0: Tstrata_types_EntityKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_EntityKind::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("object"))) };
}
__nm_Tstrata_types_EntityKind::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("role"))) };
}
__nm_Tstrata_types_EntityKind::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("capability"))) };
}
__nm_Tstrata_types_EntityKind::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("policy"))) };
}
__nm_Tstrata_types_EntityKind::C4 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("workflow"))) };
}
__nm_Tstrata_types_EntityKind::C5 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("query"))) };
}
__nm_Tstrata_types_EntityKind::C6 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("view"))) };
}
__nm_Tstrata_types_EntityKind::C7 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("segment"))) };
}
__nm_Tstrata_types_EntityKind::C8 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("setting"))) };
}
__nm_Tstrata_types_EntityKind::C9 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("ledger-unit"))) };
}
__nm_Tstrata_types_EntityKind::C10 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("ledger-pool"))) };
}
__nm_Tstrata_types_EntityKind::C11 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("ledger-limit"))) };
}
__nm_Tstrata_types_EntityKind::C12 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("mail-template"))) };
}
__nm_Tstrata_types_EntityKind::C13 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("notice-template"))) };
}
__nm_Tstrata_types_EntityKind::C14 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("token"))) };
}
__nm_Tstrata_types_EntityKind::C15 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("trigger"))) };
}
__nm_Tstrata_types_EntityKind::C16 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("automation"))) };
}
__nm_Tstrata_types_EntityKind::C17 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("operation"))) };
}
__nm_Tstrata_types_EntityKind::C18 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("ui-element"))) };
}
__nm_Tstrata_types_EntityKind::C19 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("hold-rule"))) };
}
__nm_Tstrata_types_EntityKind::C20 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("separation"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_EntityRef_07448af9(mut a0: Tstrata_types_EntityRef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_EntityKind_855dc9bb(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("kind"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("id"), t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

pub fn k_strata_kernel_json_types_Expression_a0487e84(mut a0: Tstrata_types_Expression) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_HeldOperationId_2993dcf3(mut a0: Tstrata_types_HeldOperationId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_HeldOperation_96f3ea5c(mut a0: Tstrata_types_HeldOperation) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_f944c8a9 = Tstd_Option_f944c8a9::__nm_zero();
let mut v_6: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_30: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_35: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: u64 = 0u64;
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_46: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_49: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_50: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_51: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_54: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_55: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_56: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_57: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_58: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_59: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_60: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_61: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_64: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_65: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_66: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_67: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_68: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_69: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_70: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_71: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_72: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_HeldOperationId_2993dcf3(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_f944c8a9::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_f944c8a9::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_HoldRuleId_6134bcf7(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("rule"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = a0.f_2.clone();
t_13 = k_strata_kernel_json_types_CapabilityName_a23e3d7f(t_12);
x_14 = k_std_map_insert_a965dc39_u(t_11, x_10, Arc::<str>::from("approver"), t_13);
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = a0.f_3.clone();
t_17 = k_strata_kernel_json_types_HeldChange_dcea72e7(t_16);
x_18 = k_std_map_insert_a965dc39_u(t_15, x_14, Arc::<str>::from("change"), t_17);
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_json_types_PrincipalId_5e3136ca(t_20);
x_22 = k_std_map_insert_a965dc39_u(t_19, x_18, Arc::<str>::from("requester"), t_21);
t_23 = a0.f_5.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_27 = x_22;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_24 = __f0.clone();
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_24);
r_27 = k_std_map_insert_a965dc39_u(t_25, x_22, Arc::<str>::from("on_behalf_of"), t_26);
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_30 = a0.f_6.clone();
t_31 = k_strata_kernel_json_types_Timestamp_85bf3549(t_30);
x_32 = k_std_map_insert_a965dc39_u(t_29, x_28, Arc::<str>::from("filed_at"), t_31);
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = a0.f_7.clone();
t_35 = k_strata_kernel_json_types_Timestamp_85bf3549(t_34);
x_36 = k_std_map_insert_a965dc39_u(t_33, x_32, Arc::<str>::from("expires_at"), t_35);
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = a0.f_8.clone();
t_39 = k_strata_kernel_json_str_a5e0b490(t_38);
x_40 = k_std_map_insert_a965dc39_u(t_37, x_36, Arc::<str>::from("input_hash"), t_39);
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = a0.f_9.clone();
t_43 = k_strata_kernel_json_u64_08c95e84(t_42);
x_44 = k_std_map_insert_a965dc39_u(t_41, x_40, Arc::<str>::from("revision"), t_43);
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_46 = a0.f_10.clone();
t_47 = k_strata_kernel_json_types_HoldState_0e014b70(t_46);
x_48 = k_std_map_insert_a965dc39_u(t_45, x_44, Arc::<str>::from("state"), t_47);
t_49 = a0.f_11.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_53 = x_48;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_50 = __f0.clone();
t_51 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_52 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_50);
r_53 = k_std_map_insert_a965dc39_u(t_51, x_48, Arc::<str>::from("decided_by"), t_52);
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
t_55 = a0.f_12.clone();
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_59 = x_54;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_56 = __f0.clone();
t_57 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_58 = k_strata_kernel_json_types_Timestamp_85bf3549(v_56);
r_59 = k_std_map_insert_a965dc39_u(t_57, x_54, Arc::<str>::from("decided_at"), t_58);
}
_ => {
__nm_trap();
}
}
}
x_60 = r_59;
t_61 = a0.f_13.clone();
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_65 = x_60;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_62 = __f0.clone();
t_63 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_json_str_a5e0b490(v_62);
r_65 = k_std_map_insert_a965dc39_u(t_63, x_60, Arc::<str>::from("reason"), t_64);
}
_ => {
__nm_trap();
}
}
}
x_66 = r_65;
t_67 = a0.f_14.clone();
{ let __nm_s = t_67;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_71 = x_66;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_68 = __f0.clone();
t_69 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_70 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_68);
r_71 = k_std_map_insert_a965dc39_u(t_69, x_66, Arc::<str>::from("agent"), t_70);
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_72)) };
}

pub fn k_strata_kernel_json_types_HoldRuleId_6134bcf7(mut a0: Tstrata_types_HoldRuleId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_HoldRule_855bc25d(mut a0: Tstrata_types_HoldRule) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_HoldRuleId_6134bcf7(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_HoldTarget_6ce391d7(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("target"), t_11);
t_13 = a0.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_types_Expr_91450e05(v_14);
r_17 = k_std_map_insert_a965dc39_u(t_15, x_12, Arc::<str>::from("when"), t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_json_types_CapabilityName_a23e3d7f(t_20);
x_22 = k_std_map_insert_a965dc39_u(t_19, x_18, Arc::<str>::from("approver"), t_21);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_22)) };
}

pub fn k_strata_kernel_json_types_HoldState_0e014b70(mut a0: Tstrata_types_HoldState) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_HoldState::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("pending"))) };
}
__nm_Tstrata_types_HoldState::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("applied"))) };
}
__nm_Tstrata_types_HoldState::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("rejected"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_HoldTarget_6ce391d7(mut a0: Tstrata_types_HoldTarget) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_18: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, Arc::<str>::from("operation"), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Operation"), t_7);
r_27 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = k_std_map_empty_0cbb3f3c();
x_12 = k_std_map_empty_0cbb3f3c();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_RoleId_1a2b3752(v_9);
x_15 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("role"), t_14);
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_10, t_11, Arc::<str>::from("Role"), t_16);
r_27 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = k_std_map_empty_0cbb3f3c();
x_21 = k_std_map_empty_0cbb3f3c();
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_json_types_SettingId_1233f38a(v_18);
x_24 = k_std_map_insert_a965dc39_u(t_22, x_21, Arc::<str>::from("setting"), t_23);
t_25 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_24)) };
t_26 = k_std_map_insert_a965dc39_u(t_19, t_20, Arc::<str>::from("Setting"), t_25);
r_27 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_26)) };
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

pub fn k_strata_kernel_json_types_InstalledProduc_38ad39d5(mut a0: Tstrata_types_InstalledProduct) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstd_Option_eecd993a = Tstd_Option_eecd993a::__nm_zero();
let mut v_10: Tstrata_types_PlatformCompat = Tstrata_types_PlatformCompat::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_EntityRef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_types_Json>);
let mut t_17: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_20: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_21: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_ProductId_f7debfd3(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("product"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("version"), t_7);
t_9 = a0.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_eecd993a::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_eecd993a::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_PlatformCompat_9ce0fcae(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_8, Arc::<str>::from("platform"), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = { (Arc::new(move |_a0: Tstrata_types_EntityRef| -> Tstrata_types_Json { k_strata_kernel_json_types_EntityRef_07448af9(_a0) }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_types_Json>) };
t_17 = a0.f_3.clone();
t_18 = k_strata_kernel_json_array_b42372ea_u(t_16, t_17);
x_19 = k_std_map_insert_a965dc39_u(t_15, x_14, Arc::<str>::from("owns"), t_18);
t_20 = a0.f_4.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_5fb31810::C0 => {
r_24 = x_19;
}
__nm_Tstd_Option_5fb31810::C1(__f0) => {
v_21 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_json_types_SchemaVersion_8fb9bf5b(v_21);
r_24 = k_std_map_insert_a965dc39_u(t_22, x_19, Arc::<str>::from("schema_version"), t_23);
}
_ => {
__nm_trap();
}
}
}
x_25 = r_24;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_25)) };
}

pub fn k_strata_kernel_json_types_LedgerAccount_bf28ea76(mut a0: Tstrata_types_LedgerAccount) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_6: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: u64 = 0u64;
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Arc<dyn Fn(Tstrata_types_LedgerPeriodTotal) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerPeriodTotal| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPeriodTotal) -> Tstrata_types_Json>);
let mut t_33: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut t_34: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_36: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut v_37: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_39: Arc<dyn Fn(Tstrata_types_LedgerBucket) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerBucket| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerBucket) -> Tstrata_types_Json>);
let mut t_40: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_43: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_46: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_47: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_LedgerAccountId_d0f590bd(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("account"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_LedgerOwner_9fcaea3f(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("owner"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = a0.f_2.clone();
t_13 = k_strata_kernel_json_types_LedgerUnit_249374ef(t_12);
x_14 = k_std_map_insert_a965dc39_u(t_11, x_10, Arc::<str>::from("unit"), t_13);
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = a0.f_3.clone();
t_17 = k_strata_kernel_json_types_LedgerScope_03c7b463(t_16);
x_18 = k_std_map_insert_a965dc39_u(t_15, x_14, Arc::<str>::from("scope"), t_17);
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(t_20);
x_22 = k_std_map_insert_a965dc39_u(t_19, x_18, Arc::<str>::from("balance"), t_21);
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_24 = a0.f_5.clone();
t_25 = k_strata_kernel_json_u64_08c95e84(t_24);
x_26 = k_std_map_insert_a965dc39_u(t_23, x_22, Arc::<str>::from("last_sequence"), t_25);
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = a0.f_6.clone();
t_29 = k_strata_kernel_json_types_Timestamp_85bf3549(t_28);
x_30 = k_std_map_insert_a965dc39_u(t_27, x_26, Arc::<str>::from("opened_at"), t_29);
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = { (Arc::new(move |_a0: Tstrata_types_LedgerPeriodTotal| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPeriodTotal) -> Tstrata_types_Json>) };
t_33 = a0.f_7.clone();
t_34 = k_strata_kernel_json_array_d5c5f0b0_u(t_32, t_33);
x_35 = k_std_map_insert_a965dc39_u(t_31, x_30, Arc::<str>::from("periods"), t_34);
t_36 = a0.f_8.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_3b775134::C0 => {
r_41 = x_35;
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
v_37 = __f0.clone();
t_38 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_39 = { (Arc::new(move |_a0: Tstrata_types_LedgerBucket| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerBucket_8697a800(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerBucket) -> Tstrata_types_Json>) };
t_40 = k_strata_kernel_json_array_1b77d195_u(t_39, v_37);
r_41 = k_std_map_insert_a965dc39_u(t_38, x_35, Arc::<str>::from("buckets"), t_40);
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
t_43 = a0.f_9.clone();
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_47 = x_42;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_46 = k_strata_kernel_json_str_a5e0b490(v_44);
r_47 = k_std_map_insert_a965dc39_u(t_45, x_42, Arc::<str>::from("head_hash"), t_46);
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_48)) };
}

pub fn k_strata_kernel_json_types_LedgerBucket_8697a800(mut a0: Tstrata_types_LedgerBucket) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: u64 = 0u64;
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_Timestamp_85bf3549(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("period_start"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_u64_08c95e84(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("remaining"), t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

pub fn k_strata_kernel_json_types_LedgerDeclarati_04d04c53(mut a0: Tstrata_types_LedgerDeclarations) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>);
let mut t_3: Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerUnitDecl| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_Json>);
let mut t_4: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_Json>);
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerPoolDecl| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_Json>);
let mut t_10: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstrata_types_Json>);
let mut t_15: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerUnit_249374ef(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnitDecl| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerUnitDecl_81d3c2c1(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_Json>) };
t_4 = a0.f_0.clone();
t_5 = k_strata_kernel_json_map_99aa09fc_u(t_2, t_3, t_4);
x_6 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("units"), t_5);
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerPoolName_3dad6675(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_Json>) };
t_9 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolDecl| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerPoolDecl_717cf79b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_Json>) };
t_10 = a0.f_1.clone();
t_11 = k_strata_kernel_json_map_d7103070_u(t_8, t_9, t_10);
x_12 = k_std_map_insert_a965dc39_u(t_7, x_6, Arc::<str>::from("pools"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerLimit_529a8119(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstrata_types_Json>) };
t_15 = a0.f_2.clone();
t_16 = k_strata_kernel_json_array_2469ccc9_u(t_14, t_15);
x_17 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("limits"), t_16);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_17)) };
}

pub fn k_strata_kernel_json_types_LedgerEntry_31f45675(mut a0: Tstrata_types_LedgerEntry) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: u64 = 0u64;
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_32: u64 = 0u64;
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_40: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_43: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_46: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_47: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_49: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_54: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_LedgerAccountId_d0f590bd(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("account"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_u64_08c95e84(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("sequence"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("amount"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_str_a5e0b490(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("idempotency_key"), t_15);
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_json_str_a5e0b490(t_18);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, Arc::<str>::from("reason"), t_19);
t_21 = a0.f_5.clone();
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_25 = x_20;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_22 = __f0.clone();
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_24 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_22);
r_25 = k_std_map_insert_a965dc39_u(t_23, x_20, Arc::<str>::from("caused_by"), t_24);
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = a0.f_6.clone();
t_29 = k_strata_kernel_json_types_Timestamp_85bf3549(t_28);
x_30 = k_std_map_insert_a965dc39_u(t_27, x_26, Arc::<str>::from("at"), t_29);
t_31 = a0.f_7.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_35 = x_30;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_32 = __f0.clone();
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = k_strata_kernel_json_u64_08c95e84(v_32);
r_35 = k_std_map_insert_a965dc39_u(t_33, x_30, Arc::<str>::from("corrects"), t_34);
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
t_37 = a0.f_8.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_41 = x_36;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_38 = __f0.clone();
t_39 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_str_a5e0b490(v_38);
r_41 = k_std_map_insert_a965dc39_u(t_39, x_36, Arc::<str>::from("transaction"), t_40);
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
t_43 = a0.f_9.clone();
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_47 = x_42;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_46 = k_strata_kernel_json_str_a5e0b490(v_44);
r_47 = k_std_map_insert_a965dc39_u(t_45, x_42, Arc::<str>::from("previous_hash"), t_46);
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
t_49 = a0.f_10.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_53 = x_48;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_50 = __f0.clone();
t_51 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_52 = k_strata_kernel_json_str_a5e0b490(v_50);
r_53 = k_std_map_insert_a965dc39_u(t_51, x_48, Arc::<str>::from("hash"), t_52);
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_54)) };
}

pub fn k_strata_kernel_json_types_LedgerExpiry_b064d939(mut a0: Tstrata_types_LedgerExpiry) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: u32 = 0u32;
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_LedgerPeriod_d7e465da(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("period"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_u32_b573195b(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("periods"), t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

pub fn k_strata_kernel_json_types_LedgerLimit_529a8119(mut a0: Tstrata_types_LedgerLimit) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_6: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_12: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_18: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_24: u64 = 0u64;
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut v_30: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_35: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_36: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_42: u8 = 0u8;
let mut t_43: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_LedgerUnit_249374ef(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("unit"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_LedgerOwner_9fcaea3f(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("owner"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = a0.f_2.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_15 = x_10;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(v_12);
r_15 = k_std_map_insert_a965dc39_u(t_13, x_10, Arc::<str>::from("floor"), t_14);
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
t_17 = a0.f_3.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_21 = x_16;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(v_18);
r_21 = k_std_map_insert_a965dc39_u(t_19, x_16, Arc::<str>::from("cap"), t_20);
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
t_23 = a0.f_4.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_27 = x_22;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_24 = __f0.clone();
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_u64_08c95e84(v_24);
r_27 = k_std_map_insert_a965dc39_u(t_25, x_22, Arc::<str>::from("period_cap"), t_26);
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
t_29 = a0.f_5.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_33 = x_28;
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_30 = __f0.clone();
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = k_strata_kernel_json_types_LedgerPeriod_d7e465da(v_30);
r_33 = k_std_map_insert_a965dc39_u(t_31, x_28, Arc::<str>::from("period"), t_32);
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
t_35 = a0.f_6.clone();
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_39 = x_34;
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_36 = __f0.clone();
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_json_types_LedgerScope_03c7b463(v_36);
r_39 = k_std_map_insert_a965dc39_u(t_37, x_34, Arc::<str>::from("scope"), t_38);
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
t_41 = a0.f_7.clone();
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_45 = x_40;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_44 = k_strata_kernel_json_bool_34b91b0e(v_42);
r_45 = k_std_map_insert_a965dc39_u(t_43, x_40, Arc::<str>::from("additions_only"), t_44);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_46)) };
}

pub fn k_strata_kernel_json_types_LedgerPeriodTot_0b24d03a(mut a0: Tstrata_types_LedgerPeriodTotal) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: u64 = 0u64;
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_LedgerPeriod_d7e465da(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("period"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_Timestamp_85bf3549(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("start"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_u64_08c95e84(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("credits"), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_LedgerPeriod_d7e465da(mut a0: Tstrata_types_LedgerPeriod) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("hour"))) };
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("day"))) };
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("week"))) };
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("month"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_LedgerPoolDecl_717cf79b(mut a0: Tstrata_types_LedgerPoolDecl) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstd_Option_be921c6a = Tstd_Option_be921c6a::__nm_zero();
let mut v_10: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_LedgerPoolName_3dad6675(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("pool"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("description"), t_7);
t_9 = a0.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_be921c6a::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_LedgerPoolName_3dad6675(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_8, Arc::<str>::from("parent"), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_14)) };
}

pub fn k_strata_kernel_json_types_LedgerState_01c146f8(mut a0: Tstrata_types_LedgerState) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_3: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstrata_types_Json>);
let mut t_4: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json>);
let mut t_10: Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_LedgerEntry>>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Json>);
let mut t_11: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_15: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstrata_types_Json>);
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerAccount_bf28ea76(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstrata_types_Json>) };
t_4 = a0.f_0.clone();
t_5 = k_strata_kernel_json_map_dd8c1396_u(t_2, t_3, t_4);
x_6 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("accounts"), t_5);
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_9 = { (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerEntry_31f45675(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json>) };
t_10 = k_strata_kernel_json_array_65029e43(t_9);
t_11 = a0.f_1.clone();
t_12 = k_strata_kernel_json_map_8b013ffe_u(t_8, t_10, t_11);
x_13 = k_std_map_insert_a965dc39_u(t_7, x_6, Arc::<str>::from("entries"), t_12);
t_14 = a0.f_2.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_19 = x_13;
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerLimit_529a8119(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstrata_types_Json>) };
t_18 = k_strata_kernel_json_array_2469ccc9_u(t_17, v_15);
r_19 = k_std_map_insert_a965dc39_u(t_16, x_13, Arc::<str>::from("limits"), t_18);
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
}

pub fn k_strata_kernel_json_types_LedgerTransferL_84b62bdf(mut a0: Tstrata_types_LedgerTransferLimits) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_2: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_8: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = a0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_5 = x_0;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_2 = __f0.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(v_2);
r_5 = k_std_map_insert_a965dc39_u(t_3, x_0, Arc::<str>::from("min"), t_4);
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
t_7 = a0.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_11 = x_6;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_8 = __f0.clone();
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(v_8);
r_11 = k_std_map_insert_a965dc39_u(t_9, x_6, Arc::<str>::from("max"), t_10);
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_LedgerUnitDecl_81d3c2c1(mut a0: Tstrata_types_LedgerUnitDecl) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut v_10: Tstrata_types_LedgerExpiry = Tstrata_types_LedgerExpiry::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Tstd_Option_eb0c804e = Tstd_Option_eb0c804e::__nm_zero();
let mut v_16: Tstrata_types_LedgerTransferLimits = Tstrata_types_LedgerTransferLimits::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_LedgerUnit_249374ef(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("unit"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("description"), t_7);
t_9 = a0.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_28ed1865::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_LedgerExpiry_b064d939(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_8, Arc::<str>::from("expiry"), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = a0.f_3.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_eb0c804e::C0 => {
r_19 = x_14;
}
__nm_Tstd_Option_eb0c804e::C1(__f0) => {
v_16 = __f0.clone();
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_json_types_LedgerTransferL_84b62bdf(v_16);
r_19 = k_std_map_insert_a965dc39_u(t_17, x_14, Arc::<str>::from("transfer"), t_18);
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
}

pub fn k_strata_kernel_json_types_MailTemplateDec_9c24554f(mut a0: Tstrata_types_MailTemplateDecl) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_StructuredBlocks = Tstrata_types_StructuredBlocks::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_TemplateId_9996230d(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("template"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("subject"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_StructuredBlock_edec1b84(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("body"), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_NoticeTemplateD_3716bb57(mut a0: Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_StructuredBlocks = Tstrata_types_StructuredBlocks::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_TemplateId_9996230d(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("template"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("title"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_StructuredBlock_edec1b84(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("body"), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_PlatformCompat_9ce0fcae(mut a0: Tstrata_types_PlatformCompat) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("min"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_str_a5e0b490(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("below"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_10)) };
}

pub fn k_strata_kernel_json_types_ProductId_f7debfd3(mut a0: Tstrata_types_ProductId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_Record_092b550b(mut a0: Tstrata_types_Record) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: u64 = 0u64;
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>);
let mut t_15: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_28: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_RecordId_5bd2d2d8(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("object"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_u64_08c95e84(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("version"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { k_strata_kernel_json_types_PrincipalId_5e3136ca(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_option_a17bb4f0_u(t_14, t_15);
x_17 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("created_by"), t_16);
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_json_types_Timestamp_85bf3549(t_19);
x_21 = k_std_map_insert_a965dc39_u(t_18, x_17, Arc::<str>::from("created_at"), t_20);
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = a0.f_5.clone();
t_24 = k_strata_kernel_json_types_Timestamp_85bf3549(t_23);
x_25 = k_std_map_insert_a965dc39_u(t_22, x_21, Arc::<str>::from("updated_at"), t_24);
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_28 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_29 = a0.f_6.clone();
t_30 = k_strata_kernel_json_map_f46d41b6_u(t_27, t_28, t_29);
x_31 = k_std_map_insert_a965dc39_u(t_26, x_25, Arc::<str>::from("fields"), t_30);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_31)) };
}

pub fn k_strata_kernel_json_types_ScopedRole_29984c8b(mut a0: Tstrata_types_ScopedRole) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_PrincipalId_5e3136ca(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("principal"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_RoleId_1a2b3752(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("role"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("object"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_types_Expr_91450e05(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("scope"), t_15);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

pub fn k_strata_kernel_json_types_SeparationDef_1da36d58(mut a0: Tstrata_types_SeparationDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_SeparationId_af17e700(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_CapabilityName_a23e3d7f(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("left"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("left_duty"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_types_CapabilityName_a23e3d7f(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("right"), t_15);
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_json_str_a5e0b490(t_18);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, Arc::<str>::from("right_duty"), t_19);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
}

pub fn k_strata_kernel_json_types_SeparationId_af17e700(mut a0: Tstrata_types_SeparationId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_SettingAllowed_7374c357(mut a0: Tstrata_types_SettingAllowed) -> Tstrata_types_Json {
let mut v_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_10: i64 = 0i64;
let mut v_11: i64 = 0i64;
let mut t_12: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SettingAllowed::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_6 = k_strata_kernel_json_array_36516a42_u(t_5, v_0);
x_7 = k_std_map_insert_a965dc39_u(t_4, x_3, Arc::<str>::from("values"), t_6);
t_8 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_7)) };
t_9 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("closed"), t_8);
r_32 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_9)) };
}
__nm_Tstrata_types_SettingAllowed::C1(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
t_12 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_13 = k_std_map_empty_0cbb3f3c();
x_14 = k_std_map_empty_0cbb3f3c();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_i64_7274323c(v_10);
x_17 = k_std_map_insert_a965dc39_u(t_15, x_14, Arc::<str>::from("min"), t_16);
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_json_i64_7274323c(v_11);
x_20 = k_std_map_insert_a965dc39_u(t_18, x_17, Arc::<str>::from("max"), t_19);
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
t_22 = k_std_map_insert_a965dc39_u(t_12, t_13, Arc::<str>::from("range"), t_21);
r_32 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_22)) };
}
__nm_Tstrata_types_SettingAllowed::C2(__f0) => {
v_23 = __f0.clone();
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = k_std_map_empty_0cbb3f3c();
x_26 = k_std_map_empty_0cbb3f3c();
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_23);
x_29 = k_std_map_insert_a965dc39_u(t_27, x_26, Arc::<str>::from("object"), t_28);
t_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_29)) };
t_31 = k_std_map_insert_a965dc39_u(t_24, t_25, Arc::<str>::from("reference"), t_30);
r_32 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_31)) };
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

pub fn k_strata_kernel_json_types_SettingDef_114f3860(mut a0: Tstrata_types_SettingDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstrata_types_Json>);
let mut t_19: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut v_23: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_28: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut v_29: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_30: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_34: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_37: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_40: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut v_41: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
let mut t_42: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_SettingId_1233f38a(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_SettingType_034730a4(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("type"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_types_Value_9f8198f0(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("default"), t_15);
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Tstrata_types_Json { k_strata_kernel_json_types_SettingLevel_3fd15606(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstrata_types_Json>) };
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_json_set_1109a5ec_u(t_18, t_19);
x_21 = k_std_map_insert_a965dc39_u(t_17, x_16, Arc::<str>::from("levels"), t_20);
t_22 = a0.f_5.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_0a901e80::C0 => {
r_26 = x_21;
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
v_23 = __f0.clone();
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = k_strata_kernel_json_types_SettingLevel_3fd15606(v_23);
r_26 = k_std_map_insert_a965dc39_u(t_24, x_21, Arc::<str>::from("locked_by"), t_25);
}
_ => {
__nm_trap();
}
}
}
x_27 = r_26;
t_28 = a0.f_6.clone();
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_3c059af0::C0 => {
r_32 = x_27;
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
v_29 = __f0.clone();
t_30 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_31 = k_strata_kernel_json_types_ProductId_f7debfd3(v_29);
r_32 = k_std_map_insert_a965dc39_u(t_30, x_27, Arc::<str>::from("area"), t_31);
}
_ => {
__nm_trap();
}
}
}
x_33 = r_32;
t_34 = a0.f_7.clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_38 = x_33;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_35 = __f0.clone();
t_36 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_37 = k_strata_kernel_json_str_a5e0b490(v_35);
r_38 = k_std_map_insert_a965dc39_u(t_36, x_33, Arc::<str>::from("description"), t_37);
}
_ => {
__nm_trap();
}
}
}
x_39 = r_38;
t_40 = a0.f_8.clone();
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Option_94b86190::C0 => {
r_44 = x_39;
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
v_41 = __f0.clone();
t_42 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_43 = k_strata_kernel_json_types_SettingAllowed_7374c357(v_41);
r_44 = k_std_map_insert_a965dc39_u(t_42, x_39, Arc::<str>::from("allowed"), t_43);
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_45)) };
}

pub fn k_strata_kernel_json_types_SettingOverride_baaa2e05(mut a0: Tstrata_types_SettingOverride) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: u64 = 0u64;
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_SettingId_1233f38a(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("setting"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_SettingLevel_3fd15606(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("level"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("subject"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_types_Value_9f8198f0(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("value"), t_15);
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_json_u64_08c95e84(t_18);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, Arc::<str>::from("revision"), t_19);
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = a0.f_5.clone();
t_23 = k_strata_kernel_json_types_PrincipalId_5e3136ca(t_22);
x_24 = k_std_map_insert_a965dc39_u(t_21, x_20, Arc::<str>::from("set_by"), t_23);
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = a0.f_6.clone();
t_27 = k_strata_kernel_json_types_Timestamp_85bf3549(t_26);
x_28 = k_std_map_insert_a965dc39_u(t_25, x_24, Arc::<str>::from("set_at"), t_27);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_28)) };
}

pub fn k_strata_kernel_json_types_SettingType_034730a4(mut a0: Tstrata_types_SettingType) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_SettingValues_84d3cfc5(mut a0: Tstrata_types_SettingValues) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_3: Arc<dyn Fn(Tstrata_types_SettingOverride) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SettingOverride| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingOverride) -> Tstrata_types_Json>);
let mut t_4: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Json>);
let mut t_9: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_10: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_SettingOverride| -> Tstrata_types_Json { k_strata_kernel_json_types_SettingOverride_baaa2e05(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingOverride) -> Tstrata_types_Json>) };
t_4 = a0.f_0.clone();
t_5 = k_strata_kernel_json_map_b6153c7a_u(t_2, t_3, t_4);
x_6 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("overrides"), t_5);
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Tstrata_types_Json { k_strata_kernel_json_types_SettingId_1233f38a(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Json>) };
t_9 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_10 = a0.f_1.clone();
t_11 = k_strata_kernel_json_map_6fc1ca34_u(t_8, t_9, t_10);
x_12 = k_std_map_insert_a965dc39_u(t_7, x_6, Arc::<str>::from("revisions"), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_StepRetry_d12ab9b3(mut a0: Tstrata_types_StepRetry) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: u32 = 0u32;
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut v_6: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut v_12: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_u32_b573195b(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("attempts"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_DurationMs_3a466b6a(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("first_delay"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = a0.f_2.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_15 = x_10;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_DurationMs_3a466b6a(v_12);
r_15 = k_std_map_insert_a965dc39_u(t_13, x_10, Arc::<str>::from("max_delay"), t_14);
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

pub fn k_strata_kernel_json_types_StructuredBlock_edec1b84(mut a0: Tstrata_types_StructuredBlocks) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_SummaryCount_7b88332b(mut a0: Tstrata_types_SummaryCount) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: i64 = 0i64;
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_Value_9f8198f0(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("value"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_i64_7274323c(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("count"), t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

pub fn k_strata_kernel_json_types_SummaryGroup_b3b28b43(mut a0: Tstrata_types_SummaryGroup) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_3: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: i64 = 0i64;
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: i64 = 0i64;
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Tstrata_types_SummaryCount) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SummaryCount| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryCount) -> Tstrata_types_Json>);
let mut t_20: Arc<Vec<Tstrata_types_SummaryCount>> = Arc::new(Vec::new());
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_3 = a0.f_0.clone();
t_4 = k_strata_kernel_json_array_36516a42_u(t_2, t_3);
x_5 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("key"), t_4);
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = a0.f_1.clone();
t_8 = k_strata_kernel_json_i64_7274323c(t_7);
x_9 = k_std_map_insert_a965dc39_u(t_6, x_5, Arc::<str>::from("count"), t_8);
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_i64_7274323c(t_11);
x_13 = k_std_map_insert_a965dc39_u(t_10, x_9, Arc::<str>::from("valued"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_str_a5e0b490(t_15);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("sum"), t_16);
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_SummaryCount| -> Tstrata_types_Json { k_strata_kernel_json_types_SummaryCount_7b88332b(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryCount) -> Tstrata_types_Json>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_json_array_3bc20e29_u(t_19, t_20);
x_22 = k_std_map_insert_a965dc39_u(t_18, x_17, Arc::<str>::from("values"), t_21);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_22)) };
}

pub fn k_strata_kernel_json_types_SummaryState_ce10c7fe(mut a0: Tstrata_types_SummaryState) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_11: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstrata_types_Json>);
let mut t_12: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_SchemaVersion_8fb9bf5b(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("version"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_bool_34b91b0e(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("ready"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_11 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstrata_types_Json { k_strata_kernel_json_types_SummaryGroup_b3b28b43(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstrata_types_Json>) };
t_12 = a0.f_2.clone();
t_13 = k_strata_kernel_json_map_8c8a3c50_u(t_10, t_11, t_12);
x_14 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("groups"), t_13);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_14)) };
}

pub fn k_strata_kernel_json_types_TenantSchema_3b2bf19f(mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>);
let mut t_7: Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ObjectTypeDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Tstrata_types_Json>);
let mut t_8: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_13: Arc<dyn Fn(Tstrata_types_RoleDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleDef) -> Tstrata_types_Json>);
let mut t_14: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut v_18: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_21: Arc<dyn Fn(Tstrata_types_Permission) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Permission| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Permission) -> Tstrata_types_Json>);
let mut t_22: Arc<dyn Fn(Arc<Vec<Tstrata_types_Permission>>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Permission>>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Permission>>) -> Tstrata_types_Json>);
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut v_27: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>);
let mut t_30: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>);
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_34: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut v_35: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_36: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_37: Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstrata_types_Json>);
let mut t_38: Arc<dyn Fn(Tstrata_types_InvitationDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_InvitationDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationDef) -> Tstrata_types_Json>);
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_42: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_43: Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstrata_types_Json>);
let mut t_44: Arc<dyn Fn(Tstrata_types_PolicyDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> Tstrata_types_Json>);
let mut t_45: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_46: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_47: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_48: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_49: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstrata_types_Json>);
let mut t_50: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_WorkflowDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> Tstrata_types_Json>);
let mut t_51: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_52: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_54: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_55: Arc<dyn Fn(Tstrata_types_QueryId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Tstrata_types_Json>);
let mut t_56: Arc<dyn Fn(Tstrata_types_QueryDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_QueryDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryDef) -> Tstrata_types_Json>);
let mut t_57: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_58: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_59: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_60: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_61: Arc<dyn Fn(Tstrata_types_ViewId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Tstrata_types_Json>);
let mut t_62: Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ViewDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstrata_types_Json>);
let mut t_63: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_64: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_65: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_66: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_67: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_68: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_69: Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstrata_types_Json>);
let mut t_70: Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TriggerDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Json>);
let mut t_71: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_72: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_73: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_74: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_75: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_76: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_77: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstrata_types_Json>);
let mut t_78: Arc<dyn Fn(Tstrata_types_AutomationDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_AutomationDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AutomationDef) -> Tstrata_types_Json>);
let mut t_79: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_80: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_81: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_82: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_83: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_84: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_85: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstrata_types_Json>);
let mut t_86: Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json>);
let mut t_87: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_88: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_89: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_90: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut v_91: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_92: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_93: Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Json>);
let mut t_94: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_Json>);
let mut t_95: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_96: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_97: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_98: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut v_99: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_100: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_101: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstrata_types_Json>);
let mut t_102: Arc<dyn Fn(Tstrata_types_CapabilityDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_CapabilityDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityDef) -> Tstrata_types_Json>);
let mut t_103: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_104: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_105: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_106: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_107: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_108: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_109: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_110: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_111: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_112: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_113: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_114: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_115: Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstrata_types_Json>);
let mut t_116: Arc<dyn Fn(Tstrata_types_MailTemplateDecl) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_MailTemplateDecl| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_MailTemplateDecl) -> Tstrata_types_Json>);
let mut t_117: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_118: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_119: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_120: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_121: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_122: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_123: Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstrata_types_Json>);
let mut t_124: Arc<dyn Fn(Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_NoticeTemplateDecl| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_Json>);
let mut t_125: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_126: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_127: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_128: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut v_129: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_130: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_131: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_132: Arc<dyn Fn(Tstrata_types_TokenDecl) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TokenDecl| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TokenDecl) -> Tstrata_types_Json>);
let mut t_133: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_134: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_135: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_136: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut v_137: Tstd_Map_876041ad = Tstd_Map_876041ad::__nm_zero();
let mut t_138: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_139: Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ProductId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_Json>);
let mut t_140: Arc<dyn Fn(Tstrata_types_InstalledProduct) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_InstalledProduct| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InstalledProduct) -> Tstrata_types_Json>);
let mut t_141: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_142: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_143: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_144: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut v_145: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut t_146: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_147: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_148: Arc<dyn Fn(Tstrata_types_UiElement) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_UiElement| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiElement) -> Tstrata_types_Json>);
let mut t_149: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_150: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_151: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_152: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut v_153: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_154: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_155: Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_Json>);
let mut t_156: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_157: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_158: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_159: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut v_160: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_161: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_162: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_HoldRuleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstrata_types_Json>);
let mut t_163: Arc<dyn Fn(Tstrata_types_HoldRule) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_HoldRule| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HoldRule) -> Tstrata_types_Json>);
let mut t_164: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_165: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_166: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_167: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_168: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_169: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_170: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstrata_types_Json>);
let mut t_171: Arc<dyn Fn(Tstrata_types_HeldOperation) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_HeldOperation| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> Tstrata_types_Json>);
let mut t_172: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_173: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_174: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_175: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut v_176: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_177: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_178: Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SeparationId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstrata_types_Json>);
let mut t_179: Arc<dyn Fn(Tstrata_types_SeparationDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SeparationDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationDef) -> Tstrata_types_Json>);
let mut t_180: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_181: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_182: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_SchemaVersion_8fb9bf5b(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("version"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeDef| -> Tstrata_types_Json { k_strata_kernel_json_types_ObjectTypeDef_f6ee81ec(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Tstrata_types_Json>) };
t_8 = a0.f_1.clone();
t_9 = k_strata_kernel_json_map_4b928bc1_u(t_6, t_7, t_8);
x_10 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("objects"), t_9);
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_13 = { (Arc::new(move |_a0: Tstrata_types_RoleDef| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleDef_f440e8b4(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleDef) -> Tstrata_types_Json>) };
t_14 = a0.f_2.clone();
t_15 = k_strata_kernel_json_map_28a7cdd7_u(t_12, t_13, t_14);
x_16 = k_std_map_insert_a965dc39_u(t_11, x_10, Arc::<str>::from("roles"), t_15);
t_17 = a0.f_3.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_d6ed177d::C0 => {
r_24 = x_16;
}
__nm_Tstd_Option_d6ed177d::C1(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_21 = { (Arc::new(move |_a0: Tstrata_types_Permission| -> Tstrata_types_Json { k_strata_kernel_json_types_Permission_dd9f90f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Permission) -> Tstrata_types_Json>) };
t_22 = k_strata_kernel_json_array_1531dde8(t_21);
t_23 = k_strata_kernel_json_map_b29fcc43_u(t_20, t_22, v_18);
r_24 = k_std_map_insert_a965dc39_u(t_19, x_16, Arc::<str>::from("role_permissions"), t_23);
}
_ => {
__nm_trap();
}
}
}
x_25 = r_24;
t_26 = a0.f_4.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_c530722e::C0 => {
r_32 = x_25;
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamId_a4d4d83e(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>) };
t_30 = { (Arc::new(move |_a0: Tstrata_types_TeamDef| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamDef_841579b8(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>) };
t_31 = k_strata_kernel_json_map_23c976a1_u(t_29, t_30, v_27);
r_32 = k_std_map_insert_a965dc39_u(t_28, x_25, Arc::<str>::from("teams"), t_31);
}
_ => {
__nm_trap();
}
}
}
x_33 = r_32;
t_34 = a0.f_5.clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_e14a480e::C0 => {
r_40 = x_33;
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
v_35 = __f0.clone();
t_36 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_37 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Tstrata_types_Json { k_strata_kernel_json_types_InvitationId_50323595(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstrata_types_Json>) };
t_38 = { (Arc::new(move |_a0: Tstrata_types_InvitationDef| -> Tstrata_types_Json { k_strata_kernel_json_types_InvitationDef_02e7b961(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationDef) -> Tstrata_types_Json>) };
t_39 = k_strata_kernel_json_map_a6fa6410_u(t_37, t_38, v_35);
r_40 = k_std_map_insert_a965dc39_u(t_36, x_33, Arc::<str>::from("invitations"), t_39);
}
_ => {
__nm_trap();
}
}
}
x_41 = r_40;
t_42 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_43 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Tstrata_types_Json { k_strata_kernel_json_types_PolicyId_29f515d4(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstrata_types_Json>) };
t_44 = { (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> Tstrata_types_Json { k_strata_kernel_json_types_PolicyDef_87dc27d2(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> Tstrata_types_Json>) };
t_45 = a0.f_6.clone();
t_46 = k_strata_kernel_json_map_5e2b9c74_u(t_43, t_44, t_45);
x_47 = k_std_map_insert_a965dc39_u(t_42, x_41, Arc::<str>::from("policies"), t_46);
t_48 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_49 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Tstrata_types_Json { k_strata_kernel_json_types_WorkflowId_7f9b853d(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstrata_types_Json>) };
t_50 = { (Arc::new(move |_a0: Tstrata_types_WorkflowDef| -> Tstrata_types_Json { k_strata_kernel_json_types_WorkflowDef_515469a8(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> Tstrata_types_Json>) };
t_51 = a0.f_7.clone();
t_52 = k_strata_kernel_json_map_0033c8be_u(t_49, t_50, t_51);
x_53 = k_std_map_insert_a965dc39_u(t_48, x_47, Arc::<str>::from("workflows"), t_52);
t_54 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_55 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Tstrata_types_Json { k_strata_kernel_json_types_QueryId_6a6741b9(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Tstrata_types_Json>) };
t_56 = { (Arc::new(move |_a0: Tstrata_types_QueryDef| -> Tstrata_types_Json { k_strata_kernel_json_types_QueryDef_bc83295c(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryDef) -> Tstrata_types_Json>) };
t_57 = a0.f_8.clone();
t_58 = k_strata_kernel_json_map_fec35c16_u(t_55, t_56, t_57);
x_59 = k_std_map_insert_a965dc39_u(t_54, x_53, Arc::<str>::from("queries"), t_58);
t_60 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_61 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Tstrata_types_Json { k_strata_kernel_json_types_ViewId_5a4298e2(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Tstrata_types_Json>) };
t_62 = { (Arc::new(move |_a0: Tstrata_types_ViewDef| -> Tstrata_types_Json { k_strata_kernel_json_types_ViewDef_b6f293f3(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstrata_types_Json>) };
t_63 = a0.f_9.clone();
t_64 = k_strata_kernel_json_map_c262ea03_u(t_61, t_62, t_63);
x_65 = k_std_map_insert_a965dc39_u(t_60, x_59, Arc::<str>::from("views"), t_64);
t_66 = a0.f_10.clone();
{ let __nm_s = t_66;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_72 = x_65;
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_67 = __f0.clone();
t_68 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_69 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Tstrata_types_Json { k_strata_kernel_json_types_TriggerId_a7b55356(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstrata_types_Json>) };
t_70 = { (Arc::new(move |_a0: Tstrata_types_TriggerDef| -> Tstrata_types_Json { k_strata_kernel_json_types_TriggerDef_fe0321c7(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Json>) };
t_71 = k_strata_kernel_json_map_01bc2135_u(t_69, t_70, v_67);
r_72 = k_std_map_insert_a965dc39_u(t_68, x_65, Arc::<str>::from("triggers"), t_71);
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
t_74 = a0.f_11.clone();
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_80 = x_73;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_75 = __f0.clone();
t_76 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_77 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Tstrata_types_Json { k_strata_kernel_json_types_WorkflowId_7f9b853d(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstrata_types_Json>) };
t_78 = { (Arc::new(move |_a0: Tstrata_types_AutomationDef| -> Tstrata_types_Json { k_strata_kernel_json_types_AutomationDef_647acb02(_a0) }) as Arc<dyn Fn(Tstrata_types_AutomationDef) -> Tstrata_types_Json>) };
t_79 = k_strata_kernel_json_map_34efe6c3_u(t_77, t_78, v_75);
r_80 = k_std_map_insert_a965dc39_u(t_76, x_73, Arc::<str>::from("automations"), t_79);
}
_ => {
__nm_trap();
}
}
}
x_81 = r_80;
t_82 = a0.f_12.clone();
{ let __nm_s = t_82;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_88 = x_81;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_83 = __f0.clone();
t_84 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_85 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_7d0fdbff(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstrata_types_Json>) };
t_86 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationDef| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_98c2ba6f(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json>) };
t_87 = k_strata_kernel_json_map_b7d19481_u(t_85, t_86, v_83);
r_88 = k_std_map_insert_a965dc39_u(t_84, x_81, Arc::<str>::from("operations"), t_87);
}
_ => {
__nm_trap();
}
}
}
x_89 = r_88;
t_90 = a0.f_13.clone();
{ let __nm_s = t_90;
match &*__nm_s.v {
__nm_Tstd_Option_d569fa66::C0 => {
r_96 = x_89;
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_91 = __f0.clone();
t_92 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_93 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Tstrata_types_Json { k_strata_kernel_json_types_SettingId_1233f38a(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Json>) };
t_94 = { (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_types_Json { k_strata_kernel_json_types_SettingDef_114f3860(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_Json>) };
t_95 = k_strata_kernel_json_map_45c71280_u(t_93, t_94, v_91);
r_96 = k_std_map_insert_a965dc39_u(t_92, x_89, Arc::<str>::from("settings"), t_95);
}
_ => {
__nm_trap();
}
}
}
x_97 = r_96;
t_98 = a0.f_14.clone();
{ let __nm_s = t_98;
match &*__nm_s.v {
__nm_Tstd_Option_036c948e::C0 => {
r_104 = x_97;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_99 = __f0.clone();
t_100 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_101 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Tstrata_types_Json { k_strata_kernel_json_types_CapabilityName_a23e3d7f(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstrata_types_Json>) };
t_102 = { (Arc::new(move |_a0: Tstrata_types_CapabilityDef| -> Tstrata_types_Json { k_strata_kernel_json_types_CapabilityDef_10567c1d(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityDef) -> Tstrata_types_Json>) };
t_103 = k_strata_kernel_json_map_a5a64abc_u(t_101, t_102, v_99);
r_104 = k_std_map_insert_a965dc39_u(t_100, x_97, Arc::<str>::from("capabilities"), t_103);
}
_ => {
__nm_trap();
}
}
}
x_105 = r_104;
t_106 = a0.f_15.clone();
{ let __nm_s = t_106;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_110 = x_105;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_107 = __f0.clone();
t_108 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_109 = k_strata_kernel_json_types_LedgerDeclarati_04d04c53(v_107);
r_110 = k_std_map_insert_a965dc39_u(t_108, x_105, Arc::<str>::from("ledger"), t_109);
}
_ => {
__nm_trap();
}
}
}
x_111 = r_110;
t_112 = a0.f_16.clone();
{ let __nm_s = t_112;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_118 = x_111;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_113 = __f0.clone();
t_114 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_115 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Tstrata_types_Json { k_strata_kernel_json_types_TemplateId_9996230d(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstrata_types_Json>) };
t_116 = { (Arc::new(move |_a0: Tstrata_types_MailTemplateDecl| -> Tstrata_types_Json { k_strata_kernel_json_types_MailTemplateDec_9c24554f(_a0) }) as Arc<dyn Fn(Tstrata_types_MailTemplateDecl) -> Tstrata_types_Json>) };
t_117 = k_strata_kernel_json_map_ef3e82d1_u(t_115, t_116, v_113);
r_118 = k_std_map_insert_a965dc39_u(t_114, x_111, Arc::<str>::from("mail_templates"), t_117);
}
_ => {
__nm_trap();
}
}
}
x_119 = r_118;
t_120 = a0.f_17.clone();
{ let __nm_s = t_120;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_126 = x_119;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_121 = __f0.clone();
t_122 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_123 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Tstrata_types_Json { k_strata_kernel_json_types_TemplateId_9996230d(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstrata_types_Json>) };
t_124 = { (Arc::new(move |_a0: Tstrata_types_NoticeTemplateDecl| -> Tstrata_types_Json { k_strata_kernel_json_types_NoticeTemplateD_3716bb57(_a0) }) as Arc<dyn Fn(Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_Json>) };
t_125 = k_strata_kernel_json_map_e003f43c_u(t_123, t_124, v_121);
r_126 = k_std_map_insert_a965dc39_u(t_122, x_119, Arc::<str>::from("notice_templates"), t_125);
}
_ => {
__nm_trap();
}
}
}
x_127 = r_126;
t_128 = a0.f_18.clone();
{ let __nm_s = t_128;
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_134 = x_127;
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
v_129 = __f0.clone();
t_130 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_131 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_132 = { (Arc::new(move |_a0: Tstrata_types_TokenDecl| -> Tstrata_types_Json { k_strata_kernel_json_types_TokenDecl_7346909c(_a0) }) as Arc<dyn Fn(Tstrata_types_TokenDecl) -> Tstrata_types_Json>) };
t_133 = k_strata_kernel_json_map_6bf8ce4b_u(t_131, t_132, v_129);
r_134 = k_std_map_insert_a965dc39_u(t_130, x_127, Arc::<str>::from("tokens"), t_133);
}
_ => {
__nm_trap();
}
}
}
x_135 = r_134;
t_136 = a0.f_19.clone();
{ let __nm_s = t_136;
match &*__nm_s.v {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_142 = x_135;
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
v_137 = __f0.clone();
t_138 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_139 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Tstrata_types_Json { k_strata_kernel_json_types_ProductId_f7debfd3(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Tstrata_types_Json>) };
t_140 = { (Arc::new(move |_a0: Tstrata_types_InstalledProduct| -> Tstrata_types_Json { k_strata_kernel_json_types_InstalledProduc_38ad39d5(_a0) }) as Arc<dyn Fn(Tstrata_types_InstalledProduct) -> Tstrata_types_Json>) };
t_141 = k_strata_kernel_json_map_7be6a3c4_u(t_139, t_140, v_137);
r_142 = k_std_map_insert_a965dc39_u(t_138, x_135, Arc::<str>::from("products"), t_141);
}
_ => {
__nm_trap();
}
}
}
x_143 = r_142;
t_144 = a0.f_20.clone();
{ let __nm_s = t_144;
match &*__nm_s.v {
__nm_Tstd_Option_edc7e578::C0 => {
r_150 = x_143;
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
v_145 = __f0.clone();
t_146 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_147 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_148 = { (Arc::new(move |_a0: Tstrata_types_UiElement| -> Tstrata_types_Json { k_strata_kernel_json_types_UiElement_1219f63d(_a0) }) as Arc<dyn Fn(Tstrata_types_UiElement) -> Tstrata_types_Json>) };
t_149 = k_strata_kernel_json_map_a2e5e392_u(t_147, t_148, v_145);
r_150 = k_std_map_insert_a965dc39_u(t_146, x_143, Arc::<str>::from("ui"), t_149);
}
_ => {
__nm_trap();
}
}
}
x_151 = r_150;
t_152 = a0.f_21.clone();
{ let __nm_s = t_152;
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_157 = x_151;
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_153 = __f0.clone();
t_154 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_155 = { (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> Tstrata_types_Json { k_strata_kernel_json_types_ScopedRole_29984c8b(_a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_Json>) };
t_156 = k_strata_kernel_json_array_0bc4c523_u(t_155, v_153);
r_157 = k_std_map_insert_a965dc39_u(t_154, x_151, Arc::<str>::from("scoped_roles"), t_156);
}
_ => {
__nm_trap();
}
}
}
x_158 = r_157;
t_159 = a0.f_22.clone();
{ let __nm_s = t_159;
match &*__nm_s.v {
__nm_Tstd_Option_ad3387a8::C0 => {
r_165 = x_158;
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_160 = __f0.clone();
t_161 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_162 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Tstrata_types_Json { k_strata_kernel_json_types_HoldRuleId_6134bcf7(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstrata_types_Json>) };
t_163 = { (Arc::new(move |_a0: Tstrata_types_HoldRule| -> Tstrata_types_Json { k_strata_kernel_json_types_HoldRule_855bc25d(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRule) -> Tstrata_types_Json>) };
t_164 = k_strata_kernel_json_map_3f8495b9_u(t_162, t_163, v_160);
r_165 = k_std_map_insert_a965dc39_u(t_161, x_158, Arc::<str>::from("hold_rules"), t_164);
}
_ => {
__nm_trap();
}
}
}
x_166 = r_165;
t_167 = a0.f_23.clone();
{ let __nm_s = t_167;
match &*__nm_s.v {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_173 = x_166;
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_168 = __f0.clone();
t_169 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_170 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Tstrata_types_Json { k_strata_kernel_json_types_HeldOperationId_2993dcf3(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstrata_types_Json>) };
t_171 = { (Arc::new(move |_a0: Tstrata_types_HeldOperation| -> Tstrata_types_Json { k_strata_kernel_json_types_HeldOperation_96f3ea5c(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> Tstrata_types_Json>) };
t_172 = k_strata_kernel_json_map_d1a28214_u(t_170, t_171, v_168);
r_173 = k_std_map_insert_a965dc39_u(t_169, x_166, Arc::<str>::from("holds"), t_172);
}
_ => {
__nm_trap();
}
}
}
x_174 = r_173;
t_175 = a0.f_24.clone();
{ let __nm_s = t_175;
match &*__nm_s.v {
__nm_Tstd_Option_a89b1db4::C0 => {
r_181 = x_174;
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
v_176 = __f0.clone();
t_177 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_178 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Tstrata_types_Json { k_strata_kernel_json_types_SeparationId_af17e700(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstrata_types_Json>) };
t_179 = { (Arc::new(move |_a0: Tstrata_types_SeparationDef| -> Tstrata_types_Json { k_strata_kernel_json_types_SeparationDef_1da36d58(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationDef) -> Tstrata_types_Json>) };
t_180 = k_strata_kernel_json_map_e33d6657_u(t_178, t_179, v_176);
r_181 = k_std_map_insert_a965dc39_u(t_177, x_174, Arc::<str>::from("separations"), t_180);
}
_ => {
__nm_trap();
}
}
}
x_182 = r_181;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_182)) };
}

pub fn k_strata_kernel_json_types_TenantState_92d187fb(mut a0: Tstrata_types_TenantState) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: u64 = 0u64;
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: u64 = 0u64;
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>);
let mut t_27: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_28: Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Set_a4e5261e| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json>);
let mut t_29: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_32: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_33: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>);
let mut t_34: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Json>);
let mut t_35: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>| -> Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json>>);
let mut t_36: Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Record| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>);
let mut t_37: Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Map_b6bfd7da| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Map_b6bfd7da) -> Tstrata_types_Json>);
let mut t_38: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_42: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_43: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_47: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_48: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_49: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_50: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_51: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_53: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_54: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_55: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_56: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_57: Arc<dyn Fn(Tstrata_types_SummaryState) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_SummaryState| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> Tstrata_types_Json>);
let mut t_58: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_59: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_60: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_TenantId_1c4d85bb(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("name"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_StateRevision_b16367cb(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("revision"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_u64_08c95e84(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("next_record"), t_15);
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_json_u64_08c95e84(t_18);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, Arc::<str>::from("event_seq"), t_19);
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = a0.f_5.clone();
t_23 = k_strata_kernel_json_types_TenantSchema_3b2bf19f(t_22);
x_24 = k_std_map_insert_a965dc39_u(t_21, x_20, Arc::<str>::from("schema"), t_23);
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { k_strata_kernel_json_types_PrincipalId_5e3136ca(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>) };
t_27 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_28 = k_strata_kernel_json_set_31bb4736(t_27);
t_29 = a0.f_6.clone();
t_30 = k_strata_kernel_json_map_189afe0a_u(t_26, t_28, t_29);
x_31 = k_std_map_insert_a965dc39_u(t_25, x_24, Arc::<str>::from("members"), t_30);
t_32 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_33 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>) };
t_34 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Json { k_strata_kernel_json_types_RecordId_5bd2d2d8(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Json>) };
t_35 = k_strata_kernel_json_map_de3851fc(t_34);
t_36 = { (Arc::new(move |_a0: Tstrata_types_Record| -> Tstrata_types_Json { k_strata_kernel_json_types_Record_092b550b(_a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Json>) };
t_37 = (&*(t_35))(t_36);
t_38 = a0.f_7.clone();
t_39 = k_strata_kernel_json_map_64dee312_u(t_33, t_37, t_38);
x_40 = k_std_map_insert_a965dc39_u(t_32, x_31, Arc::<str>::from("records"), t_39);
t_41 = a0.f_8.clone();
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_45 = x_40;
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_44 = k_strata_kernel_json_types_SettingValues_84d3cfc5(v_42);
r_45 = k_std_map_insert_a965dc39_u(t_43, x_40, Arc::<str>::from("setting_values"), t_44);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
t_47 = a0.f_9.clone();
{ let __nm_s = t_47;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_51 = x_46;
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_types_LedgerState_01c146f8(v_48);
r_51 = k_std_map_insert_a965dc39_u(t_49, x_46, Arc::<str>::from("ledger"), t_50);
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
t_53 = a0.f_10.clone();
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_59 = x_52;
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_56 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_57 = { (Arc::new(move |_a0: Tstrata_types_SummaryState| -> Tstrata_types_Json { k_strata_kernel_json_types_SummaryState_ce10c7fe(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> Tstrata_types_Json>) };
t_58 = k_strata_kernel_json_map_5c74390c_u(t_56, t_57, v_54);
r_59 = k_std_map_insert_a965dc39_u(t_55, x_52, Arc::<str>::from("summaries"), t_58);
}
_ => {
__nm_trap();
}
}
}
x_60 = r_59;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_60)) };
}

pub fn k_strata_kernel_json_types_TokenDecl_7346909c(mut a0: Tstrata_types_TokenDecl) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_Expression = Tstrata_types_Expression::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("name"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_Expression_a0487e84(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("expression"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("fallback"), t_11);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c(mut a0: Tstrata_types_UiAction) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_27: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_28: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: Tstrata_types_UiErrorDisplay = Tstrata_types_UiErrorDisplay::__nm_zero();
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_45: Tstd_Option_3624ff86 = Tstd_Option_3624ff86::__nm_zero();
let mut v_46: Tstrata_types_UiWhenRefused = Tstrata_types_UiWhenRefused::__nm_zero();
let mut t_47: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_48: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_49: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("screen"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("operation"), t_11);
t_13 = a0.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_str_a5e0b490(v_14);
r_17 = k_std_map_insert_a965dc39_u(t_15, x_12, Arc::<str>::from("form"), t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
t_19 = a0.f_4.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = x_18;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_str_a5e0b490(v_20);
r_23 = k_std_map_insert_a965dc39_u(t_21, x_18, Arc::<str>::from("row"), t_22);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_28 = a0.f_5.clone();
t_29 = k_strata_kernel_json_map_d0e81648_u(t_26, t_27, t_28);
x_30 = k_std_map_insert_a965dc39_u(t_25, x_24, Arc::<str>::from("arguments"), t_29);
t_31 = a0.f_6.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_35 = x_30;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_32 = __f0.clone();
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = k_strata_kernel_json_str_a5e0b490(v_32);
r_35 = k_std_map_insert_a965dc39_u(t_33, x_30, Arc::<str>::from("confirm"), t_34);
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = a0.f_7.clone();
t_39 = k_strata_kernel_json_types_UiOutcome_c6855db9(t_38);
x_40 = k_std_map_insert_a965dc39_u(t_37, x_36, Arc::<str>::from("on_success"), t_39);
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = a0.f_8.clone();
t_43 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb(t_42);
x_44 = k_std_map_insert_a965dc39_u(t_41, x_40, Arc::<str>::from("on_error"), t_43);
t_45 = a0.f_9.clone();
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstd_Option_3624ff86::C0 => {
r_49 = x_44;
}
__nm_Tstd_Option_3624ff86::C1(__f0) => {
v_46 = __f0.clone();
t_47 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_48 = k_strata_kernel_json_types_UiWhenRefused_851389c3(v_46);
r_49 = k_std_map_insert_a965dc39_u(t_47, x_44, Arc::<str>::from("when_refused"), t_48);
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_50)) };
}

pub fn k_strata_kernel_json_types_UiAuth_d0fd9064(mut a0: Tstrata_types_UiAuth) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiAuth::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("anyone"))) };
}
__nm_Tstrata_types_UiAuth::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("session"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92(mut a0: Tstrata_types_UiControl) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiControl::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("text"))) };
}
__nm_Tstrata_types_UiControl::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("textarea"))) };
}
__nm_Tstrata_types_UiControl::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("password"))) };
}
__nm_Tstrata_types_UiControl::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("checkbox"))) };
}
__nm_Tstrata_types_UiControl::C4 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("select"))) };
}
__nm_Tstrata_types_UiControl::C5 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("radio"))) };
}
__nm_Tstrata_types_UiControl::C6 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("date"))) };
}
__nm_Tstrata_types_UiControl::C7 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("number"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd(mut a0: Tstrata_types_UiDisplayType) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiDisplayType::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("text"))) };
}
__nm_Tstrata_types_UiDisplayType::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("rich-text"))) };
}
__nm_Tstrata_types_UiDisplayType::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("datetime"))) };
}
__nm_Tstrata_types_UiDisplayType::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("date"))) };
}
__nm_Tstrata_types_UiDisplayType::C4 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("duration"))) };
}
__nm_Tstrata_types_UiDisplayType::C5 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("count"))) };
}
__nm_Tstrata_types_UiDisplayType::C6 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("number"))) };
}
__nm_Tstrata_types_UiDisplayType::C7 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("money"))) };
}
__nm_Tstrata_types_UiDisplayType::C8 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("percent"))) };
}
__nm_Tstrata_types_UiDisplayType::C9 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("boolean"))) };
}
__nm_Tstrata_types_UiDisplayType::C10 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("status"))) };
}
__nm_Tstrata_types_UiDisplayType::C11 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("choice"))) };
}
__nm_Tstrata_types_UiDisplayType::C12 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("person"))) };
}
__nm_Tstrata_types_UiDisplayType::C13 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("reference"))) };
}
__nm_Tstrata_types_UiDisplayType::C14 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("references"))) };
}
__nm_Tstrata_types_UiDisplayType::C15 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("tags"))) };
}
__nm_Tstrata_types_UiDisplayType::C16 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("language"))) };
}
__nm_Tstrata_types_UiDisplayType::C17 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("media"))) };
}
__nm_Tstrata_types_UiDisplayType::C18 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("url"))) };
}
__nm_Tstrata_types_UiDisplayType::C19 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("email"))) };
}
__nm_Tstrata_types_UiDisplayType::C20 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("code"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiElement_1219f63d(mut a0: Tstrata_types_UiElement) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_5: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_10: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_15: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut t_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_20: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_25: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_UiScreen_94ceb609(v_0);
t_4 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Screen"), t_3);
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_4)) };
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = k_std_map_empty_0cbb3f3c();
t_8 = k_strata_kernel_json_types_UiForm_3b7013e9(v_5);
t_9 = k_std_map_insert_a965dc39_u(t_6, t_7, Arc::<str>::from("Form"), t_8);
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_9)) };
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_std_map_empty_0cbb3f3c();
t_13 = k_strata_kernel_json_types_UiAction_c921e25c(v_10);
t_14 = k_std_map_insert_a965dc39_u(t_11, t_12, Arc::<str>::from("Action"), t_13);
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_14)) };
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = k_std_map_empty_0cbb3f3c();
t_18 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30(v_15);
t_19 = k_std_map_insert_a965dc39_u(t_16, t_17, Arc::<str>::from("LiveBinding"), t_18);
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_19)) };
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = k_std_map_empty_0cbb3f3c();
t_23 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1(v_20);
t_24 = k_std_map_insert_a965dc39_u(t_21, t_22, Arc::<str>::from("ErrorMessage"), t_23);
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_24)) };
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = k_std_map_empty_0cbb3f3c();
t_28 = k_strata_kernel_json_types_UiPresentation_2bb6d776(v_25);
t_29 = k_std_map_insert_a965dc39_u(t_26, t_27, Arc::<str>::from("Presentation"), t_28);
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_29)) };
}
_ => {
__nm_trap();
}
}
}
return r_30;
}

pub fn k_strata_kernel_json_types_UiErrorDisplay_97699ecb(mut a0: Tstrata_types_UiErrorDisplay) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiErrorDisplay::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("inline"))) };
}
__nm_Tstrata_types_UiErrorDisplay::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("toast"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiErrorField_e24e87bc(mut a0: Tstrata_types_UiErrorField) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiErrorField::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("name"))) };
}
__nm_Tstrata_types_UiErrorField::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("prefix"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1(mut a0: Tstrata_types_UiErrorMessage) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_UiErrorOn = Tstrata_types_UiErrorOn::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_20: Tstd_Option_d20b2e08 = Tstd_Option_d20b2e08::__nm_zero();
let mut v_21: Tstrata_types_UiErrorField = Tstrata_types_UiErrorField::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_UiErrorOn_42412ff3(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("on"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_7 = a0.f_1.clone();
t_8 = k_strata_kernel_json_array_fdd6fec1_u(t_6, t_7);
x_9 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("kinds"), t_8);
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_str_a5e0b490(t_11);
x_13 = k_std_map_insert_a965dc39_u(t_10, x_9, Arc::<str>::from("text"), t_12);
t_14 = a0.f_3.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = x_13;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = k_strata_kernel_json_str_a5e0b490(v_15);
r_18 = k_std_map_insert_a965dc39_u(t_16, x_13, Arc::<str>::from("fallback"), t_17);
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
t_20 = a0.f_4.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_d20b2e08::C0 => {
r_24 = x_19;
}
__nm_Tstd_Option_d20b2e08::C1(__f0) => {
v_21 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_json_types_UiErrorField_e24e87bc(v_21);
r_24 = k_std_map_insert_a965dc39_u(t_22, x_19, Arc::<str>::from("field"), t_23);
}
_ => {
__nm_trap();
}
}
}
x_25 = r_24;
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_28 = a0.f_5.clone();
t_29 = k_strata_kernel_json_array_fdd6fec1_u(t_27, t_28);
x_30 = k_std_map_insert_a965dc39_u(t_26, x_25, Arc::<str>::from("applies_to"), t_29);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_30)) };
}

pub fn k_strata_kernel_json_types_UiErrorOn_42412ff3(mut a0: Tstrata_types_UiErrorOn) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiErrorOn::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("check"))) };
}
__nm_Tstrata_types_UiErrorOn::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("error"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiFieldDisplay_2c793187(mut a0: Tstrata_types_UiFieldDisplay) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_8bca4f8a = Tstd_Option_8bca4f8a::__nm_zero();
let mut v_6: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_9: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("display"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_8bca4f8a::C0 => {
r_11 = x_4;
}
__nm_Tstd_Option_8bca4f8a::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_10 = k_strata_kernel_json_map_d0e81648_u(t_8, t_9, v_6);
r_11 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("props"), t_10);
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca(mut a0: Tstrata_types_UiField) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_UiControl = Tstrata_types_UiControl::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstd_Option_7b468963 = Tstd_Option_7b468963::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_UiOption>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_UiOption| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json>);
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_25: u8 = 0u8;
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("name"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("input"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("label"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_types_UiControl_f0589c92(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("control"), t_15);
t_17 = a0.f_4.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_7b468963::C0 => {
r_22 = x_16;
}
__nm_Tstd_Option_7b468963::C1(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = { (Arc::new(move |_a0: Tstrata_types_UiOption| -> Tstrata_types_Json { k_strata_kernel_json_types_UiOption_bc1df152(_a0) }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json>) };
t_21 = k_strata_kernel_json_array_496eba6b_u(t_20, v_18);
r_22 = k_std_map_insert_a965dc39_u(t_19, x_16, Arc::<str>::from("options"), t_21);
}
_ => {
__nm_trap();
}
}
}
x_23 = r_22;
t_24 = a0.f_5.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_28 = x_23;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = k_strata_kernel_json_bool_34b91b0e(v_25);
r_28 = k_std_map_insert_a965dc39_u(t_26, x_23, Arc::<str>::from("trim"), t_27);
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_29)) };
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9(mut a0: Tstrata_types_UiForm) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_UiField| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json>);
let mut t_11: Arc<Vec<Tstrata_types_UiField>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut t_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_UiErrorDisplay = Tstrata_types_UiErrorDisplay::__nm_zero();
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Tstd_Option_8bca4f8a = Tstd_Option_8bca4f8a::__nm_zero();
let mut v_27: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_30: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("screen"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("operation"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_UiField| -> Tstrata_types_Json { k_strata_kernel_json_types_UiField_0eabdfca(_a0) }) as Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_array_592effdc_u(t_10, t_11);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("fields"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_str_a5e0b490(t_15);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("submit_label"), t_16);
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_json_types_UiOutcome_c6855db9(t_19);
x_21 = k_std_map_insert_a965dc39_u(t_18, x_17, Arc::<str>::from("on_success"), t_20);
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = a0.f_5.clone();
t_24 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb(t_23);
x_25 = k_std_map_insert_a965dc39_u(t_22, x_21, Arc::<str>::from("on_error"), t_24);
t_26 = a0.f_6.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_8bca4f8a::C0 => {
r_32 = x_25;
}
__nm_Tstd_Option_8bca4f8a::C1(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_30 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_31 = k_strata_kernel_json_map_d0e81648_u(t_29, t_30, v_27);
r_32 = k_std_map_insert_a965dc39_u(t_28, x_25, Arc::<str>::from("prefill"), t_31);
}
_ => {
__nm_trap();
}
}
}
x_33 = r_32;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_33)) };
}

pub fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30(mut a0: Tstrata_types_UiLiveBinding) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_UiLiveEvent = Tstrata_types_UiLiveEvent::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("screen"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_UiLiveEvent_413e86fc(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("event"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_array_fdd6fec1_u(t_10, t_11);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("kinds"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_bool_34b91b0e(t_15);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("objects"), t_16);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_17)) };
}

pub fn k_strata_kernel_json_types_UiLiveEvent_413e86fc(mut a0: Tstrata_types_UiLiveEvent) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiLiveEvent::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("notice"))) };
}
__nm_Tstrata_types_UiLiveEvent::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("session-ended"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiOption_bc1df152(mut a0: Tstrata_types_UiOption) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("value"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

pub fn k_strata_kernel_json_types_UiOutcome_c6855db9(mut a0: Tstrata_types_UiOutcome) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = a0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_5 = x_0;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_2 = __f0.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = k_strata_kernel_json_str_a5e0b490(v_2);
r_5 = k_std_map_insert_a965dc39_u(t_3, x_0, Arc::<str>::from("toast"), t_4);
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
t_7 = a0.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = x_6;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_8 = __f0.clone();
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_str_a5e0b490(v_8);
r_11 = k_std_map_insert_a965dc39_u(t_9, x_6, Arc::<str>::from("navigate"), t_10);
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

pub fn k_strata_kernel_json_types_UiPresentation_2bb6d776(mut a0: Tstrata_types_UiPresentation) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_10: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_13: Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_UiFieldDisplay| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Tstrata_types_Json>);
let mut t_14: Tstd_Map_b6eb4a85 = Tstd_Map_b6eb4a85::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("object"), t_3);
t_5 = a0.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_6);
r_9 = k_std_map_insert_a965dc39_u(t_7, x_4, Arc::<str>::from("title"), t_8);
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_13 = { (Arc::new(move |_a0: Tstrata_types_UiFieldDisplay| -> Tstrata_types_Json { k_strata_kernel_json_types_UiFieldDisplay_2c793187(_a0) }) as Arc<dyn Fn(Tstrata_types_UiFieldDisplay) -> Tstrata_types_Json>) };
t_14 = a0.f_2.clone();
t_15 = k_strata_kernel_json_map_cbc92e82_u(t_12, t_13, t_14);
x_16 = k_std_map_insert_a965dc39_u(t_11, x_10, Arc::<str>::from("fields"), t_15);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

pub fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9(mut a0: Tstrata_types_UiScreenKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiScreenKind::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("list"))) };
}
__nm_Tstrata_types_UiScreenKind::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("detail"))) };
}
__nm_Tstrata_types_UiScreenKind::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("editor"))) };
}
__nm_Tstrata_types_UiScreenKind::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("settings"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609(mut a0: Tstrata_types_UiScreen) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_UiScreenKind = Tstrata_types_UiScreenKind::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Tstrata_types_UiAuth = Tstrata_types_UiAuth::__nm_zero();
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("route"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_ViewId_5a4298e2(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("view"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("title"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("kind"), t_15);
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_json_types_UiAuth_d0fd9064(t_18);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, Arc::<str>::from("auth"), t_19);
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_23 = a0.f_5.clone();
t_24 = k_strata_kernel_json_array_fdd6fec1_u(t_22, t_23);
x_25 = k_std_map_insert_a965dc39_u(t_21, x_20, Arc::<str>::from("query"), t_24);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_25)) };
}

pub fn k_strata_kernel_json_types_UiWhenRefused_851389c3(mut a0: Tstrata_types_UiWhenRefused) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiWhenRefused::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("hide"))) };
}
__nm_Tstrata_types_UiWhenRefused::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("disable"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_world_World_4d590fe9(mut a0: Tstrata_kernel_world_World) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>);
let mut t_3: Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantState| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json>);
let mut t_4: Tstd_Map_5d3037b4 = Tstd_Map_5d3037b4::__nm_zero();
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantId_1c4d85bb(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_TenantState| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantState_92d187fb(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json>) };
t_4 = a0.f_0.clone();
t_5 = k_strata_kernel_json_map_a4422f35_u(t_2, t_3, t_4);
x_6 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("tenants"), t_5);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
}

pub fn k_strata_kernel_ledger_Replay_agrees_7fce23ea(mut a0: Tstrata_kernel_ledger_Replay) -> Arc<dyn Fn(i64) -> Arc<dyn Fn(u64) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: i64| -> Arc<dyn Fn(u64) -> u8> { k_strata_kernel_ledger_Replay_agrees_7fce23ea_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(i64) -> Arc<dyn Fn(u64) -> u8>>) };
}

pub fn k_strata_kernel_ledger_Replay_agrees_7fce23ea_l_0(mut cp_12: Tstrata_kernel_ledger_Replay, mut a0: i64) -> Arc<dyn Fn(u64) -> u8> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: u64| -> u8 { k_strata_kernel_ledger_Replay_agrees_7fce23ea_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u64) -> u8>) };
}

pub fn k_strata_kernel_ledger_Replay_agrees_7fce23ea_l_1(mut cp_2: Tstrata_kernel_ledger_Replay, mut cp_4: i64, mut a0: u64) -> u8 {
let mut t_3: i64 = 0i64;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_9: u64 = 0u64;
let mut r_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
t_3 = cp_2.f_0.clone();
t_5 = (((t_3) == (cp_4)) as u8);
t_6 = cp_2.f_1.clone();
t_7 = (((t_6) == (a0)) as u8);
t_8 = cp_2.f_2.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_10 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_9 = __f0.clone();
r_10 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_11 = ((t_7) & (r_10));
return ((t_5) & (t_11));
}

pub fn k_strata_kernel_ledger_Replay_feed_c7d8f452(mut a0: Tstrata_kernel_ledger_Replay) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_kernel_ledger_Replay> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_LedgerEntry>>| -> Tstrata_kernel_ledger_Replay { k_strata_kernel_ledger_Replay_feed_c7d8f452_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_kernel_ledger_Replay>) };
}

pub fn k_strata_kernel_ledger_Replay_feed_c7d8f452_l_0(mut cp_1: Tstrata_kernel_ledger_Replay, mut a0: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_kernel_ledger_Replay {
let mut t_2: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut t_3: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut x_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: i64 = 0i64;
let mut t_17: u64 = 0u64;
let mut t_18: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_21: i64 = 0i64;
let mut t_22: i64 = 0i64;
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut x_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: i64 = 0i64;
let mut t_33: u64 = 0u64;
let mut t_34: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_35: i64 = 0i64;
let mut t_36: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_37: u8 = 0u8;
let mut r_38: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut r_39: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut v_40: u64 = 0u64;
let mut r_41: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
t_2 = cp_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ledger.Replay.feed");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
t_7 = t_2.f_2.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
t_8 = t_2.f_1.clone();
t_9 = __nm_bofu(((t_8) as u128));
t_10 = Big::S(1i64);
t_11 = __nm_badd(t_9, t_10);
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_11.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.Replay.feed", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_12 = ((__nm_btos(t_11)) as u64);
t_13 = t_3.f_1.clone();
t_14 = (((t_13) == (x_12)) as u8);
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
t_16 = t_2.f_0.clone();
t_17 = t_2.f_1.clone();
t_18 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_12)) };
t_19 = t_2.f_3.clone();
r_39 = Tstrata_kernel_ledger_Replay { f_0: t_16, f_1: t_17, f_2: t_18, f_3: t_19 };
} else {
t_20 = t_3.f_2.clone();
x_21 = t_20.f_0.clone();
t_22 = t_2.f_0.clone();
t_23 = __nm_bofs(((t_22) as i128));
t_24 = __nm_bofs(((x_21) as i128));
x_25 = __nm_badd(t_23, t_24);
t_26 = Big::S(9223372036854775807i64);
t_27 = __nm_blt(t_26, x_25.clone());
t_28 = __nm_blit("9223372036854775808");
t_29 = __nm_bneg(t_28);
t_30 = __nm_blt(x_25.clone(), t_29);
t_31 = ((t_27) | (t_30));
if (t_31) != 0 {
t_32 = t_2.f_0.clone();
t_33 = t_2.f_1.clone();
t_34 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_12)) };
r_38 = Tstrata_kernel_ledger_Replay { f_0: t_32, f_1: t_33, f_2: t_34, f_3: 1u8 };
} else {
if (((__nm_blt(x_25.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_25.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.Replay.feed", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_35 = ((__nm_btos(x_25)) as i64);
t_36 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_37 = t_2.f_3.clone();
r_38 = Tstrata_kernel_ledger_Replay { f_0: t_35, f_1: x_12, f_2: t_36, f_3: t_37 };
}
r_39 = r_38;
}
r_41 = r_39;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_40 = __f0.clone();
r_41 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_41;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41(mut a0: Tstrata_types_LedgerState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Tuple2_32d9ac6b> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstd_Tuple2_32d9ac6b { k_strata_kernel_ledger_anonymise_f4715a41_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Tuple2_32d9ac6b>) };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_0(mut cp_1: Tstrata_types_LedgerState, mut a0: Tstrata_types_PrincipalId) -> Tstd_Tuple2_32d9ac6b {
let mut t_2: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut x_3: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_4: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut x_5: Arc<Vec<Tstd_Tuple2_9239d91d>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8>);
let mut t_16: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_17: Big = Big::default();
let mut x_18: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Tstd_Tuple2_9239d91d = Tstd_Tuple2_9239d91d::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_30: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_31: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_33: Big = Big::default();
let mut x_34: Big = Big::default();
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_57: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_ca22d448 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448>);
let mut t_58: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut x_62: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_63: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_78: Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d> = (Arc::new(|_p0: Tstd_Tuple2_9239d91d| -> Tstd_Tuple2_9239d91d { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d>);
let mut t_79: Arc<Vec<Tstd_Tuple2_9239d91d>> = Arc::new(Vec::new());
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut x_83: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_84: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_85: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_94: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_95: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_96: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut x_97: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_98: u64 = 0u64;
let mut t_99: Tstrata_kernel_ledger_Anonymised = Tstrata_kernel_ledger_Anonymised::__nm_zero();
let mut t_100: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
t_2 = cp_1.f_0.clone();
x_3 = k_std_map_entries_220faf6d(t_2);
t_4 = cp_1.f_1.clone();
x_5 = k_std_map_entries_8d0dbad6(t_4);
t_15 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8>) };
t_16 = k_std_array_filter_b97a3bee_u(t_15, x_3.clone());
t_17 = __nm_bofu((((t_16.len() as u64)) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.anonymise", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_18 = ((__nm_btos(t_17)) as u64);
t_19 = Big::S(0i64);
t_20 = t_19;
t_22 = 0u64;
t_23 = (x_5.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = x_5[__nm_ix(t_22)].clone();
t_30 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_l_25(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_31 = t_21.f_1.clone();
t_32 = k_std_array_filter_b5f35768_u(t_30, t_31);
t_33 = __nm_bofu((((t_32.len() as u64)) as u128));
t_20 = __nm_badd(t_20, t_33);
t_22 = (t_22).wrapping_add(1u64);
}
x_34 = t_20;
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_57 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_ca22d448 { k_strata_kernel_ledger_anonymise_f4715a41_l_36(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448>) };
t_58 = Arc::new(Vec::<Tstd_Tuple2_ca22d448>::new());
t_59 = 0u64;
t_60 = (x_3.len() as u64);
'l_L_61: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
{ let __v = (&*(t_57.clone()))(x_3[__nm_ix(t_59)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_58, __v); }
t_59 = (t_59).wrapping_add(1u64);
}
x_62 = k_std_map_of_entries_bc4067ae_u(t_35, t_58);
t_63 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_78 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_9239d91d| -> Tstd_Tuple2_9239d91d { k_strata_kernel_ledger_anonymise_f4715a41_l_64(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d>) };
t_79 = Arc::new(Vec::<Tstd_Tuple2_9239d91d>::new());
t_80 = 0u64;
t_81 = (x_5.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
{ let __v = (&*(t_78.clone()))(x_5[__nm_ix(t_80)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_79, __v); }
t_80 = (t_80).wrapping_add(1u64);
}
x_83 = k_std_map_of_entries_ef714055_u(t_63, t_79);
t_84 = cp_1.f_2.clone();
{ let __nm_s = t_84;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_96 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_85 = __f0.clone();
t_94 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_l_86(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_95 = k_std_array_filter_8eab7c17_u(t_94, v_85);
r_96 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(t_95)) };
}
_ => {
__nm_trap();
}
}
}
x_97 = r_96;
if (((__nm_blt(x_34.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), x_34.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.anonymise", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_98 = ((__nm_btos(x_34)) as u64);
t_99 = Tstrata_kernel_ledger_Anonymised { f_0: x_18, f_1: t_98 };
t_100 = Tstrata_types_LedgerState { f_0: x_62, f_1: x_83, f_2: x_97 };
return Tstd_Tuple2_32d9ac6b { f_0: t_99, f_1: t_100 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_25(mut cp_28: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_26: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_27: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_29: u8 = 0u8;
t_26 = a0.f_5.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_29 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_27 = __f0.clone();
r_29 = k_strata_types_PrincipalId_eq_f32e258b_u(v_27, cp_28);
}
_ => {
__nm_trap();
}
}
}
return r_29;
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_36(mut cp_43: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448 {
let mut t_37: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_40: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_41: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_42: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_44: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_45: u8 = 0u8;
let mut r_46: u8 = 0u8;
let mut r_47: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_48: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_49: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_50: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_53: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut t_54: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut t_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_56: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
t_37 = a0.f_1.clone();
t_38 = a0.f_0.clone();
t_39 = t_37.f_0.clone();
t_40 = t_37.f_1.clone();
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_46 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_41 = __f0.clone();
{ let __nm_s = v_41;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_42 = __f0.clone();
r_45 = k_strata_types_PrincipalId_eq_f32e258b_u(v_42, cp_43);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_44 = __f0.clone();
r_45 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
if (r_46) != 0 {
r_47 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
} else {
r_47 = t_37.f_1.clone();
}
t_48 = t_37.f_2.clone();
t_49 = t_37.f_3.clone();
t_50 = t_37.f_4.clone();
t_51 = t_37.f_5.clone();
t_52 = t_37.f_6.clone();
t_53 = t_37.f_7.clone();
t_54 = t_37.f_8.clone();
t_55 = t_37.f_9.clone();
t_56 = Tstrata_types_LedgerAccount { f_0: t_39, f_1: r_47, f_2: t_48, f_3: t_49, f_4: t_50, f_5: t_51, f_6: t_52, f_7: t_53, f_8: t_54, f_9: t_55 };
return Tstd_Tuple2_ca22d448 { f_0: t_38, f_1: t_56 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_6(mut cp_11: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_ca22d448) -> u8 {
let mut t_7: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_8: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_9: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
t_7 = a0.f_1.clone();
t_8 = t_7.f_1.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_14 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = v_9;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_10 = __f0.clone();
r_13 = k_strata_types_PrincipalId_eq_f32e258b_u(v_10, cp_11);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_12 = __f0.clone();
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_64(mut cp_72: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d {
let mut t_65: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_73: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> Tstrata_types_LedgerEntry { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry>);
let mut t_74: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
t_65 = a0.f_1.clone();
t_73 = { let __c0 = cp_72; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> Tstrata_types_LedgerEntry { k_strata_kernel_ledger_anonymise_f4715a41_l_66(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry>) };
t_74 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_75 = 0u64;
t_76 = (t_65.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
{ let __v = (&*(t_73.clone()))(t_65[__nm_ix(t_75)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_74, __v); }
t_75 = (t_75).wrapping_add(1u64);
}
return Tstd_Tuple2_9239d91d { f_1: t_74, ..a0 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_66(mut cp_69: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry {
let mut t_67: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_68: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_70: u8 = 0u8;
let mut r_71: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
t_67 = a0.f_5.clone();
{ let __nm_s = t_67;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_70 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_68 = __f0.clone();
r_70 = k_strata_types_PrincipalId_eq_f32e258b_u(v_68, cp_69);
}
_ => {
__nm_trap();
}
}
}
if (r_70) != 0 {
r_71 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
} else {
r_71 = a0.f_5.clone();
}
return Tstrata_types_LedgerEntry { f_5: r_71, ..a0 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_86(mut cp_90: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_87: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_88: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_89: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_91: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_92: u8 = 0u8;
let mut r_93: u8 = 0u8;
t_87 = a0.f_1.clone();
{ let __nm_s = t_87;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_93 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_88 = __f0.clone();
{ let __nm_s = v_88;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_89 = __f0.clone();
r_92 = k_strata_types_PrincipalId_eq_f32e258b_u(v_89, cp_90);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_91 = __f0.clone();
r_92 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
return ((r_93) ^ (1u8));
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>> { k_strata_kernel_ledger_balance_needs_54d19970_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>>>) };
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970_l_0(mut cp_12: Tstrata_types_TenantId, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_ledger_balance_needs_54d19970_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970_l_1(mut cp_10: Tstrata_types_TenantId, mut cp_11: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_10; let __c1 = cp_11; let __c2 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_balance_needs_54d19970_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970_l_2(mut cp_4: Tstrata_types_TenantId, mut cp_5: Tstrata_types_LedgerOwner, mut cp_6: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_3: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_8: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_9: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_3 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_7 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_4, cp_5, cp_6, a0);
t_8 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(t_7)) };
t_9 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_8)) };
return { let mut __t = t_3; let __v = t_9; __nm_push("strata.kernel.ledger.balance_needs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>> { k_strata_kernel_ledger_entries_needs_f369df3b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>>>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_0(mut cp_34: Tstrata_types_TenantId, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>> {
return { let __c0 = cp_34; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>> { k_strata_kernel_ledger_entries_needs_f369df3b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_1(mut cp_32: Tstrata_types_TenantId, mut cp_33: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>> {
return { let __c0 = cp_32; let __c1 = cp_33; let __c2 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>> { k_strata_kernel_ledger_entries_needs_f369df3b_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_2(mut cp_29: Tstrata_types_TenantId, mut cp_30: Tstrata_types_LedgerOwner, mut cp_31: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>> {
return { let __c0 = cp_29; let __c1 = cp_30; let __c2 = cp_31; let __c3 = a0; (Arc::new(move |_a0: Tstd_Option_dc91a3d8| -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa> { k_strata_kernel_ledger_entries_needs_f369df3b_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_3(mut cp_25: Tstrata_types_TenantId, mut cp_26: Tstrata_types_LedgerOwner, mut cp_27: Tstrata_types_LedgerUnit, mut cp_28: Arc<str>, mut a0: Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa> {
return { let __c0 = cp_25; let __c1 = cp_26; let __c2 = cp_27; let __c3 = cp_28; let __c4 = a0; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Tstrata_types_Result_2444e8aa { k_strata_kernel_ledger_entries_needs_f369df3b_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_4(mut cp_9: Tstrata_types_TenantId, mut cp_10: Tstrata_types_LedgerOwner, mut cp_11: Tstrata_types_LedgerUnit, mut cp_12: Arc<str>, mut cp_19: Tstd_Option_dc91a3d8, mut a0: Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa {
let mut t_5: u32 = 0u32;
let mut t_6: u32 = 0u32;
let mut t_7: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_8: u32 = 0u32;
let mut x_13: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_14: u32 = 0u32;
let mut t_15: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_17: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_21: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
t_5 = k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(0u8);
t_6 = k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(0u8);
t_7 = k_strata_kernel_ledger_page_d6bef7f7_u(a0, t_5, t_6);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_8 = __f0.clone();
x_13 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_9, cp_10, cp_11, cp_12);
x_14 = (v_8).wrapping_add(1u32);
t_15 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_16 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_13.clone())) };
t_17 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_16)) };
t_18 = { let mut __t = t_15; let __v = t_17; __nm_push("strata.kernel.ledger.entries_needs", &mut __t, __v); __t };
t_20 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C2(x_13, cp_19, x_14)) };
t_21 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_20)) };
t_22 = { let mut __t = t_18; let __v = t_21; __nm_push("strata.kernel.ledger.entries_needs", &mut __t, __v); __t };
r_24 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C0(t_22)) };
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_23 = __f0.clone();
r_24 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
return r_24;
}

pub fn k_strata_kernel_ledger_entries_of_8fb5aec8(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccountId| -> Arc<Vec<Tstrata_types_LedgerEntry>> { k_strata_kernel_ledger_entries_of_8fb5aec8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>>>) };
}

pub fn k_strata_kernel_ledger_entries_of_8fb5aec8_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>> {
let mut t_2: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_4: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
t_2 = cp_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_4 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
r_4 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_3, a0);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_ledger_expiry_life_end_697901f2(mut a0: Tstrata_types_LedgerExpiry) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Timestamp> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Timestamp { k_strata_kernel_ledger_expiry_life_end_697901f2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Timestamp>) };
}

pub fn k_strata_kernel_ledger_expiry_life_end_697901f2_l_0(mut cp_1: Tstrata_types_LedgerExpiry, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_2: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_3: u32 = 0u32;
let mut t_4: i64 = 0i64;
t_2 = cp_1.f_0.clone();
t_3 = cp_1.f_1.clone();
t_4 = ((t_3) as i64);
return k_strata_kernel_ledger_expiry_shift_period_5284a5ca_u(t_2, a0, t_4);
}

pub fn k_strata_kernel_ledger_expiry_needs_eeb9dc85(mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_expiry_needs_eeb9dc85_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_expiry_needs_eeb9dc85_l_0(mut cp_2: Tstrata_types_LedgerUnit, mut a0: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_1: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_3: i64 = 0i64;
let mut t_4: u32 = 0u32;
let mut t_5: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_6: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_1 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_3 = a0.f_0.clone();
t_4 = k_strata_kernel_ledger_expiry_EXPIRY_BATCH_6413affb(0u8);
t_5 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C8(cp_2, t_3, t_4)) };
t_6 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_5)) };
return { let mut __t = t_1; let __v = t_6; __nm_push("strata.kernel.ledger_expiry.needs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_header_of_0af356f5(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccountId| -> Tstd_Option_ddb9eb7d { k_strata_kernel_ledger_header_of_0af356f5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d>) };
}

pub fn k_strata_kernel_ledger_header_of_0af356f5_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d {
let mut t_2: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_4: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
t_2 = cp_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_4 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
r_4 = k_strata_kernel_ledger_header_1054e0dd_u(v_3, a0);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_ledger_intent_needs_b95cc166(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPostingRequest>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_LedgerPostingRequest>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_intent_needs_b95cc166_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPostingRequest>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_intent_needs_b95cc166_l_0(mut cp_7: Tstrata_types_TenantId, mut a0: Arc<Vec<Tstrata_types_LedgerPostingRequest>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_1: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_8: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut x_9: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_11: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_1 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_2 = t_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ledger.intent_needs");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
t_8 = k_strata_kernel_ledger_posting_needs_ea575041_u(cp_7.clone(), t_3);
t_2 = k_std_array_concat_9cd32787_u(t_2, t_8);
t_4 = (t_4).wrapping_add(1u64);
}
x_9 = t_2;
t_10 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_11 = k_std_set_of_array_e6506419_u(t_10, x_9);
return k_std_set_elements_51b64cf8(t_11);
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>> { k_strata_kernel_ledger_may_hear_33bcf88c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>>>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_0(mut cp_26: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>> {
return { let __c0 = cp_26; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>> { k_strata_kernel_ledger_may_hear_33bcf88c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_1(mut cp_24: Tstrata_types_TenantState, mut cp_25: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>> {
return { let __c0 = cp_24; let __c1 = cp_25; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>> { k_strata_kernel_ledger_may_hear_33bcf88c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_2(mut cp_21: Tstrata_types_TenantState, mut cp_22: Tstrata_types_Principal, mut cp_23: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>> {
return { let __c0 = cp_21; let __c1 = cp_22; let __c2 = a0; let __c3 = cp_23; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> u8> { k_strata_kernel_ledger_may_hear_33bcf88c_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_3(mut cp_17: Tstrata_types_TenantState, mut cp_18: Tstrata_types_Principal, mut cp_19: Tstrata_types_LedgerOwner, mut cp_20: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = cp_19; let __c3 = cp_20; let __c4 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_ledger_may_hear_33bcf88c_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_4(mut cp_5: Tstrata_types_TenantState, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_LedgerOwner, mut cp_11: Tstrata_types_Timestamp, mut cp_13: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> u8 {
let mut t_8: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_9: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_10: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_12: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut r_14: u8 = 0u8;
let mut v_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_16: u8 = 0u8;
t_8 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_7.clone())) };
t_9 = k_strata_kernel_ledger_may_read_98ad4855_u(cp_5.clone(), cp_6.clone(), t_8);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_10 = __f0.clone();
{ let __nm_s = v_10;
match &*__nm_s.v {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
r_14 = 1u8;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
t_12 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_7)) };
r_14 = k_strata_kernel_ledger_policy_account_perm_667cf088_u(cp_5, cp_6, cp_11, t_12, cp_13, a0);
}
_ => {
__nm_trap();
}
}
}
r_16 = r_14;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_15 = __f0.clone();
r_16 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_ledger_may_read_account_97bf67c3(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> { k_strata_kernel_ledger_may_read_account_97bf67c3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>>) };
}

pub fn k_strata_kernel_ledger_may_read_account_97bf67c3_l_0(mut cp_9: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> {
return { let __c0 = cp_9; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> u8 { k_strata_kernel_ledger_may_read_account_97bf67c3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>) };
}

pub fn k_strata_kernel_ledger_may_read_account_97bf67c3_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Tstrata_types_LedgerOwner) -> u8 {
let mut t_4: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_5: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_6: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut v_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_8: u8 = 0u8;
t_4 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a0)) };
t_5 = k_strata_kernel_ledger_may_read_98ad4855_u(cp_2, cp_3, t_4);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_6 = __f0.clone();
r_8 = 1u8;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_7 = __f0.clone();
r_8 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_ledger_partial_523eab0e(mut a0: Tstrata_types_LedgerState) -> Arc<dyn Fn(Tstrata_types_LedgerNeed) -> Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerNeed| -> Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState> { k_strata_kernel_ledger_partial_523eab0e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerNeed) -> Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState>>) };
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_0(mut cp_377: Tstrata_types_LedgerState, mut a0: Tstrata_types_LedgerNeed) -> Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState> {
return { let __c0 = a0; let __c1 = cp_377; (Arc::new(move |_a0: Tstrata_types_LedgerState| -> Tstrata_types_LedgerState { k_strata_kernel_ledger_partial_523eab0e_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState>) };
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_1(mut cp_2: Tstrata_types_LedgerNeed, mut cp_4: Tstrata_types_LedgerState, mut a0: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut v_3: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_9: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_12: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_15: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_16: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_22: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_23: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_24: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_25: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: u8 = 0u8;
let mut r_31: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_32: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut r_33: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut r_34: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_35: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_36: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_37: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_40: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_41: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_43: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_44: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_45: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_46: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_47: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_53: u8 = 0u8;
let mut t_54: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_57: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_58: u64 = 0u64;
let mut t_59: u64 = 0u64;
let mut t_66: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_67: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_68: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_69: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_77: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_78: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_79: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_80: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_81: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_82: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_83: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_84: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_85: u32 = 0u32;
let mut t_86: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_87: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_90: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_91: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_92: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_98: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut x_99: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_100: Big = Big::default();
let mut t_101: Big = Big::default();
let mut t_102: Big = Big::default();
let mut t_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_106: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_107: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_108: u64 = 0u64;
let mut t_109: u64 = 0u64;
let mut t_111: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_114: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_115: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_116: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_117: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_118: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_119: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_120: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_121: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_126: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_127: u8 = 0u8;
let mut t_128: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_129: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_130: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_131: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_132: u64 = 0u64;
let mut t_133: u64 = 0u64;
let mut t_140: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_141: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_144: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_151: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_152: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_153: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_154: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_155: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_156: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_157: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_158: Tstrata_types_LedgerOrder = Tstrata_types_LedgerOrder::__nm_zero();
let mut v_159: u32 = 0u32;
let mut v_160: u32 = 0u32;
let mut t_168: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_169: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_170: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_171: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_172: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_173: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_174: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_175: u64 = 0u64;
let mut t_176: u64 = 0u64;
let mut t_183: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_184: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_185: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_186: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_187: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_193: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_194: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_195: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_196: Big = Big::default();
let mut t_197: Big = Big::default();
let mut t_198: Big = Big::default();
let mut t_199: Big = Big::default();
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: Big = Big::default();
let mut t_203: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_204: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_205: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_206: u64 = 0u64;
let mut t_207: u64 = 0u64;
let mut t_209: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_210: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_211: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut v_214: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_215: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_216: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_217: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_218: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_219: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_220: u64 = 0u64;
let mut t_221: u64 = 0u64;
let mut t_223: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_224: u8 = 0u8;
let mut r_225: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_226: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_227: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut x_228: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_229: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_230: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_231: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_232: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_235: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_236: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_237: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_238: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_239: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_240: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_241: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_242: u64 = 0u64;
let mut t_243: u64 = 0u64;
let mut t_245: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_246: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_247: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_248: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_249: u8 = 0u8;
let mut r_250: u8 = 0u8;
let mut r_251: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_252: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_253: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut x_254: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_255: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_256: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_257: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_258: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_261: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_262: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_263: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_264: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_265: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_266: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_267: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_268: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_269: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_270: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_271: u64 = 0u64;
let mut t_272: u64 = 0u64;
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: u8 = 0u8;
let mut r_276: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_277: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_278: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut x_279: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_280: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_281: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_282: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_283: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_284: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_285: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_286: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_289: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_290: u8 = 0u8;
let mut t_291: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_292: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_293: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_294: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_295: u64 = 0u64;
let mut t_296: u64 = 0u64;
let mut t_302: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_303: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_304: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_305: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_306: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_311: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_312: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_313: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_314: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_315: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_316: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_317: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_318: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_319: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_320: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_321: u64 = 0u64;
let mut t_322: u64 = 0u64;
let mut t_324: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_325: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_326: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_327: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_328: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_329: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_332: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_333: u8 = 0u8;
let mut t_334: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_335: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_336: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_337: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_338: u64 = 0u64;
let mut t_339: u64 = 0u64;
let mut t_345: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_346: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_347: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_348: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_349: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_354: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_355: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_356: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_357: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_358: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_359: i64 = 0i64;
let mut v_360: u32 = 0u32;
let mut t_361: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_362: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_363: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_364: Big = Big::default();
let mut x_365: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_366: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_367: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_368: u64 = 0u64;
let mut t_369: u64 = 0u64;
let mut t_371: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_372: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_373: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_374: Arc<str> = Arc::<str>::from("");
let mut t_375: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_376: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
{ let __nm_s = cp_2;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
v_3 = __f0.clone();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = cp_4.f_0.clone();
t_7 = k_strata_kernel_ledger_account_key_30bdee25(v_3);
t_8 = k_std_map_get_e55d82a7_u(t_5, t_6, t_7);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_15 = a0;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = a0.f_0.clone();
t_12 = v_9.f_0.clone();
t_13 = k_strata_kernel_ledger_account_key_30bdee25(t_12);
t_14 = k_std_map_insert_c33152ce_u(t_10, t_11, t_13, v_9);
r_15 = Tstrata_types_LedgerState { f_0: t_14, ..a0 };
}
_ => {
__nm_trap();
}
}
}
r_376 = r_15;
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = cp_4.f_1.clone();
t_20 = k_strata_kernel_ledger_account_key_30bdee25(v_16);
t_21 = k_std_map_get_1c58c2e9_u(t_18, t_19, t_20);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_34 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_22 = __f0.clone();
t_23 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
t_24 = t_23;
t_26 = 0u64;
t_27 = (v_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = v_22[__nm_ix(t_26)].clone();
{ let __nm_s = t_24.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_29 = t_25.f_3.clone();
t_30 = __nm_seq(&*(t_29), &*(v_17.clone()));
if (t_30) != 0 {
r_31 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(t_25)) };
} else {
r_31 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
r_33 = r_31;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_32 = __f0.clone();
r_33 = t_24;
}
_ => {
__nm_trap();
}
}
}
t_24 = r_33;
t_26 = (t_26).wrapping_add(1u64);
}
r_34 = t_24;
}
_ => {
__nm_trap();
}
}
}
x_35 = r_34;
{ let __nm_s = x_35;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
r_82 = a0;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_36 = __f0.clone();
t_37 = v_36.f_0.clone();
x_38 = k_strata_kernel_ledger_account_key_30bdee25(t_37);
t_39 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_40 = a0.f_1.clone();
t_41 = k_std_map_get_1c58c2e9_u(t_39, t_40, x_38.clone());
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_43 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_42 = __f0.clone();
r_43 = v_42;
}
_ => {
__nm_trap();
}
}
}
x_44 = r_43;
t_45 = a0.f_0.clone();
t_46 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_47 = a0.f_1.clone();
t_52 = { let __c0 = v_36.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_48(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_53 = k_std_array_any_618d8fc9_u(t_52, x_44.clone());
if (t_53) != 0 {
r_79 = x_44;
} else {
t_54 = { let mut __t = x_44; let __v = v_36; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_55 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_56 = t_55;
t_58 = 0u64;
t_59 = (t_54.len() as u64);
'l_L_60: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_58) >= (t_59)) as u8)) != 0 {
break 'l_L_60;
} else {
}
t_57 = t_54[__nm_ix(t_58)].clone();
t_66 = { let __c0 = t_57.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_61(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_67 = k_std_array_filter_b5f35768_u(t_66, t_56.clone());
t_68 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_69 = { let mut __t = t_68; let __v = t_57.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_70 = k_std_array_concat_da9859ec_u(t_67, t_69);
t_77 = { let __c0 = t_57; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_71(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_78 = k_std_array_filter_b5f35768_u(t_77, t_56);
t_56 = k_std_array_concat_da9859ec_u(t_70, t_78);
t_58 = (t_58).wrapping_add(1u64);
}
r_79 = t_56;
}
t_80 = k_std_map_insert_9dcaf6ae_u(t_46, t_47, x_38, r_79);
t_81 = a0.f_2.clone();
r_82 = Tstrata_types_LedgerState { f_0: t_45, f_1: t_80, f_2: t_81 };
}
_ => {
__nm_trap();
}
}
}
r_376 = r_82;
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
v_85 = __f2.clone();
t_86 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_87 = cp_4.f_1.clone();
t_88 = k_strata_kernel_ledger_account_key_30bdee25(v_83);
t_89 = k_std_map_get_1c58c2e9_u(t_86, t_87, t_88);
{ let __nm_s = t_89;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_91 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_90 = __f0.clone();
r_91 = v_90;
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
t_98 = { let __c0 = v_84; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_93(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
x_99 = k_std_array_filter_b5f35768_u(t_98, x_92);
t_100 = Big::S(0i64);
t_101 = __nm_bofu((((x_99.len() as u64)) as u128));
t_102 = __nm_bofu(((v_85) as u128));
t_103 = k_std_int_min_dc475d91_u(t_101, t_102);
t_104 = __nm_bofu((((x_99.len() as u64)) as u128));
if (((__nm_blt(t_100.clone(), Big::S(0i64))) | (((__nm_blt(t_103.clone(), Big::S(0i64))) | (((__nm_blt(t_104.clone(), t_100.clone())) | (__nm_blt(__nm_bsub(t_104.clone(), t_100.clone()), t_103.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.partial", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_105 = __nm_arr_slice("strata.kernel.ledger.partial", x_99, ((__nm_btos(t_100)) as u64), ((__nm_btos(t_103)) as u64));
t_106 = a0;
t_108 = 0u64;
t_109 = (t_105.len() as u64);
'l_L_110: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_108) >= (t_109)) as u8)) != 0 {
break 'l_L_110;
} else {
}
t_107 = t_105[__nm_ix(t_108)].clone();
t_111 = t_107.f_0.clone();
x_112 = k_strata_kernel_ledger_account_key_30bdee25(t_111);
t_113 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_114 = t_106.f_1.clone();
t_115 = k_std_map_get_1c58c2e9_u(t_113, t_114, x_112.clone());
{ let __nm_s = t_115;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_117 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_116 = __f0.clone();
r_117 = v_116;
}
_ => {
__nm_trap();
}
}
}
x_118 = r_117;
t_119 = t_106.f_0.clone();
t_120 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_121 = t_106.f_1.clone();
t_126 = { let __c0 = t_107.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_122(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_127 = k_std_array_any_618d8fc9_u(t_126, x_118.clone());
if (t_127) != 0 {
r_153 = x_118;
} else {
t_128 = { let mut __t = x_118; let __v = t_107; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_129 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_130 = t_129;
t_132 = 0u64;
t_133 = (t_128.len() as u64);
'l_L_134: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_132) >= (t_133)) as u8)) != 0 {
break 'l_L_134;
} else {
}
t_131 = t_128[__nm_ix(t_132)].clone();
t_140 = { let __c0 = t_131.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_135(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_141 = k_std_array_filter_b5f35768_u(t_140, t_130.clone());
t_142 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_143 = { let mut __t = t_142; let __v = t_131.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_144 = k_std_array_concat_da9859ec_u(t_141, t_143);
t_151 = { let __c0 = t_131; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_145(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_152 = k_std_array_filter_b5f35768_u(t_151, t_130);
t_130 = k_std_array_concat_da9859ec_u(t_144, t_152);
t_132 = (t_132).wrapping_add(1u64);
}
r_153 = t_130;
}
t_154 = k_std_map_insert_9dcaf6ae_u(t_120, t_121, x_112, r_153);
t_155 = t_106.f_2.clone();
t_106 = Tstrata_types_LedgerState { f_0: t_119, f_1: t_154, f_2: t_155 };
t_108 = (t_108).wrapping_add(1u64);
}
r_376 = t_106;
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
v_156 = __f0.clone();
v_157 = __f1.clone();
v_158 = __f2.clone();
v_159 = __f3.clone();
v_160 = __f4.clone();
t_168 = { let __c0 = v_156; let __c1 = v_157; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_161(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_169 = cp_4.f_0.clone();
t_170 = k_std_map_values_0d00efc3(t_169);
x_171 = k_std_array_filter_aa6cae92_u(t_168, t_170);
t_172 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
t_173 = t_172;
t_175 = 0u64;
t_176 = (x_171.len() as u64);
'l_L_177: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_175) >= (t_176)) as u8)) != 0 {
break 'l_L_177;
} else {
}
t_174 = x_171[__nm_ix(t_175)].clone();
t_183 = { let __c0 = v_158.clone(); let __c1 = t_174.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_178(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_184 = k_std_array_filter_aa6cae92_u(t_183, t_173.clone());
t_185 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
t_186 = { let mut __t = t_185; let __v = t_174.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_187 = k_std_array_concat_bc870d85_u(t_184, t_186);
t_193 = { let __c0 = v_158.clone(); let __c1 = t_174; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_188(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_194 = k_std_array_filter_aa6cae92_u(t_193, t_173);
t_173 = k_std_array_concat_bc870d85_u(t_187, t_194);
t_175 = (t_175).wrapping_add(1u64);
}
x_195 = t_173;
t_196 = Big::S(0i64);
t_197 = __nm_bofu((((x_195.len() as u64)) as u128));
t_198 = __nm_bofu(((v_159) as u128));
t_199 = __nm_bofu(((v_160) as u128));
t_200 = __nm_badd(t_198, t_199);
t_201 = k_std_int_min_dc475d91_u(t_197, t_200);
t_202 = __nm_bofu((((x_195.len() as u64)) as u128));
if (((__nm_blt(t_196.clone(), Big::S(0i64))) | (((__nm_blt(t_201.clone(), Big::S(0i64))) | (((__nm_blt(t_202.clone(), t_196.clone())) | (__nm_blt(__nm_bsub(t_202.clone(), t_196.clone()), t_201.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.partial", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_203 = __nm_arr_slice("strata.kernel.ledger.partial", x_195, ((__nm_btos(t_196)) as u64), ((__nm_btos(t_201)) as u64));
t_204 = a0;
t_206 = 0u64;
t_207 = (t_203.len() as u64);
'l_L_208: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_206) >= (t_207)) as u8)) != 0 {
break 'l_L_208;
} else {
}
t_205 = t_203[__nm_ix(t_206)].clone();
t_209 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_210 = t_204.f_0.clone();
t_211 = t_205.f_0.clone();
t_212 = k_strata_kernel_ledger_account_key_30bdee25(t_211);
t_213 = k_std_map_insert_c33152ce_u(t_209, t_210, t_212, t_205);
t_204 = Tstrata_types_LedgerState { f_0: t_213, ..t_204 };
t_206 = (t_206).wrapping_add(1u64);
}
r_376 = t_204;
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
v_214 = __f0.clone();
t_215 = cp_4.f_0.clone();
t_216 = k_std_map_values_0d00efc3(t_215);
t_217 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
t_218 = t_217;
t_220 = 0u64;
t_221 = (t_216.len() as u64);
'l_L_222: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_220) >= (t_221)) as u8)) != 0 {
break 'l_L_222;
} else {
}
t_219 = t_216[__nm_ix(t_220)].clone();
{ let __nm_s = t_218.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_223 = t_219.f_2.clone();
t_224 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_223, v_214.clone());
if (t_224) != 0 {
r_225 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_219)) };
} else {
r_225 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}
r_227 = r_225;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_226 = __f0.clone();
r_227 = t_218;
}
_ => {
__nm_trap();
}
}
}
t_218 = r_227;
t_220 = (t_220).wrapping_add(1u64);
}
x_228 = t_218;
{ let __nm_s = x_228;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_235 = a0;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_229 = __f0.clone();
t_230 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_231 = a0.f_0.clone();
t_232 = v_229.f_0.clone();
t_233 = k_strata_kernel_ledger_account_key_30bdee25(t_232);
t_234 = k_std_map_insert_c33152ce_u(t_230, t_231, t_233, v_229);
r_235 = Tstrata_types_LedgerState { f_0: t_234, ..a0 };
}
_ => {
__nm_trap();
}
}
}
r_376 = r_235;
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
v_236 = __f0.clone();
t_237 = cp_4.f_0.clone();
t_238 = k_std_map_values_0d00efc3(t_237);
t_239 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
t_240 = t_239;
t_242 = 0u64;
t_243 = (t_238.len() as u64);
'l_L_244: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_242) >= (t_243)) as u8)) != 0 {
break 'l_L_244;
} else {
}
t_241 = t_238[__nm_ix(t_242)].clone();
{ let __nm_s = t_240.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_245 = t_241.f_1.clone();
{ let __nm_s = t_245;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_250 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_246 = __f0.clone();
{ let __nm_s = v_246;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_247 = __f0.clone();
r_249 = 0u8;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_248 = __f0.clone();
r_249 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_248, v_236.clone());
}
_ => {
__nm_trap();
}
}
}
r_250 = r_249;
}
_ => {
__nm_trap();
}
}
}
if (r_250) != 0 {
r_251 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_241)) };
} else {
r_251 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}
r_253 = r_251;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_252 = __f0.clone();
r_253 = t_240;
}
_ => {
__nm_trap();
}
}
}
t_240 = r_253;
t_242 = (t_242).wrapping_add(1u64);
}
x_254 = t_240;
{ let __nm_s = x_254;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_261 = a0;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_255 = __f0.clone();
t_256 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_257 = a0.f_0.clone();
t_258 = v_255.f_0.clone();
t_259 = k_strata_kernel_ledger_account_key_30bdee25(t_258);
t_260 = k_std_map_insert_c33152ce_u(t_256, t_257, t_259, v_255);
r_261 = Tstrata_types_LedgerState { f_0: t_260, ..a0 };
}
_ => {
__nm_trap();
}
}
}
r_376 = r_261;
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
v_262 = __f0.clone();
v_263 = __f1.clone();
v_264 = __f2.clone();
t_265 = cp_4.f_2.clone();
{ let __nm_s = t_265;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_267 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_266 = __f0.clone();
r_267 = v_266;
}
_ => {
__nm_trap();
}
}
}
t_268 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
t_269 = t_268;
t_271 = 0u64;
t_272 = (r_267.len() as u64);
'l_L_273: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_271) >= (t_272)) as u8)) != 0 {
break 'l_L_273;
} else {
}
t_270 = r_267[__nm_ix(t_271)].clone();
{ let __nm_s = t_269.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
t_274 = v_264.f_0.clone();
t_275 = k_strata_kernel_ledger_is_account_limit_446384ee_u(t_270.clone(), v_262.clone(), v_263.clone(), t_274);
if (t_275) != 0 {
r_276 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C1(t_270)) };
} else {
r_276 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}
r_278 = r_276;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_277 = __f0.clone();
r_278 = t_269;
}
_ => {
__nm_trap();
}
}
}
t_269 = r_278;
t_271 = (t_271).wrapping_add(1u64);
}
x_279 = t_269;
{ let __nm_s = x_279;
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_315 = a0;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_280 = __f0.clone();
t_281 = a0.f_2.clone();
{ let __nm_s = t_281;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_283 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_282 = __f0.clone();
r_283 = v_282;
}
_ => {
__nm_trap();
}
}
}
x_284 = r_283;
t_285 = a0.f_0.clone();
t_286 = a0.f_1.clone();
t_289 = { let __c0 = v_280.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_287(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_290 = k_std_array_any_b535d3c4_u(t_289, x_284.clone());
if (t_290) != 0 {
r_313 = x_284;
} else {
t_291 = { let mut __t = x_284; let __v = v_280; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_292 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_293 = t_292;
t_295 = 0u64;
t_296 = (t_291.len() as u64);
'l_L_297: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_295) >= (t_296)) as u8)) != 0 {
break 'l_L_297;
} else {
}
t_294 = t_291[__nm_ix(t_295)].clone();
t_302 = { let __c0 = t_294.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_298(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_303 = k_std_array_filter_8eab7c17_u(t_302, t_293.clone());
t_304 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_305 = { let mut __t = t_304; let __v = t_294.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_306 = k_std_array_concat_006338b0_u(t_303, t_305);
t_311 = { let __c0 = t_294; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_307(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_312 = k_std_array_filter_8eab7c17_u(t_311, t_293);
t_293 = k_std_array_concat_006338b0_u(t_306, t_312);
t_295 = (t_295).wrapping_add(1u64);
}
r_313 = t_293;
}
t_314 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(r_313)) };
r_315 = Tstrata_types_LedgerState { f_0: t_285, f_1: t_286, f_2: t_314 };
}
_ => {
__nm_trap();
}
}
}
r_376 = r_315;
}
__nm_Tstrata_types_LedgerNeed::C7 => {
t_316 = cp_4.f_2.clone();
{ let __nm_s = t_316;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_318 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_317 = __f0.clone();
r_318 = v_317;
}
_ => {
__nm_trap();
}
}
}
t_319 = a0;
t_321 = 0u64;
t_322 = (r_318.len() as u64);
'l_L_323: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_321) >= (t_322)) as u8)) != 0 {
break 'l_L_323;
} else {
}
t_320 = r_318[__nm_ix(t_321)].clone();
t_324 = t_319.f_2.clone();
{ let __nm_s = t_324;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_326 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_325 = __f0.clone();
r_326 = v_325;
}
_ => {
__nm_trap();
}
}
}
x_327 = r_326;
t_328 = t_319.f_0.clone();
t_329 = t_319.f_1.clone();
t_332 = { let __c0 = t_320.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_330(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_333 = k_std_array_any_b535d3c4_u(t_332, x_327.clone());
if (t_333) != 0 {
r_356 = x_327;
} else {
t_334 = { let mut __t = x_327; let __v = t_320; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_335 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_336 = t_335;
t_338 = 0u64;
t_339 = (t_334.len() as u64);
'l_L_340: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_338) >= (t_339)) as u8)) != 0 {
break 'l_L_340;
} else {
}
t_337 = t_334[__nm_ix(t_338)].clone();
t_345 = { let __c0 = t_337.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_341(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_346 = k_std_array_filter_8eab7c17_u(t_345, t_336.clone());
t_347 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_348 = { let mut __t = t_347; let __v = t_337.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_349 = k_std_array_concat_006338b0_u(t_346, t_348);
t_354 = { let __c0 = t_337; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_350(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_355 = k_std_array_filter_8eab7c17_u(t_354, t_336);
t_336 = k_std_array_concat_006338b0_u(t_349, t_355);
t_338 = (t_338).wrapping_add(1u64);
}
r_356 = t_336;
}
t_357 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(r_356)) };
t_319 = Tstrata_types_LedgerState { f_0: t_328, f_1: t_329, f_2: t_357 };
t_321 = (t_321).wrapping_add(1u64);
}
r_376 = t_319;
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
v_358 = __f0.clone();
v_359 = __f1.clone();
v_360 = __f2.clone();
t_361 = cp_4.f_0.clone();
t_362 = k_std_map_values_0d00efc3(t_361);
t_363 = Tstrata_types_Timestamp { f_0: v_359 };
t_364 = __nm_bofu(((v_360) as u128));
x_365 = k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u(t_362, v_358, t_363, t_364);
t_366 = a0;
t_368 = 0u64;
t_369 = (x_365.len() as u64);
'l_L_370: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_368) >= (t_369)) as u8)) != 0 {
break 'l_L_370;
} else {
}
t_367 = x_365[__nm_ix(t_368)].clone();
t_371 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_372 = t_366.f_0.clone();
t_373 = t_367.f_0.clone();
t_374 = k_strata_kernel_ledger_account_key_30bdee25(t_373);
t_375 = k_std_map_insert_c33152ce_u(t_371, t_372, t_374, t_367);
t_366 = Tstrata_types_LedgerState { f_0: t_375, ..t_366 };
t_368 = (t_368).wrapping_add(1u64);
}
r_376 = t_366;
}
_ => {
__nm_trap();
}
}
}
return r_376;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_122(mut cp_123: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_124: u64 = 0u64;
let mut t_125: u64 = 0u64;
t_124 = a0.f_1.clone();
t_125 = cp_123.f_1.clone();
return (((t_124) == (t_125)) as u8);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_135(mut cp_136: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_137: u64 = 0u64;
let mut t_138: u64 = 0u64;
let mut t_139: u8 = 0u8;
t_137 = cp_136.f_1.clone();
t_138 = a0.f_1.clone();
t_139 = (((t_137) < (t_138)) as u8);
return ((t_139) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_145(mut cp_146: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_147: u64 = 0u64;
let mut t_148: u64 = 0u64;
let mut t_149: u8 = 0u8;
let mut t_150: u8 = 0u8;
t_147 = cp_146.f_1.clone();
t_148 = a0.f_1.clone();
t_149 = (((t_147) < (t_148)) as u8);
t_150 = ((t_149) ^ (1u8));
return ((t_150) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_161(mut cp_163: Tstrata_types_LedgerUnit, mut cp_166: Tstrata_types_LedgerScope, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_162: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_164: u8 = 0u8;
let mut t_165: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_167: u8 = 0u8;
t_162 = a0.f_2.clone();
t_164 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_162, cp_163);
t_165 = a0.f_3.clone();
t_167 = k_strata_types_LedgerScope_eq_0e7e183a_u(t_165, cp_166);
return ((t_164) & (t_167));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_178(mut cp_179: Tstrata_types_LedgerOrder, mut cp_180: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_181: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_182: u8 = 0u8;
t_181 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_179, a0, cp_180);
{ let __nm_s = t_181;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_182 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_182 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_182 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_182;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_188(mut cp_189: Tstrata_types_LedgerOrder, mut cp_190: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_191: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_192: u8 = 0u8;
t_191 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_189, a0, cp_190);
{ let __nm_s = t_191;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_192 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_192 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_192 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_192) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_287(mut cp_288: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_288);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_298(mut cp_299: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_300: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_301: u8 = 0u8;
t_300 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_299);
{ let __nm_s = t_300;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_301 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_301 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_301 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_301;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_307(mut cp_308: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_309: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_310: u8 = 0u8;
t_309 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_308);
{ let __nm_s = t_309;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_310 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_310 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_310 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_310) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_330(mut cp_331: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_331);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_341(mut cp_342: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_343: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_344: u8 = 0u8;
t_343 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_342);
{ let __nm_s = t_343;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_344 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_344 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_344 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_344;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_350(mut cp_351: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_352: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_353: u8 = 0u8;
t_352 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_351);
{ let __nm_s = t_352;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_353 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_353 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_353 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_353) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_48(mut cp_49: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
t_50 = a0.f_1.clone();
t_51 = cp_49.f_1.clone();
return (((t_50) == (t_51)) as u8);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_61(mut cp_62: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_63: u64 = 0u64;
let mut t_64: u64 = 0u64;
let mut t_65: u8 = 0u8;
t_63 = cp_62.f_1.clone();
t_64 = a0.f_1.clone();
t_65 = (((t_63) < (t_64)) as u8);
return ((t_65) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_71(mut cp_72: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_73: u64 = 0u64;
let mut t_74: u64 = 0u64;
let mut t_75: u8 = 0u8;
let mut t_76: u8 = 0u8;
t_73 = cp_72.f_1.clone();
t_74 = a0.f_1.clone();
t_75 = (((t_73) < (t_74)) as u8);
t_76 = ((t_75) ^ (1u8));
return ((t_76) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_93(mut cp_94: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut v_95: u64 = 0u64;
let mut t_96: u64 = 0u64;
let mut r_97: u8 = 0u8;
{ let __nm_s = cp_94;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_97 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_95 = __f0.clone();
t_96 = a0.f_1.clone();
r_97 = (((v_95) < (t_96)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_0(mut cp_25: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>> {
return { let __c0 = a0; let __c1 = cp_25; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_1(mut cp_23: Tstrata_types_Principal, mut cp_24: Tstrata_types_TenantState, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>> {
return { let __c0 = cp_23; let __c1 = cp_24; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_fa0a2375| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_2(mut cp_20: Tstrata_types_Principal, mut cp_21: Tstrata_types_TenantState, mut cp_22: Tstrata_types_Timestamp, mut a0: Tstd_Option_fa0a2375) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>> {
return { let __c0 = a0; let __c1 = cp_20; let __c2 = cp_21; let __c3 = cp_22; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> u8> { k_strata_kernel_ledger_policy_account_perm_667cf088_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_3(mut cp_16: Tstd_Option_fa0a2375, mut cp_17: Tstrata_types_Principal, mut cp_18: Tstrata_types_TenantState, mut cp_19: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8> {
return { let __c0 = cp_16; let __c1 = cp_17; let __c2 = a0; let __c3 = cp_18; let __c4 = cp_19; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_ledger_policy_account_perm_667cf088_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_l_4(mut cp_5: Tstd_Option_fa0a2375, mut cp_7: Tstrata_types_Principal, mut cp_9: Tstrata_types_LedgerUnit, mut cp_12: Tstrata_types_TenantState, mut cp_13: Tstrata_types_Timestamp, mut a0: Arc<str>) -> u8 {
let mut v_6: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_10: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_11: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
{ let __nm_s = cp_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_6 = __f0.clone();
t_8 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(cp_7.clone(), cp_5.clone());
t_10 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
x_11 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(cp_5, cp_9.clone(), a0, t_10);
t_14 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(cp_12, cp_7, cp_13, cp_9, x_11);
r_15 = ((t_8) | (t_14));
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_ledger_policy_bounded_285f5a72_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> u8 {
let mut x_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_18: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_19: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
x_2 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_1.clone(), a0);
t_3 = cp_1.f_5.clone();
t_18 = { let __c0 = x_2; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_ledger_policy_bounded_285f5a72_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_19 = t_3.f_6.clone();
t_20 = k_std_map_values_8f64977d(t_19);
return k_std_array_any_44989b9c_u(t_18, t_20);
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_l_4(mut cp_14: Tstd_Set_a4e5261e, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_5: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_8: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_10: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_11: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_15: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
t_5 = a0.f_2.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_6 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_7 = __f0.clone();
r_8 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_9 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_10 = a0.f_3.clone();
t_11 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_12 = k_std_set_has_996aac9e_u(t_9, t_10, t_11);
t_13 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_15 = a0.f_1.clone();
t_16 = k_std_set_has_4580e789_u(t_13, cp_14, t_15);
t_17 = ((t_12) & (t_16));
return ((r_8) & (t_17));
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_0(mut cp_32: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>> {
return { let __c0 = a0; let __c1 = cp_32; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_1(mut cp_30: Tstrata_types_Principal, mut cp_31: Tstrata_types_TenantState, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>> {
return { let __c0 = cp_30; let __c1 = cp_31; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_2(mut cp_27: Tstrata_types_Principal, mut cp_28: Tstrata_types_TenantState, mut cp_29: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> {
return { let __c0 = cp_27; let __c1 = a0; let __c2 = cp_28; let __c3 = cp_29; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_3(mut cp_23: Tstrata_types_Principal, mut cp_24: Tstrata_types_LedgerOwner, mut cp_25: Tstrata_types_TenantState, mut cp_26: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> {
return { let __c0 = cp_23; let __c1 = cp_24; let __c2 = a0; let __c3 = cp_25; let __c4 = cp_26; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> { k_strata_kernel_ledger_policy_entry_permit_90159879_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_4(mut cp_18: Tstrata_types_Principal, mut cp_19: Tstrata_types_LedgerOwner, mut cp_20: Tstrata_types_LedgerUnit, mut cp_21: Tstrata_types_TenantState, mut cp_22: Tstrata_types_Timestamp, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> {
return { let __c0 = cp_18; let __c1 = cp_19; let __c2 = cp_20; let __c3 = a0; let __c4 = cp_21; let __c5 = cp_22; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_policy_entry_permit_90159879_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_l_5(mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_LedgerOwner, mut cp_11: Tstrata_types_LedgerUnit, mut cp_12: Arc<str>, mut cp_15: Tstrata_types_TenantState, mut cp_16: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_8: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_13: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_14: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_17: u8 = 0u8;
t_8 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_7.clone())) };
t_9 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(cp_6.clone(), t_8);
t_10 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_7)) };
t_13 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(a0)) };
x_14 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(t_10, cp_11.clone(), cp_12, t_13);
t_17 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(cp_15, cp_6, cp_16, cp_11, x_14);
return ((t_9) | (t_17));
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_0(mut cp_23: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>> {
return { let __c0 = a0; let __c1 = cp_23; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_1(mut cp_21: Tstrata_types_Principal, mut cp_22: Tstrata_types_TenantState, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>> {
return { let __c0 = cp_21; let __c1 = cp_22; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_2(mut cp_18: Tstrata_types_Principal, mut cp_19: Tstrata_types_TenantState, mut cp_20: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> {
return { let __c0 = a0; let __c1 = cp_18; let __c2 = cp_19; let __c3 = cp_20; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_l_3(mut cp_4: Tstrata_types_LedgerAccount, mut cp_7: Tstrata_types_Principal, mut cp_14: Tstrata_types_TenantState, mut cp_15: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_5: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_11: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_12: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_13: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_16: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_17: u8 = 0u8;
t_5 = cp_4.f_3.clone();
x_6 = t_5.f_0.clone();
t_8 = cp_4.f_1.clone();
t_9 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(cp_7.clone(), t_8);
t_10 = cp_4.f_1.clone();
t_11 = cp_4.f_2.clone();
t_12 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(a0)) };
x_13 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(t_10, t_11, x_6, t_12);
t_16 = cp_4.f_2.clone();
t_17 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(cp_14, cp_7, cp_15, t_16, x_13);
return ((t_9) | (t_17));
}

pub fn k_strata_kernel_ledger_policy_owns_9299a1e5(mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_fa0a2375) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_fa0a2375| -> u8 { k_strata_kernel_ledger_policy_owns_9299a1e5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fa0a2375) -> u8>) };
}

pub fn k_strata_kernel_ledger_policy_owns_9299a1e5_l_0(mut cp_1: Tstrata_types_Principal, mut a0: Tstd_Option_fa0a2375) -> u8 {
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_5: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_3 = __f0.clone();
{ let __nm_s = v_3;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_4 = __f0.clone();
r_6 = k_strata_types_PrincipalId_eq_f32e258b_u(v_2, v_4);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_5 = __f0.clone();
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_ledger_pool_tree_a1314f42(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<Vec<Tstrata_types_LedgerPoolName>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<Vec<Tstrata_types_LedgerPoolName>> { k_strata_kernel_ledger_pool_tree_a1314f42_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<Vec<Tstrata_types_LedgerPoolName>>>) };
}

pub fn k_strata_kernel_ledger_pool_tree_a1314f42_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_LedgerPoolName) -> Arc<Vec<Tstrata_types_LedgerPoolName>> {
let mut t_2: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut v_4: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut x_21: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_22: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_23: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_25: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_30: Tstd_Option_be921c6a = Tstd_Option_be921c6a::__nm_zero();
let mut v_31: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_32: u8 = 0u8;
let mut t_35: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>);
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_40: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut r_41: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut r_42: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
t_2 = cp_1.f_15.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_3 = Arc::new(Vec::<Tstrata_types_LedgerPoolName>::new());
r_42 = { let mut __t = t_3; let __v = a0; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_4 = __f0.clone();
t_5 = Big::S(0i64);
t_6 = Big::S(1i64);
t_7 = v_4.f_1.clone();
t_8 = k_std_map_size_25989d45(t_7);
t_9 = __nm_badd(t_6, t_8);
x_10 = k_std_array_range_b5e8a0dd_u(t_5, t_9);
t_11 = Arc::new(Vec::<Tstrata_types_LedgerPoolName>::new());
t_12 = { let mut __t = t_11; let __v = a0; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
t_13 = t_12;
t_15 = 0u64;
t_16 = (x_10.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.ledger.pool_tree");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = x_10[__nm_ix(t_15)].clone();
t_18 = __nm_bofu((((t_13.len() as u64)) as u128));
t_19 = __nm_blt(t_14.clone(), t_18);
if (t_19) != 0 {
t_20 = __nm_bofu((((t_13.len() as u64)) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_14.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.pool_tree", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_21 = t_13[__nm_ix(((__nm_btos(t_14)) as u64))].clone();
t_22 = v_4.f_1.clone();
t_23 = k_std_map_entries_e2bdb017(t_22);
t_24 = t_13;
t_26 = 0u64;
t_27 = (t_23.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.ledger.pool_tree");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_23[__nm_ix(t_26)].clone();
t_29 = t_25.f_1.clone();
t_30 = t_29.f_2.clone();
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_be921c6a::C0 => {
r_32 = 0u8;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_31 = __f0.clone();
r_32 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_31, x_21.clone());
}
_ => {
__nm_trap();
}
}
}
t_35 = { let __c0 = t_25.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> u8 { k_strata_kernel_ledger_pool_tree_a1314f42_l_33(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>) };
t_36 = k_std_array_any_30dea2ad_u(t_35, t_24.clone());
t_37 = ((t_36) ^ (1u8));
t_38 = ((r_32) & (t_37));
if (t_38) != 0 {
t_39 = t_25.f_0.clone();
r_40 = { let mut __t = t_24; let __v = t_39; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
} else {
r_40 = t_24;
}
t_24 = r_40;
t_26 = (t_26).wrapping_add(1u64);
}
r_41 = t_24;
} else {
r_41 = t_13;
}
t_13 = r_41;
t_15 = (t_15).wrapping_add(1u64);
}
r_42 = t_13;
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_ledger_pool_tree_a1314f42_l_33(mut cp_34: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerPoolName) -> u8 {
return k_strata_types_LedgerPoolName_eq_c1f66e0f_u(a0, cp_34);
}

pub fn k_strata_kernel_ledger_post_2c275c46(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerPostingRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPostingRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7> { k_strata_kernel_ledger_post_2c275c46_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPostingRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7>>) };
}

pub fn k_strata_kernel_ledger_post_2c275c46_l_0(mut cp_5: Tstrata_types_State, mut a0: Tstrata_types_LedgerPostingRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7> {
return { let __c0 = cp_5; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_e2eba7b7 { k_strata_kernel_ledger_post_2c275c46_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7>) };
}

pub fn k_strata_kernel_ledger_post_2c275c46_l_1(mut cp_2: Tstrata_types_State, mut cp_4: Tstrata_types_LedgerPostingRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_3: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
t_3 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
return k_strata_kernel_ledger_post_after_999b81e7_u(cp_2, t_3, cp_4, a0);
}

pub fn k_strata_kernel_ledger_posting_needs_ea575041(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_LedgerPostingRequest) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPostingRequest| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_posting_needs_ea575041_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPostingRequest) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_posting_needs_ea575041_l_0(mut cp_3: Tstrata_types_TenantId, mut a0: Tstrata_types_LedgerPostingRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_1: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut x_2: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_5: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut x_6: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_9: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_13: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_16: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_17: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_18: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_19: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_1 = a0.f_6.clone();
x_2 = k_strata_kernel_ledger_scope_text_dc8db58d(t_1);
t_4 = a0.f_0.clone();
t_5 = a0.f_1.clone();
x_6 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_3, t_4, t_5, x_2.clone());
t_7 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_8 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_6.clone())) };
t_9 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_8)) };
t_10 = { let mut __t = t_7; let __v = t_9; __nm_push("strata.kernel.ledger.posting_needs", &mut __t, __v); __t };
t_11 = a0.f_3.clone();
t_12 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C1(x_6, t_11)) };
t_13 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_12)) };
t_14 = { let mut __t = t_10; let __v = t_13; __nm_push("strata.kernel.ledger.posting_needs", &mut __t, __v); __t };
t_15 = a0.f_0.clone();
t_16 = a0.f_1.clone();
t_17 = k_strata_kernel_ledger_scope_value_6b18bec3(x_2);
t_18 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(t_15, t_16, t_17)) };
t_19 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_18)) };
return { let mut __t = t_14; let __v = t_19; __nm_push("strata.kernel.ledger.posting_needs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5(mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>> { k_strata_kernel_ledger_ranked_needs_6097b1c5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>>) };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_l_0(mut cp_41: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>> {
return { let __c0 = cp_41; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOrder| -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>> { k_strata_kernel_ledger_ranked_needs_6097b1c5_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>) };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_l_1(mut cp_39: Tstrata_types_LedgerUnit, mut cp_40: Arc<str>, mut a0: Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>> {
return { let __c0 = cp_39; let __c1 = cp_40; let __c2 = a0; (Arc::new(move |_a0: u32| -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa> { k_strata_kernel_ledger_ranked_needs_6097b1c5_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>) };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_l_2(mut cp_36: Tstrata_types_LedgerUnit, mut cp_37: Arc<str>, mut cp_38: Tstrata_types_LedgerOrder, mut a0: u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa> {
return { let __c0 = a0; let __c1 = cp_36; let __c2 = cp_37; let __c3 = cp_38; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Tstrata_types_Result_2444e8aa { k_strata_kernel_ledger_ranked_needs_6097b1c5_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>) };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_l_3(mut cp_8: u32, mut cp_25: Tstrata_types_LedgerUnit, mut cp_26: Arc<str>, mut cp_28: Tstrata_types_LedgerOrder, mut a0: Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa {
let mut t_4: u32 = 0u32;
let mut t_5: u32 = 0u32;
let mut t_6: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_7: u32 = 0u32;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: u32 = 0u32;
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: u32 = 0u32;
let mut t_20: Big = Big::default();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_29: u32 = 0u32;
let mut t_30: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_31: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_33: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
let mut v_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_35: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
t_4 = k_strata_kernel_ledger_DEFAULT_RANK_PAGE_a016ac15(0u8);
t_5 = k_strata_kernel_ledger_MAX_RANK_PAGE_412b4a8c(0u8);
t_6 = k_strata_kernel_ledger_page_d6bef7f7_u(a0, t_4, t_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_7 = __f0.clone();
t_9 = __nm_bofu(((cp_8) as u128));
t_10 = __nm_bofu(((v_7) as u128));
x_11 = __nm_badd(t_9, t_10);
t_12 = k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(0u8);
t_13 = __nm_bofu(((t_12) as u128));
t_14 = __nm_blt(t_13, x_11.clone());
if (t_14) != 0 {
t_15 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_16 = __nm_bdec(x_11);
t_17 = __nm_cat(&*(Arc::<str>::from("scan-bound-exceeded: the listing would examine ")), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(" accounts, more than ")));
t_19 = k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(0u8);
t_20 = __nm_bofu(((t_19) as u128));
t_21 = __nm_bdec(t_20);
t_22 = __nm_cat(&*(t_18), &*(t_21));
t_23 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_15, Arc::<str>::from("ledger:scan-bound-exceeded"), t_22);
r_33 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(t_23)) };
} else {
t_24 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_27 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_26);
t_29 = (v_7).wrapping_add(1u32);
t_30 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(cp_25, t_27, cp_28, cp_8, t_29)) };
t_31 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_30)) };
t_32 = { let mut __t = t_24; let __v = t_31; __nm_push("strata.kernel.ledger.ranked_needs", &mut __t, __v); __t };
r_33 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C0(t_32)) };
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_34 = __f0.clone();
r_35 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

pub fn k_strata_kernel_ledger_read_balance_ba483680(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>> { k_strata_kernel_ledger_read_balance_ba483680_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>>>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_0(mut cp_63: Tstrata_types_State, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>> {
return { let __c0 = cp_63; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> { k_strata_kernel_ledger_read_balance_ba483680_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_1(mut cp_61: Tstrata_types_State, mut cp_62: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> {
return { let __c0 = cp_61; let __c1 = cp_62; let __c2 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> { k_strata_kernel_ledger_read_balance_ba483680_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_2(mut cp_58: Tstrata_types_State, mut cp_59: Tstrata_types_LedgerOwner, mut cp_60: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> {
return { let __c0 = cp_58; let __c1 = cp_59; let __c2 = cp_60; let __c3 = a0; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> { k_strata_kernel_ledger_read_balance_ba483680_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_3(mut cp_54: Tstrata_types_State, mut cp_55: Tstrata_types_LedgerOwner, mut cp_56: Tstrata_types_LedgerUnit, mut cp_57: Arc<str>, mut a0: u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> {
return { let __c0 = cp_54; let __c1 = cp_55; let __c2 = cp_56; let __c3 = cp_57; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_18778fd6 { k_strata_kernel_ledger_read_balance_ba483680_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_4(mut cp_5: Tstrata_types_State, mut cp_9: Tstrata_types_LedgerOwner, mut cp_14: Tstrata_types_LedgerUnit, mut cp_23: Arc<str>, mut cp_34: u8, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
let mut t_6: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_7: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_8: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_10: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_11: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_12: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_18: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_21: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_22: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_28: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_29: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_30: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_31: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_32: u8 = 0u8;
let mut t_33: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_35: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_39: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_40: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_43: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_44: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_45: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_48: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_49: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_51: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_52: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_53: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
t_6 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_5.clone(), a0.clone());
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_7 = __f0.clone();
t_8 = a0.f_1.clone();
t_10 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_9.clone())) };
t_11 = k_strata_kernel_ledger_may_read_98ad4855_u(v_7.clone(), t_8, t_10);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_12 = __f0.clone();
t_13 = v_7.f_5.clone();
t_15 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_13, cp_14.clone());
t_16 = ((t_15) ^ (1u8));
if (t_16) != 0 {
t_17 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(cp_14);
r_49 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_17)) };
} else {
t_18 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_19 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_12, t_18);
t_20 = a0.f_1.clone();
t_21 = a0.f_3.clone();
t_22 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_9.clone())) };
t_24 = k_strata_kernel_ledger_policy_account_perm_667cf088_u(v_7.clone(), t_20, t_21, t_22, cp_14.clone(), cp_23.clone());
t_25 = ((t_24) ^ (1u8));
t_26 = ((t_19) & (t_25));
if (t_26) != 0 {
t_27 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_48 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_27)) };
} else {
t_28 = v_7.f_0.clone();
x_29 = k_strata_kernel_ledger_account_id_baae09fe_u(t_28, cp_9, cp_14.clone(), cp_23.clone());
t_30 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_29.clone())) };
t_31 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_5, t_30);
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_32 = __f0.clone();
t_33 = k_strata_kernel_ledger_header_1054e0dd_u(v_7, x_29.clone());
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
if (cp_34) != 0 {
t_35 = Tstrata_types_LedgerAmount { f_0: (0u64 as i64) };
t_36 = __nm_seq(&*(cp_23.clone()), &*(Arc::<str>::from("")));
t_37 = ((t_36) ^ (1u8));
if (t_37) != 0 {
t_38 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_23);
r_39 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_38)) };
} else {
r_39 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}
t_40 = Tstrata_types_LedgerBalance { f_0: x_29, f_1: cp_14, f_2: t_35, f_3: 0u64, f_4: r_39 };
r_42 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_40)) };
} else {
t_41 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_42 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_41)) };
}
r_45 = r_42;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_ledger_balance_of_39f03729(v_43);
r_45 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_46 = __f0.clone();
r_47 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_47;
}
r_49 = r_48;
}
r_51 = r_49;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_50 = __f0.clone();
r_51 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_50)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_51;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_52 = __f0.clone();
r_53 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_52)) };
}
_ => {
__nm_trap();
}
}
}
return r_53;
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e5b655bd> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_e5b655bd { k_strata_kernel_ledger_read_definitions_5894fe42_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e5b655bd>) };
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_e5b655bd {
let mut t_2: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_5: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_6: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_7: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_8: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_12: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_13: u8 = 0u8;
let mut t_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_15: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_16: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut x_17: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_18: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut x_19: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_20: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>);
let mut t_21: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_23: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_24: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_26: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_27: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_29: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_LedgerDefinitions = Tstrata_types_LedgerDefinitions::__nm_zero();
let mut v_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_42: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_43: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_45: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut v_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_49: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
t_2 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_1.clone(), a0.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_3 = __f0.clone();
t_4 = a0.f_1.clone();
t_5 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
t_6 = k_strata_kernel_ledger_may_read_98ad4855_u(v_3.clone(), t_4, t_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_7 = __f0.clone();
t_8 = a0.f_1.clone();
t_9 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_10 = k_strata_kernel_ledger_holds_d112e576_u(v_3.clone(), t_8, t_9);
if (t_10) != 0 {
t_11 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C7) };
t_12 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_1, t_11);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_13 = __f0.clone();
t_14 = v_3.f_5.clone();
x_15 = k_strata_kernel_ledger_declarations_91c22ab5(t_14);
t_16 = x_15.f_0.clone();
x_17 = k_std_map_keys_6ebba5e6(t_16);
t_18 = x_15.f_1.clone();
x_19 = k_std_map_keys_24c7161e(t_18);
t_20 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { k_strata_types_LedgerLimit_cmp_9a85570c(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>) };
t_21 = x_15.f_2.clone();
t_22 = v_3.f_9.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_27 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_23 = __f0.clone();
t_24 = v_23.f_2.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_26 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_25 = __f0.clone();
r_26 = v_25;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
}
_ => {
__nm_trap();
}
}
}
t_28 = k_std_array_concat_006338b0_u(t_21, r_27);
x_29 = k_std_array_sort_3cd471a2_u(t_20, t_28);
t_30 = Tstrata_types_LedgerDefinitions { f_0: x_17, f_1: x_19, f_2: x_29 };
r_32 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C0(t_30)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_31 = __f0.clone();
r_32 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_32;
} else {
t_33 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_34 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_35 = __nm_cat(&*(Arc::<str>::from("a read of the definitions needs ")), &*(t_34));
t_36 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_37 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_38 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(t_37));
t_39 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_40 = __nm_cat(&*(Arc::<str>::from("does not hold ")), &*(t_39));
t_41 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_38, t_40);
t_42 = { let mut __t = t_36; let __v = t_41; __nm_push("strata.kernel.ledger.read_definitions", &mut __t, __v); __t };
t_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_44 = Tstrata_types_DomainError { f_0: t_33, f_1: t_35, f_2: t_42, f_3: t_43 };
r_45 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(t_44)) };
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_46 = __f0.clone();
r_47 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_48 = __f0.clone();
r_49 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_48)) };
}
_ => {
__nm_trap();
}
}
}
return r_49;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_0(mut cp_135: Tstrata_types_State, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>> {
return { let __c0 = cp_135; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_1(mut cp_133: Tstrata_types_State, mut cp_134: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>> {
return { let __c0 = cp_133; let __c1 = cp_134; let __c2 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_2(mut cp_130: Tstrata_types_State, mut cp_131: Tstrata_types_LedgerOwner, mut cp_132: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>> {
return { let __c0 = cp_130; let __c1 = cp_131; let __c2 = cp_132; let __c3 = a0; (Arc::new(move |_a0: Tstd_Option_dc91a3d8| -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_3(mut cp_126: Tstrata_types_State, mut cp_127: Tstrata_types_LedgerOwner, mut cp_128: Tstrata_types_LedgerUnit, mut cp_129: Arc<str>, mut a0: Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>> {
return { let __c0 = cp_126; let __c1 = cp_127; let __c2 = cp_128; let __c3 = cp_129; let __c4 = a0; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_4(mut cp_121: Tstrata_types_State, mut cp_122: Tstrata_types_LedgerOwner, mut cp_123: Tstrata_types_LedgerUnit, mut cp_124: Arc<str>, mut cp_125: Tstd_Option_dc91a3d8, mut a0: Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>> {
return { let __c0 = cp_121; let __c1 = cp_122; let __c2 = cp_123; let __c3 = a0; let __c4 = cp_124; let __c5 = cp_125; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492> { k_strata_kernel_ledger_read_entries_5ca58da7_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_44(mut cp_45: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut v_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut r_48: u8 = 0u8;
{ let __nm_s = cp_45;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_48 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_46 = __f0.clone();
t_47 = a0.f_1.clone();
r_48 = (((v_46) < (t_47)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_5(mut cp_115: Tstrata_types_State, mut cp_116: Tstrata_types_LedgerOwner, mut cp_117: Tstrata_types_LedgerUnit, mut cp_118: Tstd_Option_e029f5cd, mut cp_119: Arc<str>, mut cp_120: Tstd_Option_dc91a3d8, mut a0: u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492> {
return { let __c0 = cp_115; let __c1 = cp_116; let __c2 = cp_117; let __c3 = cp_118; let __c4 = cp_119; let __c5 = a0; let __c6 = cp_120; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_306a0492 { k_strata_kernel_ledger_read_entries_5ca58da7_l_6(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_6(mut cp_7: Tstrata_types_State, mut cp_11: Tstrata_types_LedgerOwner, mut cp_16: Tstrata_types_LedgerUnit, mut cp_20: Tstd_Option_e029f5cd, mut cp_26: Arc<str>, mut cp_33: u8, mut cp_40: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_306a0492 {
let mut t_8: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_10: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_12: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_13: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_14: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_15: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_21: u32 = 0u32;
let mut t_22: u32 = 0u32;
let mut t_23: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_24: u32 = 0u32;
let mut t_25: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_27: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_28: u32 = 0u32;
let mut t_29: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_30: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_31: u8 = 0u8;
let mut t_32: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_35: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_36: Tstd_Tuple2_12ff1483 = Tstd_Tuple2_12ff1483::__nm_zero();
let mut t_37: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_38: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_39: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_41: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_42: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_43: u8 = 0u8;
let mut t_49: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_50: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut x_59: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: u8 = 0u8;
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut r_66: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_67: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: u8 = 0u8;
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_76: u64 = 0u64;
let mut r_77: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_78: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_79: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_80: u8 = 0u8;
let mut t_88: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut r_89: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_90: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_91: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_92: u8 = 0u8;
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut t_95: u8 = 0u8;
let mut v_96: u64 = 0u64;
let mut r_97: u8 = 0u8;
let mut t_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_101: Tstd_Tuple2_12ff1483 = Tstd_Tuple2_12ff1483::__nm_zero();
let mut r_102: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_103: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_104: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut r_105: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_106: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_107: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_108: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_109: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut r_110: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_111: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_112: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_113: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_114: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
t_8 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_7.clone(), a0.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_9 = __f0.clone();
t_10 = a0.f_1.clone();
t_12 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_11.clone())) };
t_13 = k_strata_kernel_ledger_may_read_98ad4855_u(v_9.clone(), t_10, t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_14 = __f0.clone();
t_15 = v_9.f_5.clone();
t_17 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_15, cp_16.clone());
t_18 = ((t_17) ^ (1u8));
if (t_18) != 0 {
t_19 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(cp_16);
r_110 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_19)) };
} else {
t_21 = k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(0u8);
t_22 = k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(0u8);
t_23 = k_strata_kernel_ledger_page_d6bef7f7_u(cp_20, t_21, t_22);
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_24 = __f0.clone();
t_25 = v_9.f_0.clone();
x_27 = k_strata_kernel_ledger_account_id_baae09fe_u(t_25, cp_11.clone(), cp_16.clone(), cp_26.clone());
x_28 = (v_24).wrapping_add(1u32);
t_29 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_27.clone())) };
t_30 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_7.clone(), t_29);
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_31 = __f0.clone();
t_32 = k_strata_kernel_ledger_header_1054e0dd_u(v_9.clone(), x_27.clone());
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
if (cp_33) != 0 {
t_34 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_35 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_36 = Tstd_Tuple2_12ff1483 { f_0: t_34, f_1: t_35 };
r_38 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C0(t_36)) };
} else {
t_37 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_38 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_37)) };
}
r_105 = r_38;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_39 = __f0.clone();
t_41 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C2(x_27.clone(), cp_40.clone(), x_28)) };
t_42 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_7, t_41);
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_43 = __f0.clone();
t_49 = { let __c0 = cp_40.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_read_entries_5ca58da7_l_44(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_50 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_9.clone(), x_27);
x_51 = k_std_array_filter_b5f35768_u(t_49, t_50);
t_52 = Big::S(0i64);
t_53 = __nm_bofu((((x_51.len() as u64)) as u128));
t_54 = __nm_bofu(((v_24) as u128));
t_55 = Big::S(1i64);
t_56 = __nm_badd(t_54, t_55);
t_57 = k_std_int_min_dc475d91_u(t_53, t_56);
t_58 = __nm_bofu((((x_51.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (((__nm_blt(t_57.clone(), Big::S(0i64))) | (((__nm_blt(t_58.clone(), t_52.clone())) | (__nm_blt(__nm_bsub(t_58.clone(), t_52.clone()), t_57.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_59 = __nm_arr_slice("strata.kernel.ledger.read_entries", x_51, ((__nm_btos(t_52)) as u64), ((__nm_btos(t_57)) as u64));
t_60 = __nm_bofu(((v_24) as u128));
t_61 = __nm_bofu((((x_59.len() as u64)) as u128));
t_62 = __nm_blt(t_60, t_61);
if (t_62) != 0 {
t_63 = Big::S(0i64);
t_64 = __nm_bofu(((v_24) as u128));
t_65 = __nm_bofu((((x_59.len() as u64)) as u128));
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (((__nm_blt(t_64.clone(), Big::S(0i64))) | (((__nm_blt(t_65.clone(), t_63.clone())) | (__nm_blt(__nm_bsub(t_65.clone(), t_63.clone()), t_64.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_66 = __nm_arr_slice("strata.kernel.ledger.read_entries", x_59.clone(), ((__nm_btos(t_63)) as u64), ((__nm_btos(t_64)) as u64));
} else {
r_66 = x_59.clone();
}
x_67 = r_66;
t_68 = __nm_bofu(((v_24) as u128));
t_69 = __nm_bofu((((x_59.len() as u64)) as u128));
t_70 = __nm_blt(t_68, t_69);
if (t_70) != 0 {
t_71 = __nm_bofu(((v_24) as u128));
t_72 = Big::S(-1i64);
t_73 = __nm_badd(t_71, t_72);
t_74 = __nm_bofu((((x_59.len() as u64)) as u128));
if (((__nm_blt(t_73.clone(), Big::S(0i64))) | (__nm_ble(t_74, t_73.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_75 = x_59[__nm_ix(((__nm_btos(t_73)) as u64))].clone();
t_76 = t_75.f_1.clone();
r_77 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_76)) };
} else {
r_77 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
x_78 = r_77;
t_79 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_80 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_14.clone(), t_79);
if (t_80) != 0 {
t_88 = { let __c0 = v_9; let __c1 = a0.f_1.clone(); let __c2 = a0.f_3.clone(); let __c3 = cp_11; let __c4 = cp_16; let __c5 = cp_26; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_read_entries_5ca58da7_l_81(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
r_89 = k_std_array_filter_b5f35768_u(t_88, x_67);
} else {
r_89 = x_67;
}
x_90 = r_89;
t_91 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_92 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_14, t_91);
t_93 = __nm_bofu((((x_90.len() as u64)) as u128));
t_94 = Big::S(0i64);
t_95 = k_std_eq_int_724c01e3_u(t_93, t_94);
{ let __nm_s = cp_40;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_97 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_96 = __f0.clone();
r_97 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_98 = ((t_95) & (r_97));
t_99 = ((t_92) & (t_98));
if (t_99) != 0 {
t_100 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_102 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_100)) };
} else {
t_101 = Tstd_Tuple2_12ff1483 { f_0: x_90, f_1: x_78 };
r_102 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C0(t_101)) };
}
r_104 = r_102;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_103 = __f0.clone();
r_104 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_103)) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_104;
}
_ => {
__nm_trap();
}
}
}
r_107 = r_105;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_106 = __f0.clone();
r_107 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_106)) };
}
_ => {
__nm_trap();
}
}
}
r_109 = r_107;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_108 = __f0.clone();
r_109 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_108)) };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_109;
}
r_112 = r_110;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_111 = __f0.clone();
r_112 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_111)) };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_112;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_113 = __f0.clone();
r_114 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_113)) };
}
_ => {
__nm_trap();
}
}
}
return r_114;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_81(mut cp_82: Tstrata_types_TenantState, mut cp_83: Tstrata_types_Principal, mut cp_84: Tstrata_types_Timestamp, mut cp_85: Tstrata_types_LedgerOwner, mut cp_86: Tstrata_types_LedgerUnit, mut cp_87: Arc<str>, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return k_strata_kernel_ledger_policy_entry_permit_90159879_u(cp_82, cp_83, cp_84, cp_85, cp_86, cp_87, a0);
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>> { k_strata_kernel_ledger_read_ranked_ee486932_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_0(mut cp_105: Tstrata_types_State, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>> {
return { let __c0 = cp_105; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>> { k_strata_kernel_ledger_read_ranked_ee486932_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_1(mut cp_103: Tstrata_types_State, mut cp_104: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>> {
return { let __c0 = cp_103; let __c1 = cp_104; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOrder| -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>> { k_strata_kernel_ledger_read_ranked_ee486932_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_2(mut cp_100: Tstrata_types_State, mut cp_101: Tstrata_types_LedgerUnit, mut cp_102: Arc<str>, mut a0: Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>> {
return { let __c0 = cp_100; let __c1 = cp_101; let __c2 = cp_102; let __c3 = a0; (Arc::new(move |_a0: u32| -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>> { k_strata_kernel_ledger_read_ranked_ee486932_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_3(mut cp_96: Tstrata_types_State, mut cp_97: Tstrata_types_LedgerUnit, mut cp_98: Arc<str>, mut cp_99: Tstrata_types_LedgerOrder, mut a0: u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>> {
return { let __c0 = cp_96; let __c1 = cp_97; let __c2 = cp_98; let __c3 = cp_99; let __c4 = a0; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b> { k_strata_kernel_ledger_read_ranked_ee486932_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_35(mut cp_37: Tstrata_types_LedgerUnit, mut cp_41: Arc<str>, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_36: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_42: u8 = 0u8;
t_36 = a0.f_2.clone();
t_38 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_36, cp_37);
t_39 = a0.f_3.clone();
t_40 = t_39.f_0.clone();
t_42 = __nm_seq(&*(t_40), &*(cp_41));
return ((t_38) & (t_42));
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_4(mut cp_91: Tstrata_types_State, mut cp_92: Tstrata_types_LedgerUnit, mut cp_93: Arc<str>, mut cp_94: Tstrata_types_LedgerOrder, mut cp_95: u32, mut a0: Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b> {
return { let __c0 = cp_91; let __c1 = cp_92; let __c2 = cp_93; let __c3 = cp_94; let __c4 = cp_95; let __c5 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_d6a6af9b { k_strata_kernel_ledger_read_ranked_ee486932_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_5(mut cp_6: Tstrata_types_State, mut cp_14: Tstrata_types_LedgerUnit, mut cp_18: Arc<str>, mut cp_19: Tstrata_types_LedgerOrder, mut cp_20: u32, mut cp_21: Tstd_Option_e029f5cd, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b {
let mut t_7: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_8: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_9: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_10: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_11: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_12: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_22: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_24: u32 = 0u32;
let mut t_25: u32 = 0u32;
let mut t_26: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_27: u32 = 0u32;
let mut t_28: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_29: u8 = 0u8;
let mut t_30: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_31: u32 = 0u32;
let mut t_32: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_33: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_34: u8 = 0u8;
let mut t_43: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_44: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_45: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>>);
let mut x_47: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut x_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut x_57: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: u8 = 0u8;
let mut t_61: u32 = 0u32;
let mut r_62: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut x_63: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: Big = Big::default();
let mut x_68: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_69: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_71: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_72: u64 = 0u64;
let mut t_73: u64 = 0u64;
let mut t_75: Tstd_Option_775b794a = Tstd_Option_775b794a::__nm_zero();
let mut v_76: Tstrata_types_LedgerAccountRank = Tstrata_types_LedgerAccountRank::__nm_zero();
let mut r_77: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_78: Tstd_Tuple2_7b8fa3eb = Tstd_Tuple2_7b8fa3eb::__nm_zero();
let mut v_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_80: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut r_81: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_82: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_83: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_84: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_85: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut r_86: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_87: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_88: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_89: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_90: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
t_7 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_6.clone(), a0.clone());
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_8 = __f0.clone();
t_9 = a0.f_1.clone();
t_10 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
t_11 = k_strata_kernel_ledger_may_read_98ad4855_u(v_8.clone(), t_9, t_10);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_12 = __f0.clone();
t_13 = v_8.f_5.clone();
t_15 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_13, cp_14.clone());
t_16 = ((t_15) ^ (1u8));
if (t_16) != 0 {
t_17 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(cp_14);
r_86 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(t_17)) };
} else {
t_22 = k_strata_kernel_ledger_ranked_needs_6097b1c5_u(cp_14.clone(), cp_18.clone(), cp_19.clone(), cp_20, cp_21.clone());
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstrata_types_Result_2444e8aa::C0(__f0) => {
v_23 = __f0.clone();
t_24 = k_strata_kernel_ledger_DEFAULT_RANK_PAGE_a016ac15(0u8);
t_25 = k_strata_kernel_ledger_MAX_RANK_PAGE_412b4a8c(0u8);
t_26 = k_strata_kernel_ledger_page_d6bef7f7_u(cp_21, t_24, t_25);
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_27 = __f0.clone();
t_28 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_29 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_12, t_28);
if (t_29) != 0 {
r_81 = k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u(cp_6, v_8, cp_14, cp_18, cp_19, cp_20, v_27, a0);
} else {
t_30 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_18.clone());
t_31 = (v_27).wrapping_add(1u32);
t_32 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(cp_14.clone(), t_30, cp_19.clone(), cp_20, t_31)) };
t_33 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_6, t_32);
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_34 = __f0.clone();
t_43 = { let __c0 = cp_14; let __c1 = cp_18; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_read_ranked_ee486932_l_35(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_44 = k_strata_kernel_ledger_accounts_of_61d914fc(v_8);
x_45 = k_std_array_filter_aa6cae92_u(t_43, t_44);
t_46 = k_strata_kernel_ledger_rank_order_8a7075c3(cp_19);
x_47 = k_std_array_sort_9d006eff_u(t_46, x_45);
x_48 = __nm_bofu((((x_47.len() as u64)) as u128));
t_49 = __nm_bofu(((cp_20) as u128));
x_50 = k_std_int_min_dc475d91_u(t_49, x_48.clone());
t_51 = __nm_bsub(x_48, x_50.clone());
t_52 = __nm_bofu(((v_27) as u128));
t_53 = Big::S(1i64);
t_54 = __nm_badd(t_52, t_53);
t_55 = k_std_int_min_dc475d91_u(t_51, t_54);
t_56 = __nm_bofu((((x_47.len() as u64)) as u128));
if (((__nm_blt(x_50.clone(), Big::S(0i64))) | (((__nm_blt(t_55.clone(), Big::S(0i64))) | (((__nm_blt(t_56.clone(), x_50.clone())) | (__nm_blt(__nm_bsub(t_56.clone(), x_50.clone()), t_55.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_57 = __nm_arr_slice("strata.kernel.ledger.read_ranked", x_47, ((__nm_btos(x_50)) as u64), ((__nm_btos(t_55)) as u64));
x_58 = __nm_bofu((((x_57.len() as u64)) as u128));
t_59 = __nm_bofu(((v_27) as u128));
t_60 = __nm_blt(t_59, x_58.clone());
if (t_60) != 0 {
t_61 = (cp_20).wrapping_add(v_27);
r_62 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(t_61)) };
} else {
r_62 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}
x_63 = r_62;
t_64 = Big::S(0i64);
t_65 = __nm_bofu(((v_27) as u128));
t_66 = k_std_int_min_dc475d91_u(x_58, t_65);
t_67 = __nm_bofu((((x_57.len() as u64)) as u128));
if (((__nm_blt(t_64.clone(), Big::S(0i64))) | (((__nm_blt(t_66.clone(), Big::S(0i64))) | (((__nm_blt(t_67.clone(), t_64.clone())) | (__nm_blt(__nm_bsub(t_67.clone(), t_64.clone()), t_66.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_68 = __nm_arr_slice("strata.kernel.ledger.read_ranked", x_57, ((__nm_btos(t_64)) as u64), ((__nm_btos(t_66)) as u64));
t_69 = Arc::new(Vec::<Tstrata_types_LedgerAccountRank>::new());
t_70 = t_69;
t_72 = 0u64;
t_73 = (x_68.len() as u64);
'l_L_74: loop {
__nm_tick("strata.kernel.ledger.read_ranked");
if ((((t_72) >= (t_73)) as u8)) != 0 {
break 'l_L_74;
} else {
}
t_71 = x_68[__nm_ix(t_72)].clone();
t_75 = k_strata_kernel_ledger_rank_row_d99bd86d(t_71);
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstd_Option_775b794a::C0 => {
r_77 = t_70;
}
__nm_Tstd_Option_775b794a::C1(__f0) => {
v_76 = __f0.clone();
r_77 = { let mut __t = t_70; let __v = v_76; __nm_push("strata.kernel.ledger.read_ranked", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_70 = r_77;
t_72 = (t_72).wrapping_add(1u64);
}
t_78 = Tstd_Tuple2_7b8fa3eb { f_0: t_70, f_1: x_63 };
r_80 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C0(t_78)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_79 = __f0.clone();
r_80 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_79)) };
}
_ => {
__nm_trap();
}
}
}
r_81 = r_80;
}
r_83 = r_81;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_82 = __f0.clone();
r_83 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_82)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstrata_types_Result_2444e8aa::C1(__f0) => {
v_84 = __f0.clone();
r_85 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_84)) };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_85;
}
r_88 = r_86;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_87 = __f0.clone();
r_88 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_89 = __f0.clone();
r_90 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_89)) };
}
_ => {
__nm_trap();
}
}
}
return r_90;
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> { k_strata_kernel_ledger_read_tree_balance_5274675e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_0(mut cp_96: Tstrata_types_State, mut a0: Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> {
return { let __c0 = cp_96; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> { k_strata_kernel_ledger_read_tree_balance_5274675e_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_1(mut cp_94: Tstrata_types_State, mut cp_95: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> {
return { let __c0 = cp_94; let __c1 = cp_95; let __c2 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> { k_strata_kernel_ledger_read_tree_balance_5274675e_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_2(mut cp_91: Tstrata_types_State, mut cp_92: Tstrata_types_LedgerPoolName, mut cp_93: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> {
return { let __c0 = cp_91; let __c1 = cp_92; let __c2 = cp_93; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_18778fd6 { k_strata_kernel_ledger_read_tree_balance_5274675e_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_3(mut cp_4: Tstrata_types_State, mut cp_8: Tstrata_types_LedgerPoolName, mut cp_30: Tstrata_types_LedgerUnit, mut cp_31: Arc<str>, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
let mut x_5: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_6: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_7: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_15: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_17: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut t_18: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut t_19: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut t_20: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut t_21: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut v_25: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut x_26: i64 = 0i64;
let mut x_27: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut x_28: u8 = 0u8;
let mut t_29: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_32: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_33: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_34: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_35: i64 = 0i64;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: i64 = 0i64;
let mut t_53: u8 = 0u8;
let mut r_54: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut t_55: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut r_56: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstrata_types_Check) -> u8> = (Arc::new(|_p0: Tstrata_types_Check| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>);
let mut t_61: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_62: u8 = 0u8;
let mut r_63: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut r_64: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_66: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut x_67: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_68: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut x_69: i64 = 0i64;
let mut x_70: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut x_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
let mut t_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_74: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_75: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_76: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_77: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_78: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_79: u64 = 0u64;
let mut t_80: u8 = 0u8;
let mut t_81: u8 = 0u8;
let mut t_82: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_83: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_84: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_85: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_87: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_88: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_89: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_90: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
x_5 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_4.clone(), a0.clone());
{ let __nm_s = x_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_6 = __f0.clone();
t_7 = v_6.f_5.clone();
t_9 = k_strata_kernel_ledger_pool_declared_83f7135b_u(t_7, cp_8.clone());
t_10 = ((t_9) ^ (1u8));
if (t_10) != 0 {
t_11 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_12 = cp_8.f_0.clone();
t_13 = __nm_cat(&*(Arc::<str>::from("the tenant declares no ledger pool ")), &*(t_12));
t_14 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_11, Arc::<str>::from("ledger:unknown-owner"), t_13);
r_88 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_14)) };
} else {
t_15 = v_6.f_5.clone();
t_16 = k_strata_kernel_ledger_pool_tree_a1314f42_u(t_15, cp_8.clone());
t_17 = Tstd_Option_75a97625 { v: Arc::new(__nm_Tstd_Option_75a97625::C0) };
t_18 = Tstd_Tuple3_0c7f3404 { f_0: (0u64 as i64), f_1: t_17, f_2: 0u8 };
t_19 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C0(t_18)) };
t_20 = t_19;
t_22 = 0u64;
t_23 = (t_16.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.ledger.read_tree_balance");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_16[__nm_ix(t_22)].clone();
{ let __nm_s = t_20.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8d16c8ab::C0(__f0) => {
v_25 = __f0.clone();
x_26 = v_25.f_0.clone();
x_27 = v_25.f_1.clone();
x_28 = v_25.f_2.clone();
t_29 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(t_21.clone())) };
t_32 = k_strata_kernel_ledger_read_balance_ba483680_u(cp_4.clone(), t_29, cp_30.clone(), cp_31.clone(), 0u8, a0.clone());
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Result_18778fd6::C0(__f0) => {
v_33 = __f0.clone();
t_34 = v_33.f_2.clone();
x_35 = t_34.f_0.clone();
t_36 = __nm_bofs(((x_26) as i128));
t_37 = __nm_bofs(((x_35) as i128));
t_38 = __nm_badd(t_36, t_37);
t_39 = Big::S(-9223372036854775808i64);
t_40 = __nm_blt(t_38, t_39);
t_41 = Big::S(9223372036854775807i64);
t_42 = __nm_bofs(((x_26) as i128));
t_43 = __nm_bofs(((x_35) as i128));
t_44 = __nm_badd(t_42, t_43);
t_45 = __nm_blt(t_41, t_44);
t_46 = ((t_40) | (t_45));
if (t_46) != 0 {
t_47 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_48 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_47, Arc::<str>::from("ledger:invalid-amount"), Arc::<str>::from("the balance of the tree is out of range"));
r_56 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C1(t_48)) };
} else {
t_49 = __nm_bofs(((x_26) as i128));
t_50 = __nm_bofs(((x_35) as i128));
t_51 = __nm_badd(t_49, t_50);
if (((__nm_blt(t_51.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_51.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_tree_balance", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_52 = ((__nm_btos(t_51)) as i64);
t_53 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(t_21, cp_8.clone());
if (t_53) != 0 {
r_54 = Tstd_Option_75a97625 { v: Arc::new(__nm_Tstd_Option_75a97625::C1(v_33)) };
} else {
r_54 = x_27;
}
t_55 = Tstd_Tuple3_0c7f3404 { f_0: t_52, f_1: r_54, f_2: 1u8 };
r_56 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C0(t_55)) };
}
r_64 = r_56;
}
__nm_Tstrata_types_Result_18778fd6::C1(__f0) => {
v_57 = __f0.clone();
t_60 = { (Arc::new(move |_a0: Tstrata_types_Check| -> u8 { k_strata_kernel_ledger_read_tree_balance_5274675e_l_58(_a0) }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>) };
t_61 = v_57.f_2.clone();
t_62 = k_std_array_any_09d4ded0_u(t_60, t_61);
if (t_62) != 0 {
r_63 = t_20;
} else {
r_63 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C1(v_57)) };
}
r_64 = r_63;
}
_ => {
__nm_trap();
}
}
}
r_66 = r_64;
}
__nm_Tstrata_types_Result_8d16c8ab::C1(__f0) => {
v_65 = __f0.clone();
r_66 = t_20;
}
_ => {
__nm_trap();
}
}
}
t_20 = r_66;
t_22 = (t_22).wrapping_add(1u64);
}
x_67 = t_20;
{ let __nm_s = x_67;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8d16c8ab::C0(__f0) => {
v_68 = __f0.clone();
x_69 = v_68.f_0.clone();
x_70 = v_68.f_1.clone();
x_71 = v_68.f_2.clone();
t_72 = ((x_71) ^ (1u8));
if (t_72) != 0 {
t_73 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_85 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_73)) };
} else {
t_74 = v_6.f_0.clone();
t_75 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(cp_8)) };
t_76 = k_strata_kernel_ledger_account_id_baae09fe_u(t_74, t_75, cp_30.clone(), cp_31.clone());
t_77 = Tstrata_types_LedgerAmount { f_0: x_69 };
{ let __nm_s = x_70;
match &*__nm_s.v {
__nm_Tstd_Option_75a97625::C0 => {
r_79 = 0u64;
}
__nm_Tstd_Option_75a97625::C1(__f0) => {
v_78 = __f0.clone();
r_79 = v_78.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
t_80 = __nm_seq(&*(cp_31.clone()), &*(Arc::<str>::from("")));
t_81 = ((t_80) ^ (1u8));
if (t_81) != 0 {
t_82 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_31);
r_83 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_82)) };
} else {
r_83 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}
t_84 = Tstrata_types_LedgerBalance { f_0: t_76, f_1: cp_30, f_2: t_77, f_3: r_79, f_4: r_83 };
r_85 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_84)) };
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_8d16c8ab::C1(__f0) => {
v_86 = __f0.clone();
r_87 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_86)) };
}
_ => {
__nm_trap();
}
}
}
r_88 = r_87;
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_89 = __f0.clone();
r_90 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_89)) };
}
_ => {
__nm_trap();
}
}
}
return r_90;
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_58(mut a0: Tstrata_types_Check) -> u8 {
let mut t_59: Arc<str> = Arc::<str>::from("");
t_59 = a0.f_0.clone();
return __nm_seq(&*(t_59), &*(Arc::<str>::from("ledger:unknown-account")));
}

pub fn k_strata_kernel_ledger_transaction_needs_cf09ba1a(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_LedgerTransaction) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerTransaction| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_transaction_needs_cf09ba1a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerTransaction) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_transaction_needs_cf09ba1a_l_0(mut cp_13: Tstrata_types_TenantId, mut a0: Tstrata_types_LedgerTransaction) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut x_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_6: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_16: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_1 = Big::S(0i64);
t_2 = a0.f_4.clone();
t_3 = __nm_bofu((((t_2.len() as u64)) as u128));
x_4 = k_std_array_range_b5e8a0dd_u(t_1, t_3);
t_5 = k_std_set_empty_e303dcfe();
t_6 = t_5;
t_8 = 0u64;
t_9 = (x_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.ledger_transaction.needs");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = x_4[__nm_ix(t_8)].clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(a0.clone(), t_7);
t_15 = k_strata_kernel_ledger_posting_needs_ea575041_u(cp_13.clone(), t_14);
t_16 = k_std_set_of_array_e6506419_u(t_12, t_15);
t_6 = k_std_set_union_14dbc0a2_u(t_11, t_6, t_16);
t_8 = (t_8).wrapping_add(1u64);
}
return k_std_set_elements_51b64cf8(t_6);
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>> { k_strata_kernel_ledger_tree_needs_288dc18c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>>>) };
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_0(mut cp_22: Tstrata_types_TenantState, mut a0: Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = cp_22; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_ledger_tree_needs_288dc18c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_1(mut cp_20: Tstrata_types_TenantState, mut cp_21: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_20; let __c1 = cp_21; let __c2 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_tree_needs_288dc18c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_5: Tstrata_types_LedgerPoolName, mut cp_14: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed>);
let mut t_16: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
t_4 = cp_3.f_5.clone();
t_6 = k_strata_kernel_ledger_pool_tree_a1314f42_u(t_4, cp_5);
t_15 = { let __c0 = cp_3.f_0.clone(); let __c1 = cp_14; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Tstrata_types_StateNeed { k_strata_kernel_ledger_tree_needs_288dc18c_l_7(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed>) };
t_16 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_17 = 0u64;
t_18 = (t_6.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.ledger.tree_needs");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
{ let __v = (&*(t_15.clone()))(t_6[__nm_ix(t_17)].clone()); __nm_push("strata.kernel.ledger.tree_needs", &mut t_16, __v); }
t_17 = (t_17).wrapping_add(1u64);
}
return t_16;
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_7(mut cp_8: Tstrata_types_TenantId, mut cp_10: Tstrata_types_LedgerUnit, mut cp_11: Arc<str>, mut a0: Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed {
let mut t_9: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_12: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_13: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
t_9 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(a0)) };
t_12 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_8, t_9, cp_10, cp_11);
t_13 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(t_12)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_13)) };
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_bf6b37d9 { k_strata_kernel_ledger_verify_access_1f2060d4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9>) };
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9 {
let mut t_2: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_5: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_6: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_7: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_8: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_17: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_18: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_26: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_28: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_2 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_1, a0.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_3 = __f0.clone();
t_4 = a0.f_1.clone();
t_5 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
t_6 = k_strata_kernel_ledger_may_read_98ad4855_u(v_3.clone(), t_4, t_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = v_7;
match &*__nm_s.v {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
t_8 = a0.f_1.clone();
t_9 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_10 = k_strata_kernel_ledger_holds_d112e576_u(v_3, t_8, t_9);
if (t_10) != 0 {
r_17 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
} else {
t_11 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_12 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_13 = Tstrata_types_Check { f_0: Arc::<str>::from("permission:capability:ledger-read"), f_1: 0u8, f_2: Arc::<str>::from("does not hold ledger-read without a ledger policy") };
t_14 = { let mut __t = t_12; let __v = t_13; __nm_push("strata.kernel.ledger.verify_access", &mut __t, __v); __t };
t_15 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_16 = Tstrata_types_DomainError { f_0: t_11, f_1: Arc::<str>::from("verifying a balance needs ledger-read, unbounded by a ledger policy"), f_2: t_14, f_3: t_15 };
r_17 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_16)) };
}
r_24 = r_17;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
t_18 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_19 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_20 = Tstrata_types_Check { f_0: Arc::<str>::from("permission:capability:ledger-read"), f_1: 0u8, f_2: Arc::<str>::from("does not hold ledger-read without a ledger policy") };
t_21 = { let mut __t = t_19; let __v = t_20; __nm_push("strata.kernel.ledger.verify_access", &mut __t, __v); __t };
t_22 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_23 = Tstrata_types_DomainError { f_0: t_18, f_1: Arc::<str>::from("verifying a balance needs ledger-read, unbounded by a ledger policy"), f_2: t_21, f_3: t_22 };
r_24 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_25 = __f0.clone();
r_26 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_27 = __f0.clone();
r_28 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
return r_28;
}

pub fn k_strata_kernel_object_meta_removal_needs_b74e1e80(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Set_434a496e| -> Tstd_Set_434a496e { k_strata_kernel_object_meta_removal_needs_b74e1e80_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>) };
}

pub fn k_strata_kernel_object_meta_removal_needs_b74e1e80_l_0(mut cp_1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a0: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_2: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
let mut t_3: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_4: Tstd_Tuple2_168a05a7 = Tstd_Tuple2_168a05a7::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_10: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_2 = k_strata_kernel_object_meta_removals_063464d0(cp_1);
t_3 = a0;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.object_meta.removal_needs");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_9 = t_4.f_0.clone();
t_10 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_9)) };
t_3 = k_std_set_insert_cc1161f9_u(t_8, t_3, t_10);
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_operations_needs_ab004dea(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>> { k_strata_kernel_operations_needs_ab004dea_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>>>) };
}

pub fn k_strata_kernel_operations_needs_ab004dea_l_0(mut cp_9: Tstrata_types_TenantSchema, mut a0: Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>> {
return { let __c0 = cp_9; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_7ba94ddd| -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> { k_strata_kernel_operations_needs_ab004dea_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>>) };
}

pub fn k_strata_kernel_operations_needs_ab004dea_l_1(mut cp_7: Tstrata_types_TenantSchema, mut cp_8: Tstrata_types_TenantOperationId, mut a0: Tstd_Map_7ba94ddd) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> {
return { let __c0 = cp_7; let __c1 = cp_8; let __c2 = a0; (Arc::new(move |_a0: Tstd_Set_434a496e| -> Tstd_Set_434a496e { k_strata_kernel_operations_needs_ab004dea_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>) };
}

pub fn k_strata_kernel_operations_needs_ab004dea_l_2(mut cp_3: Tstrata_types_TenantSchema, mut cp_5: Tstrata_types_TenantOperationId, mut cp_6: Tstd_Map_7ba94ddd, mut a0: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_4: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
t_4 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C0) };
return k_strata_kernel_operations_plan_e45a5da5_u(cp_3, t_4, cp_5, cp_6, a0);
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_operations_refine_needs_94e8277f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f_l_0(mut cp_8: Tstrata_types_TenantState, mut a0: Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_7ba94ddd| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_operations_refine_needs_94e8277f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_5: Tstrata_types_TenantOperationId, mut a0: Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_6: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_7: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_3 = cp_2.f_5.clone();
t_4 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(cp_2)) };
t_6 = k_std_set_empty_e303dcfe();
t_7 = k_strata_kernel_operations_plan_e45a5da5_u(t_3, t_4, cp_5, a0, t_6);
return k_std_set_elements_51b64cf8(t_7);
}

pub fn k_strata_kernel_operations_result_of_f030807f(mut a0: Tstrata_types_Output) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502> { k_strata_kernel_operations_result_of_f030807f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502>>) };
}

pub fn k_strata_kernel_operations_result_of_f030807f_l_0(mut cp_40: Tstrata_types_Output, mut a0: Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502> {
return { let __c0 = cp_40; let __c1 = a0; (Arc::new(move |_a0: u8| -> Tstd_Option_e1203502 { k_strata_kernel_operations_result_of_f030807f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstd_Option_e1203502>) };
}

pub fn k_strata_kernel_operations_result_of_f030807f_l_1(mut cp_2: Tstrata_types_Output, mut cp_27: Tstrata_types_StateRevision, mut a0: u8) -> Tstd_Option_e1203502 {
let mut v_3: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_6: u64 = 0u64;
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_9: Arc<Vec<Tstrata_types_ErasedRecord>> = Arc::new(Vec::new());
let mut v_10: u8 = 0u8;
let mut v_11: Arc<Vec<Tstrata_types_TeamId>> = Arc::new(Vec::new());
let mut v_12: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_14: u8 = 0u8;
let mut v_15: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_16: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_17: u64 = 0u64;
let mut v_18: u8 = 0u8;
let mut v_19: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_20: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_21: u64 = 0u64;
let mut v_22: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_24: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_25: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_26: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_TenantOperationResult = Tstrata_types_TenantOperationResult::__nm_zero();
let mut v_29: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_33: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_34: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_35: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_36: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_37: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut v_38: u64 = 0u64;
let mut r_39: Tstd_Option_e1203502 = Tstd_Option_e1203502::__nm_zero();
{ let __nm_s = cp_2;
match &*__nm_s.v {
__nm_Tstrata_types_Output::C0 => {
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C1(__f0) => {
v_3 = __f0.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C2 => {
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C3(__f0, __f1, __f2) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C4(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C5(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
v_12 = __f3.clone();
v_13 = __f4.clone();
v_14 = __f5.clone();
v_15 = __f6.clone();
v_16 = __f7.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C6(__f0, __f1, __f2) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C7(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C8(__f0, __f1, __f2, __f3, __f4) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
v_24 = __f2.clone();
v_25 = __f3.clone();
v_26 = __f4.clone();
t_28 = Tstrata_types_TenantOperationResult { f_0: v_22, f_1: a0, f_2: v_23, f_3: v_24, f_4: v_25, f_5: v_26, f_6: cp_27 };
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C1(t_28)) };
}
__nm_Tstrata_types_Output::C9(__f0) => {
v_29 = __f0.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C10(__f0, __f1, __f2) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C11(__f0, __f1, __f2) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C12(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_39;
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4>> { k_strata_kernel_query_plan_explain_query_6f15d3a1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4>>>) };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_l_0(mut cp_77: Tstrata_types_State, mut a0: Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4>> {
return { let __c0 = cp_77; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4> { k_strata_kernel_query_plan_explain_query_6f15d3a1_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4>>) };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_l_1(mut cp_75: Tstrata_types_State, mut cp_76: Tstrata_types_QueryId, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4> {
return { let __c0 = a0; let __c1 = cp_75; let __c2 = cp_76; (Arc::new(move |_a0: Tstd_Option_bb81b09c| -> Tstrata_types_Result_31667ca4 { k_strata_kernel_query_plan_explain_query_6f15d3a1_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4>) };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_l_2(mut cp_3: Tstrata_types_Principal, mut cp_9: Tstrata_types_State, mut cp_17: Tstrata_types_QueryId, mut a0: Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4 {
let mut t_4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_10: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_13: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_16: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_18: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_23: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_24: Tstrata_kernel_query_plan_TypeStats = Tstrata_kernel_query_plan_TypeStats::__nm_zero();
let mut r_25: Tstrata_kernel_query_plan_TypeStats = Tstrata_kernel_query_plan_TypeStats::__nm_zero();
let mut x_26: Tstrata_kernel_query_plan_TypeStats = Tstrata_kernel_query_plan_TypeStats::__nm_zero();
let mut x_27: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: Tstd_Map_1853843c = Tstd_Map_1853843c::__nm_zero();
let mut t_30: Tstrata_kernel_query_plan_TypeStats = Tstrata_kernel_query_plan_TypeStats::__nm_zero();
let mut t_31: Tstd_Option_bb81b09c = Tstd_Option_bb81b09c::__nm_zero();
let mut x_32: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut t_39: Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_kernel_query_plan_ExplainedPlan> = (Arc::new(|_p0: Tstrata_kernel_query_plan_QueryPlan| -> Tstrata_kernel_query_plan_ExplainedPlan { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_kernel_query_plan_ExplainedPlan>);
let mut t_40: Arc<Vec<Tstrata_kernel_query_plan_ExplainedPlan>> = Arc::new(Vec::new());
let mut t_41: u64 = 0u64;
let mut t_42: u64 = 0u64;
let mut x_44: Arc<Vec<Tstrata_kernel_query_plan_ExplainedPlan>> = Arc::new(Vec::new());
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstd_Map_1853843c = Tstd_Map_1853843c::__nm_zero();
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut t_50: Tstrata_kernel_query_plan_ExplainedPlan = Tstrata_kernel_query_plan_ExplainedPlan::__nm_zero();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut v_52: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_53: Arc<str> = Arc::<str>::from("");
let mut r_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_55: u8 = 0u8;
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut r_57: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_58: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_59: Tstd_Map_1853843c = Tstd_Map_1853843c::__nm_zero();
let mut t_60: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut t_65: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstd_Tuple2_2d8b0419> = (Arc::new(|_p0: Tstd_Tuple2_c9bbe0e9| -> Tstd_Tuple2_2d8b0419 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstd_Tuple2_2d8b0419>);
let mut t_66: Arc<Vec<Tstd_Tuple2_2d8b0419>> = Arc::new(Vec::new());
let mut t_67: u64 = 0u64;
let mut t_68: u64 = 0u64;
let mut t_70: Tstd_Map_5e115935 = Tstd_Map_5e115935::__nm_zero();
let mut t_71: Tstrata_kernel_query_plan_Explain = Tstrata_kernel_query_plan_Explain::__nm_zero();
let mut r_72: Tstrata_types_Result_31667ca4 = Tstrata_types_Result_31667ca4::__nm_zero();
let mut r_73: Tstrata_types_Result_31667ca4 = Tstrata_types_Result_31667ca4::__nm_zero();
let mut r_74: Tstrata_types_Result_31667ca4 = Tstrata_types_Result_31667ca4::__nm_zero();
t_4 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
t_5 = k_strata_types_Principal_eq_daf11ec5_u(cp_3, t_4);
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, Arc::<str>::from("explain-query is served to the system principal only"));
r_74 = Tstrata_types_Result_31667ca4 { v: Arc::new(__nm_Tstrata_types_Result_31667ca4::C1(t_8)) };
} else {
t_10 = cp_9.f_1.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_11 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_12 = k_strata_kernel_intent_DomainError_new_996df661_u(t_11, Arc::<str>::from("no such tenant"));
r_73 = Tstrata_types_Result_31667ca4 { v: Arc::new(__nm_Tstrata_types_Result_31667ca4::C1(t_12)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_13 = __f0.clone();
x_14 = v_13.f_5.clone();
t_15 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_16 = x_14.f_8.clone();
t_18 = k_std_map_get_44a7418e_u(t_15, t_16, cp_17.clone());
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
t_19 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
t_20 = cp_17.f_0.clone();
t_21 = __nm_cat(&*(Arc::<str>::from("no query ")), &*(t_20));
t_22 = k_strata_kernel_intent_DomainError_new_996df661_u(t_19, t_21);
r_72 = Tstrata_types_Result_31667ca4 { v: Arc::new(__nm_Tstrata_types_Result_31667ca4::C1(t_22)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_23 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_bb81b09c::C0 => {
r_25 = k_strata_kernel_query_plan_query_stats_9b6602b8_u(cp_9, v_23.clone());
}
__nm_Tstd_Option_bb81b09c::C1(__f0) => {
v_24 = __f0.clone();
r_25 = k_strata_kernel_query_plan_for_query_ada696e4_u(x_14.clone(), v_23.clone(), v_24);
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
x_27 = k_strata_kernel_query_plan_plan_query_4ad84954_u(x_14.clone(), v_23.clone());
t_28 = x_26.f_0.clone();
t_29 = x_26.f_1.clone();
t_30 = Tstrata_kernel_query_plan_TypeStats { f_0: t_28, f_1: t_29 };
t_31 = Tstd_Option_bb81b09c { v: Arc::new(__nm_Tstd_Option_bb81b09c::C1(t_30)) };
x_32 = k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(x_14.clone(), v_23.clone(), t_31);
t_33 = k_strata_kernel_query_plan_sound_plans_6dba8d55_u(x_14.clone(), v_23.clone());
t_39 = { let __c0 = x_26.f_1.clone(); let __c1 = x_26.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_query_plan_QueryPlan| -> Tstrata_kernel_query_plan_ExplainedPlan { k_strata_kernel_query_plan_explain_query_6f15d3a1_l_34(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_kernel_query_plan_ExplainedPlan>) };
t_40 = Arc::new(Vec::<Tstrata_kernel_query_plan_ExplainedPlan>::new());
t_41 = 0u64;
t_42 = (t_33.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.query_plan.explain_query");
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
{ let __v = (&*(t_39.clone()))(t_33[__nm_ix(t_41)].clone()); __nm_push("strata.kernel.query_plan.explain_query", &mut t_40, __v); }
t_41 = (t_41).wrapping_add(1u64);
}
x_44 = t_40;
t_45 = cp_17.f_0.clone();
t_46 = k_strata_kernel_query_plan_describe_e06a09b4(x_32.clone());
t_47 = x_26.f_1.clone();
t_48 = x_26.f_0.clone();
t_49 = k_strata_kernel_query_plan_estimate_1c8481f0_u(x_32, t_47, t_48);
t_50 = Tstrata_kernel_query_plan_ExplainedPlan { f_0: t_46, f_1: t_49 };
t_51 = k_strata_kernel_query_plan_describe_e06a09b4(x_27.clone());
{ let __nm_s = x_27.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_54 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_52 = __f0.clone();
r_54 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_53 = __f0.clone();
r_54 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_53)) };
}
_ => {
__nm_trap();
}
}
}
t_55 = k_strata_kernel_query_plan_QueryPlan_is_sc_086c9319(x_27);
if (t_55) != 0 {
t_56 = k_strata_kernel_query_plan_plan_hint_8300d443_u(x_14, v_23);
r_57 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_56)) };
} else {
r_57 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
t_58 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_59 = x_26.f_1.clone();
t_60 = k_std_map_entries_192c32de(t_59);
t_65 = { (Arc::new(move |_a0: Tstd_Tuple2_c9bbe0e9| -> Tstd_Tuple2_2d8b0419 { k_strata_kernel_query_plan_explain_query_6f15d3a1_l_61(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstd_Tuple2_2d8b0419>) };
t_66 = Arc::new(Vec::<Tstd_Tuple2_2d8b0419>::new());
t_67 = 0u64;
t_68 = (t_60.len() as u64);
'l_L_69: loop {
__nm_tick("strata.kernel.query_plan.explain_query");
if ((((t_67) >= (t_68)) as u8)) != 0 {
break 'l_L_69;
} else {
}
{ let __v = (&*(t_65.clone()))(t_60[__nm_ix(t_67)].clone()); __nm_push("strata.kernel.query_plan.explain_query", &mut t_66, __v); }
t_67 = (t_67).wrapping_add(1u64);
}
t_70 = k_std_map_of_entries_a4abe3f3_u(t_58, t_66);
t_71 = Tstrata_kernel_query_plan_Explain { f_0: t_45, f_1: t_50, f_2: t_51, f_3: x_44, f_4: r_54, f_5: r_57, f_6: t_70 };
r_72 = Tstrata_types_Result_31667ca4 { v: Arc::new(__nm_Tstrata_types_Result_31667ca4::C0(t_71)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
}
_ => {
__nm_trap();
}
}
}
r_74 = r_73;
}
return r_74;
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_l_34(mut cp_36: Tstd_Map_1853843c, mut cp_37: u64, mut a0: Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_kernel_query_plan_ExplainedPlan {
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_38: u64 = 0u64;
t_35 = k_strata_kernel_query_plan_describe_e06a09b4(a0.clone());
t_38 = k_strata_kernel_query_plan_estimate_1c8481f0_u(a0, cp_36, cp_37);
return Tstrata_kernel_query_plan_ExplainedPlan { f_0: t_35, f_1: t_38 };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_l_61(mut a0: Tstd_Tuple2_c9bbe0e9) -> Tstd_Tuple2_2d8b0419 {
let mut t_62: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Tstrata_kernel_query_plan_FieldStats = Tstrata_kernel_query_plan_FieldStats::__nm_zero();
t_62 = a0.f_0.clone();
t_63 = t_62.f_0.clone();
t_64 = a0.f_1.clone();
return Tstd_Tuple2_2d8b0419 { f_0: t_63, f_1: t_64 };
}

pub fn k_strata_kernel_query_plan_field_stats_0de41159(mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_kernel_query_plan_FieldStats> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_kernel_query_plan_FieldStats { k_strata_kernel_query_plan_field_stats_0de41159_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_kernel_query_plan_FieldStats>) };
}

pub fn k_strata_kernel_query_plan_field_stats_0de41159_l_0(mut cp_1: Arc<Vec<Tstrata_types_Record>>, mut a0: Tstrata_types_FieldId) -> Tstrata_kernel_query_plan_FieldStats {
let mut t_2: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut t_3: Tstd_Tuple3_656dcb33 = Tstd_Tuple3_656dcb33::__nm_zero();
let mut t_4: Tstd_Tuple3_656dcb33 = Tstd_Tuple3_656dcb33::__nm_zero();
let mut t_5: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut x_9: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut x_12: Tstd_Option_1153bb03 = Tstd_Option_1153bb03::__nm_zero();
let mut t_13: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut v_17: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_18: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut t_19: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut t_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut r_30: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut x_31: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut r_36: Tstd_Tuple3_656dcb33 = Tstd_Tuple3_656dcb33::__nm_zero();
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut t_39: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut t_40: Big = Big::default();
let mut t_41: u64 = 0u64;
let mut t_42: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut t_43: Arc<Vec<Tstd_Tuple2_761eea02>> = Arc::new(Vec::new());
t_2 = k_std_map_empty_0d60471a();
t_3 = Tstd_Tuple3_656dcb33 { f_0: t_2, f_1: 0u64, f_2: 0u64 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (cp_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.query_plan.field_stats");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = cp_1[__nm_ix(t_6)].clone();
x_9 = t_5.f_6.clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_3d9cea3a_u(t_10, x_9, a0.clone());
x_12 = k_strata_kernel_query_plan_stat_values_b29b66d2(t_11);
{ let __nm_s = x_12;
match &*__nm_s.v {
__nm_Tstd_Option_1153bb03::C0 => {
t_13 = t_4.f_0.clone();
t_14 = t_4.f_1.clone();
t_15 = (t_14).wrapping_add(1u64);
t_16 = t_4.f_2.clone();
r_36 = Tstd_Tuple3_656dcb33 { f_0: t_13, f_1: t_15, f_2: t_16 };
}
__nm_Tstd_Option_1153bb03::C1(__f0) => {
v_17 = __f0.clone();
t_18 = t_4.f_0.clone();
t_19 = t_18;
t_21 = 0u64;
t_22 = (v_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.query_plan.field_stats");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = v_17[__nm_ix(t_21)].clone();
t_24 = k_strata_kernel_query_plan_stat_key_19fbfc22(t_20);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_30 = t_19;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = k_std_map_get_or_49313b25_u(t_27, t_19.clone(), v_25.clone(), 0u64);
t_29 = (t_28).wrapping_add(1u64);
r_30 = k_std_map_insert_3344fe7b_u(t_26, t_19, v_25, t_29);
}
_ => {
__nm_trap();
}
}
}
t_19 = r_30;
t_21 = (t_21).wrapping_add(1u64);
}
x_31 = t_19;
t_32 = t_4.f_1.clone();
t_33 = (t_32).wrapping_add(1u64);
t_34 = t_4.f_2.clone();
t_35 = (t_34).wrapping_add(1u64);
r_36 = Tstd_Tuple3_656dcb33 { f_0: x_31, f_1: t_33, f_2: t_35 };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_36;
t_6 = (t_6).wrapping_add(1u64);
}
t_37 = t_4.f_1.clone();
t_38 = t_4.f_2.clone();
t_39 = t_4.f_0.clone();
t_40 = k_std_map_size_588b5c4f(t_39);
if (((__nm_blt(t_40.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_40.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.field_stats", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_41 = ((__nm_btos(t_40)) as u64);
t_42 = t_4.f_0.clone();
t_43 = k_std_map_entries_89fe5832(t_42);
return k_strata_kernel_query_plan_field_stats_of_7a6356cc_u(t_37, t_38, t_41, t_43);
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc(mut a0: u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats>>> {
return { let __c0 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats>> { k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats>>>) };
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_0(mut cp_48: u64, mut a0: u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats>> {
return { let __c0 = cp_48; let __c1 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats> { k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats>>) };
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_1(mut cp_46: u64, mut cp_47: u64, mut a0: u64) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats> {
return { let __c0 = cp_46; let __c1 = cp_47; let __c2 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_761eea02>>| -> Tstrata_kernel_query_plan_FieldStats { k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats>) };
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_2(mut cp_40: u64, mut cp_41: u64, mut cp_45: u64, mut a0: Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats {
let mut t_12: Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_761eea02| -> Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Tstd_Ordering>>);
let mut x_13: Arc<Vec<Tstd_Tuple2_761eea02>> = Arc::new(Vec::new());
let mut x_14: Big = Big::default();
let mut x_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut r_17: Big = Big::default();
let mut x_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut x_21: Arc<Vec<Tstd_Tuple2_761eea02>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstd_Tuple2_41d852a0>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstd_Tuple2_41d852a0>> = Arc::new(Vec::new());
let mut t_24: Tstd_Tuple2_761eea02 = Tstd_Tuple2_761eea02::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_types_Result_9fb7268b = Tstrata_types_Result_9fb7268b::__nm_zero();
let mut v_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_31: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_32: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut r_36: Arc<Vec<Tstd_Tuple2_41d852a0>> = Arc::new(Vec::new());
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut r_38: Arc<Vec<Tstd_Tuple2_41d852a0>> = Arc::new(Vec::new());
let mut x_39: Arc<Vec<Tstd_Tuple2_41d852a0>> = Arc::new(Vec::new());
let mut t_42: u8 = 0u8;
let mut r_43: u64 = 0u64;
let mut x_44: u64 = 0u64;
t_12 = { (Arc::new(move |_a0: Tstd_Tuple2_761eea02| -> Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Tstd_Ordering> { k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_3(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Tstd_Ordering>>) };
x_13 = k_std_array_sort_33e283ad_u(t_12, a0);
x_14 = __nm_bofu((((x_13.len() as u64)) as u128));
x_15 = k_strata_kernel_query_plan_COMMON_VALUES_a89507dc(0u8);
t_16 = __nm_blt(x_14.clone(), x_15.clone());
if (t_16) != 0 {
r_17 = x_14;
} else {
r_17 = x_15;
}
x_18 = r_17;
t_19 = Big::S(0i64);
t_20 = __nm_bofu((((x_13.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (((__nm_blt(x_18.clone(), Big::S(0i64))) | (((__nm_blt(t_20.clone(), t_19.clone())) | (__nm_blt(__nm_bsub(t_20.clone(), t_19.clone()), x_18.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.field_stats_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_21 = __nm_arr_slice("strata.kernel.query_plan.field_stats_of", x_13, ((__nm_btos(t_19)) as u64), ((__nm_btos(x_18)) as u64));
t_22 = Arc::new(Vec::<Tstd_Tuple2_41d852a0>::new());
t_23 = t_22;
t_25 = 0u64;
t_26 = (x_21.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.query_plan.field_stats_of");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = x_21[__nm_ix(t_25)].clone();
t_28 = t_24.f_0.clone();
t_29 = k_strata_kernel_json_from_str_23ac16b2(t_28);
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9fb7268b::C0(__f0) => {
v_30 = __f0.clone();
t_31 = k_strata_kernel_json_de_types_Value_ac36a9ea(v_30);
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_32 = __f0.clone();
t_33 = t_24.f_1.clone();
t_34 = Tstd_Tuple2_41d852a0 { f_0: v_32, f_1: t_33 };
r_36 = { let mut __t = t_23; let __v = t_34; __nm_push("strata.kernel.query_plan.field_stats_of", &mut __t, __v); __t };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_35 = __f0.clone();
r_36 = t_23;
}
_ => {
__nm_trap();
}
}
}
r_38 = r_36;
}
__nm_Tstrata_types_Result_9fb7268b::C1(__f0) => {
v_37 = __f0.clone();
r_38 = t_23;
}
_ => {
__nm_trap();
}
}
}
t_23 = r_38;
t_25 = (t_25).wrapping_add(1u64);
}
x_39 = t_23;
t_42 = (((cp_40) < (cp_41)) as u8);
if (t_42) != 0 {
r_43 = 0u64;
} else {
r_43 = (cp_40).wrapping_sub(cp_41);
}
x_44 = r_43;
return Tstrata_kernel_query_plan_FieldStats { f_0: cp_40, f_1: cp_45, f_2: x_44, f_3: x_39 };
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_3(mut a0: Tstd_Tuple2_761eea02) -> Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_761eea02| -> Tstd_Ordering { k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_l_4(mut cp_5: Tstd_Tuple2_761eea02, mut a0: Tstd_Tuple2_761eea02) -> Tstd_Ordering {
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_8: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_6 = a0.f_1.clone();
t_7 = cp_5.f_1.clone();
t_8 = k_std_cmp_u64_e16f91d7_u(t_6, t_7);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_9 = cp_5.f_0.clone();
t_10 = a0.f_0.clone();
r_11 = k_std_cmp_str_ffdd67d4_u(t_9, t_10);
}
__nm_Tstd_Ordering::C2 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

pub fn k_strata_kernel_query_plan_plan_name_dc20b6cf(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_QueryDef) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<str>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_QueryDef| -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<str>> { k_strata_kernel_query_plan_plan_name_dc20b6cf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_QueryDef) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<str>>>) };
}

pub fn k_strata_kernel_query_plan_plan_name_dc20b6cf_l_0(mut cp_5: Tstrata_types_TenantSchema, mut a0: Tstrata_types_QueryDef) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<str>> {
return { let __c0 = cp_5; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_bb81b09c| -> Arc<str> { k_strata_kernel_query_plan_plan_name_dc20b6cf_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<str>>) };
}

pub fn k_strata_kernel_query_plan_plan_name_dc20b6cf_l_1(mut cp_2: Tstrata_types_TenantSchema, mut cp_3: Tstrata_types_QueryDef, mut a0: Tstd_Option_bb81b09c) -> Arc<str> {
let mut t_4: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
t_4 = k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(cp_2, cp_3, a0);
return k_strata_kernel_query_plan_describe_e06a09b4(t_4);
}

pub fn k_strata_kernel_query_plan_query_stats_9b6602b8(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_TypeStats> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_QueryDef| -> Tstrata_kernel_query_plan_TypeStats { k_strata_kernel_query_plan_query_stats_9b6602b8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_TypeStats>) };
}

pub fn k_strata_kernel_query_plan_query_stats_9b6602b8_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_TypeStats {
let mut t_2: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_3: Tstd_Map_1853843c = Tstd_Map_1853843c::__nm_zero();
let mut v_4: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_5: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_8: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_9: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_10: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_11: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_12: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_13: Tstrata_kernel_query_plan_TypeStats = Tstrata_kernel_query_plan_TypeStats::__nm_zero();
let mut r_14: Tstrata_kernel_query_plan_TypeStats = Tstrata_kernel_query_plan_TypeStats::__nm_zero();
t_2 = cp_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_3 = k_std_map_empty_c746780d();
r_14 = Tstrata_kernel_query_plan_TypeStats { f_0: 0u64, f_1: t_3 };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_4 = __f0.clone();
x_5 = v_4.f_5.clone();
x_6 = a0.f_1.clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_8 = v_4.f_7.clone();
t_9 = k_std_map_get_c0f25c9a_u(t_7, t_8, x_6);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_11 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_10 = __f0.clone();
r_11 = k_std_map_values_f3310c06(v_10);
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
t_13 = k_strata_kernel_query_plan_type_stats_f425c5bc(x_12);
r_14 = k_strata_kernel_query_plan_for_query_ada696e4_u(x_5, a0, t_13);
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_kernel_read_audience_needs_3570adbd(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_read_audience_needs_3570adbd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_Record) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_7: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_9: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_10: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_11: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_16: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_17: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_23: u8 = 0u8;
let mut t_24: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_74: Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>> = (Arc::new(|_p0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>);
let mut r_75: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_76: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_77: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_78: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_79: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut v_80: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_81: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_82: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_83: u64 = 0u64;
let mut t_84: u64 = 0u64;
let mut t_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_88: u8 = 0u8;
let mut t_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_138: Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>> = (Arc::new(|_p0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>);
let mut r_139: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_140: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_141: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_142: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_144: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: u64 = 0u64;
let mut t_147: u64 = 0u64;
let mut t_149: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_150: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_151: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_152: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_153: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_154: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_155: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_156: u8 = 0u8;
let mut v_157: i64 = 0i64;
let mut v_158: Arc<str> = Arc::<str>::from("");
let mut v_159: i64 = 0i64;
let mut v_160: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_161: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_162: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_163: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_164: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_165: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_166: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_167: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_168: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_169: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_170: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_171: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_172: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = cp_1.f_1.clone();
t_4 = a0.f_1.clone();
t_5 = k_std_map_get_72d7be2b_u(t_2, t_3, t_4);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_172 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_6 = __f0.clone();
t_7 = cp_1.f_6.clone();
t_8 = k_std_map_values_8f64977d(t_7);
t_9 = k_std_set_empty_f00da84b();
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.read.audience_needs");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
t_15 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_16 = t_11.f_3.clone();
t_17 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_18 = k_std_set_has_996aac9e_u(t_15, t_16, t_17);
if (t_18) != 0 {
t_19 = t_11.f_2.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_20 = __f0.clone();
t_21 = a0.f_1.clone();
r_23 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_20, t_21);
}
__nm_Tstrata_types_Resource::C1 => {
r_23 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_23 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_23 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_22 = __f0.clone();
r_23 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_23) != 0 {
t_24 = t_11.f_4.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_75 = t_10;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_25 = __f0.clone();
t_74 = { (Arc::new(move |_a0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { k_strata_kernel_read_audience_needs_3570adbd_l_26(_a0) }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>) };
r_75 = k_strata_kernel_aggregates_walk_312ba010_u(v_25, t_74, t_10);
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
} else {
r_76 = t_10;
}
r_77 = r_76;
} else {
r_77 = t_10;
}
t_10 = r_77;
t_12 = (t_12).wrapping_add(1u64);
}
x_78 = t_10;
t_79 = cp_1.f_21.clone();
{ let __nm_s = t_79;
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_140 = x_78;
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_80 = __f0.clone();
t_81 = x_78;
t_83 = 0u64;
t_84 = (v_80.len() as u64);
'l_L_85: loop {
__nm_tick("strata.kernel.read.audience_needs");
if ((((t_83) >= (t_84)) as u8)) != 0 {
break 'l_L_85;
} else {
}
t_82 = v_80[__nm_ix(t_83)].clone();
t_86 = t_82.f_2.clone();
t_87 = a0.f_1.clone();
t_88 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_86, t_87);
if (t_88) != 0 {
t_89 = t_82.f_3.clone();
t_138 = { (Arc::new(move |_a0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { k_strata_kernel_read_audience_needs_3570adbd_l_90(_a0) }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>) };
r_139 = k_strata_kernel_aggregates_walk_312ba010_u(t_89, t_138, t_81);
} else {
r_139 = t_81;
}
t_81 = r_139;
t_83 = (t_83).wrapping_add(1u64);
}
r_140 = t_81;
}
_ => {
__nm_trap();
}
}
}
x_141 = r_140;
t_142 = k_std_set_elements_d9bfcab4(x_141);
t_143 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_144 = t_143;
t_146 = 0u64;
t_147 = (t_142.len() as u64);
'l_L_148: loop {
__nm_tick("strata.kernel.read.audience_needs");
if ((((t_146) >= (t_147)) as u8)) != 0 {
break 'l_L_148;
} else {
}
t_145 = t_142[__nm_ix(t_146)].clone();
t_149 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_145);
{ let __nm_s = t_149;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_150 = __f0.clone();
t_151 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_152 = v_6.f_2.clone();
t_153 = k_std_map_get_57f6cd71_u(t_151, t_152, v_150.clone());
{ let __nm_s = t_153;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_169 = t_144;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_154 = __f0.clone();
t_155 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.clone(), v_150);
{ let __nm_s = t_155;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_168 = t_144;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_156 = __f0.clone();
r_168 = t_144;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_157 = __f0.clone();
r_168 = t_144;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_158 = __f0.clone();
r_168 = t_144;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_159 = __f0.clone();
r_168 = t_144;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_160 = __f0.clone();
t_161 = v_154.f_2.clone();
t_162 = k_strata_kernel_types_FieldType_ref_target_01044950(t_161);
{ let __nm_s = t_162;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_166 = t_144;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_163 = __f0.clone();
t_164 = v_163.f_0.clone();
t_165 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_164, v_160)) };
r_166 = { let mut __t = t_144; let __v = t_165; __nm_push("strata.kernel.read.audience_needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_168 = r_166;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_167 = __f0.clone();
r_168 = t_144;
}
_ => {
__nm_trap();
}
}
}
r_169 = r_168;
}
_ => {
__nm_trap();
}
}
}
r_171 = r_169;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_170 = __f0.clone();
r_171 = t_144;
}
_ => {
__nm_trap();
}
}
}
t_144 = r_171;
t_146 = (t_146).wrapping_add(1u64);
}
r_172 = t_144;
}
_ => {
__nm_trap();
}
}
}
return r_172;
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_l_26(mut a0: Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Set_284063f7 { k_strata_kernel_read_audience_needs_3570adbd_l_27(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_l_27(mut cp_29: Tstd_Set_284063f7, mut a0: Tstrata_types_Expr) -> Tstd_Set_284063f7 {
let mut v_28: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_30: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_40: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_41: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_63: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_68: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_70: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_73: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_28 = __f0.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_73 = k_std_set_insert_9d1a40e7_u(t_35, cp_29, v_33);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_36 = __f0.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C4 => {
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C5 => {
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_37 = __f0.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_38 = __f0.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_39 = __f0.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_40 = __f0.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
v_43 = __f2.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_46 = __f0.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_47 = __f0.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_48 = __f0.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_53 = __f0.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_54 = __f0.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_55 = __f0.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
v_58 = __f2.clone();
v_59 = __f3.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
v_62 = __f2.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
v_65 = __f2.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
r_73 = cp_29;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_72 = __f0.clone();
r_73 = cp_29;
}
_ => {
__nm_trap();
}
}
}
return r_73;
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_l_90(mut a0: Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Set_284063f7 { k_strata_kernel_read_audience_needs_3570adbd_l_91(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_l_91(mut cp_93: Tstd_Set_284063f7, mut a0: Tstrata_types_Expr) -> Tstd_Set_284063f7 {
let mut v_92: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_94: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_95: Arc<str> = Arc::<str>::from("");
let mut v_96: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_97: Arc<str> = Arc::<str>::from("");
let mut v_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_100: Arc<str> = Arc::<str>::from("");
let mut v_101: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_104: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_105: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_113: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_124: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_127: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_128: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_129: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_132: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_133: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_134: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_135: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_137: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_92 = __f0.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_96 = __f0.clone();
v_97 = __f1.clone();
v_98 = __f2.clone();
t_99 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_137 = k_std_set_insert_9d1a40e7_u(t_99, cp_93, v_97);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_100 = __f0.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C4 => {
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C5 => {
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_101 = __f0.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_102 = __f0.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_103 = __f0.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_104 = __f0.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
v_107 = __f2.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_108 = __f0.clone();
v_109 = __f1.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_110 = __f0.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_111 = __f0.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_112 = __f0.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_113 = __f0.clone();
v_114 = __f1.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_115 = __f0.clone();
v_116 = __f1.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_117 = __f0.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_118 = __f0.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_119 = __f0.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_120 = __f0.clone();
v_121 = __f1.clone();
v_122 = __f2.clone();
v_123 = __f3.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_124 = __f0.clone();
v_125 = __f1.clone();
v_126 = __f2.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_127 = __f0.clone();
v_128 = __f1.clone();
v_129 = __f2.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_132 = __f0.clone();
v_133 = __f1.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
r_137 = cp_93;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_136 = __f0.clone();
r_137 = cp_93;
}
_ => {
__nm_trap();
}
}
}
return r_137;
}

pub fn k_strata_kernel_read_read_needs_155572f4(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ReadRequest| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_read_read_needs_155572f4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_read_read_needs_155572f4_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ReadRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: Tstd_Option_bb81b09c = Tstd_Option_bb81b09c::__nm_zero();
t_2 = Tstd_Option_bb81b09c { v: Arc::new(__nm_Tstd_Option_bb81b09c::C0) };
return k_strata_kernel_read_read_needs_with_stats_2c4a0045_u(cp_1, a0, t_2);
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ReadRequest| -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_0(mut cp_27: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; let __c1 = cp_27; (Arc::new(move |_a0: Tstd_Option_bb81b09c| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_1(mut cp_2: Tstrata_types_ReadRequest, mut cp_7: Tstrata_types_TenantSchema, mut a0: Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_3: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_4: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_5: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_6: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_10: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_11: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_12: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_20: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_StateNeed>);
let mut t_21: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut r_25: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_26: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = cp_2;
match &*__nm_s.v {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
v_6 = __f3.clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_9 = cp_7.f_8.clone();
t_10 = k_std_map_get_44a7418e_u(t_8, t_9, v_3);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_12 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = k_strata_kernel_query_plan_named_needs_74e94e94_u(cp_7, v_11, v_4, v_5, v_6, a0);
}
_ => {
__nm_trap();
}
}
}
r_26 = r_12;
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
t_15 = __nm_bofu((((v_14.len() as u64)) as u128));
t_16 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_17 = __nm_ble(t_15, t_16);
if (t_17) != 0 {
t_20 = { let __c0 = v_13; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_StateNeed { k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_18(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_StateNeed>) };
t_21 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_22 = 0u64;
t_23 = (v_14.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.read.read_needs_with_stats");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
{ let __v = (&*(t_20.clone()))(v_14[__nm_ix(t_22)].clone()); __nm_push("strata.kernel.read.read_needs_with_stats", &mut t_21, __v); }
t_22 = (t_22).wrapping_add(1u64);
}
r_25 = t_21;
} else {
r_25 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
r_26 = r_25;
}
_ => {
__nm_trap();
}
}
}
return r_26;
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_l_18(mut cp_19: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_RecordId) -> Tstrata_types_StateNeed {
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(cp_19, a0)) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19> { k_strata_kernel_retention_due_need_2ab47f41_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19>>) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_l_0(mut cp_33: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19> {
return { let __c0 = cp_33; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_7793767e| -> Tstd_Option_d7d56b19 { k_strata_kernel_retention_due_need_2ab47f41_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_7793767e) -> Tstd_Option_d7d56b19>) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_l_1(mut cp_2: Tstrata_types_ObjectTypeDef, mut cp_25: Tstrata_types_Timestamp, mut a0: Tstd_Option_7793767e) -> Tstd_Option_d7d56b19 {
let mut t_3: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_4: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_5: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_8: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_9: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: u32 = 0u32;
let mut t_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_15: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: u32 = 0u32;
let mut v_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: i64 = 0i64;
let mut t_23: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_24: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_26: i64 = 0i64;
let mut t_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_28: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_29: Big = Big::default();
let mut t_30: u32 = 0u32;
let mut r_31: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_32: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_3 = cp_2.f_4.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_32 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_4 = __f0.clone();
t_5 = v_4.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
t_6 = cp_2.f_0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
r_9 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_7 = __f0.clone();
t_8 = v_7.f_1.clone();
r_9 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_8)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_10.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_11 = ((__nm_btos(t_10)) as u32);
r_31 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_6, r_9, t_11)) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
t_12 = cp_2.f_0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
r_15 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_13 = __f0.clone();
t_14 = v_13.f_1.clone();
r_15 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_14)) };
}
_ => {
__nm_trap();
}
}
}
t_16 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_16.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_17 = ((__nm_btos(t_16)) as u32);
r_31 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_12, r_15, t_17)) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_18 = __f0.clone();
t_19 = cp_2.f_0.clone();
t_20 = __nm_blit("9223372036854775808");
t_21 = __nm_bneg(t_20);
if (((__nm_blt(t_21.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_21.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_22 = ((__nm_btos(t_21)) as i64);
t_23 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_22)) };
t_24 = Tstrata_types_IndexBound { f_0: t_23, f_1: 1u8 };
t_26 = k_strata_kernel_retention_cutoff_c18b6553_u(v_4, cp_25);
t_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_26)) };
t_28 = Tstrata_types_IndexBound { f_0: t_27, f_1: 1u8 };
t_29 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_29.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_30 = ((__nm_btos(t_29)) as u32);
r_31 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C6(t_19, v_18, t_24, t_28, 0u8, a0, t_30)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(r_31)) };
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

pub fn k_strata_kernel_retention_due_page_182e01fb(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeDef| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>> { k_strata_kernel_retention_due_page_182e01fb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>>>) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_0(mut cp_97: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>> {
return { let __c0 = a0; let __c1 = cp_97; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf> { k_strata_kernel_retention_due_page_182e01fb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>>) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_1(mut cp_95: Tstrata_types_ObjectTypeDef, mut cp_96: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf> {
return { let __c0 = cp_95; let __c1 = a0; let __c2 = cp_96; (Arc::new(move |_a0: Tstd_Option_7793767e| -> Tstrata_types_Result_faa702cf { k_strata_kernel_retention_due_page_182e01fb_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf>) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_2(mut cp_3: Tstrata_types_ObjectTypeDef, mut cp_4: Tstrata_types_Timestamp, mut cp_10: Tstrata_kernel_rules_Lookup, mut a0: Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf {
let mut x_5: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_7: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_8: Tstrata_kernel_retention_DuePage = Tstrata_kernel_retention_DuePage::__nm_zero();
let mut v_9: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_11: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_12: u8 = 0u8;
let mut x_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_15: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_16: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_18: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_19: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_20: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_21: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_22: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_31: u32 = 0u32;
let mut t_39: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_40: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_41: Big = Big::default();
let mut x_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u8 = 0u8;
let mut r_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_49: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_52: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_53: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_54: u8 = 0u8;
let mut v_55: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_56: u32 = 0u32;
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_59: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_60: Arc<str> = Arc::<str>::from("");
let mut v_61: u8 = 0u8;
let mut v_62: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_63: u32 = 0u32;
let mut v_64: Arc<str> = Arc::<str>::from("");
let mut r_65: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_66: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut t_69: u8 = 0u8;
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut x_73: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_74: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_75: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_76: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_78: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_79: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_80: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_81: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_82: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut x_83: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_87: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_88: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_89: Big = Big::default();
let mut x_90: u8 = 0u8;
let mut t_91: Tstrata_kernel_retention_DuePage = Tstrata_kernel_retention_DuePage::__nm_zero();
let mut t_92: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_93: Tstrata_types_Result_faa702cf = Tstrata_types_Result_faa702cf::__nm_zero();
let mut r_94: Tstrata_types_Result_faa702cf = Tstrata_types_Result_faa702cf::__nm_zero();
x_5 = k_strata_kernel_retention_due_need_2ab47f41_u(cp_3.clone(), cp_4.clone(), a0);
{ let __nm_s = x_5;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_6 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_7 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
t_8 = Tstrata_kernel_retention_DuePage { f_0: t_6, f_1: t_7, f_2: 0u8 };
r_94 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C0(t_8)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_9 = __f0.clone();
t_11 = cp_10.f_1.clone();
t_12 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_11, v_9.clone());
if (t_12) != 0 {
x_13 = cp_3.f_0.clone();
x_14 = x_13;
x_15 = cp_10.f_0.clone();
x_16 = cp_10.f_1.clone();
t_17 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = x_15.f_7.clone();
t_19 = k_std_map_get_c0f25c9a_u(t_17, t_18, x_14);
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_21 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_20 = __f0.clone();
r_21 = k_std_map_values_f3310c06(v_20);
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
{ let __nm_s = v_9;
match &*__nm_s.v {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_28 = __f0.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
t_39 = { let __c0 = v_30; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_retention_due_page_182e01fb_l_32(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_40 = k_std_array_filter_7cea53a3_u(t_39, x_22);
x_41 = __nm_bofu(((v_31) as u128));
x_42 = __nm_bofu((((x_40.len() as u64)) as u128));
t_43 = Big::S(0i64);
t_44 = __nm_blt(x_41.clone(), x_42.clone());
if (t_44) != 0 {
r_45 = x_41;
} else {
r_45 = x_42;
}
t_46 = __nm_bofu((((x_40.len() as u64)) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (((__nm_blt(r_45.clone(), Big::S(0i64))) | (((__nm_blt(t_46.clone(), t_43.clone())) | (__nm_blt(__nm_bsub(t_46.clone(), t_43.clone()), r_45.clone())))))))) != 0 {
__nm_fail("strata.kernel.retention.due_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_65 = __nm_arr_slice("strata.kernel.retention.due_page", x_40, ((__nm_btos(t_43)) as u64), ((__nm_btos(r_45)) as u64));
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_49 = __f0.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
v_52 = __f2.clone();
v_53 = __f3.clone();
v_54 = __f4.clone();
v_55 = __f5.clone();
v_56 = __f6.clone();
r_65 = k_strata_kernel_query_plan_index_page_b3ecd293_u(x_22, v_51, v_52, v_53, v_54, v_55, v_56);
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
v_59 = __f2.clone();
v_60 = __f3.clone();
v_61 = __f4.clone();
v_62 = __f5.clone();
v_63 = __f6.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_64 = __f0.clone();
r_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
_ => {
__nm_trap();
}
}
}
x_66 = r_65;
x_67 = __nm_bofu((((x_66.len() as u64)) as u128));
t_68 = Big::S(0i64);
t_69 = __nm_blt(t_68, x_67.clone());
if (t_69) != 0 {
t_70 = Big::S(1i64);
t_71 = __nm_bsub(x_67.clone(), t_70);
t_72 = __nm_bofu((((x_66.len() as u64)) as u128));
if (((__nm_blt(t_71.clone(), Big::S(0i64))) | (__nm_ble(t_72, t_71.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_73 = x_66[__nm_ix(((__nm_btos(t_71)) as u64))].clone();
t_74 = cp_3.f_4.clone();
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_79 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_75 = __f0.clone();
t_76 = v_75.f_1.clone();
{ let __nm_s = t_76;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
r_78 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_78 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_77 = __f0.clone();
r_78 = k_strata_kernel_state_Record_get_4ef205d7_u(x_73.clone(), v_77);
}
_ => {
__nm_trap();
}
}
}
r_79 = r_78;
}
_ => {
__nm_trap();
}
}
}
t_80 = x_73.f_0.clone();
t_81 = Tstrata_types_IndexPosition { f_0: r_79, f_1: t_80 };
r_82 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(t_81)) };
} else {
r_82 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
}
x_83 = r_82;
t_87 = { let __c0 = cp_3; let __c1 = cp_4; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_retention_due_page_182e01fb_l_84(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_88 = k_std_array_filter_7cea53a3_u(t_87, x_66);
t_89 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
x_90 = __nm_ble(t_89, x_67);
t_91 = Tstrata_kernel_retention_DuePage { f_0: x_88, f_1: x_83, f_2: x_90 };
r_93 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C0(t_91)) };
} else {
t_92 = k_strata_kernel_rules_insufficient_f1fa08ec(v_9);
r_93 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C1(t_92)) };
}
r_94 = r_93;
}
_ => {
__nm_trap();
}
}
}
return r_94;
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_32(mut cp_33: Tstd_Option_9c2dd50d, mut a0: Tstrata_types_Record) -> u8 {
let mut v_34: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_35: u64 = 0u64;
let mut t_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_37: u64 = 0u64;
let mut r_38: u8 = 0u8;
{ let __nm_s = cp_33;
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_38 = 1u8;
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_34 = __f0.clone();
t_35 = v_34.f_0.clone();
t_36 = a0.f_0.clone();
t_37 = t_36.f_0.clone();
r_38 = (((t_35) < (t_37)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_38;
}

pub fn k_strata_kernel_retention_due_page_182e01fb_l_84(mut cp_85: Tstrata_types_ObjectTypeDef, mut cp_86: Tstrata_types_Timestamp, mut a0: Tstrata_types_Record) -> u8 {
return k_strata_kernel_retention_ended_a1e8debd_u(cp_85, a0, cp_86);
}

pub fn k_strata_kernel_retention_needs_28aea3e9(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_retention_needs_28aea3e9_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_retention_needs_28aea3e9_l_0(mut cp_67: Tstrata_types_TenantSchema, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_4: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_5: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_14: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_18: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_22: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_23: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_24: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut v_26: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_33: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_34: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_37: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_39: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_40: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_41: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_42: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_43: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_44: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_45: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_46: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_47: u64 = 0u64;
let mut v_48: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_49: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_50: Arc<str> = Arc::<str>::from("");
let mut v_51: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_52: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_53: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_54: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_57: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_58: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_60: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_61: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_64: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_65: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_68: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_76: Arc<dyn Fn(Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstd_Tuple3_1c1ab26c| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed>);
let mut t_77: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_78: u64 = 0u64;
let mut t_79: u64 = 0u64;
let mut t_81: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_82: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_85: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_86: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_87: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_88: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_89: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_90: u64 = 0u64;
let mut v_91: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_92: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_93: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_95: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
v_11 = __f3.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
v_26 = __f2.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_27 = __f0.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_28 = __f0.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
v_33 = __f2.clone();
v_34 = __f3.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
v_37 = __f2.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
v_41 = __f3.clone();
v_42 = __f4.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
v_45 = __f2.clone();
v_46 = __f3.clone();
v_47 = __f4.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
v_50 = __f2.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_51 = __f0.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_52 = __f0.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_57 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_58 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_59 = t_58;
t_61 = 0u64;
t_62 = (v_56.len() as u64);
'l_L_63: loop {
__nm_tick("strata.kernel.retention.needs");
if ((((t_61) >= (t_62)) as u8)) != 0 {
break 'l_L_63;
} else {
}
t_60 = v_56[__nm_ix(t_61)].clone();
t_64 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_65 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_55.clone(), t_60.clone())) };
t_66 = { let mut __t = t_64; let __v = t_65; __nm_push("strata.kernel.retention.needs", &mut __t, __v); __t };
t_68 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(cp_67.clone(), v_55.clone());
t_76 = { let __c0 = t_60; (Arc::new(move |_a0: Tstd_Tuple3_1c1ab26c| -> Tstrata_types_StateNeed { k_strata_kernel_retention_needs_28aea3e9_l_69(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed>) };
t_77 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_78 = 0u64;
t_79 = (t_68.len() as u64);
'l_L_80: loop {
__nm_tick("strata.kernel.retention.needs");
if ((((t_78) >= (t_79)) as u8)) != 0 {
break 'l_L_80;
} else {
}
{ let __v = (&*(t_76.clone()))(t_68[__nm_ix(t_78)].clone()); __nm_push("strata.kernel.retention.needs", &mut t_77, __v); }
t_78 = (t_78).wrapping_add(1u64);
}
t_81 = k_std_array_concat_9cd32787_u(t_66, t_77);
t_59 = k_std_array_concat_9cd32787_u(t_59, t_81);
t_61 = (t_61).wrapping_add(1u64);
}
t_82 = k_std_set_of_array_e6506419_u(t_57, t_59);
r_95 = k_std_set_elements_51b64cf8(t_82);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
v_87 = __f2.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
v_90 = __f2.clone();
v_91 = __f3.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
v_94 = __f2.clone();
r_95 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
_ => {
__nm_trap();
}
}
}
return r_95;
}

pub fn k_strata_kernel_retention_needs_28aea3e9_l_69(mut cp_74: Tstrata_types_RecordId, mut a0: Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed {
let mut t_70: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_72: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_73: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_75: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_70 = a0.f_0.clone();
t_71 = t_70.f_0.clone();
t_72 = a0.f_1.clone();
t_73 = t_72.f_0.clone();
t_75 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(cp_74)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_71, t_73, t_75)) };
}

pub fn k_strata_kernel_rewrite_new_cells_04ff42d5(mut a0: Tstrata_types_SchemaChange) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<Vec<Tstd_Tuple2_8f02d251>> { k_strata_kernel_rewrite_new_cells_04ff42d5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>>>) };
}

pub fn k_strata_kernel_rewrite_new_cells_04ff42d5_l_0(mut cp_1: Tstrata_types_SchemaChange, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_11: u8 = 0u8;
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_18: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_22: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_23: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_24: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_25: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_26: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_27: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_28: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_29: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_30: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_31: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_32: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_33: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_34: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_39: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_40: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_41: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_42: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_43: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_44: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_45: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_46: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: u8 = 0u8;
let mut v_61: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_62: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_63: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_64: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_65: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_66: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_67: Arc<str> = Arc::<str>::from("");
let mut v_68: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_69: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_77: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_78: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_83: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_85: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_86: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_87: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_90: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_93: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_96: Arc<str> = Arc::<str>::from("");
let mut v_97: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_98: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_99: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_100: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_101: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
v_9 = __f3.clone();
v_10 = __f4.clone();
v_11 = __f5.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_18 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_21 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_22 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_23 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_24 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_25 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_26 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_27 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_28 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_29 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_30 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_31 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_32 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_33 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_34 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_39 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_40 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_41 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_42 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_43 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_44 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_45 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_46 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_49 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_52 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_55 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_58 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_61 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_62 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_63 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_64 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_65 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_66 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_67 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_68 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_69 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_72 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_73 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
v_76 = __f2.clone();
t_77 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_78 = Tstd_Tuple2_8f02d251 { f_0: v_74, f_1: v_76 };
r_101 = { let mut __t = t_77; let __v = t_78; __nm_push("strata.kernel.rewrite.new_cells", &mut __t, __v); __t };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
v_82 = __f3.clone();
t_83 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a0, v_79, v_81);
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_87 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_84 = __f0.clone();
t_85 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_86 = Tstd_Tuple2_8f02d251 { f_0: v_84, f_1: v_82 };
r_87 = { let mut __t = t_85; let __v = t_86; __nm_push("strata.kernel.rewrite.new_cells", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_87;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
v_90 = __f2.clone();
v_91 = __f3.clone();
v_92 = __f4.clone();
v_93 = __f5.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_96 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_97 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_98 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_99 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_100 = __f0.clone();
r_101 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
_ => {
__nm_trap();
}
}
}
return r_101;
}

pub fn k_strata_kernel_rules_held_capabilities_53793ef5(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Tstd_Set_284063f7 { k_strata_kernel_rules_held_capabilities_53793ef5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_rules_held_capabilities_53793ef5_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Tstd_Set_284063f7 {
let mut t_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_4: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_5: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_12: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_2 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_1.clone(), a0);
t_3 = k_std_set_elements_7ed4fff1(t_2);
t_4 = k_std_set_empty_f00da84b();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.rules.held_capabilities");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = cp_1.f_5.clone();
t_12 = k_strata_kernel_rules_role_capabilities_72752e36_u(t_11, t_6);
t_5 = k_std_set_union_d531662b_u(t_10, t_5, t_12);
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_search_entries_of_821c06e8(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<Vec<Tstd_Tuple2_98a2d717>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<Vec<Tstd_Tuple2_98a2d717>> { k_strata_kernel_search_entries_of_821c06e8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<Vec<Tstd_Tuple2_98a2d717>>>) };
}

pub fn k_strata_kernel_search_entries_of_821c06e8_l_0(mut cp_1: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Record) -> Arc<Vec<Tstd_Tuple2_98a2d717>> {
let mut t_2: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_98a2d717>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstd_Tuple2_98a2d717>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Tstd_Tuple2_98a2d717 = Tstd_Tuple2_98a2d717::__nm_zero();
let mut r_16: Arc<Vec<Tstd_Tuple2_98a2d717>> = Arc::new(Vec::new());
t_2 = k_strata_kernel_search_indexed_fields_f99e694d(cp_1);
t_3 = k_std_set_elements_78e553b6(t_2);
t_4 = Arc::new(Vec::<Tstd_Tuple2_98a2d717>::new());
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.search.entries_of");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.clone(), t_6.clone());
x_11 = k_strata_kernel_search_field_tokens_c17dc30e(t_10);
t_12 = Big::S(0i64);
t_13 = __nm_bofu((((x_11.len() as u64)) as u128));
t_14 = __nm_blt(t_12, t_13);
if (t_14) != 0 {
t_15 = Tstd_Tuple2_98a2d717 { f_0: t_6, f_1: x_11 };
r_16 = { let mut __t = t_5; let __v = t_15; __nm_push("strata.kernel.search.entries_of", &mut __t, __v); __t };
} else {
r_16 = t_5;
}
t_5 = r_16;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f(mut a0: Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<Vec<Arc<str>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<Vec<Arc<str>>> { k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<Vec<Arc<str>>>>) };
}

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_0(mut cp_1: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_ObjectTypeId) -> Arc<Vec<Arc<str>>> {
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_4: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_5: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_25: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut r_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_34: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_40: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut t_45: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = cp_1.f_2.clone();
t_4 = k_std_map_entries_72674ccf(t_3);
t_5 = cp_1.f_0.clone();
t_6 = k_std_set_elements_78e553b6(t_5);
t_11 = { let __c0 = a0.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_12 = Arc::new(Vec::<Arc<str>>::new());
t_13 = 0u64;
t_14 = (t_6.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.segments.Reads.field_names");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
{ let __v = (&*(t_11.clone()))(t_6[__nm_ix(t_13)].clone()); __nm_push("strata.kernel.segments.Reads.field_names", &mut t_12, __v); }
t_13 = (t_13).wrapping_add(1u64);
}
t_16 = t_12;
t_18 = 0u64;
t_19 = (t_4.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.segments.Reads.field_names");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_4[__nm_ix(t_18)].clone();
t_21 = t_17.f_0.clone();
t_22 = t_17.f_1.clone();
t_23 = t_22.f_0.clone();
t_24 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_25 = cp_1.f_0.clone();
t_26 = t_17.f_0.clone();
t_27 = k_std_set_has_f402d93c_u(t_24, t_25, t_26);
t_28 = ((t_27) ^ (1u8));
if (t_28) != 0 {
t_29 = a0.f_0.clone();
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(".")));
t_31 = t_21.f_0.clone();
t_32 = __nm_cat(&*(t_30), &*(t_31));
r_33 = { let mut __t = t_16; let __v = t_32; __nm_push("strata.kernel.segments.Reads.field_names", &mut __t, __v); __t };
} else {
r_33 = t_16;
}
t_34 = t_22.f_1.clone();
t_35 = k_std_set_elements_78e553b6(t_34);
t_40 = { let __c0 = t_23.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_36(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_41 = Arc::new(Vec::<Arc<str>>::new());
t_42 = 0u64;
t_43 = (t_35.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.segments.Reads.field_names");
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
{ let __v = (&*(t_40.clone()))(t_35[__nm_ix(t_42)].clone()); __nm_push("strata.kernel.segments.Reads.field_names", &mut t_41, __v); }
t_42 = (t_42).wrapping_add(1u64);
}
t_16 = k_std_array_concat_2da9cacc_u(r_33, t_41);
t_18 = (t_18).wrapping_add(1u64);
}
t_45 = k_std_set_of_array_7ceb5b19_u(t_2, t_16);
return k_std_set_elements_d9bfcab4(t_45);
}

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_36(mut cp_37: Arc<str>, mut a0: Tstrata_types_FieldId) -> Arc<str> {
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
t_38 = __nm_cat(&*(cp_37), &*(Arc::<str>::from(".")));
t_39 = a0.f_0.clone();
return __nm_cat(&*(t_38), &*(t_39));
}

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f_l_7(mut cp_8: Arc<str>, mut a0: Tstrata_types_FieldId) -> Arc<str> {
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
t_9 = __nm_cat(&*(cp_8), &*(Arc::<str>::from(".")));
t_10 = a0.f_0.clone();
return __nm_cat(&*(t_9), &*(t_10));
}

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0(mut a0: Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Set_ea0251ef> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstd_Set_ea0251ef { k_strata_kernel_segments_Reads_objects_2d4b8dc0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Set_ea0251ef>) };
}

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_l_0(mut cp_1: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_ObjectTypeId) -> Tstd_Set_ea0251ef {
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_5: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_6: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_8: Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId> = (Arc::new(|_p0: Tstd_Tuple2_b29f2922| -> Tstrata_types_ObjectTypeId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>);
let mut t_9: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_4 = { let mut __t = t_3; let __v = a0; __nm_push("strata.kernel.segments.Reads.objects", &mut __t, __v); __t };
t_5 = cp_1.f_2.clone();
t_6 = k_std_map_values_3b09f76e(t_5);
t_8 = { (Arc::new(move |_a0: Tstd_Tuple2_b29f2922| -> Tstrata_types_ObjectTypeId { k_strata_kernel_segments_Reads_objects_2d4b8dc0_l_7(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>) };
t_9 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.segments.Reads.objects");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
{ let __v = (&*(t_8.clone()))(t_6[__nm_ix(t_10)].clone()); __nm_push("strata.kernel.segments.Reads.objects", &mut t_9, __v); }
t_10 = (t_10).wrapping_add(1u64);
}
t_13 = k_std_array_concat_a4672ecc_u(t_4, t_9);
return k_std_set_of_array_d9fc5f50_u(t_2, t_13);
}

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_l_7(mut a0: Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId {
return a0.f_0.clone();
}

pub fn k_strata_kernel_segments_batch_current_c095229c(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> u8 { k_strata_kernel_segments_batch_current_c095229c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>) };
}

pub fn k_strata_kernel_segments_batch_current_c095229c_l_0(mut cp_9: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Batch) -> u8 {
let mut t_8: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
t_8 = { let __c0 = a0.f_0.clone(); let __c1 = a0.f_2.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_batch_current_c095229c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
return k_std_array_any_831478f2_u(t_8, cp_9);
}

pub fn k_strata_kernel_segments_batch_current_c095229c_l_1(mut cp_3: Tstrata_types_SegmentId, mut cp_6: u64, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_2: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: u64 = 0u64;
let mut t_7: u8 = 0u8;
t_2 = a0.f_0.clone();
t_4 = k_strata_types_SegmentId_eq_70eafeff_u(t_2, cp_3);
t_5 = a0.f_4.clone();
t_7 = (((t_5) == (cp_6)) as u8);
return ((t_4) & (t_7));
}

pub fn k_strata_kernel_segments_batch_load_f921f36f(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad> { k_strata_kernel_segments_batch_load_f921f36f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad>>) };
}

pub fn k_strata_kernel_segments_batch_load_f921f36f_l_0(mut cp_25: Tstrata_kernel_segments_Segment, mut a0: Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad> {
return { let __c0 = a0; let __c1 = cp_25; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_kernel_segments_BatchLoad { k_strata_kernel_segments_batch_load_f921f36f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad>) };
}

pub fn k_strata_kernel_segments_batch_load_f921f36f_l_1(mut cp_2: Tstrata_kernel_segments_Batch, mut cp_4: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad {
let mut t_3: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u32 = 0u32;
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_14: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u32 = 0u32;
let mut t_19: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u32 = 0u32;
let mut r_24: Tstrata_kernel_segments_BatchLoad = Tstrata_kernel_segments_BatchLoad::__nm_zero();
t_3 = cp_2.f_1.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_BatchScope::C0 => {
t_5 = cp_4.f_2.clone();
t_6 = cp_2.f_3.clone();
t_7 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_8 = Big::S(1i64);
t_9 = __nm_badd(t_7, t_8);
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_9.clone())))) != 0 {
__nm_fail("strata.kernel.segments.batch_load", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_10 = ((__nm_btos(t_9)) as u32);
r_24 = Tstrata_kernel_segments_BatchLoad { v: Arc::new(__nm_Tstrata_kernel_segments_BatchLoad::C0(t_5, t_6, t_10)) };
}
__nm_Tstrata_kernel_segments_BatchScope::C1(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
t_13 = cp_4.f_2.clone();
t_14 = cp_2.f_3.clone();
t_15 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_16 = Big::S(1i64);
t_17 = __nm_badd(t_15, t_16);
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.segments.batch_load", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_18 = ((__nm_btos(t_17)) as u32);
r_24 = Tstrata_kernel_segments_BatchLoad { v: Arc::new(__nm_Tstrata_kernel_segments_BatchLoad::C1(t_13, v_11, v_12, t_14, t_18)) };
}
__nm_Tstrata_kernel_segments_BatchScope::C2 => {
t_19 = cp_4.f_0.clone();
t_20 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_21 = Big::S(1i64);
t_22 = __nm_badd(t_20, t_21);
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_22.clone())))) != 0 {
__nm_fail("strata.kernel.segments.batch_load", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_23 = ((__nm_btos(t_22)) as u32);
r_24 = Tstrata_kernel_segments_BatchLoad { v: Arc::new(__nm_Tstrata_kernel_segments_BatchLoad::C2(t_19, a0, t_23)) };
}
_ => {
__nm_trap();
}
}
}
return r_24;
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_40(mut cp_41: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target {
let mut t_42: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_43: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
t_42 = a0.f_1.clone();
t_43 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
return Tstrata_kernel_segments_Target { f_0: cp_41, f_1: t_42, f_2: t_43 };
}

pub fn k_strata_kernel_world_World_hash_94f163f7(mut a0: Tstrata_kernel_world_World) -> Arc<str> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_strata_kernel_json_world_World_4d590fe9(a0);
return k_strata_kernel_canon_hash_of_d98d0076(t_0);
}

pub fn k_strata_kernel_world_World_tenant_hash_a419df17_u(mut a0: Tstrata_kernel_world_World, mut a1: Tstrata_types_TenantId) -> Arc<str> {
let mut t_0: Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantState| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json>);
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_5d3037b4 = Tstd_Map_5d3037b4::__nm_zero();
let mut t_3: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_TenantState| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantState_92d187fb(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { k_strata_types_TenantId_cmp_d2fee46c(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_std_map_get_ed2bccf9_u(t_1, t_2, a1);
t_4 = k_strata_kernel_json_option_e916e3b3_u(t_0, t_3);
return k_strata_kernel_canon_hash_of_d98d0076(t_4);
}

