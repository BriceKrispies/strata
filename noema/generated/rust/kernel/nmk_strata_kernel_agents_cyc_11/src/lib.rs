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

pub fn k_strata_kernel_segments_batch_targets_3dd986bb(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>> { k_strata_kernel_segments_batch_targets_3dd986bb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>>>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_0(mut cp_115: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>> {
return { let __c0 = a0; let __c1 = cp_115; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>> { k_strata_kernel_segments_batch_targets_3dd986bb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_1(mut cp_113: Tstrata_kernel_segments_Batch, mut cp_114: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>> {
return { let __c0 = cp_113; let __c1 = cp_114; let __c2 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Wake>>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75> { k_strata_kernel_segments_batch_targets_3dd986bb_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_2(mut cp_110: Tstrata_kernel_segments_Batch, mut cp_111: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_112: Arc<Vec<Tstrata_types_Record>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75> {
return { let __c0 = cp_110; let __c1 = cp_111; let __c2 = a0; let __c3 = cp_112; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Tuple2_ad799d75 { k_strata_kernel_segments_batch_targets_3dd986bb_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_3(mut cp_4: Tstrata_kernel_segments_Batch, mut cp_6: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_33: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut cp_63: Arc<Vec<Tstrata_types_Record>>, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75 {
let mut x_5: Big = Big::default();
let mut t_7: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_8: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_9: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_14: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_18: u8 = 0u8;
let mut r_19: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut r_20: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_21: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_22: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut x_23: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_26: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut v_29: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_30: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_31: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_32: u8 = 0u8;
let mut x_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut r_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut x_39: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_44: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target> = (Arc::new(|_p0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_Target { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target>);
let mut t_45: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut x_49: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_50: u8 = 0u8;
let mut t_51: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_52: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_55: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_56: u64 = 0u64;
let mut t_57: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_58: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_59: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut r_61: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut x_62: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut x_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: u8 = 0u8;
let mut r_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut x_69: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_71: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_72: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut t_73: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut t_74: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_79: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_80: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_81: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_82: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_83: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_84: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_85: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_86: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_87: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_88: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_89: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_90: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_91: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut r_92: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut x_93: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut t_94: u8 = 0u8;
let mut t_95: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_96: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_97: u64 = 0u64;
let mut t_98: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_99: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_100: u64 = 0u64;
let mut t_101: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_102: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_103: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut r_105: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut x_106: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut t_107: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_108: Tstd_Tuple2_ad799d75 = Tstd_Tuple2_ad799d75::__nm_zero();
let mut r_109: Tstd_Tuple2_ad799d75 = Tstd_Tuple2_ad799d75::__nm_zero();
x_5 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_7 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_8 = t_7;
t_10 = 0u64;
t_11 = (cp_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.segments.batch_targets");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = cp_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_13 = t_9.f_0.clone();
t_14 = cp_4.f_0.clone();
t_15 = k_strata_types_SegmentId_eq_70eafeff_u(t_13, t_14);
if (t_15) != 0 {
t_16 = t_9.f_4.clone();
t_17 = cp_4.f_2.clone();
t_18 = (((t_16) == (t_17)) as u8);
if (t_18) != 0 {
r_19 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_9)) };
} else {
r_19 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_20 = r_19;
} else {
r_20 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_22 = r_20;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_21 = __f0.clone();
r_22 = t_8;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_22;
t_10 = (t_10).wrapping_add(1u64);
}
x_23 = t_8;
{ let __nm_s = x_23;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_24 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_25 = cp_4.f_0.clone();
t_26 = cp_4.f_1.clone();
t_27 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_26);
t_28 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C1(t_25, t_27)) };
r_109 = Tstd_Tuple2_ad799d75 { f_0: t_24, f_1: t_28 };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_29 = __f0.clone();
t_30 = cp_4.f_1.clone();
t_31 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C2) };
t_32 = k_strata_kernel_segments_BatchScope_eq_7e0c34a9_u(t_30, t_31);
if (t_32) != 0 {
x_34 = __nm_bofu((((cp_33.len() as u64)) as u128));
t_35 = Big::S(0i64);
t_36 = __nm_ble(x_34.clone(), x_5.clone());
if (t_36) != 0 {
r_37 = x_34.clone();
} else {
r_37 = x_5.clone();
}
t_38 = __nm_bofu((((cp_33.len() as u64)) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (((__nm_blt(r_37.clone(), Big::S(0i64))) | (((__nm_blt(t_38.clone(), t_35.clone())) | (__nm_blt(__nm_bsub(t_38.clone(), t_35.clone()), r_37.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.batch_targets", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_39 = __nm_arr_slice("strata.kernel.segments.batch_targets", cp_33, ((__nm_btos(t_35)) as u64), ((__nm_btos(r_37)) as u64));
t_44 = { let __c0 = v_29.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_Target { k_strata_kernel_segments_batch_targets_3dd986bb_l_40(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target>) };
t_45 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_46 = 0u64;
t_47 = (x_39.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.segments.batch_targets");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
{ let __v = (&*(t_44.clone()))(x_39[__nm_ix(t_46)].clone()); __nm_push("strata.kernel.segments.batch_targets", &mut t_45, __v); }
t_46 = (t_46).wrapping_add(1u64);
}
x_49 = t_45;
t_50 = __nm_blt(x_5, x_34);
if (t_50) != 0 {
t_51 = cp_4.f_0.clone();
t_52 = cp_4.f_1.clone();
t_53 = cp_4.f_2.clone();
t_54 = cp_4.f_3.clone();
t_55 = cp_4.f_4.clone();
t_56 = cp_4.f_5.clone();
t_57 = Tstrata_kernel_segments_Batch { f_0: t_51, f_1: t_52, f_2: t_53, f_3: t_54, f_4: t_55, f_5: t_56, f_6: a0 };
r_61 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_57)) };
} else {
t_58 = cp_4.f_0.clone();
t_59 = cp_4.f_1.clone();
t_60 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_59);
r_61 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C1(t_58, t_60)) };
}
x_62 = r_61;
r_108 = Tstd_Tuple2_ad799d75 { f_0: x_49, f_1: x_62 };
} else {
x_64 = __nm_bofu((((cp_63.len() as u64)) as u128));
t_65 = Big::S(0i64);
t_66 = __nm_ble(x_64.clone(), x_5.clone());
if (t_66) != 0 {
r_67 = x_64.clone();
} else {
r_67 = x_5.clone();
}
t_68 = __nm_bofu((((cp_63.len() as u64)) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (((__nm_blt(r_67.clone(), Big::S(0i64))) | (((__nm_blt(t_68.clone(), t_65.clone())) | (__nm_blt(__nm_bsub(t_68.clone(), t_65.clone()), r_67.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.batch_targets", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_69 = __nm_arr_slice("strata.kernel.segments.batch_targets", cp_63, ((__nm_btos(t_65)) as u64), ((__nm_btos(r_67)) as u64));
t_70 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_71 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_72 = Tstd_Tuple2_e6ca380d { f_0: t_70, f_1: t_71 };
t_73 = t_72;
t_75 = 0u64;
t_76 = (x_69.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.segments.batch_targets");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = x_69[__nm_ix(t_75)].clone();
t_78 = v_29.f_9.clone();
t_79 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_74.clone(), t_78);
{ let __nm_s = t_79;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_80 = t_73.f_0.clone();
t_81 = t_74.f_0.clone();
t_82 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_81)) };
r_92 = Tstd_Tuple2_e6ca380d { f_0: t_80, f_1: t_82 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_83 = __f0.clone();
t_84 = t_73.f_0.clone();
t_85 = v_29.f_0.clone();
t_86 = t_74.f_0.clone();
t_87 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_86)) };
t_88 = Tstrata_kernel_segments_Target { f_0: t_85, f_1: v_83, f_2: t_87 };
t_89 = { let mut __t = t_84; let __v = t_88; __nm_push("strata.kernel.segments.batch_targets", &mut __t, __v); __t };
t_90 = t_74.f_0.clone();
t_91 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_90)) };
r_92 = Tstd_Tuple2_e6ca380d { f_0: t_89, f_1: t_91 };
}
_ => {
__nm_trap();
}
}
}
t_73 = r_92;
t_75 = (t_75).wrapping_add(1u64);
}
x_93 = t_73;
t_94 = __nm_blt(x_5, x_64);
if (t_94) != 0 {
t_95 = cp_4.f_0.clone();
t_96 = cp_4.f_1.clone();
t_97 = cp_4.f_2.clone();
t_98 = x_93.f_1.clone();
t_99 = cp_4.f_4.clone();
t_100 = cp_4.f_5.clone();
t_101 = Tstrata_kernel_segments_Batch { f_0: t_95, f_1: t_96, f_2: t_97, f_3: t_98, f_4: t_99, f_5: t_100, f_6: a0 };
r_105 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_101)) };
} else {
t_102 = cp_4.f_0.clone();
t_103 = cp_4.f_1.clone();
t_104 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_103);
r_105 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C1(t_102, t_104)) };
}
x_106 = r_105;
t_107 = x_93.f_0.clone();
r_108 = Tstd_Tuple2_ad799d75 { f_0: t_107, f_1: x_106 };
}
r_109 = r_108;
}
_ => {
__nm_trap();
}
}
}
return r_109;
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_40(mut cp_41: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target {
let mut t_42: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_43: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
t_42 = a0.f_1.clone();
t_43 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
return Tstrata_kernel_segments_Target { f_0: cp_41, f_1: t_42, f_2: t_43 };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>> { k_strata_kernel_segments_decide_targets_b0650388_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_0(mut cp_574: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>> {
return { let __c0 = a0; let __c1 = cp_574; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>> { k_strata_kernel_segments_decide_targets_b0650388_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_1(mut cp_572: Tstrata_types_State, mut cp_573: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>> {
return { let __c0 = cp_572; let __c1 = a0; let __c2 = cp_573; (Arc::new(move |_a0: Tstrata_kernel_segments_Rows| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73> { k_strata_kernel_segments_decide_targets_b0650388_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_2(mut cp_569: Tstrata_types_State, mut cp_570: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_571: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73> {
return { let __c0 = cp_569; let __c1 = a0; let __c2 = cp_570; let __c3 = cp_571; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Tstrata_types_Result_3861bb73 { k_strata_kernel_segments_decide_targets_b0650388_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3(mut cp_4: Tstrata_types_State, mut cp_27: Tstrata_kernel_segments_Rows, mut cp_28: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_56: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73 {
let mut t_5: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_8: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_9: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_10: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_11: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_23: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_26: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_29: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_30: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_31: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut t_32: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut t_33: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut v_37: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_38: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_39: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_40: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_41: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_42: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_43: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_44: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_45: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_46: u8 = 0u8;
let mut t_47: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_48: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_49: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_50: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_51: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_52: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_53: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_54: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut x_55: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_57: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_58: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_59: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_63: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_64: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_65: u8 = 0u8;
let mut r_66: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_67: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_68: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut x_69: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_70: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_71: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut v_72: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_73: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_74: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_76: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_77: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_78: u8 = 0u8;
let mut t_79: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_80: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_81: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_82: u64 = 0u64;
let mut t_83: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut r_84: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_85: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_86: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_87: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_89: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_90: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_91: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_92: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_93: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_94: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_95: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_96: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_97: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_98: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_99: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_100: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_101: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_102: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_103: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_104: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_105: u8 = 0u8;
let mut t_106: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_107: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_108: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_109: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_110: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_111: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_112: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_113: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_114: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_115: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_116: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_117: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_118: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_119: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_120: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_121: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_122: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_123: Tstrata_kernel_segments_Seen = Tstrata_kernel_segments_Seen::__nm_zero();
let mut t_124: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_125: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_126: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_127: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_128: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_129: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_130: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_131: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_132: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_134: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_135: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_136: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_137: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_138: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_139: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_140: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_141: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_142: u8 = 0u8;
let mut t_143: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut x_144: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_145: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_146: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_147: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut x_148: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut x_149: u8 = 0u8;
let mut x_150: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_151: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_152: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_153: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_154: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_155: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_156: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_157: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_158: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_159: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_160: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_161: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_162: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_163: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_164: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_165: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_166: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_167: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_168: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_169: u64 = 0u64;
let mut t_170: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_171: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_172: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_173: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_174: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_175: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_176: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_177: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_178: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_179: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_180: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_181: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_182: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_183: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_184: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_185: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_186: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_187: u64 = 0u64;
let mut t_188: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_189: u64 = 0u64;
let mut t_190: u64 = 0u64;
let mut t_191: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_192: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_193: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_194: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_195: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_196: u64 = 0u64;
let mut t_197: u64 = 0u64;
let mut t_198: u8 = 0u8;
let mut t_199: u8 = 0u8;
let mut t_200: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_201: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_202: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_203: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_204: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_205: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_206: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_207: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_208: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_209: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_210: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_211: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_212: u64 = 0u64;
let mut t_213: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_214: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_215: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_216: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_217: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_218: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_219: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_220: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_221: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_222: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_223: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_224: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_225: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_226: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_227: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_228: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_229: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_230: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_231: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_232: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_233: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_234: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_235: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_236: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_237: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_238: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_239: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_240: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_241: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_242: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_243: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_244: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_245: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_246: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_247: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_248: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_249: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_250: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_251: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_252: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_253: u64 = 0u64;
let mut t_254: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_255: u64 = 0u64;
let mut t_256: u64 = 0u64;
let mut t_257: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_258: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_259: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_260: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_261: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_262: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_263: u8 = 0u8;
let mut t_264: u8 = 0u8;
let mut t_265: u8 = 0u8;
let mut r_266: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_267: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_268: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_269: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_270: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_271: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_272: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_273: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_274: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_275: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_276: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_277: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_278: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_279: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_280: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_281: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_282: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_283: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_284: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_285: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_286: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_287: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_288: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_289: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_290: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_291: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_292: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_293: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_294: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_295: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_296: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_297: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_298: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_299: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_300: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_301: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_302: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_303: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_304: u8 = 0u8;
let mut t_305: u8 = 0u8;
let mut t_306: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_307: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_308: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_309: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_310: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_311: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_312: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_313: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_314: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_315: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_316: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_317: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_318: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_319: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_320: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_321: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_322: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_323: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_324: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_325: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_326: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_327: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_328: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_329: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_330: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut v_331: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_332: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_333: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_334: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_335: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut x_336: u8 = 0u8;
let mut x_337: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_338: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_339: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_340: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_341: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_342: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_343: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_344: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_345: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_346: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_347: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_348: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_349: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_350: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_351: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_352: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_353: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_354: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_355: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_356: u64 = 0u64;
let mut t_357: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_358: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_359: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_360: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_361: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_362: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_363: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_364: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_365: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_366: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_367: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_368: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_369: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_370: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_371: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_372: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_373: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_374: u64 = 0u64;
let mut t_375: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_376: u64 = 0u64;
let mut t_377: u64 = 0u64;
let mut t_378: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_379: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_380: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_381: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_382: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_383: u64 = 0u64;
let mut t_384: u64 = 0u64;
let mut t_385: u8 = 0u8;
let mut t_386: u8 = 0u8;
let mut t_387: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_388: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_389: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_390: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_391: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_392: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_393: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_394: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_395: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_396: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_397: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_398: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_399: u64 = 0u64;
let mut t_400: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_401: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_402: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_403: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_404: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_405: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_406: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_407: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_408: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_409: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_410: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_411: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_412: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_413: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_414: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_415: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_416: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_417: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_418: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_419: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_420: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_421: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_422: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_423: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_424: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_425: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_426: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_427: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_428: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_429: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_430: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_431: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_432: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_433: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_434: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_435: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_436: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_437: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_438: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_439: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_440: u64 = 0u64;
let mut t_441: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_442: u64 = 0u64;
let mut t_443: u64 = 0u64;
let mut t_444: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_445: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_446: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_447: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_448: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_449: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_450: u8 = 0u8;
let mut t_451: u8 = 0u8;
let mut t_452: u8 = 0u8;
let mut r_453: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_454: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_455: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_456: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_457: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_458: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_459: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_460: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_461: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_462: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_463: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_464: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_465: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_466: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_467: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_468: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_469: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_470: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_471: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_472: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_473: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_474: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_475: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_476: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_477: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_478: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_479: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_480: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_481: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_482: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_483: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_484: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_485: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_486: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_487: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_488: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_489: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_490: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_491: u8 = 0u8;
let mut t_492: u8 = 0u8;
let mut t_493: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_494: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_495: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_496: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_497: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_498: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_499: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_500: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_501: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_502: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_503: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_504: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_505: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_506: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_507: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_508: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_509: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_510: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_511: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_512: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_513: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_514: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_515: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_516: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_517: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut v_518: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_519: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_520: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_521: u8 = 0u8;
let mut t_522: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_523: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_524: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_525: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_526: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_527: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_528: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_529: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_530: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_531: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_532: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_533: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_534: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_535: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_536: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_537: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_538: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_539: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_540: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_541: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut r_542: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_543: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_544: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut v_545: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_546: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_547: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut t_548: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_549: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_550: Arc<str> = Arc::<str>::from("");
let mut t_551: Arc<str> = Arc::<str>::from("");
let mut t_552: Arc<str> = Arc::<str>::from("");
let mut t_553: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_554: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_555: Arc<str> = Arc::<str>::from("");
let mut t_556: Arc<str> = Arc::<str>::from("");
let mut t_557: Arc<str> = Arc::<str>::from("");
let mut t_558: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_559: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_560: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_561: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut v_562: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_563: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut v_564: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_565: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_566: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_567: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
let mut r_568: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
t_5 = cp_4.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_6 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_6, Arc::<str>::from("no such tenant"));
r_568 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(t_7)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_8 = __f0.clone();
t_9 = cp_4.f_2.clone();
x_10 = Tstrata_kernel_rules_Lookup { f_0: v_8, f_1: t_9 };
t_11 = k_std_map_empty_07528fba();
t_12 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_13 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_14 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_15 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_16 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_17 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_18 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_19 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_20 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_21 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_22 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
t_23 = Tstrata_kernel_segments_SegmentWrite { f_0: t_11, f_1: t_12, f_2: t_13, f_3: t_14, f_4: t_15, f_5: t_16, f_6: t_17, f_7: t_18, f_8: t_19, f_9: t_20, f_10: t_21, f_11: t_22 };
t_24 = Arc::new(Vec::<Tstrata_types_SegmentMembershipEvent>::new());
t_25 = Arc::new(Vec::<Tstrata_types_Check>::new());
x_26 = Tstrata_kernel_segments_Decided { f_0: t_23, f_1: t_24, f_2: t_25 };
t_29 = k_std_set_empty_dfc58152();
t_30 = Tstd_Tuple2_fada4cb3 { f_0: x_26, f_1: t_29 };
t_31 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_30)) };
t_32 = t_31;
t_34 = 0u64;
t_35 = (cp_28.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.segments.decide_targets");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = cp_28[__nm_ix(t_34)].clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Result_44c501b1::C0(__f0) => {
v_37 = __f0.clone();
t_38 = t_33.f_0.clone();
t_39 = t_33.f_1.clone();
x_40 = Tstd_Tuple2_8b48a8ec { f_0: t_38, f_1: t_39 };
t_41 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_42 = k_std_Tuple2_cmp_4dab94eb(t_41);
t_43 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_44 = (&*(t_42))(t_43);
t_45 = v_37.f_1.clone();
t_46 = k_std_set_has_51e6e3b1_u(t_44, t_45, x_40.clone());
if (t_46) != 0 {
t_47 = v_37.f_0.clone();
t_48 = v_37.f_1.clone();
t_49 = Tstd_Tuple2_fada4cb3 { f_0: t_47, f_1: t_48 };
r_561 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_49)) };
} else {
t_50 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_51 = k_std_Tuple2_cmp_4dab94eb(t_50);
t_52 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_53 = (&*(t_51))(t_52);
t_54 = v_37.f_1.clone();
x_55 = k_std_set_insert_0b86739c_u(t_53, t_54, x_40.clone());
t_57 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_58 = t_57;
t_60 = 0u64;
t_61 = (cp_56.len() as u64);
'l_L_62: loop {
__nm_tick("strata.kernel.segments.decide_targets");
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
t_59 = cp_56[__nm_ix(t_60)].clone();
{ let __nm_s = t_58.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_63 = t_59.f_0.clone();
t_64 = t_33.f_0.clone();
t_65 = k_strata_types_SegmentId_eq_70eafeff_u(t_63, t_64);
if (t_65) != 0 {
r_66 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_59)) };
} else {
r_66 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_68 = r_66;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_67 = __f0.clone();
r_68 = t_58;
}
_ => {
__nm_trap();
}
}
}
t_58 = r_68;
t_60 = (t_60).wrapping_add(1u64);
}
x_69 = t_58;
{ let __nm_s = x_69;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_70 = v_37.f_0.clone();
t_71 = Tstd_Tuple2_fada4cb3 { f_0: t_70, f_1: x_55 };
r_560 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_71)) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_72 = __f0.clone();
t_73 = v_37.f_0.clone();
t_74 = t_73.f_0.clone();
t_75 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_76 = t_74.f_0.clone();
t_77 = v_72.f_0.clone();
t_78 = k_std_map_has_44c3bb35_u(t_75, t_76, t_77);
if (t_78) != 0 {
r_84 = t_74.f_0.clone();
} else {
t_79 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_80 = t_74.f_0.clone();
t_81 = v_72.f_0.clone();
t_82 = v_72.f_4.clone();
t_83 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_82)) };
r_84 = k_std_map_insert_7ddb8aa8_u(t_79, t_80, t_81, t_83);
}
t_85 = t_74.f_1.clone();
t_86 = t_74.f_2.clone();
t_87 = t_74.f_3.clone();
t_88 = t_74.f_4.clone();
t_89 = t_74.f_5.clone();
t_90 = t_74.f_6.clone();
t_91 = t_74.f_7.clone();
t_92 = t_74.f_8.clone();
t_93 = t_74.f_9.clone();
t_94 = t_74.f_10.clone();
t_95 = t_74.f_11.clone();
t_96 = Tstrata_kernel_segments_SegmentWrite { f_0: r_84, f_1: t_85, f_2: t_86, f_3: t_87, f_4: t_88, f_5: t_89, f_6: t_90, f_7: t_91, f_8: t_92, f_9: t_93, f_10: t_94, f_11: t_95 };
t_97 = t_73.f_1.clone();
t_98 = t_73.f_2.clone();
x_99 = Tstrata_kernel_segments_Decided { f_0: t_96, f_1: t_97, f_2: t_98 };
t_100 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_101 = k_std_Tuple2_cmp_4dab94eb(t_100);
t_102 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_103 = (&*(t_101))(t_102);
t_104 = cp_27.f_0.clone();
t_105 = k_std_set_has_51e6e3b1_u(t_103, t_104, x_40.clone());
if (t_105) != 0 {
t_106 = x_99.f_0.clone();
t_107 = t_106.f_0.clone();
t_108 = t_106.f_1.clone();
t_109 = v_72.f_0.clone();
t_110 = t_33.f_1.clone();
t_111 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_112 = k_std_Tuple2_cmp_4dab94eb(t_111);
t_113 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_114 = (&*(t_112))(t_113);
t_115 = cp_27.f_1.clone();
t_116 = k_std_map_get_3c6714a7_u(t_114, t_115, x_40.clone());
t_117 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_118 = k_std_Tuple2_cmp_4dab94eb(t_117);
t_119 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_120 = (&*(t_118))(t_119);
t_121 = cp_27.f_2.clone();
t_122 = k_std_map_get_ddb72bdb_u(t_120, t_121, x_40.clone());
t_123 = Tstrata_kernel_segments_Seen { f_0: t_109, f_1: t_110, f_2: t_116, f_3: t_122 };
t_124 = { let mut __t = t_108; let __v = t_123; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_125 = t_106.f_2.clone();
t_126 = t_106.f_3.clone();
t_127 = t_106.f_4.clone();
t_128 = t_106.f_5.clone();
t_129 = t_106.f_6.clone();
t_130 = t_106.f_7.clone();
t_131 = t_106.f_8.clone();
t_132 = t_106.f_9.clone();
t_133 = t_106.f_10.clone();
t_134 = t_106.f_11.clone();
t_135 = Tstrata_kernel_segments_SegmentWrite { f_0: t_107, f_1: t_124, f_2: t_125, f_3: t_126, f_4: t_127, f_5: t_128, f_6: t_129, f_7: t_130, f_8: t_131, f_9: t_132, f_10: t_133, f_11: t_134 };
t_136 = x_99.f_1.clone();
t_137 = x_99.f_2.clone();
x_138 = Tstrata_kernel_segments_Decided { f_0: t_135, f_1: t_136, f_2: t_137 };
t_139 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_140 = cp_27.f_3.clone();
t_141 = t_33.f_1.clone();
t_142 = k_std_set_has_f7dc0dff_u(t_139, t_140, t_141);
if (t_142) != 0 {
t_143 = Tstd_Tuple2_fada4cb3 { f_0: x_138, f_1: x_55 };
r_547 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_143)) };
} else {
x_144 = k_strata_kernel_segments_locate_b6f1ef24_u(v_72.clone(), x_10.clone(), t_33.clone());
{ let __nm_s = x_144;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_145 = __f0.clone();
{ let __nm_s = v_145;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_146 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
t_147 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
x_148 = Tstrata_kernel_segments_Evaluation { f_0: 0u8, f_1: t_146, f_2: t_147 };
x_149 = x_148.f_0.clone();
x_150 = x_148.f_1.clone();
t_151 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_152 = k_std_Tuple2_cmp_4dab94eb(t_151);
t_153 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_154 = (&*(t_152))(t_153);
t_155 = cp_27.f_1.clone();
t_156 = k_std_map_get_3c6714a7_u(t_154, t_155, x_40.clone());
{ let __nm_s = t_156;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
if (x_149) != 0 {
t_157 = x_138.f_0.clone();
t_158 = t_157.f_0.clone();
t_159 = t_157.f_1.clone();
t_160 = t_157.f_2.clone();
t_161 = t_157.f_3.clone();
t_162 = t_157.f_4.clone();
t_163 = t_157.f_5.clone();
t_164 = v_72.f_0.clone();
t_165 = t_33.f_1.clone();
t_166 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
t_167 = v_72.f_0.clone();
t_168 = t_33.f_1.clone();
t_169 = v_72.f_4.clone();
t_170 = a0.f_3.clone();
t_171 = Tstrata_kernel_segments_Membership { f_0: t_167, f_1: t_168, f_2: t_169, f_3: t_170 };
t_172 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_171)) };
t_173 = Tstrata_kernel_segments_MembershipChange { f_0: t_164, f_1: t_165, f_2: t_166, f_3: t_172 };
t_174 = { let mut __t = t_163; let __v = t_173; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_175 = t_157.f_6.clone();
t_176 = t_157.f_7.clone();
t_177 = t_157.f_8.clone();
t_178 = t_157.f_9.clone();
t_179 = t_157.f_10.clone();
t_180 = t_157.f_11.clone();
t_181 = Tstrata_kernel_segments_SegmentWrite { f_0: t_158, f_1: t_159, f_2: t_160, f_3: t_161, f_4: t_162, f_5: t_174, f_6: t_175, f_7: t_176, f_8: t_177, f_9: t_178, f_10: t_179, f_11: t_180 };
t_182 = x_138.f_1.clone();
t_183 = v_72.f_0.clone();
t_184 = t_33.f_1.clone();
t_185 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C0) };
t_186 = a0.f_0.clone();
t_187 = v_72.f_4.clone();
t_188 = a0.f_2.clone();
t_189 = a0.f_1.clone();
t_190 = (t_189).wrapping_add(1u64);
t_191 = Tstrata_types_SegmentMembershipEvent { f_0: t_183, f_1: t_184, f_2: t_185, f_3: t_186, f_4: t_187, f_5: t_188, f_6: t_190 };
t_192 = { let mut __t = t_182; let __v = t_191; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_193 = x_138.f_2.clone();
r_194 = Tstrata_kernel_segments_Decided { f_0: t_181, f_1: t_192, f_2: t_193 };
} else {
r_194 = x_138;
}
r_261 = r_194;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_195 = __f0.clone();
if (x_149) != 0 {
t_196 = v_195.f_2.clone();
t_197 = v_72.f_4.clone();
t_198 = (((t_196) == (t_197)) as u8);
t_199 = ((t_198) ^ (1u8));
if (t_199) != 0 {
t_200 = x_138.f_0.clone();
t_201 = t_200.f_0.clone();
t_202 = t_200.f_1.clone();
t_203 = t_200.f_2.clone();
t_204 = t_200.f_3.clone();
t_205 = t_200.f_4.clone();
t_206 = t_200.f_5.clone();
t_207 = v_72.f_0.clone();
t_208 = t_33.f_1.clone();
t_209 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_195.clone())) };
t_210 = v_195.f_0.clone();
t_211 = v_195.f_1.clone();
t_212 = v_72.f_4.clone();
t_213 = v_195.f_3.clone();
t_214 = Tstrata_kernel_segments_Membership { f_0: t_210, f_1: t_211, f_2: t_212, f_3: t_213 };
t_215 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_214)) };
t_216 = Tstrata_kernel_segments_MembershipChange { f_0: t_207, f_1: t_208, f_2: t_209, f_3: t_215 };
t_217 = { let mut __t = t_206; let __v = t_216; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_218 = t_200.f_6.clone();
t_219 = t_200.f_7.clone();
t_220 = t_200.f_8.clone();
t_221 = t_200.f_9.clone();
t_222 = t_200.f_10.clone();
t_223 = t_200.f_11.clone();
t_224 = Tstrata_kernel_segments_SegmentWrite { f_0: t_201, f_1: t_202, f_2: t_203, f_3: t_204, f_4: t_205, f_5: t_217, f_6: t_218, f_7: t_219, f_8: t_220, f_9: t_221, f_10: t_222, f_11: t_223 };
t_225 = x_138.f_1.clone();
t_226 = x_138.f_2.clone();
r_227 = Tstrata_kernel_segments_Decided { f_0: t_224, f_1: t_225, f_2: t_226 };
} else {
r_227 = x_138;
}
r_260 = r_227;
} else {
t_228 = x_138.f_0.clone();
t_229 = t_228.f_0.clone();
t_230 = t_228.f_1.clone();
t_231 = t_228.f_2.clone();
t_232 = t_228.f_3.clone();
t_233 = t_228.f_4.clone();
t_234 = t_228.f_5.clone();
t_235 = v_72.f_0.clone();
t_236 = t_33.f_1.clone();
t_237 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_195)) };
t_238 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
t_239 = Tstrata_kernel_segments_MembershipChange { f_0: t_235, f_1: t_236, f_2: t_237, f_3: t_238 };
t_240 = { let mut __t = t_234; let __v = t_239; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_241 = t_228.f_6.clone();
t_242 = t_228.f_7.clone();
t_243 = t_228.f_8.clone();
t_244 = t_228.f_9.clone();
t_245 = t_228.f_10.clone();
t_246 = t_228.f_11.clone();
t_247 = Tstrata_kernel_segments_SegmentWrite { f_0: t_229, f_1: t_230, f_2: t_231, f_3: t_232, f_4: t_233, f_5: t_240, f_6: t_241, f_7: t_242, f_8: t_243, f_9: t_244, f_10: t_245, f_11: t_246 };
t_248 = x_138.f_1.clone();
t_249 = v_72.f_0.clone();
t_250 = t_33.f_1.clone();
t_251 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C1) };
t_252 = a0.f_0.clone();
t_253 = v_72.f_4.clone();
t_254 = a0.f_2.clone();
t_255 = a0.f_1.clone();
t_256 = (t_255).wrapping_add(1u64);
t_257 = Tstrata_types_SegmentMembershipEvent { f_0: t_249, f_1: t_250, f_2: t_251, f_3: t_252, f_4: t_253, f_5: t_254, f_6: t_256 };
t_258 = { let mut __t = t_248; let __v = t_257; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_259 = x_138.f_2.clone();
r_260 = Tstrata_kernel_segments_Decided { f_0: t_247, f_1: t_258, f_2: t_259 };
}
r_261 = r_260;
}
_ => {
__nm_trap();
}
}
}
x_262 = r_261;
t_263 = v_72.f_5.clone();
t_264 = v_72.f_6.clone();
t_265 = ((t_263) & (t_264));
if (t_265) != 0 {
r_266 = x_150;
} else {
r_266 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
{ let __nm_s = r_266;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
t_267 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_268 = k_std_Tuple2_cmp_4dab94eb(t_267);
t_269 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_270 = (&*(t_268))(t_269);
t_271 = cp_27.f_2.clone();
t_272 = k_std_map_get_ddb72bdb_u(t_270, t_271, x_40);
{ let __nm_s = t_272;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_294 = x_262;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_273 = __f0.clone();
t_274 = x_262.f_0.clone();
t_275 = t_274.f_0.clone();
t_276 = t_274.f_1.clone();
t_277 = t_274.f_2.clone();
t_278 = t_274.f_3.clone();
t_279 = t_274.f_4.clone();
t_280 = t_274.f_5.clone();
t_281 = t_274.f_6.clone();
t_282 = v_72.f_0.clone();
t_283 = t_33.f_1.clone();
t_284 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(t_282, t_283)) };
t_285 = { let mut __t = t_281; let __v = t_284; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_286 = t_274.f_7.clone();
t_287 = t_274.f_8.clone();
t_288 = t_274.f_9.clone();
t_289 = t_274.f_10.clone();
t_290 = t_274.f_11.clone();
t_291 = Tstrata_kernel_segments_SegmentWrite { f_0: t_275, f_1: t_276, f_2: t_277, f_3: t_278, f_4: t_279, f_5: t_280, f_6: t_285, f_7: t_286, f_8: t_287, f_9: t_288, f_10: t_289, f_11: t_290 };
t_292 = x_262.f_1.clone();
t_293 = x_262.f_2.clone();
r_294 = Tstrata_kernel_segments_Decided { f_0: t_291, f_1: t_292, f_2: t_293 };
}
_ => {
__nm_trap();
}
}
}
r_328 = r_294;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_295 = __f0.clone();
t_296 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_297 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_298 = k_std_Tuple2_cmp_4dab94eb(t_297);
t_299 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_300 = (&*(t_298))(t_299);
t_301 = cp_27.f_2.clone();
t_302 = k_std_map_get_ddb72bdb_u(t_300, t_301, x_40);
t_303 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(v_295.clone())) };
t_304 = k_std_Option_eq_39d8a494_u(t_296, t_302, t_303);
t_305 = ((t_304) ^ (1u8));
if (t_305) != 0 {
t_306 = x_262.f_0.clone();
t_307 = t_306.f_0.clone();
t_308 = t_306.f_1.clone();
t_309 = t_306.f_2.clone();
t_310 = t_306.f_3.clone();
t_311 = t_306.f_4.clone();
t_312 = t_306.f_5.clone();
t_313 = t_306.f_6.clone();
t_314 = v_72.f_0.clone();
t_315 = t_33.f_1.clone();
t_316 = Tstrata_kernel_segments_Wake { f_0: t_314, f_1: t_315, f_2: v_295 };
t_317 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C0(t_316)) };
t_318 = { let mut __t = t_313; let __v = t_317; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_319 = t_306.f_7.clone();
t_320 = t_306.f_8.clone();
t_321 = t_306.f_9.clone();
t_322 = t_306.f_10.clone();
t_323 = t_306.f_11.clone();
t_324 = Tstrata_kernel_segments_SegmentWrite { f_0: t_307, f_1: t_308, f_2: t_309, f_3: t_310, f_4: t_311, f_5: t_312, f_6: t_318, f_7: t_319, f_8: t_320, f_9: t_321, f_10: t_322, f_11: t_323 };
t_325 = x_262.f_1.clone();
t_326 = x_262.f_2.clone();
r_327 = Tstrata_kernel_segments_Decided { f_0: t_324, f_1: t_325, f_2: t_326 };
} else {
r_327 = x_262;
}
r_328 = r_327;
}
_ => {
__nm_trap();
}
}
}
x_329 = r_328;
t_330 = Tstd_Tuple2_fada4cb3 { f_0: x_329, f_1: x_55 };
r_544 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_330)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_331 = __f0.clone();
t_332 = t_33.f_1.clone();
t_333 = a0.f_3.clone();
x_334 = k_strata_kernel_segments_evaluate_4531040b_u(v_72.clone(), cp_4.clone(), v_331, t_332, t_333);
{ let __nm_s = x_334;
match &*__nm_s.v {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_335 = __f0.clone();
x_336 = v_335.f_0.clone();
x_337 = v_335.f_1.clone();
t_338 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_339 = k_std_Tuple2_cmp_4dab94eb(t_338);
t_340 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_341 = (&*(t_339))(t_340);
t_342 = cp_27.f_1.clone();
t_343 = k_std_map_get_3c6714a7_u(t_341, t_342, x_40.clone());
{ let __nm_s = t_343;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
if (x_336) != 0 {
t_344 = x_138.f_0.clone();
t_345 = t_344.f_0.clone();
t_346 = t_344.f_1.clone();
t_347 = t_344.f_2.clone();
t_348 = t_344.f_3.clone();
t_349 = t_344.f_4.clone();
t_350 = t_344.f_5.clone();
t_351 = v_72.f_0.clone();
t_352 = t_33.f_1.clone();
t_353 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
t_354 = v_72.f_0.clone();
t_355 = t_33.f_1.clone();
t_356 = v_72.f_4.clone();
t_357 = a0.f_3.clone();
t_358 = Tstrata_kernel_segments_Membership { f_0: t_354, f_1: t_355, f_2: t_356, f_3: t_357 };
t_359 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_358)) };
t_360 = Tstrata_kernel_segments_MembershipChange { f_0: t_351, f_1: t_352, f_2: t_353, f_3: t_359 };
t_361 = { let mut __t = t_350; let __v = t_360; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_362 = t_344.f_6.clone();
t_363 = t_344.f_7.clone();
t_364 = t_344.f_8.clone();
t_365 = t_344.f_9.clone();
t_366 = t_344.f_10.clone();
t_367 = t_344.f_11.clone();
t_368 = Tstrata_kernel_segments_SegmentWrite { f_0: t_345, f_1: t_346, f_2: t_347, f_3: t_348, f_4: t_349, f_5: t_361, f_6: t_362, f_7: t_363, f_8: t_364, f_9: t_365, f_10: t_366, f_11: t_367 };
t_369 = x_138.f_1.clone();
t_370 = v_72.f_0.clone();
t_371 = t_33.f_1.clone();
t_372 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C0) };
t_373 = a0.f_0.clone();
t_374 = v_72.f_4.clone();
t_375 = a0.f_2.clone();
t_376 = a0.f_1.clone();
t_377 = (t_376).wrapping_add(1u64);
t_378 = Tstrata_types_SegmentMembershipEvent { f_0: t_370, f_1: t_371, f_2: t_372, f_3: t_373, f_4: t_374, f_5: t_375, f_6: t_377 };
t_379 = { let mut __t = t_369; let __v = t_378; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_380 = x_138.f_2.clone();
r_381 = Tstrata_kernel_segments_Decided { f_0: t_368, f_1: t_379, f_2: t_380 };
} else {
r_381 = x_138;
}
r_448 = r_381;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_382 = __f0.clone();
if (x_336) != 0 {
t_383 = v_382.f_2.clone();
t_384 = v_72.f_4.clone();
t_385 = (((t_383) == (t_384)) as u8);
t_386 = ((t_385) ^ (1u8));
if (t_386) != 0 {
t_387 = x_138.f_0.clone();
t_388 = t_387.f_0.clone();
t_389 = t_387.f_1.clone();
t_390 = t_387.f_2.clone();
t_391 = t_387.f_3.clone();
t_392 = t_387.f_4.clone();
t_393 = t_387.f_5.clone();
t_394 = v_72.f_0.clone();
t_395 = t_33.f_1.clone();
t_396 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_382.clone())) };
t_397 = v_382.f_0.clone();
t_398 = v_382.f_1.clone();
t_399 = v_72.f_4.clone();
t_400 = v_382.f_3.clone();
t_401 = Tstrata_kernel_segments_Membership { f_0: t_397, f_1: t_398, f_2: t_399, f_3: t_400 };
t_402 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_401)) };
t_403 = Tstrata_kernel_segments_MembershipChange { f_0: t_394, f_1: t_395, f_2: t_396, f_3: t_402 };
t_404 = { let mut __t = t_393; let __v = t_403; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_405 = t_387.f_6.clone();
t_406 = t_387.f_7.clone();
t_407 = t_387.f_8.clone();
t_408 = t_387.f_9.clone();
t_409 = t_387.f_10.clone();
t_410 = t_387.f_11.clone();
t_411 = Tstrata_kernel_segments_SegmentWrite { f_0: t_388, f_1: t_389, f_2: t_390, f_3: t_391, f_4: t_392, f_5: t_404, f_6: t_405, f_7: t_406, f_8: t_407, f_9: t_408, f_10: t_409, f_11: t_410 };
t_412 = x_138.f_1.clone();
t_413 = x_138.f_2.clone();
r_414 = Tstrata_kernel_segments_Decided { f_0: t_411, f_1: t_412, f_2: t_413 };
} else {
r_414 = x_138;
}
r_447 = r_414;
} else {
t_415 = x_138.f_0.clone();
t_416 = t_415.f_0.clone();
t_417 = t_415.f_1.clone();
t_418 = t_415.f_2.clone();
t_419 = t_415.f_3.clone();
t_420 = t_415.f_4.clone();
t_421 = t_415.f_5.clone();
t_422 = v_72.f_0.clone();
t_423 = t_33.f_1.clone();
t_424 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_382)) };
t_425 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
t_426 = Tstrata_kernel_segments_MembershipChange { f_0: t_422, f_1: t_423, f_2: t_424, f_3: t_425 };
t_427 = { let mut __t = t_421; let __v = t_426; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_428 = t_415.f_6.clone();
t_429 = t_415.f_7.clone();
t_430 = t_415.f_8.clone();
t_431 = t_415.f_9.clone();
t_432 = t_415.f_10.clone();
t_433 = t_415.f_11.clone();
t_434 = Tstrata_kernel_segments_SegmentWrite { f_0: t_416, f_1: t_417, f_2: t_418, f_3: t_419, f_4: t_420, f_5: t_427, f_6: t_428, f_7: t_429, f_8: t_430, f_9: t_431, f_10: t_432, f_11: t_433 };
t_435 = x_138.f_1.clone();
t_436 = v_72.f_0.clone();
t_437 = t_33.f_1.clone();
t_438 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C1) };
t_439 = a0.f_0.clone();
t_440 = v_72.f_4.clone();
t_441 = a0.f_2.clone();
t_442 = a0.f_1.clone();
t_443 = (t_442).wrapping_add(1u64);
t_444 = Tstrata_types_SegmentMembershipEvent { f_0: t_436, f_1: t_437, f_2: t_438, f_3: t_439, f_4: t_440, f_5: t_441, f_6: t_443 };
t_445 = { let mut __t = t_435; let __v = t_444; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_446 = x_138.f_2.clone();
r_447 = Tstrata_kernel_segments_Decided { f_0: t_434, f_1: t_445, f_2: t_446 };
}
r_448 = r_447;
}
_ => {
__nm_trap();
}
}
}
x_449 = r_448;
t_450 = v_72.f_5.clone();
t_451 = v_72.f_6.clone();
t_452 = ((t_450) & (t_451));
if (t_452) != 0 {
r_453 = x_337;
} else {
r_453 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
{ let __nm_s = r_453;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
t_454 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_455 = k_std_Tuple2_cmp_4dab94eb(t_454);
t_456 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_457 = (&*(t_455))(t_456);
t_458 = cp_27.f_2.clone();
t_459 = k_std_map_get_ddb72bdb_u(t_457, t_458, x_40);
{ let __nm_s = t_459;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_481 = x_449;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_460 = __f0.clone();
t_461 = x_449.f_0.clone();
t_462 = t_461.f_0.clone();
t_463 = t_461.f_1.clone();
t_464 = t_461.f_2.clone();
t_465 = t_461.f_3.clone();
t_466 = t_461.f_4.clone();
t_467 = t_461.f_5.clone();
t_468 = t_461.f_6.clone();
t_469 = v_72.f_0.clone();
t_470 = t_33.f_1.clone();
t_471 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(t_469, t_470)) };
t_472 = { let mut __t = t_468; let __v = t_471; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_473 = t_461.f_7.clone();
t_474 = t_461.f_8.clone();
t_475 = t_461.f_9.clone();
t_476 = t_461.f_10.clone();
t_477 = t_461.f_11.clone();
t_478 = Tstrata_kernel_segments_SegmentWrite { f_0: t_462, f_1: t_463, f_2: t_464, f_3: t_465, f_4: t_466, f_5: t_467, f_6: t_472, f_7: t_473, f_8: t_474, f_9: t_475, f_10: t_476, f_11: t_477 };
t_479 = x_449.f_1.clone();
t_480 = x_449.f_2.clone();
r_481 = Tstrata_kernel_segments_Decided { f_0: t_478, f_1: t_479, f_2: t_480 };
}
_ => {
__nm_trap();
}
}
}
r_515 = r_481;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_482 = __f0.clone();
t_483 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_484 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_485 = k_std_Tuple2_cmp_4dab94eb(t_484);
t_486 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_487 = (&*(t_485))(t_486);
t_488 = cp_27.f_2.clone();
t_489 = k_std_map_get_ddb72bdb_u(t_487, t_488, x_40);
t_490 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(v_482.clone())) };
t_491 = k_std_Option_eq_39d8a494_u(t_483, t_489, t_490);
t_492 = ((t_491) ^ (1u8));
if (t_492) != 0 {
t_493 = x_449.f_0.clone();
t_494 = t_493.f_0.clone();
t_495 = t_493.f_1.clone();
t_496 = t_493.f_2.clone();
t_497 = t_493.f_3.clone();
t_498 = t_493.f_4.clone();
t_499 = t_493.f_5.clone();
t_500 = t_493.f_6.clone();
t_501 = v_72.f_0.clone();
t_502 = t_33.f_1.clone();
t_503 = Tstrata_kernel_segments_Wake { f_0: t_501, f_1: t_502, f_2: v_482 };
t_504 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C0(t_503)) };
t_505 = { let mut __t = t_500; let __v = t_504; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_506 = t_493.f_7.clone();
t_507 = t_493.f_8.clone();
t_508 = t_493.f_9.clone();
t_509 = t_493.f_10.clone();
t_510 = t_493.f_11.clone();
t_511 = Tstrata_kernel_segments_SegmentWrite { f_0: t_494, f_1: t_495, f_2: t_496, f_3: t_497, f_4: t_498, f_5: t_499, f_6: t_505, f_7: t_506, f_8: t_507, f_9: t_508, f_10: t_509, f_11: t_510 };
t_512 = x_449.f_1.clone();
t_513 = x_449.f_2.clone();
r_514 = Tstrata_kernel_segments_Decided { f_0: t_511, f_1: t_512, f_2: t_513 };
} else {
r_514 = x_449;
}
r_515 = r_514;
}
_ => {
__nm_trap();
}
}
}
x_516 = r_515;
t_517 = Tstd_Tuple2_fada4cb3 { f_0: x_516, f_1: x_55 };
r_543 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_517)) };
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_518 = __f0.clone();
t_519 = v_518.f_0.clone();
t_520 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_521 = k_strata_types_ErrorKind_eq_2f326402_u(t_519, t_520);
if (t_521) != 0 {
t_522 = x_138.f_0.clone();
t_523 = t_522.f_0.clone();
t_524 = t_522.f_1.clone();
t_525 = t_522.f_2.clone();
t_526 = t_522.f_3.clone();
t_527 = t_522.f_4.clone();
t_528 = t_522.f_5.clone();
t_529 = t_522.f_6.clone();
t_530 = t_522.f_7.clone();
t_531 = t_522.f_8.clone();
t_532 = t_522.f_9.clone();
t_533 = t_522.f_10.clone();
t_534 = t_522.f_11.clone();
t_535 = Tstrata_kernel_segments_SegmentWrite { f_0: t_523, f_1: t_524, f_2: t_525, f_3: t_526, f_4: t_527, f_5: t_528, f_6: t_529, f_7: t_530, f_8: t_531, f_9: t_532, f_10: t_533, f_11: t_534 };
t_536 = x_138.f_1.clone();
t_537 = x_138.f_2.clone();
t_538 = v_518.f_2.clone();
t_539 = k_std_array_concat_a022c4f7_u(t_537, t_538);
t_540 = Tstrata_kernel_segments_Decided { f_0: t_535, f_1: t_536, f_2: t_539 };
t_541 = Tstd_Tuple2_fada4cb3 { f_0: t_540, f_1: x_55 };
r_542 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_541)) };
} else {
r_542 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_518)) };
}
r_543 = r_542;
}
_ => {
__nm_trap();
}
}
}
r_544 = r_543;
}
_ => {
__nm_trap();
}
}
}
r_546 = r_544;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_545 = __f0.clone();
r_546 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_545)) };
}
_ => {
__nm_trap();
}
}
}
r_547 = r_546;
}
r_559 = r_547;
} else {
t_548 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_549 = t_33.f_1.clone();
t_550 = t_549.f_0.clone();
t_551 = __nm_cat(&*(Arc::<str>::from("the membership of ")), &*(t_550));
t_552 = __nm_cat(&*(t_551), &*(Arc::<str>::from(" in segment ")));
t_553 = v_72.f_0.clone();
t_554 = t_553.f_0.clone();
t_555 = t_554.f_0.clone();
t_556 = __nm_cat(&*(t_552), &*(t_555));
t_557 = __nm_cat(&*(t_556), &*(Arc::<str>::from(" was not loaded")));
t_558 = k_strata_kernel_intent_DomainError_new_996df661_u(t_548, t_557);
r_559 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(t_558)) };
}
r_560 = r_559;
}
_ => {
__nm_trap();
}
}
}
r_561 = r_560;
}
r_563 = r_561;
}
__nm_Tstrata_types_Result_44c501b1::C1(__f0) => {
v_562 = __f0.clone();
r_563 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_562)) };
}
_ => {
__nm_trap();
}
}
}
t_32 = r_563;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Result_44c501b1::C0(__f0) => {
v_564 = __f0.clone();
t_565 = v_564.f_0.clone();
r_567 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C0(t_565)) };
}
__nm_Tstrata_types_Result_44c501b1::C1(__f0) => {
v_566 = __f0.clone();
r_567 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(v_566)) };
}
_ => {
__nm_trap();
}
}
}
r_568 = r_567;
}
_ => {
__nm_trap();
}
}
}
return r_568;
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>> { k_strata_kernel_segments_decide_write_7e44a47d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_0(mut cp_41: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>> {
return { let __c0 = cp_41; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>> { k_strata_kernel_segments_decide_write_7e44a47d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_1(mut cp_39: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_40: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>> {
return { let __c0 = cp_39; let __c1 = cp_40; let __c2 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Rows| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>> { k_strata_kernel_segments_decide_write_7e44a47d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_2(mut cp_36: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_37: Tstrata_types_State, mut cp_38: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a0: Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>> {
return { let __c0 = cp_36; let __c1 = cp_37; let __c2 = cp_38; let __c3 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73> { k_strata_kernel_segments_decide_write_7e44a47d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_3(mut cp_32: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_33: Tstrata_types_State, mut cp_34: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_35: Tstrata_kernel_segments_Rows, mut a0: Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73> {
return { let __c0 = cp_32; let __c1 = cp_33; let __c2 = cp_34; let __c3 = cp_35; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3861bb73 { k_strata_kernel_segments_decide_write_7e44a47d_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_4(mut cp_5: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_6: Tstrata_types_State, mut cp_7: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_8: Tstrata_kernel_segments_Rows, mut cp_9: Tstrata_kernel_segments_Occasion, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3861bb73 {
let mut t_10: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
let mut v_11: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_12: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_13: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_25: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_26: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_29: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_30: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_31: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
t_10 = k_strata_kernel_segments_decide_targets_b0650388_u(cp_5, cp_6, cp_7, cp_8, cp_9);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3861bb73::C0(__f0) => {
v_11 = __f0.clone();
t_12 = v_11.f_0.clone();
t_13 = t_12.f_0.clone();
t_14 = t_12.f_1.clone();
t_15 = v_11.f_1.clone();
t_16 = k_strata_kernel_segments_stamp_cc652fbc_u(t_15, a0);
t_17 = t_12.f_3.clone();
t_18 = t_12.f_4.clone();
t_19 = t_12.f_5.clone();
t_20 = t_12.f_6.clone();
t_21 = t_12.f_7.clone();
t_22 = t_12.f_8.clone();
t_23 = t_12.f_9.clone();
t_24 = t_12.f_10.clone();
t_25 = t_12.f_11.clone();
t_26 = Tstrata_kernel_segments_SegmentWrite { f_0: t_13, f_1: t_14, f_2: t_16, f_3: t_17, f_4: t_18, f_5: t_19, f_6: t_20, f_7: t_21, f_8: t_22, f_9: t_23, f_10: t_24, f_11: t_25 };
t_27 = v_11.f_1.clone();
t_28 = v_11.f_2.clone();
t_29 = Tstrata_kernel_segments_Decided { f_0: t_26, f_1: t_27, f_2: t_28 };
r_31 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C0(t_29)) };
}
__nm_Tstrata_types_Result_3861bb73::C1(__f0) => {
v_30 = __f0.clone();
r_31 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(v_30)) };
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

pub fn k_strata_kernel_segments_define_33ed1fd6(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>> { k_strata_kernel_segments_define_33ed1fd6_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_0(mut cp_399: Tstrata_types_TenantState, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>> {
return { let __c0 = cp_399; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Definition| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026> { k_strata_kernel_segments_define_33ed1fd6_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_1(mut cp_397: Tstrata_types_TenantState, mut cp_398: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026> {
return { let __c0 = cp_397; let __c1 = a0; let __c2 = cp_398; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_af620026 { k_strata_kernel_segments_define_33ed1fd6_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_195(mut cp_197: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_196: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_198: u8 = 0u8;
t_196 = a0.f_0.clone();
t_198 = k_strata_types_SegmentId_eq_70eafeff_u(t_196, cp_197);
return ((t_198) ^ (1u8));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Tstrata_kernel_segments_Definition, mut cp_44: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_af620026 {
let mut t_5: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_6: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_11: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut x_14: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_15: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_16: u8 = 0u8;
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut x_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_28: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_30: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_31: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_33: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_34: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_43: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut x_45: u8 = 0u8;
let mut t_46: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_49: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_52: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_53: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_54: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_55: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_56: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_57: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_58: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_59: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_63: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_64: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_65: u8 = 0u8;
let mut r_66: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_67: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_68: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut x_69: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_70: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_71: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_72: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_75: u8 = 0u8;
let mut t_76: u8 = 0u8;
let mut t_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
let mut t_81: u8 = 0u8;
let mut t_82: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_83: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_84: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_85: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_86: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_87: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_89: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut r_90: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_91: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_92: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: u8 = 0u8;
let mut t_99: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_100: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: u64 = 0u64;
let mut t_103: u64 = 0u64;
let mut t_105: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_106: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_107: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_108: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: u64 = 0u64;
let mut t_111: u64 = 0u64;
let mut v_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut r_116: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_117: Arc<str> = Arc::<str>::from("");
let mut r_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_120: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_121: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_122: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_123: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_124: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_125: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_128: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_129: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_130: Tstd_Tuple2_ae1a42f6 = Tstd_Tuple2_ae1a42f6::__nm_zero();
let mut t_131: Tstrata_types_Result_d495bdd6 = Tstrata_types_Result_d495bdd6::__nm_zero();
let mut v_132: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut t_133: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut x_134: u8 = 0u8;
let mut t_135: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_136: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_137: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_138: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_139: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_140: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_141: u32 = 0u32;
let mut t_142: u8 = 0u8;
let mut r_143: u32 = 0u32;
let mut x_144: u32 = 0u32;
let mut t_145: Big = Big::default();
let mut t_146: Big = Big::default();
let mut t_147: u8 = 0u8;
let mut t_148: u32 = 0u32;
let mut t_149: Big = Big::default();
let mut t_150: Big = Big::default();
let mut t_151: u8 = 0u8;
let mut t_152: u8 = 0u8;
let mut t_153: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_154: Big = Big::default();
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Big = Big::default();
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: u32 = 0u32;
let mut t_162: Big = Big::default();
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_167: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_168: Big = Big::default();
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: u32 = 0u32;
let mut t_173: Big = Big::default();
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_178: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_179: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_180: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_181: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut r_182: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_183: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_184: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_185: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_186: u32 = 0u32;
let mut t_187: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_188: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_189: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_190: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_191: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_192: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut r_193: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_194: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_199: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut x_200: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_201: Big = Big::default();
let mut t_202: Big = Big::default();
let mut t_203: Big = Big::default();
let mut t_204: Big = Big::default();
let mut t_205: u8 = 0u8;
let mut t_206: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_207: Big = Big::default();
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_211: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_212: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_213: Big = Big::default();
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_218: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_219: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_220: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_221: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_222: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_223: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_224: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_225: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_226: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_227: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_228: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_229: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_230: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_231: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_232: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_233: u64 = 0u64;
let mut t_234: u64 = 0u64;
let mut t_236: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_244: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut t_245: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut x_246: Big = Big::default();
let mut t_247: Big = Big::default();
let mut t_248: Big = Big::default();
let mut t_249: Big = Big::default();
let mut t_250: u8 = 0u8;
let mut t_251: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_257: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_258: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_259: Big = Big::default();
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_267: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_268: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_269: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_270: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_271: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut v_272: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_273: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_274: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_275: u8 = 0u8;
let mut t_276: u8 = 0u8;
let mut t_277: u8 = 0u8;
let mut t_282: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut t_283: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut x_284: Big = Big::default();
let mut t_285: Big = Big::default();
let mut t_286: Big = Big::default();
let mut t_287: Big = Big::default();
let mut t_288: u8 = 0u8;
let mut t_289: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_290: Arc<str> = Arc::<str>::from("");
let mut t_291: Arc<str> = Arc::<str>::from("");
let mut t_292: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_293: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_294: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_295: Big = Big::default();
let mut t_296: Arc<str> = Arc::<str>::from("");
let mut t_297: Arc<str> = Arc::<str>::from("");
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_300: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_301: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_302: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_303: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_304: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_305: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_306: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_307: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_308: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_309: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_310: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_311: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_312: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_313: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_314: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_315: u8 = 0u8;
let mut r_316: u8 = 0u8;
let mut x_317: u8 = 0u8;
let mut v_318: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_319: u64 = 0u64;
let mut r_320: u64 = 0u64;
let mut r_321: u64 = 0u64;
let mut x_322: u64 = 0u64;
let mut t_323: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_324: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_325: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_326: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_327: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_328: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_329: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_330: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_331: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_332: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_333: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_334: u8 = 0u8;
let mut t_335: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_336: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_337: u8 = 0u8;
let mut t_338: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_339: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_340: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_341: u64 = 0u64;
let mut v_342: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_343: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_344: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_345: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_346: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_347: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_348: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_349: u64 = 0u64;
let mut r_350: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_351: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_352: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_353: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_354: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_355: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_356: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_357: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_358: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_359: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_360: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_361: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_362: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_363: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_364: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_365: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_366: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_367: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_368: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_369: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut r_370: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_371: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_372: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_373: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut x_374: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_375: Tstrata_kernel_segments_Defined = Tstrata_kernel_segments_Defined::__nm_zero();
let mut v_376: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_377: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_378: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_379: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_380: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_381: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_382: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_383: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_384: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_385: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_386: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_387: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_388: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_389: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_390: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_391: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_392: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_393: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_394: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_395: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut r_396: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
t_5 = cp_3.f_0.clone();
t_6 = a0.f_0.clone();
t_7 = k_strata_types_TenantId_eq_dc38ce95_u(t_5, t_6);
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_10 = k_strata_kernel_intent_DomainError_new_996df661_u(t_9, Arc::<str>::from("the snapshot is of another tenant"));
r_396 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(t_10)) };
} else {
x_11 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_12 = a0.f_1.clone();
t_13 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
x_14 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_3.clone(), t_12, t_13, x_11);
t_15 = x_14.f_0.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_16 = __f0.clone();
t_17 = cp_4.f_1.clone();
x_18 = k_std_str_trim_f3b21b62(t_17);
t_19 = __nm_bofu(((__nm_sblen(&*(x_18.clone()))) as u128));
t_20 = Big::S(0i64);
t_21 = __nm_beq(t_19, t_20);
t_22 = k_strata_kernel_segments_MAX_NAME_CHARS_5514e03b(0u8);
t_23 = k_std_str_char_len_96e96389(x_18.clone());
t_24 = __nm_blt(t_22, t_23);
t_25 = ((t_21) | (t_24));
if (t_25) != 0 {
t_26 = x_14.f_1.clone();
t_27 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:name"), Arc::<str>::from("a name has 1 to 120 characters"));
x_28 = { let mut __t = t_26; let __v = t_27; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_29 = k_strata_kernel_segments_invalid_67836d3b_u(Arc::<str>::from("a segment name has 1 to 120 characters"), x_28.clone());
t_30 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_29)) };
r_33 = Tstd_Tuple2_62acca40 { f_0: t_30, f_1: x_28 };
} else {
t_31 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_32 = x_14.f_1.clone();
r_33 = Tstd_Tuple2_62acca40 { f_0: t_31, f_1: t_32 };
}
t_34 = r_33.f_0.clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_43 = { let __c0 = cp_4.f_0.clone(); let __c1 = x_18.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_35(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_45 = k_std_array_any_831478f2_u(t_43, cp_44.clone());
if (x_45) != 0 {
t_46 = r_33.f_1.clone();
t_47 = __nm_cat(&*(x_18.clone()), &*(Arc::<str>::from(" is taken")));
t_48 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:name"), t_47);
x_49 = { let mut __t = t_46; let __v = t_48; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_50 = __nm_cat(&*(Arc::<str>::from("another segment is named ")), &*(x_18.clone()));
t_51 = k_strata_kernel_segments_invalid_67836d3b_u(t_50, x_49.clone());
t_52 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_51)) };
r_55 = Tstd_Tuple2_62acca40 { f_0: t_52, f_1: x_49 };
} else {
t_53 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_54 = r_33.f_1.clone();
r_55 = Tstd_Tuple2_62acca40 { f_0: t_53, f_1: t_54 };
}
t_56 = r_55.f_0.clone();
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_57 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_58 = t_57;
t_60 = 0u64;
t_61 = (cp_44.len() as u64);
'l_L_62: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
t_59 = cp_44[__nm_ix(t_60)].clone();
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_63 = t_59.f_0.clone();
t_64 = cp_4.f_0.clone();
t_65 = k_strata_types_SegmentId_eq_70eafeff_u(t_63, t_64);
if (t_65) != 0 {
r_66 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_59)) };
} else {
r_66 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_68 = r_66;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_67 = __f0.clone();
r_68 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
t_58 = r_68;
t_60 = (t_60).wrapping_add(1u64);
}
x_69 = t_58;
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_70 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_71 = r_55.f_1.clone();
r_90 = Tstd_Tuple2_62acca40 { f_0: t_70, f_1: t_71 };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_72 = __f0.clone();
t_73 = v_72.f_2.clone();
t_74 = cp_4.f_2.clone();
t_75 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_73, t_74);
t_76 = ((t_75) ^ (1u8));
t_77 = v_72.f_9.clone();
t_78 = cp_4.f_5.clone();
t_79 = k_strata_types_FieldId_eq_929a38f5_u(t_77, t_78);
t_80 = ((t_79) ^ (1u8));
t_81 = ((t_76) | (t_80));
if (t_81) != 0 {
t_82 = r_55.f_1.clone();
t_83 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:subject"), Arc::<str>::from("the subject type and principal field of a segment do not change"));
x_84 = { let mut __t = t_82; let __v = t_83; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_85 = k_strata_kernel_segments_invalid_67836d3b_u(Arc::<str>::from("the subject type and principal field of a segment do not change; remove it and define another"), x_84.clone());
t_86 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_85)) };
r_89 = Tstd_Tuple2_62acca40 { f_0: t_86, f_1: x_84 };
} else {
t_87 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_88 = r_55.f_1.clone();
r_89 = Tstd_Tuple2_62acca40 { f_0: t_87, f_1: t_88 };
}
r_90 = r_89;
}
_ => {
__nm_trap();
}
}
}
t_91 = r_90.f_0.clone();
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_92 = cp_3.f_5.clone();
t_93 = cp_4.f_2.clone();
t_94 = cp_4.f_5.clone();
x_95 = k_strata_kernel_segments_principal_field_p_ce588556_u(t_92, t_93, t_94);
t_96 = Big::S(0i64);
t_97 = __nm_bofu((((x_95.len() as u64)) as u128));
t_98 = __nm_blt(t_96, t_97);
if (t_98) != 0 {
t_99 = r_90.f_1.clone();
t_100 = t_99;
t_102 = 0u64;
t_103 = (x_95.len() as u64);
'l_L_104: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_102) >= (t_103)) as u8)) != 0 {
break 'l_L_104;
} else {
}
t_101 = x_95[__nm_ix(t_102)].clone();
t_105 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:principal-field"), t_101);
{ let __v = t_105; __nm_push("strata.kernel.segments.define", &mut t_100, __v); }
t_102 = (t_102).wrapping_add(1u64);
}
x_106 = t_100;
t_107 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_108 = t_107;
t_110 = 0u64;
t_111 = (x_95.len() as u64);
'l_L_112: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_110) >= (t_111)) as u8)) != 0 {
break 'l_L_112;
} else {
}
t_109 = x_95[__nm_ix(t_110)].clone();
{ let __nm_s = t_108;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_116 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_109)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_113 = __f0.clone();
t_114 = __nm_cat(&*(v_113), &*(Arc::<str>::from("; ")));
t_115 = __nm_cat(&*(t_114), &*(t_109));
r_116 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_115)) };
}
_ => {
__nm_trap();
}
}
}
t_108 = r_116;
t_110 = (t_110).wrapping_add(1u64);
}
{ let __nm_s = t_108;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_118 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_117 = __f0.clone();
r_118 = v_117;
}
_ => {
__nm_trap();
}
}
}
t_119 = k_strata_kernel_segments_invalid_67836d3b_u(r_118, x_106.clone());
t_120 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_119)) };
r_123 = Tstd_Tuple2_62acca40 { f_0: t_120, f_1: x_106 };
} else {
t_121 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_122 = r_90.f_1.clone();
r_123 = Tstd_Tuple2_62acca40 { f_0: t_121, f_1: t_122 };
}
t_124 = r_123.f_0.clone();
{ let __nm_s = t_124;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_125 = a0.f_1.clone();
t_126 = cp_4.f_2.clone();
t_127 = cp_4.f_5.clone();
t_128 = cp_4.f_3.clone();
t_129 = r_123.f_1.clone();
x_130 = k_strata_kernel_segments_predicate_check_8e73533e_u(cp_3.clone(), t_125, t_126, t_127, t_128, t_129);
t_131 = x_130.f_0.clone();
{ let __nm_s = t_131;
match &*__nm_s.v {
__nm_Tstrata_types_Result_d495bdd6::C0(__f0) => {
v_132 = __f0.clone();
t_133 = v_132.f_0.clone();
x_134 = t_133.f_3.clone();
if (x_134) != 0 {
t_135 = cp_4.f_4.clone();
{ let __nm_s = t_135;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
t_136 = x_130.f_1.clone();
t_137 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:refresh"), Arc::<str>::from("no refresh interval"));
x_138 = { let mut __t = t_136; let __v = t_137; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_139 = k_strata_kernel_segments_invalid_67836d3b_u(Arc::<str>::from("a predicate that reads the time declares a refresh interval (SEG-017)"), x_138.clone());
t_140 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_139)) };
r_182 = Tstd_Tuple2_62acca40 { f_0: t_140, f_1: x_138 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_141 = __f0.clone();
t_142 = v_132.f_1.clone();
if (t_142) != 0 {
r_143 = k_strata_kernel_segments_MIN_REFRESH_SECON_3af568fc(0u8);
} else {
r_143 = k_strata_kernel_segments_MIN_FULL_REFRESH__a43febeb(0u8);
}
x_144 = r_143;
t_145 = __nm_bofu(((v_141) as u128));
t_146 = __nm_bofu(((x_144) as u128));
t_147 = __nm_blt(t_145, t_146);
t_148 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_149 = __nm_bofu(((t_148) as u128));
t_150 = __nm_bofu(((v_141) as u128));
t_151 = __nm_blt(t_149, t_150);
t_152 = ((t_147) | (t_151));
if (t_152) != 0 {
t_153 = x_130.f_1.clone();
t_154 = __nm_bofu(((v_141) as u128));
t_155 = __nm_bdec(t_154);
t_156 = __nm_cat(&*(t_155), &*(Arc::<str>::from(" s is outside ")));
t_157 = __nm_bofu(((x_144) as u128));
t_158 = __nm_bdec(t_157);
t_159 = __nm_cat(&*(t_156), &*(t_158));
t_160 = __nm_cat(&*(t_159), &*(Arc::<str>::from(" s to ")));
t_161 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_162 = __nm_bofu(((t_161) as u128));
t_163 = __nm_bdec(t_162);
t_164 = __nm_cat(&*(t_160), &*(t_163));
t_165 = __nm_cat(&*(t_164), &*(Arc::<str>::from(" s")));
t_166 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:refresh"), t_165);
x_167 = { let mut __t = t_153; let __v = t_166; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_168 = __nm_bofu(((x_144) as u128));
t_169 = __nm_bdec(t_168);
t_170 = __nm_cat(&*(Arc::<str>::from("the refresh interval of this predicate is from ")), &*(t_169));
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(" to ")));
t_172 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_173 = __nm_bofu(((t_172) as u128));
t_174 = __nm_bdec(t_173);
t_175 = __nm_cat(&*(t_171), &*(t_174));
t_176 = __nm_cat(&*(t_175), &*(Arc::<str>::from(" seconds (SEG-017, SEG-1546)")));
t_177 = k_strata_kernel_segments_invalid_67836d3b_u(t_176, x_167.clone());
t_178 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_177)) };
r_181 = Tstd_Tuple2_62acca40 { f_0: t_178, f_1: x_167 };
} else {
t_179 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_180 = x_130.f_1.clone();
r_181 = Tstd_Tuple2_62acca40 { f_0: t_179, f_1: t_180 };
}
r_182 = r_181;
}
_ => {
__nm_trap();
}
}
}
r_193 = r_182;
} else {
t_183 = cp_4.f_4.clone();
{ let __nm_s = t_183;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
t_184 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_185 = x_130.f_1.clone();
r_192 = Tstd_Tuple2_62acca40 { f_0: t_184, f_1: t_185 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_186 = __f0.clone();
t_187 = x_130.f_1.clone();
t_188 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:refresh"), Arc::<str>::from("the predicate does not read the time"));
x_189 = { let mut __t = t_187; let __v = t_188; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_190 = k_strata_kernel_segments_invalid_67836d3b_u(Arc::<str>::from("a predicate that does not read the time has no refresh interval (SEG-020)"), x_189.clone());
t_191 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_190)) };
r_192 = Tstd_Tuple2_62acca40 { f_0: t_191, f_1: x_189 };
}
_ => {
__nm_trap();
}
}
}
r_193 = r_192;
}
t_194 = r_193.f_0.clone();
{ let __nm_s = t_194;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_199 = { let __c0 = cp_4.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_195(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_200 = k_std_array_filter_2844d08f_u(t_199, cp_44);
t_201 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_202 = __nm_bofu((((x_200.len() as u64)) as u128));
t_203 = Big::S(1i64);
t_204 = __nm_badd(t_202, t_203);
t_205 = __nm_blt(t_201, t_204);
if (t_205) != 0 {
t_206 = r_193.f_1.clone();
t_207 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_208 = __nm_bdec(t_207);
t_209 = __nm_cat(&*(t_208), &*(Arc::<str>::from(" already")));
t_210 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("limit:segments"), t_209);
x_211 = { let mut __t = t_206; let __v = t_210; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_212 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_213 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_214 = __nm_bdec(t_213);
t_215 = __nm_cat(&*(Arc::<str>::from("a tenant holds at most ")), &*(t_214));
t_216 = __nm_cat(&*(t_215), &*(Arc::<str>::from(" segments (SEG-029)")));
t_217 = k_strata_kernel_intent_DomainError_new_996df661_u(t_212, t_216);
t_218 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_217, x_211.clone());
t_219 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_218)) };
r_222 = Tstd_Tuple2_62acca40 { f_0: t_219, f_1: x_211 };
} else {
t_220 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_221 = r_193.f_1.clone();
r_222 = Tstd_Tuple2_62acca40 { f_0: t_220, f_1: t_221 };
}
t_223 = r_222.f_0.clone();
{ let __nm_s = t_223;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_224 = v_132.f_0.clone();
t_225 = cp_4.f_2.clone();
t_226 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(t_224, t_225);
t_227 = k_std_set_elements_f0e6db89(t_226);
t_228 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_229 = r_222.f_1.clone();
t_230 = Tstd_Tuple2_62acca40 { f_0: t_228, f_1: t_229 };
t_231 = t_230;
t_233 = 0u64;
t_234 = (t_227.len() as u64);
'l_L_235: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_233) >= (t_234)) as u8)) != 0 {
break 'l_L_235;
} else {
}
t_232 = t_227[__nm_ix(t_233)].clone();
t_236 = t_231.f_0.clone();
{ let __nm_s = t_236;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_244 = { let __c0 = cp_3.f_5.clone(); let __c1 = t_232.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_237(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
t_245 = k_std_array_filter_2844d08f_u(t_244, x_200.clone());
x_246 = __nm_bofu((((t_245.len() as u64)) as u128));
t_247 = k_strata_kernel_segments_MAX_SEGMENTS_PER__c7770f69(0u8);
t_248 = Big::S(1i64);
t_249 = __nm_badd(x_246.clone(), t_248);
t_250 = __nm_blt(t_247, t_249);
if (t_250) != 0 {
t_251 = t_231.f_1.clone();
t_252 = __nm_bdec(x_246);
t_253 = __nm_cat(&*(t_252), &*(Arc::<str>::from(" segments read ")));
t_254 = t_232.f_0.clone();
t_255 = __nm_cat(&*(t_253), &*(t_254));
t_256 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("limit:segments-per-object"), t_255);
x_257 = { let mut __t = t_251; let __v = t_256; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_258 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_259 = k_strata_kernel_segments_MAX_SEGMENTS_PER__c7770f69(0u8);
t_260 = __nm_bdec(t_259);
t_261 = __nm_cat(&*(Arc::<str>::from("at most ")), &*(t_260));
t_262 = __nm_cat(&*(t_261), &*(Arc::<str>::from(" segments read ")));
t_263 = t_232.f_0.clone();
t_264 = __nm_cat(&*(t_262), &*(t_263));
t_265 = __nm_cat(&*(t_264), &*(Arc::<str>::from(" (SEG-029)")));
t_266 = k_strata_kernel_intent_DomainError_new_996df661_u(t_258, t_265);
t_267 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_266, x_257.clone());
t_268 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_267)) };
r_271 = Tstd_Tuple2_62acca40 { f_0: t_268, f_1: x_257 };
} else {
t_269 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_270 = t_231.f_1.clone();
r_271 = Tstd_Tuple2_62acca40 { f_0: t_269, f_1: t_270 };
}
r_273 = r_271;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_272 = __f0.clone();
r_273 = t_231;
}
_ => {
__nm_trap();
}
}
}
t_231 = r_273;
t_233 = (t_233).wrapping_add(1u64);
}
t_274 = t_231.f_0.clone();
{ let __nm_s = t_274;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_275 = v_132.f_1.clone();
t_276 = ((t_275) ^ (1u8));
t_277 = ((x_134) & (t_276));
if (t_277) != 0 {
t_282 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_278(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
t_283 = k_std_array_filter_2844d08f_u(t_282, x_200);
x_284 = __nm_bofu((((t_283.len() as u64)) as u128));
t_285 = k_strata_kernel_segments_MAX_FULL_REFRESH__1233fa2e(0u8);
t_286 = Big::S(1i64);
t_287 = __nm_badd(x_284.clone(), t_286);
t_288 = __nm_blt(t_285, t_287);
if (t_288) != 0 {
t_289 = t_231.f_1.clone();
t_290 = __nm_bdec(x_284);
t_291 = __nm_cat(&*(t_290), &*(Arc::<str>::from(" segments refresh in full")));
t_292 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("limit:full-refresh"), t_291);
x_293 = { let mut __t = t_289; let __v = t_292; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_294 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_295 = k_strata_kernel_segments_MAX_FULL_REFRESH__1233fa2e(0u8);
t_296 = __nm_bdec(t_295);
t_297 = __nm_cat(&*(Arc::<str>::from("a tenant holds at most ")), &*(t_296));
t_298 = __nm_cat(&*(t_297), &*(Arc::<str>::from(" time-dependent segments that are not indexable (SEG-1547)")));
t_299 = k_strata_kernel_intent_DomainError_new_996df661_u(t_294, t_298);
t_300 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_299, x_293.clone());
t_301 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_300)) };
r_304 = Tstd_Tuple2_62acca40 { f_0: t_301, f_1: x_293 };
} else {
t_302 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_303 = t_231.f_1.clone();
r_304 = Tstd_Tuple2_62acca40 { f_0: t_302, f_1: t_303 };
}
r_307 = r_304;
} else {
t_305 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_306 = t_231.f_1.clone();
r_307 = Tstd_Tuple2_62acca40 { f_0: t_305, f_1: t_306 };
}
t_308 = r_307.f_0.clone();
{ let __nm_s = t_308;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_309 = r_307.f_1.clone();
t_310 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("segment:bounds"), Arc::<str>::from("within the tenant's bounds"));
x_311 = { let mut __t = t_309; let __v = t_310; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_316 = 1u8;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_312 = __f0.clone();
t_313 = v_312.f_3.clone();
t_314 = cp_4.f_3.clone();
t_315 = k_strata_types_Expr_eq_d8adcf0d_u(t_313, t_314);
r_316 = ((t_315) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
x_317 = r_316;
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_321 = 1u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_318 = __f0.clone();
if (x_317) != 0 {
t_319 = v_318.f_4.clone();
r_320 = (t_319).wrapping_add(1u64);
} else {
r_320 = v_318.f_4.clone();
}
r_321 = r_320;
}
_ => {
__nm_trap();
}
}
}
x_322 = r_321;
t_323 = a0.f_1.clone();
{ let __nm_s = t_323;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_325 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_324 = __f0.clone();
r_325 = v_324.f_8.clone();
}
_ => {
__nm_trap();
}
}
}
r_329 = r_325;
}
__nm_Tstrata_types_Principal::C1 => {
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_327 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_326 = __f0.clone();
r_327 = v_326.f_8.clone();
}
_ => {
__nm_trap();
}
}
}
r_329 = r_327;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_328 = __f0.clone();
r_329 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_328)) };
}
_ => {
__nm_trap();
}
}
}
x_330 = r_329;
t_331 = cp_4.f_0.clone();
t_332 = cp_4.f_2.clone();
t_333 = cp_4.f_3.clone();
t_334 = v_132.f_1.clone();
t_335 = cp_4.f_4.clone();
t_336 = cp_4.f_5.clone();
t_337 = cp_4.f_6.clone();
t_338 = cp_3.f_5.clone();
t_339 = t_338.f_0.clone();
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_341 = 0u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_340 = __f0.clone();
r_341 = v_340.f_12.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_343 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_342 = __f0.clone();
r_343 = v_342.f_13.clone();
}
_ => {
__nm_trap();
}
}
}
x_344 = Tstrata_kernel_segments_Segment { f_0: t_331, f_1: x_18, f_2: t_332, f_3: t_333, f_4: x_322, f_5: x_134, f_6: t_334, f_7: t_335, f_8: x_330, f_9: t_336, f_10: t_337, f_11: t_339, f_12: r_341, f_13: r_343 };
t_345 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_346 = k_std_map_empty_07528fba();
t_347 = cp_4.f_0.clone();
{ let __nm_s = x_69;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_350 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_348 = __f0.clone();
t_349 = v_348.f_4.clone();
r_350 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_349)) };
}
_ => {
__nm_trap();
}
}
}
t_351 = k_std_map_insert_7ddb8aa8_u(t_345, t_346, t_347, r_350);
t_352 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_353 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_354 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_355 = { let mut __t = t_354; let __v = x_344.clone(); __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_356 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_357 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_358 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
if (x_317) != 0 {
t_359 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_360 = cp_4.f_0.clone();
r_361 = { let mut __t = t_359; let __v = t_360; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
} else {
r_361 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}
if (x_317) != 0 {
t_362 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_363 = cp_4.f_0.clone();
t_364 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_365 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_366 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C1) };
t_367 = a0.f_3.clone();
t_368 = Tstrata_kernel_segments_Batch { f_0: t_363, f_1: t_364, f_2: x_322, f_3: t_365, f_4: t_366, f_5: 0u64, f_6: t_367 };
t_369 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_368)) };
r_370 = { let mut __t = t_362; let __v = t_369; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
} else {
r_370 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
}
t_371 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_372 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_373 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
x_374 = Tstrata_kernel_segments_SegmentWrite { f_0: t_351, f_1: t_352, f_2: t_353, f_3: t_355, f_4: t_356, f_5: t_357, f_6: t_358, f_7: r_361, f_8: r_370, f_9: t_371, f_10: t_372, f_11: t_373 };
t_375 = Tstrata_kernel_segments_Defined { f_0: x_344, f_1: x_374, f_2: x_317, f_3: x_311 };
r_377 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C0(t_375)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_376 = __f0.clone();
r_377 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_376)) };
}
_ => {
__nm_trap();
}
}
}
r_379 = r_377;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_378 = __f0.clone();
r_379 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_378)) };
}
_ => {
__nm_trap();
}
}
}
r_381 = r_379;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_380 = __f0.clone();
r_381 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_380)) };
}
_ => {
__nm_trap();
}
}
}
r_383 = r_381;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_382 = __f0.clone();
r_383 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_382)) };
}
_ => {
__nm_trap();
}
}
}
r_385 = r_383;
}
__nm_Tstrata_types_Result_d495bdd6::C1(__f0) => {
v_384 = __f0.clone();
r_385 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_384)) };
}
_ => {
__nm_trap();
}
}
}
r_387 = r_385;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_386 = __f0.clone();
r_387 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_386)) };
}
_ => {
__nm_trap();
}
}
}
r_389 = r_387;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_388 = __f0.clone();
r_389 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_388)) };
}
_ => {
__nm_trap();
}
}
}
r_391 = r_389;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_390 = __f0.clone();
r_391 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_390)) };
}
_ => {
__nm_trap();
}
}
}
r_393 = r_391;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_392 = __f0.clone();
r_393 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_392)) };
}
_ => {
__nm_trap();
}
}
}
r_395 = r_393;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_394 = __f0.clone();
r_395 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_394)) };
}
_ => {
__nm_trap();
}
}
}
r_396 = r_395;
}
return r_396;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_237(mut cp_239: Tstrata_types_TenantSchema, mut cp_243: Tstrata_types_ObjectTypeId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_238: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_240: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_241: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_242: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
t_238 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_240 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_239, a0.clone());
t_241 = a0.f_2.clone();
t_242 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(t_240, t_241);
return k_std_set_has_8a7a6b7d_u(t_238, t_242, cp_243);
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_278(mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_279: u8 = 0u8;
let mut t_280: u8 = 0u8;
let mut t_281: u8 = 0u8;
t_279 = a0.f_5.clone();
t_280 = a0.f_6.clone();
t_281 = ((t_280) ^ (1u8));
return ((t_279) & (t_281));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_35(mut cp_37: Tstrata_types_SegmentId, mut cp_41: Arc<str>, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_36: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_42: u8 = 0u8;
t_36 = a0.f_0.clone();
t_38 = k_strata_types_SegmentId_eq_70eafeff_u(t_36, cp_37);
t_39 = ((t_38) ^ (1u8));
t_40 = a0.f_1.clone();
t_42 = k_std_eq_str_3d2bf7a2_u(t_40, cp_41);
return ((t_39) & (t_42));
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Tstrata_types_SegmentId { k_strata_kernel_segments_derive_segment_id_5a47b808_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>) };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_l_0(mut cp_1: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_13: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_27: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut x_28: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_31: u8 = 0u8;
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut x_38: Big = Big::default();
let mut t_39: u8 = 0u8;
let mut x_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: u8 = 0u8;
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut r_45: Big = Big::default();
let mut x_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: u8 = 0u8;
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut r_51: Big = Big::default();
let mut x_52: Big = Big::default();
let mut t_53: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_54: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: u64 = 0u64;
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut t_65: u64 = 0u64;
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: u64 = 0u64;
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: u64 = 0u64;
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: u64 = 0u64;
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut x_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_2 = Arc::new(Vec::<Big>::new());
t_3 = Big::S(0i64);
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
x_5 = k_std_unicode_encode_7dd1ca56(t_4);
t_6 = __nm_cat(&*(Arc::<str>::from("strata-segment")), &*(x_5.clone()));
t_7 = cp_1.f_0.clone();
t_8 = __nm_cat(&*(t_6), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(x_5));
t_10 = a0.f_0.clone();
t_11 = __nm_cat(&*(t_9), &*(t_10));
t_12 = k_std_str_bytes_33c0a508(t_11);
x_13 = k_std_crypto_sha256_49443120(t_12);
t_14 = Big::S(16i64);
t_27 = { let __c0 = x_13; (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_segments_derive_segment_id_5a47b808_l_15(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
x_28 = k_std_array_tabulate_bd59c5d5_u(t_14, t_27);
t_29 = Arc::new(Vec::<Big>::new());
t_30 = t_29;
t_32 = 0u64;
t_33 = (x_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.segments.derive_segment_id");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = x_28[__nm_ix(t_32)].clone();
t_35 = Big::S(4i64);
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_35.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("u8 out of range")));
} else {
}
t_36 = ((__nm_btos(t_35)) as u8);
if ((((t_36) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("shift amount out of range")));
} else {
}
t_37 = (t_31).wrapping_shr((t_36) as u32);
x_38 = __nm_bofu(((t_37) as u128));
t_39 = ((t_31) & (15u8));
x_40 = __nm_bofu(((t_39) as u128));
t_41 = Big::S(10i64);
t_42 = __nm_blt(x_38.clone(), t_41);
if (t_42) != 0 {
t_43 = Big::S(48i64);
r_45 = __nm_badd(x_38, t_43);
} else {
t_44 = Big::S(87i64);
r_45 = __nm_badd(x_38, t_44);
}
x_46 = r_45;
t_47 = Big::S(10i64);
t_48 = __nm_blt(x_40.clone(), t_47);
if (t_48) != 0 {
t_49 = Big::S(48i64);
r_51 = __nm_badd(x_40, t_49);
} else {
t_50 = Big::S(87i64);
r_51 = __nm_badd(x_40, t_50);
}
x_52 = r_51;
t_53 = { let mut __t = t_30; let __v = x_46; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_30 = { let mut __t = t_53; let __v = x_52; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_32 = (t_32).wrapping_add(1u64);
}
x_54 = t_30;
x_55 = k_std_unicode_encode_7dd1ca56(x_54);
t_56 = Big::S(0i64);
t_57 = Big::S(8i64);
t_58 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (((__nm_blt(t_57.clone(), Big::S(0i64))) | (((__nm_blt(t_58.clone(), t_56.clone())) | (__nm_blt(__nm_bsub(t_58.clone(), t_56.clone()), t_57.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_59 = (((__nm_btos(t_56.clone())) as u64)).wrapping_add(((__nm_btos(t_57.clone())) as u64));
if ((((((__nm_sbound(&*(x_55.clone()), ((__nm_btos(t_56.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_55.clone()), t_59)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_60 = __nm_sslice(&*(x_55.clone()), ((__nm_btos(t_56)) as u64), ((__nm_btos(t_57)) as u64));
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from("-")));
t_62 = Big::S(8i64);
t_63 = Big::S(4i64);
t_64 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
if (((__nm_blt(t_62.clone(), Big::S(0i64))) | (((__nm_blt(t_63.clone(), Big::S(0i64))) | (((__nm_blt(t_64.clone(), t_62.clone())) | (__nm_blt(__nm_bsub(t_64.clone(), t_62.clone()), t_63.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_65 = (((__nm_btos(t_62.clone())) as u64)).wrapping_add(((__nm_btos(t_63.clone())) as u64));
if ((((((__nm_sbound(&*(x_55.clone()), ((__nm_btos(t_62.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_55.clone()), t_65)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_66 = __nm_sslice(&*(x_55.clone()), ((__nm_btos(t_62)) as u64), ((__nm_btos(t_63)) as u64));
t_67 = __nm_cat(&*(t_61), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from("-")));
t_69 = Big::S(12i64);
t_70 = Big::S(4i64);
t_71 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
if (((__nm_blt(t_69.clone(), Big::S(0i64))) | (((__nm_blt(t_70.clone(), Big::S(0i64))) | (((__nm_blt(t_71.clone(), t_69.clone())) | (__nm_blt(__nm_bsub(t_71.clone(), t_69.clone()), t_70.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_72 = (((__nm_btos(t_69.clone())) as u64)).wrapping_add(((__nm_btos(t_70.clone())) as u64));
if ((((((__nm_sbound(&*(x_55.clone()), ((__nm_btos(t_69.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_55.clone()), t_72)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_73 = __nm_sslice(&*(x_55.clone()), ((__nm_btos(t_69)) as u64), ((__nm_btos(t_70)) as u64));
t_74 = __nm_cat(&*(t_68), &*(t_73));
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from("-")));
t_76 = Big::S(16i64);
t_77 = Big::S(4i64);
t_78 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
if (((__nm_blt(t_76.clone(), Big::S(0i64))) | (((__nm_blt(t_77.clone(), Big::S(0i64))) | (((__nm_blt(t_78.clone(), t_76.clone())) | (__nm_blt(__nm_bsub(t_78.clone(), t_76.clone()), t_77.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_79 = (((__nm_btos(t_76.clone())) as u64)).wrapping_add(((__nm_btos(t_77.clone())) as u64));
if ((((((__nm_sbound(&*(x_55.clone()), ((__nm_btos(t_76.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_55.clone()), t_79)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_80 = __nm_sslice(&*(x_55.clone()), ((__nm_btos(t_76)) as u64), ((__nm_btos(t_77)) as u64));
t_81 = __nm_cat(&*(t_75), &*(t_80));
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from("-")));
t_83 = Big::S(20i64);
t_84 = Big::S(12i64);
t_85 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
if (((__nm_blt(t_83.clone(), Big::S(0i64))) | (((__nm_blt(t_84.clone(), Big::S(0i64))) | (((__nm_blt(t_85.clone(), t_83.clone())) | (__nm_blt(__nm_bsub(t_85.clone(), t_83.clone()), t_84.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_86 = (((__nm_btos(t_83.clone())) as u64)).wrapping_add(((__nm_btos(t_84.clone())) as u64));
if ((((((__nm_sbound(&*(x_55.clone()), ((__nm_btos(t_83.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_55.clone()), t_86)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_87 = __nm_sslice(&*(x_55), ((__nm_btos(t_83)) as u64), ((__nm_btos(t_84)) as u64));
x_88 = __nm_cat(&*(t_82), &*(t_87));
t_89 = Tstrata_types_Uuid { f_0: x_88 };
return Tstrata_types_SegmentId { f_0: t_89 };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_l_15(mut cp_16: Arc<Vec<u8>>, mut a0: Big) -> u8 {
let mut t_17: Big = Big::default();
let mut x_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
t_17 = __nm_bofu((((cp_16.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_17, a0.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_18 = cp_16[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_19 = Big::S(6i64);
t_20 = __nm_beq(a0.clone(), t_19);
if (t_20) != 0 {
t_21 = ((x_18) & (15u8));
r_26 = ((t_21) | (128u8));
} else {
t_22 = Big::S(8i64);
t_23 = __nm_beq(a0, t_22);
if (t_23) != 0 {
t_24 = ((x_18) & (63u8));
r_25 = ((t_24) | (128u8));
} else {
r_25 = x_18;
}
r_26 = r_25;
}
return r_26;
}

pub fn k_strata_kernel_segments_erase_1b633f24(mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Wake>>| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>> { k_strata_kernel_segments_erase_1b633f24_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_0(mut cp_73: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>> {
return { let __c0 = cp_73; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>> { k_strata_kernel_segments_erase_1b633f24_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_1(mut cp_71: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_72: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>> {
return { let __c0 = a0; let __c1 = cp_71; let __c2 = cp_72; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744> { k_strata_kernel_segments_erase_1b633f24_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_11(mut cp_13: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Wake) -> u8 {
let mut t_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_12 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_12, cp_13);
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_17(mut cp_19: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange {
let mut t_18: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_20: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_21: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
t_18 = a0.f_0.clone();
t_20 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(a0)) };
t_21 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
return Tstrata_kernel_segments_MembershipChange { f_0: t_18, f_1: cp_19, f_2: t_20, f_3: t_21 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_2(mut cp_68: Tstrata_types_PrincipalId, mut cp_69: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_70: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744> {
return { let __c0 = cp_68; let __c1 = cp_69; let __c2 = cp_70; let __c3 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Tstd_Tuple2_13c9c744 { k_strata_kernel_segments_erase_1b633f24_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_28(mut cp_29: Tstrata_kernel_segments_Occasion, mut cp_31: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent {
let mut t_30: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_32: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_33: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_36: u64 = 0u64;
let mut t_37: Big = Big::default();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
t_30 = a0.f_0.clone();
t_32 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C1) };
t_33 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C3) };
t_34 = a0.f_2.clone();
t_35 = cp_29.f_2.clone();
t_36 = cp_29.f_1.clone();
t_37 = Big::S(1i64);
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_37.clone())))) != 0 {
__nm_fail("strata.kernel.segments.erase", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_38 = ((__nm_btos(t_37)) as u64);
t_39 = (t_36).wrapping_add(t_38);
return Tstrata_types_SegmentMembershipEvent { f_0: t_30, f_1: cp_31, f_2: t_32, f_3: t_33, f_4: t_34, f_5: t_35, f_6: t_39 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_3(mut cp_7: Tstrata_types_PrincipalId, mut cp_9: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_15: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut cp_40: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744 {
let mut t_8: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>);
let mut x_10: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Wake| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8>);
let mut x_16: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_22: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Tstrata_kernel_segments_MembershipChange { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange>);
let mut t_23: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut x_27: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_41: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Tstrata_types_SegmentMembershipEvent { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent>);
let mut t_42: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut x_46: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_50: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange> = (Arc::new(|_p0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_WakeChange { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange>);
let mut t_51: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut x_55: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_56: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_57: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_66: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_67: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
t_8 = { let __c0 = cp_7.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_erase_1b633f24_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
x_10 = k_std_array_filter_3cda37ee_u(t_8, cp_9);
t_14 = { let __c0 = cp_7.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> u8 { k_strata_kernel_segments_erase_1b633f24_l_11(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8>) };
x_16 = k_std_array_filter_d2b0d7f3_u(t_14, cp_15);
t_22 = { let __c0 = cp_7.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Tstrata_kernel_segments_MembershipChange { k_strata_kernel_segments_erase_1b633f24_l_17(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange>) };
t_23 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_24 = 0u64;
t_25 = (x_10.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
{ let __v = (&*(t_22.clone()))(x_10[__nm_ix(t_24)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_23, __v); }
t_24 = (t_24).wrapping_add(1u64);
}
x_27 = t_23;
t_41 = { let __c0 = a0; let __c1 = cp_40; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Tstrata_types_SegmentMembershipEvent { k_strata_kernel_segments_erase_1b633f24_l_28(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent>) };
t_42 = Arc::new(Vec::<Tstrata_types_SegmentMembershipEvent>::new());
t_43 = 0u64;
t_44 = (x_10.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
{ let __v = (&*(t_41.clone()))(x_10[__nm_ix(t_43)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_42, __v); }
t_43 = (t_43).wrapping_add(1u64);
}
x_46 = t_42;
t_50 = { let __c0 = cp_7.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_WakeChange { k_strata_kernel_segments_erase_1b633f24_l_47(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange>) };
t_51 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_52 = 0u64;
t_53 = (x_16.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
{ let __v = (&*(t_50.clone()))(x_16[__nm_ix(t_52)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_51, __v); }
t_52 = (t_52).wrapping_add(1u64);
}
x_55 = t_51;
t_56 = k_std_map_empty_07528fba();
t_57 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_58 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_59 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_60 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_61 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_62 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_63 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_64 = { let mut __t = t_63; let __v = cp_7; __nm_push("strata.kernel.segments.erase", &mut __t, __v); __t };
t_65 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_66 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
t_67 = Tstrata_kernel_segments_SegmentWrite { f_0: t_56, f_1: t_57, f_2: t_58, f_3: t_59, f_4: t_60, f_5: x_27, f_6: x_55, f_7: t_61, f_8: t_62, f_9: t_64, f_10: t_65, f_11: t_66 };
return Tstd_Tuple2_13c9c744 { f_0: t_67, f_1: x_46 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_4(mut cp_6: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
let mut t_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_5 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_5, cp_6);
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_47(mut cp_49: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange {
let mut t_48: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
t_48 = a0.f_0.clone();
return Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(t_48, cp_49)) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>> { k_strata_kernel_segments_from_decl_aa20516d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_0(mut cp_31: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>> {
return { let __c0 = cp_31; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentDecl| -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>> { k_strata_kernel_segments_from_decl_aa20516d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_1(mut cp_29: Tstrata_types_TenantId, mut cp_30: Tstrata_types_SegmentKey, mut a0: Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>> {
return { let __c0 = a0; let __c1 = cp_29; let __c2 = cp_30; (Arc::new(move |_a0: Tstd_Option_e67dac91| -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2> { k_strata_kernel_segments_from_decl_aa20516d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_2(mut cp_26: Tstrata_types_SegmentDecl, mut cp_27: Tstrata_types_TenantId, mut cp_28: Tstrata_types_SegmentKey, mut a0: Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2> {
return { let __c0 = cp_26; let __c1 = a0; let __c2 = cp_27; let __c3 = cp_28; (Arc::new(move |_a0: u8| -> Tstrata_types_Result_c4b92de2 { k_strata_kernel_segments_from_decl_aa20516d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_3(mut cp_4: Tstrata_types_SegmentDecl, mut cp_9: Tstd_Option_e67dac91, mut cp_14: Tstrata_types_TenantId, mut cp_15: Tstrata_types_SegmentKey, mut a0: u8) -> Tstrata_types_Result_c4b92de2 {
let mut t_5: Tstrata_types_Expression = Tstrata_types_Expression::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_11: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut x_12: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_20: Tstrata_kernel_segments_Definition = Tstrata_kernel_segments_Definition::__nm_zero();
let mut v_21: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
t_5 = cp_4.f_2.clone();
t_6 = t_5.f_0.clone();
t_7 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_6);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = cp_9;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_11 = k_strata_kernel_model_FieldId_new_e8fb91f0(Arc::<str>::from("principal"));
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_10 = __f0.clone();
r_11 = Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C0(v_10)) };
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
{ let __nm_s = x_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_13 = __f0.clone();
t_16 = k_strata_kernel_segments_derive_segment_id_5a47b808_u(cp_14, cp_15);
t_17 = cp_4.f_0.clone();
t_18 = cp_4.f_1.clone();
t_19 = cp_4.f_3.clone();
t_20 = Tstrata_kernel_segments_Definition { f_0: t_16, f_1: t_17, f_2: t_18, f_3: v_8, f_4: t_19, f_5: v_13, f_6: a0 };
r_23 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C0(t_20)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_21 = __f0.clone();
t_22 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_21);
r_23 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(t_22)) };
}
_ => {
__nm_trap();
}
}
}
r_25 = r_23;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_24 = __f0.clone();
r_25 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(v_24)) };
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

pub fn k_strata_kernel_segments_members_page_2520b934(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>> { k_strata_kernel_segments_members_page_2520b934_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_0(mut cp_80: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>> {
return { let __c0 = cp_80; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>> { k_strata_kernel_segments_members_page_2520b934_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_1(mut cp_78: Tstrata_types_State, mut cp_79: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>> {
return { let __c0 = cp_78; let __c1 = a0; let __c2 = cp_79; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Membership>>| -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>> { k_strata_kernel_segments_members_page_2520b934_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_2(mut cp_75: Tstrata_types_State, mut cp_76: Tstrata_kernel_segments_Segment, mut cp_77: Tstrata_types_Principal, mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>> {
return { let __c0 = cp_75; let __c1 = cp_76; let __c2 = cp_77; let __c3 = a0; (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206> { k_strata_kernel_segments_members_page_2520b934_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_3(mut cp_71: Tstrata_types_State, mut cp_72: Tstrata_kernel_segments_Segment, mut cp_73: Tstrata_types_Principal, mut cp_74: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206> {
return { let __c0 = cp_71; let __c1 = cp_72; let __c2 = cp_73; let __c3 = a0; let __c4 = cp_74; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_693af206 { k_strata_kernel_segments_members_page_2520b934_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_4(mut cp_5: Tstrata_types_State, mut cp_6: Tstrata_kernel_segments_Segment, mut cp_11: Tstrata_types_Principal, mut cp_14: Big, mut cp_19: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206 {
let mut t_7: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_12: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut t_17: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_18: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_20: Big = Big::default();
let mut x_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut x_24: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut t_27: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut t_28: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut v_32: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut t_33: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_34: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_35: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut x_36: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_37: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_40: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_41: u8 = 0u8;
let mut t_42: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_43: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_44: u64 = 0u64;
let mut t_45: Tstrata_types_SegmentMember = Tstrata_types_SegmentMember::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut r_47: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_49: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut r_50: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_52: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_54: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut x_55: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_56: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut t_57: Big = Big::default();
let mut t_58: u8 = 0u8;
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_63: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_64: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_65: Tstd_Tuple2_99b49fcc = Tstd_Tuple2_99b49fcc::__nm_zero();
let mut v_66: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_67: Tstrata_types_Result_693af206 = Tstrata_types_Result_693af206::__nm_zero();
let mut v_68: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_69: Tstrata_types_Result_693af206 = Tstrata_types_Result_693af206::__nm_zero();
let mut r_70: Tstrata_types_Result_693af206 = Tstrata_types_Result_693af206::__nm_zero();
t_7 = cp_5.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_8 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_9 = k_strata_kernel_intent_DomainError_new_996df661_u(t_8, Arc::<str>::from("no such tenant"));
r_70 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(t_9)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_10 = __f0.clone();
t_12 = k_strata_kernel_segments_may_read_members_0d65a689_u(v_10.clone(), cp_11.clone(), cp_6.clone());
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_13 = __f0.clone();
t_15 = Big::S(1i64);
x_16 = k_std_int_max_e3d80f03_u(cp_14, t_15);
t_17 = cp_5.f_2.clone();
x_18 = Tstrata_kernel_rules_Lookup { f_0: v_10, f_1: t_17 };
t_20 = __nm_bofu((((cp_19.len() as u64)) as u128));
x_21 = k_std_int_min_dc475d91_u(x_16.clone(), t_20);
t_22 = Big::S(0i64);
t_23 = __nm_bofu((((cp_19.len() as u64)) as u128));
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (((__nm_blt(x_21.clone(), Big::S(0i64))) | (((__nm_blt(t_23.clone(), t_22.clone())) | (__nm_blt(__nm_bsub(t_23.clone(), t_22.clone()), x_21.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.members_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_24 = __nm_arr_slice("strata.kernel.segments.members_page", cp_19.clone(), ((__nm_btos(t_22)) as u64), ((__nm_btos(x_21)) as u64));
t_25 = Arc::new(Vec::<Tstrata_types_SegmentMember>::new());
t_26 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(t_25)) };
t_27 = t_26;
t_29 = 0u64;
t_30 = (x_24.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.segments.members_page");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = x_24[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_26c40adc::C0(__f0) => {
v_32 = __f0.clone();
t_33 = cp_6.f_0.clone();
t_34 = t_28.f_1.clone();
t_35 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
x_36 = Tstrata_kernel_segments_Target { f_0: t_33, f_1: t_34, f_2: t_35 };
t_37 = k_strata_kernel_segments_locate_b6f1ef24_u(cp_6.clone(), x_18.clone(), x_36);
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_38 = __f0.clone();
{ let __nm_s = v_38;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_50 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(v_32)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_39 = __f0.clone();
t_40 = k_strata_kernel_segments_member_visible_1e130fae_u(x_18.clone(), cp_11.clone(), cp_6.clone(), v_39, a0.clone());
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_41 = __f0.clone();
if (v_41) != 0 {
t_42 = t_28.f_1.clone();
t_43 = t_28.f_3.clone();
t_44 = t_28.f_2.clone();
t_45 = Tstrata_types_SegmentMember { f_0: t_42, f_1: t_43, f_2: t_44 };
t_46 = { let mut __t = v_32; let __v = t_45; __nm_push("strata.kernel.segments.members_page", &mut __t, __v); __t };
r_47 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(t_46)) };
} else {
r_47 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(v_32)) };
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_48 = __f0.clone();
r_49 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C1(v_48)) };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_49;
}
_ => {
__nm_trap();
}
}
}
r_52 = r_50;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_51 = __f0.clone();
r_52 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_26c40adc::C1(__f0) => {
v_53 = __f0.clone();
r_54 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_54;
t_29 = (t_29).wrapping_add(1u64);
}
x_55 = t_27;
{ let __nm_s = x_55;
match &*__nm_s.v {
__nm_Tstrata_types_Result_26c40adc::C0(__f0) => {
v_56 = __f0.clone();
t_57 = __nm_bofu((((cp_19.len() as u64)) as u128));
t_58 = __nm_blt(x_16.clone(), t_57);
if (t_58) != 0 {
t_59 = Big::S(1i64);
t_60 = __nm_bsub(x_16, t_59);
t_61 = __nm_bofu((((cp_19.len() as u64)) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (__nm_ble(t_61, t_60.clone())))) != 0 {
__nm_fail("strata.kernel.segments.members_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_62 = cp_19[__nm_ix(((__nm_btos(t_60)) as u64))].clone();
t_63 = t_62.f_1.clone();
r_64 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_63)) };
} else {
r_64 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
t_65 = Tstd_Tuple2_99b49fcc { f_0: v_56, f_1: r_64 };
r_67 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C0(t_65)) };
}
__nm_Tstrata_types_Result_26c40adc::C1(__f0) => {
v_66 = __f0.clone();
r_67 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(v_66)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_67;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_68 = __f0.clone();
r_69 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(v_68)) };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_69;
}
_ => {
__nm_trap();
}
}
}
return r_70;
}

pub fn k_strata_kernel_segments_my_segments_b2816875(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1> { k_strata_kernel_segments_my_segments_b2816875_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>>) };
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_0(mut cp_43: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1> {
return { let __c0 = a0; let __c1 = cp_43; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Membership>>| -> Tstrata_types_Result_62aa3ec1 { k_strata_kernel_segments_my_segments_b2816875_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>) };
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_1(mut cp_2: Tstrata_types_Principal, mut cp_29: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1 {
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>);
let mut t_16: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_SegmentSummary>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_SegmentSummary>> = Arc::new(Vec::new());
let mut t_19: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_28: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut x_30: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut x_36: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_37: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_40: Tstrata_types_SegmentSummary = Tstrata_types_SegmentSummary::__nm_zero();
let mut r_41: Arc<Vec<Tstrata_types_SegmentSummary>> = Arc::new(Vec::new());
let mut r_42: Tstrata_types_Result_62aa3ec1 = Tstrata_types_Result_62aa3ec1::__nm_zero();
{ let __nm_s = cp_2;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_4 = k_strata_kernel_segments_SEGMENTS_READ_OWN_29b57a85(0u8);
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(" is held by signed-in persons")));
t_6 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_5);
r_42 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C1(t_6)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_8 = k_strata_kernel_segments_SEGMENTS_READ_OWN_29b57a85(0u8);
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(" is held by signed-in persons")));
t_10 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, t_9);
r_42 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C1(t_10)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_11 = __f0.clone();
t_15 = { let __c0 = v_11; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_my_segments_b2816875_l_12(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
t_16 = k_std_array_filter_3cda37ee_u(t_15, a0);
t_17 = Arc::new(Vec::<Tstrata_types_SegmentSummary>::new());
t_18 = t_17;
t_20 = 0u64;
t_21 = (t_16.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.segments.my_segments");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_16[__nm_ix(t_20)].clone();
t_28 = { let __c0 = t_19.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_my_segments_b2816875_l_23(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_30 = k_std_array_filter_2844d08f_u(t_28, cp_29.clone());
t_31 = Big::S(0i64);
t_32 = __nm_bofu((((x_30.len() as u64)) as u128));
t_33 = __nm_blt(t_31, t_32);
if (t_33) != 0 {
t_34 = Big::S(0i64);
t_35 = __nm_bofu((((x_30.len() as u64)) as u128));
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_ble(t_35, t_34.clone())))) != 0 {
__nm_fail("strata.kernel.segments.my_segments", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_36 = x_30[__nm_ix(((__nm_btos(t_34)) as u64))].clone();
t_37 = x_36.f_0.clone();
t_38 = x_36.f_1.clone();
t_39 = t_19.f_3.clone();
t_40 = Tstrata_types_SegmentSummary { f_0: t_37, f_1: t_38, f_2: t_39 };
r_41 = { let mut __t = t_18; let __v = t_40; __nm_push("strata.kernel.segments.my_segments", &mut __t, __v); __t };
} else {
r_41 = t_18;
}
t_18 = r_41;
t_20 = (t_20).wrapping_add(1u64);
}
r_42 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C0(t_18)) };
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_12(mut cp_14: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
let mut t_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_13 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_13, cp_14);
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_23(mut cp_25: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_24: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
t_24 = a0.f_0.clone();
t_26 = k_strata_types_SegmentId_eq_70eafeff_u(t_24, cp_25);
t_27 = a0.f_10.clone();
return ((t_26) & (t_27));
}

pub fn k_strata_kernel_segments_needs_for_3c15394f(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_segments_needs_for_3c15394f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_l_0(mut cp_116: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; let __c1 = cp_116; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_segments_needs_for_3c15394f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_l_1(mut cp_2: Tstrata_types_State, mut cp_13: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_3: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_4: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_5: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_6: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_7: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_8: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_9: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_14: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_15: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_16: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_21: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_22: u8 = 0u8;
let mut r_23: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_24: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_25: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_26: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_27: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut v_28: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_30: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_31: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_34: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_35: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_36: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_37: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_38: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_39: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_40: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_41: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut t_45: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_46: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_47: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_48: u8 = 0u8;
let mut v_49: i64 = 0i64;
let mut v_50: Arc<str> = Arc::<str>::from("");
let mut v_51: i64 = 0i64;
let mut v_52: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_53: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_55: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_60: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_61: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_62: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_63: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_64: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_66: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut r_68: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_70: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_71: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_74: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_75: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_76: u8 = 0u8;
let mut t_77: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_78: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_79: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_80: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_81: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_82: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_83: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_84: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_85: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_86: u64 = 0u64;
let mut t_87: u64 = 0u64;
let mut t_89: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_90: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_91: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_92: u8 = 0u8;
let mut v_93: i64 = 0i64;
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: i64 = 0i64;
let mut v_96: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_97: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_99: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_100: u8 = 0u8;
let mut t_101: u8 = 0u8;
let mut t_102: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_104: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_105: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_106: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_107: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_108: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_109: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_110: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_111: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut r_112: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_113: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_114: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_115: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_3 = cp_2.f_1.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_115 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_4 = __f0.clone();
t_5 = cp_2.f_2.clone();
x_6 = Tstrata_kernel_rules_Lookup { f_0: v_4.clone(), f_1: t_5 };
t_7 = k_std_set_empty_e303dcfe();
t_8 = t_7;
t_10 = 0u64;
t_11 = (a0.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = a0[__nm_ix(t_10)].clone();
t_14 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_15 = t_14;
t_17 = 0u64;
t_18 = (cp_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = cp_13[__nm_ix(t_17)].clone();
{ let __nm_s = t_15.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_20 = t_16.f_0.clone();
t_21 = t_9.f_0.clone();
t_22 = k_strata_types_SegmentId_eq_70eafeff_u(t_20, t_21);
if (t_22) != 0 {
r_23 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_16)) };
} else {
r_23 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_25 = r_23;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_24 = __f0.clone();
r_25 = t_15;
}
_ => {
__nm_trap();
}
}
}
t_15 = r_25;
t_17 = (t_17).wrapping_add(1u64);
}
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_114 = t_8;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_26 = __f0.clone();
t_27 = t_9.f_2.clone();
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
v_28 = __f0.clone();
t_29 = v_26.f_2.clone();
x_30 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_29, v_28)) };
t_31 = cp_2.f_2.clone();
t_32 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_31, x_30.clone());
if (t_32) != 0 {
t_33 = k_strata_kernel_segments_locate_b6f1ef24_u(v_26.clone(), x_6.clone(), t_9);
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_34 = __f0.clone();
{ let __nm_s = v_34;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_64 = t_8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_35 = __f0.clone();
t_36 = v_4.f_5.clone();
x_37 = k_strata_kernel_segments_reads_of_21f88d02_u(t_36, v_26);
t_38 = x_37.f_2.clone();
t_39 = k_std_map_entries_72674ccf(t_38);
t_40 = t_8;
t_42 = 0u64;
t_43 = (t_39.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = t_39[__nm_ix(t_42)].clone();
t_45 = t_41.f_1.clone();
t_46 = t_41.f_0.clone();
x_47 = k_strata_kernel_state_Record_get_4ef205d7_u(v_35.clone(), t_46);
{ let __nm_s = x_47;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_63 = t_40;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_48 = __f0.clone();
r_63 = t_40;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_49 = __f0.clone();
r_63 = t_40;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_50 = __f0.clone();
r_63 = t_40;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_51 = __f0.clone();
r_63 = t_40;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_52 = __f0.clone();
t_53 = cp_2.f_2.clone();
t_54 = t_45.f_0.clone();
t_55 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_54, v_52.clone())) };
t_56 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_53, t_55);
t_57 = ((t_56) ^ (1u8));
if (t_57) != 0 {
t_58 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_59 = t_45.f_0.clone();
t_60 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_59, v_52)) };
r_61 = k_std_set_insert_cc1161f9_u(t_58, t_40, t_60);
} else {
r_61 = t_40;
}
r_63 = r_61;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_62 = __f0.clone();
r_63 = t_40;
}
_ => {
__nm_trap();
}
}
}
t_40 = r_63;
t_42 = (t_42).wrapping_add(1u64);
}
r_64 = t_40;
}
_ => {
__nm_trap();
}
}
}
r_66 = r_64;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_65 = __f0.clone();
r_66 = t_8;
}
_ => {
__nm_trap();
}
}
}
r_68 = r_66;
} else {
t_67 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_68 = k_std_set_insert_cc1161f9_u(t_67, t_8, x_30);
}
r_113 = r_68;
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
t_69 = v_26.f_2.clone();
t_70 = v_26.f_9.clone();
t_71 = t_9.f_1.clone();
t_72 = t_71.f_0.clone();
t_73 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_72)) };
x_74 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_69, t_70, t_73)) };
t_75 = cp_2.f_2.clone();
t_76 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_75, x_74.clone());
if (t_76) != 0 {
t_77 = k_strata_kernel_segments_locate_b6f1ef24_u(v_26.clone(), x_6.clone(), t_9);
{ let __nm_s = t_77;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_78 = __f0.clone();
{ let __nm_s = v_78;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_108 = t_8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_79 = __f0.clone();
t_80 = v_4.f_5.clone();
x_81 = k_strata_kernel_segments_reads_of_21f88d02_u(t_80, v_26);
t_82 = x_81.f_2.clone();
t_83 = k_std_map_entries_72674ccf(t_82);
t_84 = t_8;
t_86 = 0u64;
t_87 = (t_83.len() as u64);
'l_L_88: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = t_83[__nm_ix(t_86)].clone();
t_89 = t_85.f_1.clone();
t_90 = t_85.f_0.clone();
x_91 = k_strata_kernel_state_Record_get_4ef205d7_u(v_79.clone(), t_90);
{ let __nm_s = x_91;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_107 = t_84;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_92 = __f0.clone();
r_107 = t_84;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_93 = __f0.clone();
r_107 = t_84;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_94 = __f0.clone();
r_107 = t_84;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_95 = __f0.clone();
r_107 = t_84;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_96 = __f0.clone();
t_97 = cp_2.f_2.clone();
t_98 = t_89.f_0.clone();
t_99 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_98, v_96.clone())) };
t_100 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_97, t_99);
t_101 = ((t_100) ^ (1u8));
if (t_101) != 0 {
t_102 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_103 = t_89.f_0.clone();
t_104 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_103, v_96)) };
r_105 = k_std_set_insert_cc1161f9_u(t_102, t_84, t_104);
} else {
r_105 = t_84;
}
r_107 = r_105;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_106 = __f0.clone();
r_107 = t_84;
}
_ => {
__nm_trap();
}
}
}
t_84 = r_107;
t_86 = (t_86).wrapping_add(1u64);
}
r_108 = t_84;
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_109 = __f0.clone();
r_110 = t_8;
}
_ => {
__nm_trap();
}
}
}
r_112 = r_110;
} else {
t_111 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_112 = k_std_set_insert_cc1161f9_u(t_111, t_8, x_74);
}
r_113 = r_112;
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
r_113 = t_8;
}
_ => {
__nm_trap();
}
}
}
r_114 = r_113;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_114;
t_10 = (t_10).wrapping_add(1u64);
}
r_115 = k_std_set_elements_51b64cf8(t_8);
}
_ => {
__nm_trap();
}
}
}
return r_115;
}

pub fn k_strata_kernel_segments_overlay_e74f38f0(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_6da49e2a>>| -> Tstrata_types_State { k_strata_kernel_segments_overlay_e74f38f0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State>) };
}

pub fn k_strata_kernel_segments_overlay_e74f38f0_l_0(mut cp_1: Tstrata_types_State, mut a0: Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State {
let mut t_2: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut v_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_6: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_7: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_8: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut t_9: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut t_10: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_15: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_16: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_17: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_18: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_22: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_23: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_24: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_25: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_28: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_29: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_30: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_31: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_32: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_33: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_34: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_35: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_36: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut v_37: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_39: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_41: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_42: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_43: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_44: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_45: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_46: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_47: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_48: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_49: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut x_50: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_52: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_53: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_54: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_55: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_56: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_57: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut t_58: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_59: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_60: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_61: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut v_62: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_63: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_64: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut r_65: Tstrata_types_State = Tstrata_types_State::__nm_zero();
t_2 = cp_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_65 = cp_1;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = cp_1.f_2.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Coverage::C0 => {
r_6 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5;
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
t_8 = Tstd_Tuple2_dcc56c7f { f_0: v_3, f_1: x_7 };
t_9 = t_8;
t_11 = 0u64;
t_12 = (a0.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.segments.overlay");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = a0[__nm_ix(t_11)].clone();
t_14 = t_10.f_1.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_15 = t_10.f_0.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_16 = t_9.f_0.clone();
t_17 = t_9.f_1.clone();
r_36 = Tstd_Tuple2_dcc56c7f { f_0: t_16, f_1: t_17 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_18 = __f0.clone();
x_19 = v_18.f_1.clone();
x_20 = v_18.f_0.clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_22 = t_9.f_1.clone();
t_23 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(x_19.clone(), x_20.clone())) };
x_24 = k_std_set_insert_cc1161f9_u(t_21, t_22, t_23);
t_25 = t_9.f_0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_27 = t_25.f_7.clone();
t_28 = k_std_map_get_c0f25c9a_u(t_26, t_27, x_19.clone());
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_34 = t_25.f_7.clone();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_29 = __f0.clone();
t_30 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_31 = t_25.f_7.clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_33 = k_std_map_remove_de2b604d_u(t_32, v_29, x_20);
r_34 = k_std_map_insert_f262bfb6_u(t_30, t_31, x_19, t_33);
}
_ => {
__nm_trap();
}
}
}
x_35 = Tstrata_types_TenantState { f_7: r_34, ..t_25 };
r_36 = Tstd_Tuple2_dcc56c7f { f_0: x_35, f_1: x_24 };
}
_ => {
__nm_trap();
}
}
}
r_57 = r_36;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_37 = __f0.clone();
x_38 = v_37.f_1.clone();
x_39 = v_37.f_0.clone();
t_40 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_41 = t_9.f_1.clone();
t_42 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(x_38.clone(), x_39.clone())) };
x_43 = k_std_set_insert_cc1161f9_u(t_40, t_41, t_42);
t_44 = t_9.f_0.clone();
t_45 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_46 = t_44.f_7.clone();
t_47 = k_std_map_get_c0f25c9a_u(t_45, t_46, x_38.clone());
{ let __nm_s = t_47;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_49 = k_std_map_empty_cca1c725();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_48 = __f0.clone();
r_49 = v_48;
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
t_51 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_52 = t_44.f_7.clone();
t_53 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_54 = k_std_map_insert_7a9d6b06_u(t_53, x_50, x_39, v_37);
t_55 = k_std_map_insert_f262bfb6_u(t_51, t_52, x_38, t_54);
x_56 = Tstrata_types_TenantState { f_7: t_55, ..t_44 };
r_57 = Tstd_Tuple2_dcc56c7f { f_0: x_56, f_1: x_43 };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_57;
t_11 = (t_11).wrapping_add(1u64);
}
t_58 = cp_1.f_0.clone();
t_59 = t_9.f_0.clone();
t_60 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_59)) };
t_61 = cp_1.f_2.clone();
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstrata_types_Coverage::C0 => {
r_64 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) };
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
v_62 = __f0.clone();
t_63 = t_9.f_1.clone();
r_64 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_63)) };
}
_ => {
__nm_trap();
}
}
}
r_65 = Tstrata_types_State { f_0: t_58, f_1: t_60, f_2: r_64 };
}
_ => {
__nm_trap();
}
}
}
return r_65;
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan> { k_strata_kernel_segments_plan_change_7c6bc03f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>>) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_0(mut cp_299: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan> {
return { let __c0 = cp_299; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_DomainEvent>>| -> Tstrata_kernel_segments_ChangePlan { k_strata_kernel_segments_plan_change_7c6bc03f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_1(mut cp_3: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_12: Tstrata_types_TenantSchema, mut a0: Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan {
let mut x_2: Arc<Vec<Tstd_Tuple2_6da49e2a>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_6: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_7: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_8: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut x_13: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_14: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_16: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_17: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_18: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_23: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_24: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_26: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_27: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_29: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_30: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_31: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_35: u8 = 0u8;
let mut t_36: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_37: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_40: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_41: u8 = 0u8;
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_53: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_54: u8 = 0u8;
let mut r_55: u8 = 0u8;
let mut r_56: u8 = 0u8;
let mut t_57: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_58: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_59: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_60: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_61: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_62: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_64: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_65: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_66: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_67: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_68: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_69: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_70: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_71: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_72: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_73: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_75: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_76: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_77: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_78: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_80: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_81: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_82: u8 = 0u8;
let mut r_83: u8 = 0u8;
let mut x_84: u8 = 0u8;
let mut t_85: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_86: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_87: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_88: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_89: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_90: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_91: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_92: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_93: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_94: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_95: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_96: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_98: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_99: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_100: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_101: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_102: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_103: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_104: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_105: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_106: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_107: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_108: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_109: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_110: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_111: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_112: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_113: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_114: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_115: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_116: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_117: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_118: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_119: u8 = 0u8;
let mut r_120: u8 = 0u8;
let mut x_121: u8 = 0u8;
let mut t_122: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_123: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_124: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_125: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_126: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_127: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_128: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_129: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_130: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_131: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_132: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_133: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_135: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_136: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_137: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_138: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_139: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_140: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_141: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_142: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_143: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_144: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_145: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_146: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_147: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_149: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_150: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_151: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_152: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_153: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_154: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_155: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_156: u8 = 0u8;
let mut r_157: u8 = 0u8;
let mut x_158: u8 = 0u8;
let mut t_159: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_160: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_161: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_162: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_163: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_164: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_165: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_166: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_167: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_168: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_169: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_170: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_171: u64 = 0u64;
let mut t_172: u64 = 0u64;
let mut t_174: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_175: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_176: u8 = 0u8;
let mut t_180: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_181: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_182: u8 = 0u8;
let mut t_183: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_184: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_185: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_186: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_187: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_188: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_189: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_190: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_191: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_192: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_193: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_194: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_195: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_196: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_197: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_198: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_199: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_200: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_201: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_202: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_203: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_204: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_205: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_206: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_207: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_208: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_209: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_210: u64 = 0u64;
let mut t_211: u64 = 0u64;
let mut t_213: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_214: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_215: u8 = 0u8;
let mut t_219: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_220: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_221: u8 = 0u8;
let mut t_222: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_223: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_224: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_225: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_226: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_227: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_228: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_229: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_230: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_231: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_232: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut x_233: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_234: u8 = 0u8;
let mut t_235: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_236: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_237: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_238: u64 = 0u64;
let mut t_239: u64 = 0u64;
let mut t_241: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut v_242: Arc<str> = Arc::<str>::from("");
let mut v_243: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_244: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_245: u64 = 0u64;
let mut v_246: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_247: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_248: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_249: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_250: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_251: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_252: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_253: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_254: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_255: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_256: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_257: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_258: Arc<str> = Arc::<str>::from("");
let mut v_259: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_260: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_261: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_262: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_263: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_264: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_265: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_266: u64 = 0u64;
let mut v_267: Arc<str> = Arc::<str>::from("");
let mut r_268: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_269: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_270: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_271: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_272: u64 = 0u64;
let mut t_273: u64 = 0u64;
let mut t_278: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut t_279: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_280: u8 = 0u8;
let mut t_281: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_282: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_283: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_284: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_285: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_286: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_287: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_288: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_289: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_290: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_291: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_292: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_293: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_294: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_295: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>);
let mut t_296: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_297: Tstd_Set_20622254 = Tstd_Set_20622254::__nm_zero();
let mut t_298: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
x_2 = k_strata_kernel_segments_changes_14599c0f(a0.clone());
t_4 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_5 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
t_6 = Tstd_Tuple2_a9e8399a { f_0: t_4, f_1: t_5 };
t_7 = t_6;
t_9 = 0u64;
t_10 = (cp_3.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = cp_3[__nm_ix(t_9)].clone();
x_13 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_12.clone(), t_8.clone());
t_14 = k_std_set_empty_1d526e9c();
t_15 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
t_16 = Tstd_Tuple2_8a3fb8e3 { f_0: t_14, f_1: t_15 };
t_17 = t_16;
t_19 = 0u64;
t_20 = (x_2.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = x_2[__nm_ix(t_19)].clone();
t_22 = t_18.f_0.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_23 = t_18.f_1.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_26 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_24 = __f0.clone();
t_25 = v_24.f_1.clone();
r_26 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_25)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_26;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_27 = __f0.clone();
t_28 = v_27.f_1.clone();
r_29 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_28)) };
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
{ let __nm_s = x_30;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_31 = t_17.f_0.clone();
t_32 = t_17.f_1.clone();
r_232 = Tstd_Tuple2_8a3fb8e3 { f_0: t_31, f_1: t_32 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_33 = __f0.clone();
t_34 = t_8.f_2.clone();
t_35 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_33.clone(), t_34);
if (t_35) != 0 {
t_36 = t_18.f_0.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_56 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_37 = __f0.clone();
t_38 = t_18.f_1.clone();
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_55 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_39 = __f0.clone();
x_40 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_37, v_39);
t_41 = x_13.f_1.clone();
t_52 = { let __c0 = t_8.f_9.clone(); let __c1 = x_13.f_0.clone(); let __c2 = x_13.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_42(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_53 = k_std_set_elements_78e553b6(x_40);
t_54 = k_std_array_any_5fb98682_u(t_52, t_53);
r_55 = ((t_41) | (t_54));
}
_ => {
__nm_trap();
}
}
}
r_56 = r_55;
}
_ => {
__nm_trap();
}
}
}
if (r_56) != 0 {
t_57 = t_18.f_0.clone();
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_58 = t_18.f_1.clone();
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_70 = t_17.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_59 = __f0.clone();
t_60 = t_8.f_9.clone();
t_61 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_59.clone(), t_60);
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_69 = t_17.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_62 = __f0.clone();
t_63 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_64 = t_17.f_0.clone();
t_65 = t_8.f_0.clone();
t_66 = v_59.f_0.clone();
t_67 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_66)) };
t_68 = Tstrata_kernel_segments_Target { f_0: t_65, f_1: v_62, f_2: t_67 };
r_69 = k_std_set_insert_4f68949e_u(t_63, t_64, t_68);
}
_ => {
__nm_trap();
}
}
}
r_70 = r_69;
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
t_72 = t_18.f_0.clone();
{ let __nm_s = t_72;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_91 = x_71;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_73 = __f0.clone();
t_74 = t_8.f_9.clone();
t_75 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_73, t_74);
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_90 = x_71;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_76 = __f0.clone();
t_77 = t_18.f_1.clone();
{ let __nm_s = t_77;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_83 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_78 = __f0.clone();
t_79 = t_8.f_9.clone();
t_80 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_78, t_79);
{ let __nm_s = t_80;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_82 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_81 = __f0.clone();
r_82 = k_strata_types_PrincipalId_eq_f32e258b_u(v_81, v_76.clone());
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
}
_ => {
__nm_trap();
}
}
}
x_84 = r_83;
if (x_84) != 0 {
r_89 = x_71;
} else {
t_85 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_86 = t_8.f_0.clone();
t_87 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_88 = Tstrata_kernel_segments_Target { f_0: t_86, f_1: v_76, f_2: t_87 };
r_89 = k_std_set_insert_4f68949e_u(t_85, x_71, t_88);
}
r_90 = r_89;
}
_ => {
__nm_trap();
}
}
}
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
t_92 = t_17.f_1.clone();
r_191 = Tstd_Tuple2_8a3fb8e3 { f_0: r_91, f_1: t_92 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_93 = __f0.clone();
t_94 = t_18.f_1.clone();
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_95 = t_18.f_1.clone();
{ let __nm_s = t_95;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_107 = t_17.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_96 = __f0.clone();
t_97 = t_8.f_9.clone();
t_98 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_96.clone(), t_97);
{ let __nm_s = t_98;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_106 = t_17.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_99 = __f0.clone();
t_100 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_101 = t_17.f_0.clone();
t_102 = t_8.f_0.clone();
t_103 = v_96.f_0.clone();
t_104 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_103)) };
t_105 = Tstrata_kernel_segments_Target { f_0: t_102, f_1: v_99, f_2: t_104 };
r_106 = k_std_set_insert_4f68949e_u(t_100, t_101, t_105);
}
_ => {
__nm_trap();
}
}
}
r_107 = r_106;
}
_ => {
__nm_trap();
}
}
}
x_108 = r_107;
t_109 = t_18.f_0.clone();
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_128 = x_108;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_110 = __f0.clone();
t_111 = t_8.f_9.clone();
t_112 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_110, t_111);
{ let __nm_s = t_112;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_127 = x_108;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_113 = __f0.clone();
t_114 = t_18.f_1.clone();
{ let __nm_s = t_114;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_120 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_115 = __f0.clone();
t_116 = t_8.f_9.clone();
t_117 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_115, t_116);
{ let __nm_s = t_117;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_119 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_118 = __f0.clone();
r_119 = k_strata_types_PrincipalId_eq_f32e258b_u(v_118, v_113.clone());
}
_ => {
__nm_trap();
}
}
}
r_120 = r_119;
}
_ => {
__nm_trap();
}
}
}
x_121 = r_120;
if (x_121) != 0 {
r_126 = x_108;
} else {
t_122 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_123 = t_8.f_0.clone();
t_124 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_125 = Tstrata_kernel_segments_Target { f_0: t_123, f_1: v_113, f_2: t_124 };
r_126 = k_std_set_insert_4f68949e_u(t_122, x_108, t_125);
}
r_127 = r_126;
}
_ => {
__nm_trap();
}
}
}
r_128 = r_127;
}
_ => {
__nm_trap();
}
}
}
t_129 = t_17.f_1.clone();
r_190 = Tstd_Tuple2_8a3fb8e3 { f_0: r_128, f_1: t_129 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_130 = __f0.clone();
x_131 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_93, v_130.clone());
t_132 = t_18.f_1.clone();
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_144 = t_17.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_133 = __f0.clone();
t_134 = t_8.f_9.clone();
t_135 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_133.clone(), t_134);
{ let __nm_s = t_135;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_143 = t_17.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_136 = __f0.clone();
t_137 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_138 = t_17.f_0.clone();
t_139 = t_8.f_0.clone();
t_140 = v_133.f_0.clone();
t_141 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_140)) };
t_142 = Tstrata_kernel_segments_Target { f_0: t_139, f_1: v_136, f_2: t_141 };
r_143 = k_std_set_insert_4f68949e_u(t_137, t_138, t_142);
}
_ => {
__nm_trap();
}
}
}
r_144 = r_143;
}
_ => {
__nm_trap();
}
}
}
x_145 = r_144;
t_146 = t_18.f_0.clone();
{ let __nm_s = t_146;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_165 = x_145;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_147 = __f0.clone();
t_148 = t_8.f_9.clone();
t_149 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_147, t_148);
{ let __nm_s = t_149;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_164 = x_145;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_150 = __f0.clone();
t_151 = t_18.f_1.clone();
{ let __nm_s = t_151;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_157 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_152 = __f0.clone();
t_153 = t_8.f_9.clone();
t_154 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_152, t_153);
{ let __nm_s = t_154;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_156 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_155 = __f0.clone();
r_156 = k_strata_types_PrincipalId_eq_f32e258b_u(v_155, v_150.clone());
}
_ => {
__nm_trap();
}
}
}
r_157 = r_156;
}
_ => {
__nm_trap();
}
}
}
x_158 = r_157;
if (x_158) != 0 {
r_163 = x_145;
} else {
t_159 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_160 = t_8.f_0.clone();
t_161 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_162 = Tstrata_kernel_segments_Target { f_0: t_160, f_1: v_150, f_2: t_161 };
r_163 = k_std_set_insert_4f68949e_u(t_159, x_145, t_162);
}
r_164 = r_163;
}
_ => {
__nm_trap();
}
}
}
r_165 = r_164;
}
_ => {
__nm_trap();
}
}
}
t_166 = x_13.f_2.clone();
t_167 = k_std_map_entries_72674ccf(t_166);
t_168 = t_17.f_1.clone();
t_169 = t_168;
t_171 = 0u64;
t_172 = (t_167.len() as u64);
'l_L_173: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_171) >= (t_172)) as u8)) != 0 {
break 'l_L_173;
} else {
}
t_170 = t_167[__nm_ix(t_171)].clone();
t_174 = t_170.f_1.clone();
t_175 = t_174.f_0.clone();
t_176 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_175, v_33.clone());
if (t_176) != 0 {
t_180 = { let __c0 = t_174.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_177(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_181 = k_std_set_elements_78e553b6(x_131.clone());
t_182 = k_std_array_any_5fb98682_u(t_180, t_181);
if (t_182) != 0 {
t_183 = t_8.f_0.clone();
t_184 = t_8.f_2.clone();
t_185 = t_170.f_0.clone();
t_186 = v_130.f_0.clone();
t_187 = Tstrata_kernel_segments_Referencing { f_0: t_183, f_1: t_184, f_2: t_185, f_3: t_186 };
r_188 = { let mut __t = t_169; let __v = t_187; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_188 = t_169;
}
r_189 = r_188;
} else {
r_189 = t_169;
}
t_169 = r_189;
t_171 = (t_171).wrapping_add(1u64);
}
r_190 = Tstd_Tuple2_8a3fb8e3 { f_0: r_165, f_1: t_169 };
}
_ => {
__nm_trap();
}
}
}
r_191 = r_190;
}
_ => {
__nm_trap();
}
}
}
r_194 = r_191;
} else {
t_192 = t_17.f_0.clone();
t_193 = t_17.f_1.clone();
r_194 = Tstd_Tuple2_8a3fb8e3 { f_0: t_192, f_1: t_193 };
}
r_231 = r_194;
} else {
t_195 = t_18.f_0.clone();
{ let __nm_s = t_195;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_196 = t_17.f_0.clone();
t_197 = t_17.f_1.clone();
r_230 = Tstd_Tuple2_8a3fb8e3 { f_0: t_196, f_1: t_197 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_198 = __f0.clone();
t_199 = t_18.f_1.clone();
{ let __nm_s = t_199;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_200 = t_17.f_0.clone();
t_201 = t_17.f_1.clone();
r_229 = Tstd_Tuple2_8a3fb8e3 { f_0: t_200, f_1: t_201 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_202 = __f0.clone();
x_203 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_198, v_202.clone());
t_204 = t_17.f_0.clone();
t_205 = x_13.f_2.clone();
t_206 = k_std_map_entries_72674ccf(t_205);
t_207 = t_17.f_1.clone();
t_208 = t_207;
t_210 = 0u64;
t_211 = (t_206.len() as u64);
'l_L_212: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_210) >= (t_211)) as u8)) != 0 {
break 'l_L_212;
} else {
}
t_209 = t_206[__nm_ix(t_210)].clone();
t_213 = t_209.f_1.clone();
t_214 = t_213.f_0.clone();
t_215 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_214, v_33.clone());
if (t_215) != 0 {
t_219 = { let __c0 = t_213.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_216(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_220 = k_std_set_elements_78e553b6(x_203.clone());
t_221 = k_std_array_any_5fb98682_u(t_219, t_220);
if (t_221) != 0 {
t_222 = t_8.f_0.clone();
t_223 = t_8.f_2.clone();
t_224 = t_209.f_0.clone();
t_225 = v_202.f_0.clone();
t_226 = Tstrata_kernel_segments_Referencing { f_0: t_222, f_1: t_223, f_2: t_224, f_3: t_225 };
r_227 = { let mut __t = t_208; let __v = t_226; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_227 = t_208;
}
r_228 = r_227;
} else {
r_228 = t_208;
}
t_208 = r_228;
t_210 = (t_210).wrapping_add(1u64);
}
r_229 = Tstd_Tuple2_8a3fb8e3 { f_0: t_204, f_1: t_208 };
}
_ => {
__nm_trap();
}
}
}
r_230 = r_229;
}
_ => {
__nm_trap();
}
}
}
r_231 = r_230;
}
r_232 = r_231;
}
_ => {
__nm_trap();
}
}
}
t_17 = r_232;
t_19 = (t_19).wrapping_add(1u64);
}
x_233 = t_17;
t_234 = x_13.f_4.clone();
if (t_234) != 0 {
t_235 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_236 = t_235;
t_238 = 0u64;
t_239 = (a0.len() as u64);
'l_L_240: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_238) >= (t_239)) as u8)) != 0 {
break 'l_L_240;
} else {
}
t_237 = a0[__nm_ix(t_238)].clone();
t_241 = t_237.f_6.clone();
{ let __nm_s = t_241;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_242 = __f0.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_243 = __f0.clone();
v_244 = __f1.clone();
v_245 = __f2.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_246 = __f0.clone();
v_247 = __f1.clone();
r_268 = { let mut __t = t_236; let __v = v_246; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_248 = __f0.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_249 = __f0.clone();
v_250 = __f1.clone();
v_251 = __f2.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_252 = __f0.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_253 = __f0.clone();
v_254 = __f1.clone();
v_255 = __f2.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_256 = __f0.clone();
v_257 = __f1.clone();
v_258 = __f2.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_259 = __f0.clone();
v_260 = __f1.clone();
v_261 = __f2.clone();
v_262 = __f3.clone();
v_263 = __f4.clone();
v_264 = __f5.clone();
v_265 = __f6.clone();
v_266 = __f7.clone();
v_267 = __f8.clone();
r_268 = t_236;
}
_ => {
__nm_trap();
}
}
}
t_236 = r_268;
t_238 = (t_238).wrapping_add(1u64);
}
t_269 = x_233.f_0.clone();
t_270 = t_269;
t_272 = 0u64;
t_273 = (t_236.len() as u64);
'l_L_274: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_272) >= (t_273)) as u8)) != 0 {
break 'l_L_274;
} else {
}
t_271 = t_236[__nm_ix(t_272)].clone();
t_278 = { let __c0 = t_271.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_275(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
t_279 = k_std_set_elements_c3cea6e8(t_270.clone());
t_280 = k_std_array_any_4deb9a73_u(t_278, t_279);
if (t_280) != 0 {
r_285 = t_270;
} else {
t_281 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_282 = t_8.f_0.clone();
t_283 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
t_284 = Tstrata_kernel_segments_Target { f_0: t_282, f_1: t_271, f_2: t_283 };
r_285 = k_std_set_insert_4f68949e_u(t_281, t_270, t_284);
}
t_270 = r_285;
t_272 = (t_272).wrapping_add(1u64);
}
r_286 = t_270;
} else {
r_286 = x_233.f_0.clone();
}
x_287 = r_286;
x_288 = k_std_set_elements_c3cea6e8(x_287);
t_289 = t_7.f_0.clone();
t_290 = k_std_array_concat_85ba4464_u(t_289, x_288);
t_291 = t_7.f_1.clone();
t_292 = x_233.f_1.clone();
t_293 = k_std_array_concat_5dae7524_u(t_291, t_292);
t_7 = Tstd_Tuple2_a9e8399a { f_0: t_290, f_1: t_293 };
t_9 = (t_9).wrapping_add(1u64);
}
t_294 = t_7.f_0.clone();
t_295 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { k_strata_kernel_segments_Referencing_cmp_d4c5d6d4(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>) };
t_296 = t_7.f_1.clone();
t_297 = k_std_set_of_array_dfdbf636_u(t_295, t_296);
t_298 = k_std_set_elements_605ceef8(t_297);
return Tstrata_kernel_segments_ChangePlan { f_0: t_294, f_1: t_298 };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_177(mut cp_179: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_178: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_178 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_178, cp_179, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_216(mut cp_218: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_217: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_217 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_217, cp_218, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_275(mut cp_277: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
let mut t_276: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_276 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_276, cp_277);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_42(mut cp_43: Tstrata_types_FieldId, mut cp_46: Tstd_Set_9f8c6afd, mut cp_49: Tstd_Map_2a33b0c7, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_44: u8 = 0u8;
let mut t_45: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_47: u8 = 0u8;
let mut t_48: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_50: u8 = 0u8;
let mut t_51: u8 = 0u8;
t_44 = k_strata_types_FieldId_eq_929a38f5_u(a0.clone(), cp_43);
t_45 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_47 = k_std_set_has_f402d93c_u(t_45, cp_46, a0.clone());
t_48 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_50 = k_std_map_has_8cbd1594_u(t_48, cp_49, a0);
t_51 = ((t_47) | (t_50));
return ((t_44) | (t_51));
}

pub fn k_strata_kernel_segments_preview_d431df6f(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>> { k_strata_kernel_segments_preview_d431df6f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_0(mut cp_98: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>> {
return { let __c0 = cp_98; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>> { k_strata_kernel_segments_preview_d431df6f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_1(mut cp_96: Tstrata_types_State, mut cp_97: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>> {
return { let __c0 = a0; let __c1 = cp_96; let __c2 = cp_97; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>> { k_strata_kernel_segments_preview_d431df6f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_2(mut cp_93: Tstrata_kernel_segments_Segment, mut cp_94: Tstrata_types_State, mut cp_95: Tstrata_types_Principal, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>> {
return { let __c0 = cp_93; let __c1 = cp_94; let __c2 = a0; let __c3 = cp_95; (Arc::new(move |_a0: u32| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d> { k_strata_kernel_segments_preview_d431df6f_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_3(mut cp_89: Tstrata_kernel_segments_Segment, mut cp_90: Tstrata_types_State, mut cp_91: Arc<Vec<Tstrata_types_Record>>, mut cp_92: Tstrata_types_Principal, mut a0: u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d> {
return { let __c0 = cp_89; let __c1 = cp_90; let __c2 = a0; let __c3 = cp_91; let __c4 = cp_92; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_81a8c75d { k_strata_kernel_segments_preview_d431df6f_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_4(mut cp_5: Tstrata_kernel_segments_Segment, mut cp_6: Tstrata_types_State, mut cp_13: u32, mut cp_21: Arc<Vec<Tstrata_types_Record>>, mut cp_37: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d {
let mut t_7: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_12: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u32 = 0u32;
let mut t_16: u8 = 0u8;
let mut r_17: u32 = 0u32;
let mut r_18: u32 = 0u32;
let mut x_19: u32 = 0u32;
let mut x_20: Big = Big::default();
let mut x_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut r_24: Big = Big::default();
let mut x_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut x_28: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_29: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_30: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_31: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_32: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut v_36: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_38: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_39: u8 = 0u8;
let mut t_40: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_41: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_42: u32 = 0u32;
let mut t_43: u32 = 0u32;
let mut t_44: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut v_45: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_46: u32 = 0u32;
let mut x_47: u32 = 0u32;
let mut t_48: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_49: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_50: u8 = 0u8;
let mut t_51: u32 = 0u32;
let mut t_52: u32 = 0u32;
let mut t_53: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_54: u32 = 0u32;
let mut t_55: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_56: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_58: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_59: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_60: u8 = 0u8;
let mut t_61: u32 = 0u32;
let mut t_62: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_63: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_64: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_65: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_66: u32 = 0u32;
let mut t_67: u32 = 0u32;
let mut t_68: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_69: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_70: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_71: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_73: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_74: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_75: u32 = 0u32;
let mut t_76: u32 = 0u32;
let mut t_77: Tstrata_types_SegmentPreview = Tstrata_types_SegmentPreview::__nm_zero();
let mut t_78: u8 = 0u8;
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_83: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_84: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_85: Tstd_Tuple2_2e484fb6 = Tstd_Tuple2_2e484fb6::__nm_zero();
let mut v_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_87: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
let mut r_88: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
t_7 = cp_6.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_8 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_9 = k_strata_kernel_intent_DomainError_new_996df661_u(t_8, Arc::<str>::from("no such tenant"));
r_88 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(t_9)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_10 = __f0.clone();
t_11 = cp_6.f_2.clone();
x_12 = Tstrata_kernel_rules_Lookup { f_0: v_10, f_1: t_11 };
t_14 = (((cp_13) < (1u32)) as u8);
if (t_14) != 0 {
r_18 = 1u32;
} else {
t_15 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
t_16 = (((t_15) < (cp_13)) as u8);
if (t_16) != 0 {
r_17 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
} else {
r_17 = cp_13;
}
r_18 = r_17;
}
x_19 = r_18;
x_20 = __nm_bofu(((x_19) as u128));
x_22 = __nm_bofu((((cp_21.len() as u64)) as u128));
t_23 = __nm_blt(x_20.clone(), x_22.clone());
if (t_23) != 0 {
r_24 = x_20.clone();
} else {
r_24 = x_22.clone();
}
x_25 = r_24;
t_26 = Big::S(0i64);
t_27 = __nm_bofu((((cp_21.len() as u64)) as u128));
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (((__nm_blt(x_25.clone(), Big::S(0i64))) | (((__nm_blt(t_27.clone(), t_26.clone())) | (__nm_blt(__nm_bsub(t_27.clone(), t_26.clone()), x_25.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_28 = __nm_arr_slice("strata.kernel.segments.preview", cp_21.clone(), ((__nm_btos(t_26)) as u64), ((__nm_btos(x_25)) as u64));
t_29 = Tstd_Tuple2_135984bc { f_0: 0u32, f_1: 0u32 };
t_30 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_29)) };
t_31 = t_30;
t_33 = 0u64;
t_34 = (x_28.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.segments.preview");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = x_28[__nm_ix(t_33)].clone();
{ let __nm_s = t_31.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_36 = __f0.clone();
t_38 = k_strata_kernel_read_visible_in_a16c2a52_u(x_12.clone(), cp_37.clone(), t_32.clone(), a0.clone());
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_39 = __f0.clone();
if (v_39) != 0 {
t_40 = cp_5.f_9.clone();
t_41 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_32.clone(), t_40);
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_42 = v_36.f_0.clone();
t_43 = v_36.f_1.clone();
t_44 = Tstd_Tuple2_135984bc { f_0: t_42, f_1: t_43 };
r_65 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_44)) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_45 = __f0.clone();
t_46 = v_36.f_1.clone();
x_47 = (t_46).wrapping_add(1u32);
t_48 = k_strata_kernel_segments_evaluate_4531040b_u(cp_5.clone(), cp_6.clone(), t_32, v_45, a0.clone());
{ let __nm_s = t_48;
match &*__nm_s.v {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_49 = __f0.clone();
t_50 = v_49.f_0.clone();
if (t_50) != 0 {
t_51 = v_36.f_0.clone();
t_52 = (t_51).wrapping_add(1u32);
t_53 = Tstd_Tuple2_135984bc { f_0: t_52, f_1: x_47 };
r_56 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_53)) };
} else {
t_54 = v_36.f_0.clone();
t_55 = Tstd_Tuple2_135984bc { f_0: t_54, f_1: x_47 };
r_56 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_55)) };
}
r_64 = r_56;
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_57 = __f0.clone();
t_58 = v_57.f_0.clone();
t_59 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_60 = k_strata_types_ErrorKind_eq_2f326402_u(t_58, t_59);
if (t_60) != 0 {
t_61 = v_36.f_0.clone();
t_62 = Tstd_Tuple2_135984bc { f_0: t_61, f_1: x_47 };
r_63 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_62)) };
} else {
r_63 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_57)) };
}
r_64 = r_63;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
r_69 = r_65;
} else {
t_66 = v_36.f_0.clone();
t_67 = v_36.f_1.clone();
t_68 = Tstd_Tuple2_135984bc { f_0: t_66, f_1: t_67 };
r_69 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_68)) };
}
r_71 = r_69;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_70 = __f0.clone();
r_71 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_70)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_72 = __f0.clone();
r_73 = t_31;
}
_ => {
__nm_trap();
}
}
}
t_31 = r_73;
t_33 = (t_33).wrapping_add(1u64);
}
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_74 = __f0.clone();
t_75 = v_74.f_0.clone();
t_76 = v_74.f_1.clone();
t_77 = Tstrata_types_SegmentPreview { f_0: t_75, f_1: t_76 };
t_78 = __nm_blt(x_20.clone(), x_22);
if (t_78) != 0 {
t_79 = Big::S(1i64);
t_80 = __nm_bsub(x_20, t_79);
t_81 = __nm_bofu((((cp_21.len() as u64)) as u128));
if (((__nm_blt(t_80.clone(), Big::S(0i64))) | (__nm_ble(t_81, t_80.clone())))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_82 = cp_21[__nm_ix(((__nm_btos(t_80)) as u64))].clone();
t_83 = t_82.f_0.clone();
r_84 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_83)) };
} else {
r_84 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
t_85 = Tstd_Tuple2_2e484fb6 { f_0: t_77, f_1: r_84 };
r_87 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C0(t_85)) };
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_86 = __f0.clone();
r_87 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(v_86)) };
}
_ => {
__nm_trap();
}
}
}
r_88 = r_87;
}
_ => {
__nm_trap();
}
}
}
return r_88;
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_segments_record_needs_61eed0a7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_l_0(mut cp_22: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_22; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_segments_record_needs_61eed0a7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_l_1(mut cp_3: Tstrata_kernel_segments_Segment, mut cp_5: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_17: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_18: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_19: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_21: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
t_2 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_4 = { let mut __t = t_2; let __v = cp_3.clone(); __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
t_6 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_7 = t_6;
t_9 = 0u64;
t_10 = (a0.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.record_needs");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a0[__nm_ix(t_9)].clone();
t_12 = cp_3.f_9.clone();
t_13 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_8.clone(), t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_21 = t_7;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_14 = __f0.clone();
t_15 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_16 = cp_3.f_0.clone();
t_17 = t_8.f_0.clone();
t_18 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_17)) };
t_19 = Tstrata_kernel_segments_Target { f_0: t_16, f_1: v_14, f_2: t_18 };
t_20 = { let mut __t = t_15; let __v = t_19; __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
r_21 = k_std_array_concat_85ba4464_u(t_7, t_20);
}
_ => {
__nm_trap();
}
}
}
t_7 = r_21;
t_9 = (t_9).wrapping_add(1u64);
}
return k_strata_kernel_segments_needs_for_3c15394f_u(t_4, cp_5, t_7);
}

pub fn k_strata_kernel_segments_remove_68458c0f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>> { k_strata_kernel_segments_remove_68458c0f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_0(mut cp_50: Tstrata_types_TenantState, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>> {
return { let __c0 = cp_50; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef> { k_strata_kernel_segments_remove_68458c0f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_1(mut cp_48: Tstrata_types_TenantState, mut cp_49: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef> {
return { let __c0 = cp_48; let __c1 = cp_49; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_f114a8ef { k_strata_kernel_segments_remove_68458c0f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_10: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_18: Tstrata_types_SegmentId, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef {
let mut t_4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_7: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_8: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_9: u8 = 0u8;
let mut t_11: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_12: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_13: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_19: u8 = 0u8;
let mut r_20: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_21: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_22: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_23: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_24: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_28: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_31: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_43: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_44: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut r_45: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
t_4 = a0.f_1.clone();
t_5 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_6 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_7 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_3, t_4, t_5, t_6);
t_8 = t_7.f_0.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_9 = __f0.clone();
t_11 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_12 = t_11;
t_14 = 0u64;
t_15 = (cp_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.segments.remove");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = cp_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_17 = t_13.f_0.clone();
t_19 = k_strata_types_SegmentId_eq_70eafeff_u(t_17, cp_18.clone());
if (t_19) != 0 {
r_20 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_13)) };
} else {
r_20 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_22 = r_20;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_21 = __f0.clone();
r_22 = t_12;
}
_ => {
__nm_trap();
}
}
}
t_12 = r_22;
t_14 = (t_14).wrapping_add(1u64);
}
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_23 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_24 = cp_18.f_0.clone();
t_25 = t_24.f_0.clone();
t_26 = __nm_cat(&*(Arc::<str>::from("no segment ")), &*(t_25));
t_27 = k_strata_kernel_intent_DomainError_new_996df661_u(t_23, t_26);
r_45 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(t_27)) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_28 = __f0.clone();
t_29 = v_28.f_4.clone();
t_30 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_29)) };
t_31 = k_std_map_singleton_ba3275ef_u(cp_18.clone(), t_30);
t_32 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_33 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_34 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_35 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_36 = { let mut __t = t_35; let __v = cp_18; __nm_push("strata.kernel.segments.remove", &mut __t, __v); __t };
t_37 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_38 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_39 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_40 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_41 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_42 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_43 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
t_44 = Tstrata_kernel_segments_SegmentWrite { f_0: t_31, f_1: t_32, f_2: t_33, f_3: t_34, f_4: t_36, f_5: t_37, f_6: t_38, f_7: t_39, f_8: t_40, f_9: t_41, f_10: t_42, f_11: t_43 };
r_45 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C0(t_44)) };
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
r_47 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
return r_47;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>> { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>>>) };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_0(mut cp_120: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>> {
return { let __c0 = cp_120; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<Vec<Arc<str>>> { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>>) };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1(mut cp_2: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_9: Tstrata_types_TenantSchema, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>> {
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_10: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_11: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_12: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_13: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_18: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_25: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_27: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_36: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut t_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut t_46: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_47: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_49: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_52: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_53: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_54: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_55: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_56: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_57: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_59: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_61: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_62: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_63: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_64: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut v_76: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_77: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_78: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut r_92: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_93: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_94: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: u8 = 0u8;
let mut t_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_101: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
let mut v_102: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut v_103: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_105: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: u64 = 0u64;
let mut t_108: u64 = 0u64;
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut r_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_116: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_117: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_118: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_119: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_3 = Arc::new(Vec::<Arc<str>>::new());
t_4 = t_3;
t_6 = 0u64;
t_7 = (cp_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = cp_2[__nm_ix(t_6)].clone();
t_10 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_9.clone(), t_5.clone());
t_11 = t_10.f_2.clone();
t_12 = k_std_map_values_3b09f76e(t_11);
t_13 = t_10.f_0.clone();
t_14 = k_std_set_elements_78e553b6(t_13);
t_17 = { let __c0 = t_5.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_15(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_18 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_19 = 0u64;
t_20 = (t_14.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
{ let __v = (&*(t_17.clone()))(t_14[__nm_ix(t_19)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_18, __v); }
t_19 = (t_19).wrapping_add(1u64);
}
t_22 = t_5.f_2.clone();
t_23 = t_5.f_9.clone();
t_24 = Tstd_Tuple2_8f02d251 { f_0: t_22, f_1: t_23 };
t_25 = { let mut __t = t_18; let __v = t_24; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
t_26 = t_25;
t_28 = 0u64;
t_29 = (t_12.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_12[__nm_ix(t_28)].clone();
t_31 = t_27.f_1.clone();
t_32 = k_std_set_elements_78e553b6(t_31);
t_35 = { let __c0 = t_27.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_33(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_36 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_37 = 0u64;
t_38 = (t_32.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
{ let __v = (&*(t_35.clone()))(t_32[__nm_ix(t_37)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_36, __v); }
t_37 = (t_37).wrapping_add(1u64);
}
t_26 = k_std_array_concat_b1c4d4b8_u(t_26, t_36);
t_28 = (t_28).wrapping_add(1u64);
}
t_40 = Arc::new(Vec::<Arc<str>>::new());
t_41 = t_40;
t_43 = 0u64;
t_44 = (t_26.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = t_26[__nm_ix(t_43)].clone();
t_46 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_47 = cp_9.f_1.clone();
t_48 = t_42.f_0.clone();
t_49 = k_std_map_get_72d7be2b_u(t_46, t_47, t_48);
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_54 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_50 = __f0.clone();
t_51 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_52 = v_50.f_2.clone();
t_53 = t_42.f_1.clone();
r_54 = k_std_map_get_57f6cd71_u(t_51, t_52, t_53);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_54;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_94 = t_41;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_55 = __f0.clone();
t_56 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_57 = a0.f_1.clone();
t_58 = t_42.f_0.clone();
t_59 = k_std_map_get_72d7be2b_u(t_56, t_57, t_58);
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_64 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_60 = __f0.clone();
t_61 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_62 = v_60.f_2.clone();
t_63 = t_42.f_1.clone();
r_64 = k_std_map_get_57f6cd71_u(t_61, t_62, t_63);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_64;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_65 = t_5.f_1.clone();
t_66 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_65));
t_67 = __nm_cat(&*(t_66), &*(Arc::<str>::from(" names ")));
t_68 = t_42.f_0.clone();
t_69 = t_68.f_0.clone();
t_70 = __nm_cat(&*(t_67), &*(t_69));
t_71 = __nm_cat(&*(t_70), &*(Arc::<str>::from(".")));
t_72 = t_42.f_1.clone();
t_73 = t_72.f_0.clone();
t_74 = __nm_cat(&*(t_71), &*(t_73));
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from(", which the change removes (SEG-006)")));
r_93 = { let mut __t = t_41; let __v = t_75; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_76 = __f0.clone();
t_77 = v_55.f_2.clone();
t_78 = v_76.f_2.clone();
t_79 = k_strata_types_FieldType_eq_ed28b960_u(t_77, t_78);
t_80 = ((t_79) ^ (1u8));
if (t_80) != 0 {
t_81 = t_5.f_1.clone();
t_82 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_81));
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(" names ")));
t_84 = t_42.f_0.clone();
t_85 = t_84.f_0.clone();
t_86 = __nm_cat(&*(t_83), &*(t_85));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(".")));
t_88 = t_42.f_1.clone();
t_89 = t_88.f_0.clone();
t_90 = __nm_cat(&*(t_87), &*(t_89));
t_91 = __nm_cat(&*(t_90), &*(Arc::<str>::from(", which the change retypes (SEG-006)")));
r_92 = { let mut __t = t_41; let __v = t_91; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
} else {
r_92 = t_41;
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
r_94 = r_93;
}
_ => {
__nm_trap();
}
}
}
t_41 = r_94;
t_43 = (t_43).wrapping_add(1u64);
}
x_95 = t_41;
t_96 = __nm_bofu((((x_95.len() as u64)) as u128));
t_97 = Big::S(0i64);
t_98 = __nm_beq(t_96, t_97);
if (t_98) != 0 {
t_99 = t_5.f_2.clone();
t_100 = t_5.f_3.clone();
t_101 = k_strata_kernel_segments_analyze_3fa0f092_u(a0.clone(), t_99, t_100);
{ let __nm_s = t_101;
match &*__nm_s.v {
__nm_Tstrata_types_Result_971ee488::C0(__f0) => {
v_102 = __f0.clone();
r_115 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_Result_971ee488::C1(__f0) => {
v_103 = __f0.clone();
t_104 = Arc::new(Vec::<Arc<str>>::new());
t_105 = t_104;
t_107 = 0u64;
t_108 = (v_103.len() as u64);
'l_L_109: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_107) >= (t_108)) as u8)) != 0 {
break 'l_L_109;
} else {
}
t_106 = v_103[__nm_ix(t_107)].clone();
t_110 = t_5.f_1.clone();
t_111 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_110));
t_112 = __nm_cat(&*(t_111), &*(Arc::<str>::from(": ")));
t_113 = __nm_cat(&*(t_112), &*(t_106));
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" (SEG-006)")));
{ let __v = t_114; __nm_push("strata.kernel.segments.schema_change_problems", &mut t_105, __v); }
t_107 = (t_107).wrapping_add(1u64);
}
r_115 = t_105;
}
_ => {
__nm_trap();
}
}
}
t_116 = t_5.f_2.clone();
t_117 = t_5.f_9.clone();
t_118 = k_strata_kernel_segments_principal_field_p_ce588556_u(a0.clone(), t_116, t_117);
r_119 = k_std_array_concat_2da9cacc_u(r_115, t_118);
} else {
r_119 = x_95;
}
t_4 = k_std_array_concat_2da9cacc_u(t_4, r_119);
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_15(mut cp_16: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_16, f_1: a0 };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_33(mut cp_34: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_34, f_1: a0 };
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_kernel_segments_SegmentWrite { k_strata_kernel_segments_skip_refresh_01351cbc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite>) };
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_l_0(mut cp_1: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite {
let mut t_2: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_14: Tstd_Tuple2_34d9bee5 = Tstd_Tuple2_34d9bee5::__nm_zero();
let mut t_15: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_16: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
t_2 = k_std_map_empty_07528fba();
t_3 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_4 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_5 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_6 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_7 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_8 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_9 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_10 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_11 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_12 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_13 = cp_1.f_0.clone();
t_14 = Tstd_Tuple2_34d9bee5 { f_0: t_13, f_1: a0 };
t_15 = { let mut __t = t_12; let __v = t_14; __nm_push("strata.kernel.segments.skip_refresh", &mut __t, __v); __t };
t_16 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
return Tstrata_kernel_segments_SegmentWrite { f_0: t_2, f_1: t_3, f_2: t_4, f_3: t_5, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9, f_8: t_10, f_9: t_11, f_10: t_15, f_11: t_16 };
}

pub fn k_strata_kernel_segments_stamp_cc652fbc(mut a0: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { k_strata_kernel_segments_stamp_cc652fbc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>>) };
}

pub fn k_strata_kernel_segments_stamp_cc652fbc_l_0(mut cp_1: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>, mut a0: Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
let mut t_7: Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent> = (Arc::new(|_p0: Tstrata_types_SegmentMembershipEvent| -> Tstrata_kernel_segments_SegmentEvent { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent>);
let mut t_8: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
t_7 = { let __c0 = a0.f_0.clone(); let __c1 = a0.f_3.clone(); let __c2 = a0.f_1.clone(); let __c3 = a0.f_4.clone(); (Arc::new(move |_a0: Tstrata_types_SegmentMembershipEvent| -> Tstrata_kernel_segments_SegmentEvent { k_strata_kernel_segments_stamp_cc652fbc_l_2(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent>) };
t_8 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_9 = 0u64;
t_10 = (cp_1.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.stamp");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(cp_1[__nm_ix(t_9)].clone()); __nm_push("strata.kernel.segments.stamp", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
return t_8;
}

pub fn k_strata_kernel_segments_stamp_cc652fbc_l_2(mut cp_3: Tstrata_types_TenantId, mut cp_4: Tstrata_types_Timestamp, mut cp_5: Tstrata_types_Principal, mut cp_6: Arc<str>, mut a0: Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent {
return Tstrata_kernel_segments_SegmentEvent { f_0: cp_3, f_1: cp_4, f_2: cp_5, f_3: cp_6, f_4: a0 };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Batch>>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8> { k_strata_kernel_segments_start_refresh_5da8e833_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>>) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_0(mut cp_28: Tstrata_kernel_segments_Segment, mut a0: Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8> {
return { let __c0 = cp_28; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Option_c96297e8 { k_strata_kernel_segments_start_refresh_5da8e833_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_17: Arc<Vec<Tstrata_kernel_segments_Batch>>, mut a0: Tstrata_types_Timestamp) -> Tstd_Option_c96297e8 {
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Batch| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>);
let mut x_18: u8 = 0u8;
let mut t_19: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_20: u8 = 0u8;
let mut r_21: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_24: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_25: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_26: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
let mut r_27: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
t_3 = cp_2.f_5.clone();
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
r_27 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) };
} else {
t_16 = { let __c0 = cp_2.f_0.clone(); let __c1 = cp_2.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> u8 { k_strata_kernel_segments_start_refresh_5da8e833_l_5(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>) };
x_18 = k_std_array_any_a50ee0a0_u(t_16, cp_17);
if (x_18) != 0 {
r_26 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) };
} else {
t_19 = cp_2.f_0.clone();
t_20 = cp_2.f_6.clone();
if (t_20) != 0 {
r_21 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C2) };
} else {
r_21 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
}
t_22 = cp_2.f_4.clone();
t_23 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_24 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C2) };
t_25 = Tstrata_kernel_segments_Batch { f_0: t_19, f_1: r_21, f_2: t_22, f_3: t_23, f_4: t_24, f_5: 0u64, f_6: a0 };
r_26 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C1(t_25)) };
}
r_27 = r_26;
}
return r_27;
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_5(mut cp_7: Tstrata_types_SegmentId, mut cp_10: u64, mut a0: Tstrata_kernel_segments_Batch) -> u8 {
let mut t_6: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u64 = 0u64;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_14: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_15: u8 = 0u8;
t_6 = a0.f_0.clone();
t_8 = k_strata_types_SegmentId_eq_70eafeff_u(t_6, cp_7);
t_9 = a0.f_2.clone();
t_11 = (((t_9) == (cp_10)) as u8);
t_12 = ((t_8) & (t_11));
t_13 = a0.f_1.clone();
t_14 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_15 = k_strata_kernel_segments_BatchScope_eq_7e0c34a9_u(t_13, t_14);
return ((t_12) & (t_15));
}

pub fn k_strata_kernel_segments_targets_99f1badf(mut a0: Tstrata_kernel_segments_ChangePlan) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>> { k_strata_kernel_segments_targets_99f1badf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_0(mut cp_160: Tstrata_kernel_segments_ChangePlan, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>> {
return { let __c0 = cp_160; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_9c80922e>>| -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>> { k_strata_kernel_segments_targets_99f1badf_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_1(mut cp_158: Tstrata_kernel_segments_ChangePlan, mut cp_159: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>> {
return { let __c0 = cp_158; let __c1 = cp_159; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_3aa39e81| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>> { k_strata_kernel_segments_targets_99f1badf_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_15(mut cp_17: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
let mut t_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
t_16 = a0.f_0.clone();
return k_strata_types_SegmentId_eq_70eafeff_u(t_16, cp_17);
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_2(mut cp_155: Tstrata_kernel_segments_ChangePlan, mut cp_156: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_157: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut a0: Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>> {
return { let __c0 = cp_155; let __c1 = cp_156; let __c2 = cp_157; let __c3 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9> { k_strata_kernel_segments_targets_99f1badf_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_3(mut cp_151: Tstrata_kernel_segments_ChangePlan, mut cp_152: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_153: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut cp_154: Tstd_Map_3aa39e81, mut a0: u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9> {
return { let __c0 = cp_151; let __c1 = cp_152; let __c2 = a0; let __c3 = cp_153; let __c4 = cp_154; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Tuple2_9fae6ad9 { k_strata_kernel_segments_targets_99f1badf_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_4(mut cp_5: Tstrata_kernel_segments_ChangePlan, mut cp_6: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_35: u64, mut cp_52: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut cp_100: Tstd_Map_3aa39e81, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9 {
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_9: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_10: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_11: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_18: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut t_19: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_20: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut x_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut r_27: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_31: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_34: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_36: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_37: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_38: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_39: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_41: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>);
let mut t_42: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut x_46: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_48: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_50: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_51: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_53: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_54: Tstd_Tuple2_9c80922e = Tstd_Tuple2_9c80922e::__nm_zero();
let mut t_55: u64 = 0u64;
let mut t_56: u64 = 0u64;
let mut t_58: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut t_59: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_60: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_61: u8 = 0u8;
let mut t_62: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_63: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_64: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_65: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_66: Big = Big::default();
let mut t_67: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_68: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_69: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_73: u8 = 0u8;
let mut t_74: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_75: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_76: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_77: u8 = 0u8;
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: u8 = 0u8;
let mut t_86: u8 = 0u8;
let mut t_87: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_89: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_90: Big = Big::default();
let mut t_91: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_92: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut x_95: Big = Big::default();
let mut t_96: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_97: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_98: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_99: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_102: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_103: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_104: Tstd_Option_f50695c4 = Tstd_Option_f50695c4::__nm_zero();
let mut v_105: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_106: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_107: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_108: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut v_109: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_110: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_111: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_112: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_113: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut v_114: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_115: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_116: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_117: u8 = 0u8;
let mut t_118: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_119: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_120: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_121: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_122: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_124: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_125: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_126: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_127: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_128: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_129: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_130: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_131: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_132: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_133: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut x_134: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_135: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_136: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_137: u8 = 0u8;
let mut t_138: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_139: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_140: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_141: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_142: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_143: u64 = 0u64;
let mut t_144: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_145: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_146: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_147: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut r_148: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_149: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_150: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
t_7 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_8 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
t_9 = Tstd_Tuple2_9fae6ad9 { f_0: t_7, f_1: t_8 };
t_10 = t_9;
t_12 = 0u64;
t_13 = (cp_6.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = cp_6[__nm_ix(t_12)].clone();
t_18 = { let __c0 = t_11.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_targets_99f1badf_l_15(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
t_19 = cp_5.f_0.clone();
x_20 = k_std_array_filter_95bb7281_u(t_18, t_19);
t_21 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_22 = __nm_bofu((((x_20.len() as u64)) as u128));
x_23 = __nm_blt(t_21, t_22);
if (x_23) != 0 {
t_24 = Big::S(0i64);
t_25 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_26 = __nm_bofu((((x_20.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (((__nm_blt(t_25.clone(), Big::S(0i64))) | (((__nm_blt(t_26.clone(), t_24.clone())) | (__nm_blt(__nm_bsub(t_26.clone(), t_24.clone()), t_25.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.targets", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_27 = __nm_arr_slice("strata.kernel.segments.targets", x_20, ((__nm_btos(t_24)) as u64), ((__nm_btos(t_25)) as u64));
} else {
r_27 = x_20;
}
x_28 = r_27;
if (x_23) != 0 {
t_29 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
t_30 = t_11.f_0.clone();
t_31 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_32 = t_11.f_4.clone();
t_33 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_34 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) };
t_36 = Tstrata_kernel_segments_Batch { f_0: t_30, f_1: t_31, f_2: t_32, f_3: t_33, f_4: t_34, f_5: cp_35, f_6: a0.clone() };
r_37 = { let mut __t = t_29; let __v = t_36; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_37 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
}
x_38 = r_37;
t_39 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_41 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { k_strata_kernel_segments_targets_99f1badf_l_40(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>) };
t_42 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_43 = 0u64;
t_44 = (x_28.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
{ let __v = (&*(t_41.clone()))(x_28[__nm_ix(t_43)].clone()); __nm_push("strata.kernel.segments.targets", &mut t_42, __v); }
t_43 = (t_43).wrapping_add(1u64);
}
x_46 = k_std_set_of_array_c128c3e2_u(t_39, t_42);
t_47 = t_10.f_0.clone();
x_48 = k_std_array_concat_85ba4464_u(t_47, x_28);
t_49 = t_10.f_1.clone();
x_50 = k_std_array_concat_27633ede_u(t_49, x_38);
x_51 = Tstd_Tuple3_ac63af33 { f_0: x_46, f_1: x_48, f_2: x_50 };
t_53 = x_51;
t_55 = 0u64;
t_56 = (cp_52.len() as u64);
'l_L_57: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_55) >= (t_56)) as u8)) != 0 {
break 'l_L_57;
} else {
}
t_54 = cp_52[__nm_ix(t_55)].clone();
t_58 = t_54.f_0.clone();
t_59 = t_58.f_0.clone();
t_60 = t_11.f_0.clone();
t_61 = k_strata_types_SegmentId_eq_70eafeff_u(t_59, t_60);
if (t_61) != 0 {
t_62 = t_54.f_1.clone();
t_63 = t_53.f_0.clone();
t_64 = t_53.f_1.clone();
t_65 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_66 = Big::S(0i64);
t_67 = Tstd_Tuple5_6d2c9438 { f_0: t_63, f_1: t_64, f_2: t_65, f_3: 0u8, f_4: t_66 };
t_68 = t_67;
t_70 = 0u64;
t_71 = (t_62.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_62[__nm_ix(t_70)].clone();
t_73 = t_68.f_3.clone();
if (t_73) != 0 {
t_74 = t_68.f_0.clone();
t_75 = t_68.f_1.clone();
t_76 = t_68.f_2.clone();
t_77 = t_68.f_3.clone();
t_78 = t_68.f_4.clone();
r_133 = Tstd_Tuple5_6d2c9438 { f_0: t_74, f_1: t_75, f_2: t_76, f_3: t_77, f_4: t_78 };
} else {
t_79 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_80 = t_68.f_0.clone();
t_81 = k_std_set_size_fe7323d7(t_80);
t_82 = __nm_ble(t_79, t_81);
t_83 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_84 = t_68.f_4.clone();
t_85 = __nm_ble(t_83, t_84);
t_86 = ((t_82) | (t_85));
if (t_86) != 0 {
t_87 = t_68.f_0.clone();
t_88 = t_68.f_1.clone();
t_89 = t_68.f_2.clone();
t_90 = t_68.f_4.clone();
r_132 = Tstd_Tuple5_6d2c9438 { f_0: t_87, f_1: t_88, f_2: t_89, f_3: 1u8, f_4: t_90 };
} else {
t_91 = t_69.f_0.clone();
x_92 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_91)) };
t_93 = t_68.f_4.clone();
t_94 = Big::S(1i64);
x_95 = __nm_badd(t_93, t_94);
t_96 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_97 = k_std_Tuple2_cmp_5f72b2af(t_96);
t_98 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_99 = (&*(t_97))(t_98);
t_101 = t_69.f_1.clone();
t_102 = t_69.f_0.clone();
t_103 = Tstd_Tuple2_da862ef4 { f_0: t_101, f_1: t_102 };
t_104 = k_std_map_get_b9492ba8_u(t_99, cp_100.clone(), t_103);
{ let __nm_s = t_104;
match &*__nm_s.v {
__nm_Tstd_Option_f50695c4::C0 => {
r_106 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_69.clone())) };
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
v_105 = __f0.clone();
r_106 = v_105;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_106;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_107 = t_68.f_0.clone();
t_108 = t_68.f_1.clone();
r_131 = Tstd_Tuple5_6d2c9438 { f_0: t_107, f_1: t_108, f_2: x_92, f_3: 0u8, f_4: x_95 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_109 = __f0.clone();
t_110 = t_11.f_9.clone();
t_111 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_109, t_110);
{ let __nm_s = t_111;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_112 = t_68.f_0.clone();
t_113 = t_68.f_1.clone();
r_130 = Tstd_Tuple5_6d2c9438 { f_0: t_112, f_1: t_113, f_2: x_92, f_3: 0u8, f_4: x_95 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_114 = __f0.clone();
t_115 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_116 = t_68.f_0.clone();
t_117 = k_std_set_has_f7dc0dff_u(t_115, t_116, v_114.clone());
if (t_117) != 0 {
t_118 = t_68.f_0.clone();
t_119 = t_68.f_1.clone();
r_129 = Tstd_Tuple5_6d2c9438 { f_0: t_118, f_1: t_119, f_2: x_92, f_3: 0u8, f_4: x_95 };
} else {
t_120 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_121 = t_68.f_0.clone();
t_122 = k_std_set_insert_76d61f50_u(t_120, t_121, v_114.clone());
t_123 = t_68.f_1.clone();
t_124 = t_11.f_0.clone();
t_125 = t_69.f_0.clone();
t_126 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_125)) };
t_127 = Tstrata_kernel_segments_Target { f_0: t_124, f_1: v_114, f_2: t_126 };
t_128 = { let mut __t = t_123; let __v = t_127; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
r_129 = Tstd_Tuple5_6d2c9438 { f_0: t_122, f_1: t_128, f_2: x_92, f_3: 0u8, f_4: x_95 };
}
r_130 = r_129;
}
_ => {
__nm_trap();
}
}
}
r_131 = r_130;
}
_ => {
__nm_trap();
}
}
}
r_132 = r_131;
}
r_133 = r_132;
}
t_68 = r_133;
t_70 = (t_70).wrapping_add(1u64);
}
x_134 = t_68;
t_135 = x_134.f_0.clone();
t_136 = x_134.f_1.clone();
t_137 = x_134.f_3.clone();
if (t_137) != 0 {
t_138 = t_53.f_2.clone();
t_139 = t_11.f_0.clone();
t_140 = t_58.f_2.clone();
t_141 = t_58.f_3.clone();
t_142 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C1(t_140, t_141)) };
t_143 = t_11.f_4.clone();
t_144 = x_134.f_2.clone();
t_145 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) };
t_146 = Tstrata_kernel_segments_Batch { f_0: t_139, f_1: t_142, f_2: t_143, f_3: t_144, f_4: t_145, f_5: cp_35, f_6: a0.clone() };
r_147 = { let mut __t = t_138; let __v = t_146; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_147 = t_53.f_2.clone();
}
r_148 = Tstd_Tuple3_ac63af33 { f_0: t_135, f_1: t_136, f_2: r_147 };
} else {
r_148 = t_53;
}
t_53 = r_148;
t_55 = (t_55).wrapping_add(1u64);
}
t_149 = t_53.f_1.clone();
t_150 = t_53.f_2.clone();
t_10 = Tstd_Tuple2_9fae6ad9 { f_0: t_149, f_1: t_150 };
t_12 = (t_12).wrapping_add(1u64);
}
return t_10;
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_40(mut a0: Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId {
return a0.f_1.clone();
}

pub fn k_strata_kernel_segments_test_predicate_29f63135(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>> { k_strata_kernel_segments_test_predicate_29f63135_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_0(mut cp_66: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>> {
return { let __c0 = cp_66; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>> { k_strata_kernel_segments_test_predicate_29f63135_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_1(mut cp_64: Tstrata_types_State, mut cp_65: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>> {
return { let __c0 = cp_64; let __c1 = a0; let __c2 = cp_65; (Arc::new(move |_a0: Tstrata_kernel_segments_Reads| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>> { k_strata_kernel_segments_test_predicate_29f63135_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_2(mut cp_61: Tstrata_types_State, mut cp_62: Tstrata_kernel_segments_Segment, mut cp_63: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>> {
return { let __c0 = cp_61; let __c1 = cp_62; let __c2 = cp_63; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c> { k_strata_kernel_segments_test_predicate_29f63135_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_3(mut cp_57: Tstrata_types_State, mut cp_58: Tstrata_kernel_segments_Segment, mut cp_59: Tstrata_types_Principal, mut cp_60: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c> {
return { let __c0 = cp_57; let __c1 = cp_58; let __c2 = a0; let __c3 = cp_59; let __c4 = cp_60; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_c7f8ac6c { k_strata_kernel_segments_test_predicate_29f63135_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_4(mut cp_5: Tstrata_types_State, mut cp_10: Tstrata_kernel_segments_Segment, mut cp_14: Tstrata_types_PrincipalId, mut cp_29: Tstrata_types_Principal, mut cp_37: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c {
let mut t_6: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_12: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_13: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_15: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut x_16: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_17: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_18: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_28: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_30: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_31: u8 = 0u8;
let mut v_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_33: u8 = 0u8;
let mut t_34: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_35: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Tstrata_types_SegmentTestResult = Tstrata_types_SegmentTestResult::__nm_zero();
let mut v_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut t_43: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_52: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_53: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut v_54: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_55: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_56: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
t_6 = cp_5.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, Arc::<str>::from("no such tenant"));
r_56 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_9 = __f0.clone();
t_11 = cp_5.f_2.clone();
x_12 = Tstrata_kernel_rules_Lookup { f_0: v_9, f_1: t_11 };
t_13 = cp_10.f_0.clone();
t_15 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
x_16 = Tstrata_kernel_segments_Target { f_0: t_13, f_1: cp_14.clone(), f_2: t_15 };
t_17 = k_strata_kernel_segments_locate_b6f1ef24_u(cp_10.clone(), x_12.clone(), x_16);
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_18 = __f0.clone();
{ let __nm_s = v_18;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_19 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_20 = cp_10.f_2.clone();
t_21 = t_20.f_0.clone();
t_22 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_21));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" record of ")));
t_24 = cp_14.f_0.clone();
t_25 = __nm_cat(&*(t_23), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" that the caller may read")));
t_27 = k_strata_kernel_intent_DomainError_new_996df661_u(t_19, t_26);
r_53 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_27)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_28 = __f0.clone();
t_30 = k_strata_kernel_read_visible_in_a16c2a52_u(x_12, cp_29, v_28.clone(), a0.clone());
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_31 = __f0.clone();
r_33 = v_31;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_32 = __f0.clone();
r_33 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_33) != 0 {
t_34 = k_strata_kernel_segments_evaluate_4531040b_u(cp_10.clone(), cp_5, v_28, cp_14, a0);
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_35 = __f0.clone();
t_36 = v_35.f_0.clone();
t_38 = cp_10.f_2.clone();
t_39 = k_strata_kernel_segments_Reads_field_names_aed2ab3f_u(cp_37, t_38);
t_40 = Tstrata_types_SegmentTestResult { f_0: t_36, f_1: t_39 };
r_42 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C0(t_40)) };
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_41 = __f0.clone();
r_42 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_41)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_42;
} else {
t_43 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_44 = cp_10.f_2.clone();
t_45 = t_44.f_0.clone();
t_46 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_45));
t_47 = __nm_cat(&*(t_46), &*(Arc::<str>::from(" record of ")));
t_48 = cp_14.f_0.clone();
t_49 = __nm_cat(&*(t_47), &*(t_48));
t_50 = __nm_cat(&*(t_49), &*(Arc::<str>::from(" that the caller may read")));
t_51 = k_strata_kernel_intent_DomainError_new_996df661_u(t_43, t_50);
r_52 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_51)) };
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_54 = __f0.clone();
r_55 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_54)) };
}
_ => {
__nm_trap();
}
}
}
r_56 = r_55;
}
_ => {
__nm_trap();
}
}
}
return r_56;
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>> { k_strata_kernel_settings_copy_dependencies_b1d0a440_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>>) };
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_l_0(mut cp_27: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>> {
return { let __c0 = cp_27; let __c1 = a0; (Arc::new(move |_a0: Tstd_Set_d0358b3b| -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> { k_strata_kernel_settings_copy_dependencies_b1d0a440_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>) };
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_l_1(mut cp_9: Tstrata_types_TenantState, mut cp_13: Tstrata_types_Principal, mut a0: Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> {
let mut t_2: Arc<Vec<Tstrata_types_SettingId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_10: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_11: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_12: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_14: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
let mut x_15: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_18: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_19: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_20: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut r_21: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_23: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut r_24: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut t_25: Tstrata_kernel_settings_CopyDependency = Tstrata_kernel_settings_CopyDependency::__nm_zero();
let mut r_26: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
t_2 = k_std_set_elements_171b1d66(a0);
t_3 = Arc::new(Vec::<Tstrata_kernel_settings_CopyDependency>::new());
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.settings.copy_dependencies");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_10 = cp_9.f_5.clone();
t_11 = k_strata_kernel_settings_definition_4873b07d_u(t_10, t_5.clone());
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
r_26 = t_4;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_12 = __f0.clone();
t_14 = k_std_map_empty_5c451277();
x_15 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_9.clone(), v_12, cp_13.clone(), t_14);
t_16 = x_15.f_4.clone();
t_17 = x_15.f_5.clone();
t_18 = x_15.f_2.clone();
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_SettingSource::C0 => {
r_24 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C1 => {
r_24 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C2 => {
r_24 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C3 => {
t_19 = x_15.f_3.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_55a4d743::C0 => {
r_21 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_20 = __f0.clone();
r_21 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_21;
}
__nm_Tstrata_types_SettingSource::C4 => {
{ let __nm_s = cp_13.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_23 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_23 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_22 = __f0.clone();
r_23 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C2(v_22)) };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_23;
}
_ => {
__nm_trap();
}
}
}
t_25 = Tstrata_kernel_settings_CopyDependency { f_0: t_5, f_1: t_16, f_2: t_17, f_3: r_24 };
r_26 = { let mut __t = t_4; let __v = t_25; __nm_push("strata.kernel.settings.copy_dependencies", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_26;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_settings_may_read_effbd5bd(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_settings_may_read_effbd5bd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

pub fn k_strata_kernel_settings_may_read_effbd5bd_l_0(mut cp_2: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> u8 {
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_10: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_11: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_7 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_7 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_1 = __f0.clone();
t_3 = cp_2.f_5.clone();
t_4 = k_strata_kernel_automation_automation_role_d889f745_u(t_3, v_1);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_6 = 1u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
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
if (r_7) != 0 {
r_11 = 1u8;
} else {
t_8 = k_strata_kernel_settings_SETTING_READ_8daebf9f(0u8);
t_9 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_8)) };
t_10 = k_std_set_singleton_448112f6(t_9);
r_11 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_2, a0, t_10);
}
return r_11;
}

pub fn k_strata_kernel_settings_resolve_all_c2a7e261(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<Vec<Tstrata_types_SettingResolution>> { k_strata_kernel_settings_resolve_all_c2a7e261_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_c2a7e261_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_2: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_2 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_all_with_edc3588b_u(cp_1, a0, t_2);
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>> { k_strata_kernel_settings_resolve_all_with_edc3588b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_0(mut cp_15: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>> {
return { let __c0 = cp_15; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Arc<Vec<Tstrata_types_SettingResolution>> { k_strata_kernel_settings_resolve_all_with_edc3588b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_9: Tstrata_types_Principal, mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>);
let mut t_11: Arc<Vec<Tstrata_types_SettingResolution>> = Arc::new(Vec::new());
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
t_3 = cp_2.f_5.clone();
t_4 = k_strata_kernel_settings_all_definitions_5b01acd2(t_3);
t_10 = { let __c0 = cp_2; let __c1 = cp_9; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { k_strata_kernel_settings_resolve_all_with_edc3588b_l_5(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>) };
t_11 = Arc::new(Vec::<Tstrata_types_SettingResolution>::new());
t_12 = 0u64;
t_13 = (t_4.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.settings.resolve_all_with");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
{ let __v = (&*(t_10.clone()))(t_4[__nm_ix(t_12)].clone()); __nm_push("strata.kernel.settings.resolve_all_with", &mut t_11, __v); }
t_12 = (t_12).wrapping_add(1u64);
}
return t_11;
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_5(mut cp_6: Tstrata_types_TenantState, mut cp_7: Tstrata_types_Principal, mut cp_8: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution {
return k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_6, a0, cp_7, cp_8);
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800> { k_strata_kernel_settings_resolve_for_ea5a0c0f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>>) };
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_l_0(mut cp_5: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800> {
return { let __c0 = cp_5; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Tstrata_types_Result_f4719800 { k_strata_kernel_settings_resolve_for_ea5a0c0f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>) };
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_PrincipalId, mut a0: Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800 {
let mut t_4: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_4 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_for_with_10a75151_u(cp_2, cp_3, a0, t_4);
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>> { k_strata_kernel_settings_resolve_for_with_10a75151_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_0(mut cp_32: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>> {
return { let __c0 = cp_32; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800> { k_strata_kernel_settings_resolve_for_with_10a75151_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_1(mut cp_30: Tstrata_types_TenantState, mut cp_31: Tstrata_types_PrincipalId, mut a0: Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800> {
return { let __c0 = cp_30; let __c1 = cp_31; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Tstrata_types_Result_f4719800 { k_strata_kernel_settings_resolve_for_with_10a75151_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_2(mut cp_4: Tstrata_types_TenantState, mut cp_6: Tstrata_types_PrincipalId, mut cp_18: Tstrata_types_SettingId, mut a0: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
let mut t_3: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_12: Arc<dyn Fn(Tstrata_types_TeamDef) -> u8> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>);
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_29: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
t_3 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_5 = cp_4.f_6.clone();
t_7 = k_std_map_has_364f4ccb_u(t_3, t_5, cp_6.clone());
t_12 = { let __c0 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_types_TeamDef| -> u8 { k_strata_kernel_settings_resolve_for_with_10a75151_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>) };
t_13 = cp_4.f_5.clone();
t_14 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(t_13);
t_15 = k_std_array_any_501939f6_u(t_12, t_14);
t_16 = ((t_7) | (t_15));
if (t_16) != 0 {
t_17 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(cp_6)) };
r_29 = k_strata_kernel_settings_resolve_with_e4981bfc_u(cp_4, t_17, cp_18, a0);
} else {
t_19 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_20 = cp_6.f_0.clone();
t_21 = __nm_cat(&*(Arc::<str>::from("the tenant has no principal ")), &*(t_20));
t_22 = k_strata_kernel_intent_DomainError_new_996df661_u(t_19, t_21);
t_23 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_24 = cp_6.f_0.clone();
t_25 = __nm_cat(&*(Arc::<str>::from("the tenant has no principal ")), &*(t_24));
t_26 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("setting:recipient_is_a_person"), t_25);
t_27 = { let mut __t = t_23; let __v = t_26; __nm_push("strata.kernel.settings.resolve_for_with", &mut __t, __v); __t };
t_28 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_22, t_27);
r_29 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C1(t_28)) };
}
return r_29;
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_8(mut cp_11: Tstrata_types_PrincipalId, mut a0: Tstrata_types_TeamDef) -> u8 {
let mut t_9: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_10: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
t_9 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
return k_std_set_has_f7dc0dff_u(t_9, t_10, cp_11);
}

pub fn k_strata_kernel_settings_views_for_044f5176(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>> { k_strata_kernel_settings_views_for_044f5176_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>>) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_0(mut cp_77: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>> {
return { let __c0 = cp_77; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Arc<Vec<Tstrata_kernel_settings_SettingView>> { k_strata_kernel_settings_views_for_044f5176_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_71: Tstrata_types_Principal, mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>> {
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_72: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>);
let mut t_73: Arc<Vec<Tstrata_kernel_settings_SettingView>> = Arc::new(Vec::new());
let mut t_74: u64 = 0u64;
let mut t_75: u64 = 0u64;
t_3 = cp_2.f_5.clone();
t_4 = k_strata_kernel_settings_all_definitions_5b01acd2(t_3);
t_72 = { let __c0 = cp_2; let __c1 = cp_71; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { k_strata_kernel_settings_views_for_044f5176_l_5(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>) };
t_73 = Arc::new(Vec::<Tstrata_kernel_settings_SettingView>::new());
t_74 = 0u64;
t_75 = (t_4.len() as u64);
'l_L_76: loop {
__nm_tick("strata.kernel.settings.views_for");
if ((((t_74) >= (t_75)) as u8)) != 0 {
break 'l_L_76;
} else {
}
{ let __v = (&*(t_72.clone()))(t_4[__nm_ix(t_74)].clone()); __nm_push("strata.kernel.settings.views_for", &mut t_73, __v); }
t_74 = (t_74).wrapping_add(1u64);
}
return t_73;
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_11(mut cp_12: Tstrata_types_Principal, mut cp_17: Tstrata_types_TenantState, mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_14: u8 = 0u8;
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_19: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_23: u8 = 0u8;
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_27: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_28: u8 = 0u8;
let mut r_29: u8 = 0u8;
let mut v_30: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_31: u8 = 0u8;
let mut t_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_35: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
let mut v_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_39: u8 = 0u8;
let mut r_40: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
{ let __nm_s = cp_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_14 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_14 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_13 = __f0.clone();
r_14 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_14) != 0 {
t_15 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_20 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_16 = __f0.clone();
t_18 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_16)) };
t_19 = k_std_set_singleton_448112f6(t_18);
r_20 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_17, cp_12, t_19);
}
_ => {
__nm_trap();
}
}
}
r_21 = r_20;
} else {
r_21 = 0u8;
}
r_40 = r_21;
}
__nm_Tstrata_types_SettingLevel::C1 => {
{ let __nm_s = cp_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_23 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_23 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_22 = __f0.clone();
r_23 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_23) != 0 {
t_24 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_28 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_25 = __f0.clone();
t_26 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_25)) };
t_27 = k_std_set_singleton_448112f6(t_26);
r_28 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_17, cp_12, t_27);
}
_ => {
__nm_trap();
}
}
}
r_29 = r_28;
} else {
r_29 = 0u8;
}
r_40 = r_29;
}
__nm_Tstrata_types_SettingLevel::C2 => {
{ let __nm_s = cp_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_30 = __f0.clone();
r_31 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_31) != 0 {
t_32 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_36 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_33 = __f0.clone();
t_34 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_33)) };
t_35 = k_std_set_singleton_448112f6(t_34);
r_36 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_17, cp_12, t_35);
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
} else {
r_37 = 0u8;
}
r_40 = r_37;
}
__nm_Tstrata_types_SettingLevel::C3 => {
{ let __nm_s = cp_12;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_39 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_39 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_38 = __f0.clone();
r_39 = 1u8;
}
_ => {
__nm_trap();
}
}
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

pub fn k_strata_kernel_settings_views_for_044f5176_l_5(mut cp_6: Tstrata_types_TenantState, mut cp_7: Tstrata_types_Principal, mut cp_8: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView {
let mut t_9: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_41: Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>);
let mut t_42: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_45: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_46: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_47: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_48: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_49: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_50: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_51: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_52: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut r_55: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_56: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_57: u64 = 0u64;
let mut v_58: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_59: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_60: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_61: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_62: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_64: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut r_67: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_68: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_69: u64 = 0u64;
let mut r_70: u64 = 0u64;
t_9 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_6.clone(), a0.clone(), cp_7.clone(), cp_8);
t_10 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_41 = { let __c0 = cp_7.clone(); let __c1 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> u8 { k_strata_kernel_settings_views_for_044f5176_l_11(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>) };
t_42 = k_strata_kernel_settings_open_levels_af3d69f1(a0.clone());
t_43 = k_std_set_elements_f70c683a(t_42);
t_44 = k_std_array_filter_6476f870_u(t_41, t_43);
t_45 = k_std_set_of_array_98c26e36_u(t_10, t_44);
t_46 = cp_6.f_8.clone();
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_55 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_47 = __f0.clone();
t_48 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_49 = v_47.f_0.clone();
t_50 = a0.f_0.clone();
t_51 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_52 = cp_6.f_0.clone();
t_53 = t_52.f_0.clone();
t_54 = k_strata_kernel_settings_override_key_33b5d0f9_u(t_50, t_51, t_53);
r_55 = k_std_map_get_13336c4e_u(t_48, t_49, t_54);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_55;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_57 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_56 = __f0.clone();
r_57 = v_56.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = cp_7;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_70 = 0u64;
}
__nm_Tstrata_types_Principal::C1 => {
r_70 = 0u64;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_58 = __f0.clone();
t_59 = cp_6.f_8.clone();
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_67 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_60 = __f0.clone();
t_61 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_62 = v_60.f_0.clone();
t_63 = a0.f_0.clone();
t_64 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
t_65 = v_58.f_0.clone();
t_66 = k_strata_kernel_settings_override_key_33b5d0f9_u(t_63, t_64, t_65);
r_67 = k_std_map_get_13336c4e_u(t_61, t_62, t_66);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_67;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_69 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_68 = __f0.clone();
r_69 = v_68.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
r_70 = r_69;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_settings_SettingView { f_0: a0, f_1: t_9, f_2: t_45, f_3: r_57, f_4: r_70 };
}

pub fn k_strata_kernel_summary_differences_fdc31a59(mut a0: Tstrata_types_SummaryState) -> Arc<dyn Fn(Tstrata_types_SummaryState) -> Arc<Vec<Arc<str>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryState| -> Arc<Vec<Arc<str>>> { k_strata_kernel_summary_differences_fdc31a59_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> Arc<Vec<Arc<str>>>>) };
}

pub fn k_strata_kernel_summary_differences_fdc31a59_l_0(mut cp_1: Tstrata_types_SummaryState, mut a0: Tstrata_types_SummaryState) -> Arc<Vec<Arc<str>>> {
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = cp_1.f_2.clone();
t_4 = k_std_map_keys_5340edd8(t_3);
t_5 = a0.f_2.clone();
t_6 = k_std_map_keys_5340edd8(t_5);
t_7 = k_std_array_concat_2da9cacc_u(t_4, t_6);
t_8 = k_std_set_of_array_7ceb5b19_u(t_2, t_7);
x_9 = k_std_set_elements_d9bfcab4(t_8);
t_19 = { let __c0 = cp_1.f_2.clone(); let __c1 = a0.f_2.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_summary_differences_fdc31a59_l_10(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
return k_std_array_filter_f106dbf4_u(t_19, x_9);
}

pub fn k_strata_kernel_summary_differences_fdc31a59_l_10(mut cp_13: Tstd_Map_37b1562c, mut cp_16: Tstd_Map_37b1562c, mut a0: Arc<str>) -> u8 {
let mut t_11: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>);
let mut t_12: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
let mut t_18: u8 = 0u8;
t_11 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { k_strata_types_SummaryGroup_eq_c29441d2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) };
t_12 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_std_map_get_4d6dc625_u(t_12, cp_13, a0.clone());
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = k_std_map_get_4d6dc625_u(t_15, cp_16, a0);
t_18 = k_std_Option_eq_21f47bbb_u(t_11, t_14, t_17);
return ((t_18) ^ (1u8));
}

pub fn k_strata_kernel_summary_may_see_f194e755(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067> { k_strata_kernel_summary_may_see_f194e755_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>>) };
}

pub fn k_strata_kernel_summary_may_see_f194e755_l_0(mut cp_24: Tstrata_types_TenantState, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067> {
return { let __c0 = cp_24; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Tstrata_types_Result_6525f067 { k_strata_kernel_summary_may_see_f194e755_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_kernel_summary_may_see_f194e755_l_1(mut cp_3: Tstrata_types_TenantState, mut cp_6: Arc<str>, mut a0: Tstrata_types_Principal) -> Tstrata_types_Result_6525f067 {
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_5: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_7: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut x_10: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_16: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_17: u8 = 0u8;
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut r_21: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_22: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_23: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = cp_3.f_5.clone();
t_5 = k_strata_kernel_summary_declared_36903441(t_4);
t_7 = k_std_map_get_fde456ee_u(t_2, t_5, cp_6.clone());
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
t_8 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a maintained summary")));
r_23 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_8)) };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_9 = __f0.clone();
x_10 = v_9.f_2.clone();
t_11 = k_strata_kernel_summary_in_audience_17598c2d_u(cp_3.clone(), x_10, a0);
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
t_13 = __nm_cat(&*(Arc::<str>::from("only the audience of ")), &*(cp_6));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(" sees its state")));
r_22 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_14)) };
} else {
t_15 = cp_3.f_5.clone();
t_16 = k_strata_kernel_summary_eligibility_aee1c6dd_u(t_15, v_9);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_17 = __f0.clone();
r_21 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_18 = __f0.clone();
t_19 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not served: ")));
t_20 = __nm_cat(&*(t_19), &*(v_18));
r_21 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_20)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_21;
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_kernel_summary_merge_group_93fb00f1(mut a0: Tstd_Option_bf1896d2) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstd_Option_bf1896d2 { k_strata_kernel_summary_merge_group_93fb00f1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2>) };
}

pub fn k_strata_kernel_summary_merge_group_93fb00f1_l_0(mut cp_1: Tstd_Option_bf1896d2, mut a0: Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2 {
let mut t_2: Big = Big::default();
let mut t_3: i128 = 0i128;
let mut t_4: Big = Big::default();
let mut t_5: i128 = 0i128;
let mut t_6: Big = Big::default();
let mut t_7: i128 = 0i128;
let mut t_8: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut v_9: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut r_10: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_11: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_12: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_13: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut r_18: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstd_Option_bf1896d2::C0 => {
t_2 = Big::S(0i64);
if (((__nm_blt(t_2.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_2.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_3 = ((__nm_btos(t_2)) as i128);
t_4 = Big::S(0i64);
if (((__nm_blt(t_4.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_4.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_5 = ((__nm_btos(t_4)) as i128);
t_6 = Big::S(0i64);
if (((__nm_blt(t_6.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_6.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_7 = ((__nm_btos(t_6)) as i128);
t_8 = k_std_map_empty_7a2b7f79();
r_10 = Tstrata_kernel_summary_Acc { f_0: t_3, f_1: t_5, f_2: t_7, f_3: t_8 };
}
__nm_Tstd_Option_bf1896d2::C1(__f0) => {
v_9 = __f0.clone();
r_10 = k_strata_kernel_summary_Acc_of_e3839de6(v_9);
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
t_12 = k_strata_kernel_summary_Acc_of_e3839de6(a0.clone());
x_13 = k_strata_kernel_summary_Acc_add_8375f4ba_u(x_11, t_12);
t_14 = k_strata_kernel_summary_Acc_is_zero_08d3e92c(x_13.clone());
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
t_16 = a0.f_0.clone();
t_17 = k_strata_kernel_summary_Acc_group_c45bc7f4_u(x_13, t_16);
r_18 = Tstd_Option_bf1896d2 { v: Arc::new(__nm_Tstd_Option_bf1896d2::C1(t_17)) };
} else {
r_18 = Tstd_Option_bf1896d2 { v: Arc::new(__nm_Tstd_Option_bf1896d2::C0) };
}
return r_18;
}

pub fn k_strata_kernel_summary_same_groups_7db59c8d(mut a0: Tstrata_types_SummaryState) -> Arc<dyn Fn(Tstrata_types_SummaryState) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryState| -> u8 { k_strata_kernel_summary_same_groups_7db59c8d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> u8>) };
}

pub fn k_strata_kernel_summary_same_groups_7db59c8d_l_0(mut cp_1: Tstrata_types_SummaryState, mut a0: Tstrata_types_SummaryState) -> u8 {
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_3: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>);
let mut t_4: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_5: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { k_strata_types_SummaryGroup_eq_c29441d2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) };
t_4 = cp_1.f_2.clone();
t_5 = a0.f_2.clone();
return k_std_Map_eq_9fcea270_u(t_2, t_3, t_4, t_5);
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_transition_refine_needs_69ac52d8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_7: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_8: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_23: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_25: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_26: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_30: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_31: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_36: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_37: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_40: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_41: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_42: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_43: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_44: u64 = 0u64;
let mut t_45: u64 = 0u64;
let mut t_47: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut t_50: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_51: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_52: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_53: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_54: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_55: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_56: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_57: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_58: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_59: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_60: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_63: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_64: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_65: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_66: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_67: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_68: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_69: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_70: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_71: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_72: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_73: u64 = 0u64;
let mut v_74: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_75: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_76: Arc<str> = Arc::<str>::from("");
let mut v_77: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut t_78: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut v_79: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_80: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut v_81: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_82: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_86: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_87: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_88: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_89: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_90: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut v_91: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_92: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_93: u64 = 0u64;
let mut v_94: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_95: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_96: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut v_97: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut r_98: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_99: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_100: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_102: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_103: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_2 = cp_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_103 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
v_14 = __f3.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
v_29 = __f2.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_30 = __f0.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_31 = __f0.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
v_37 = __f3.clone();
t_38 = k_strata_kernel_state_TenantState_record_0f3416b9_u(v_3.clone(), v_34.clone(), v_35);
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_60 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_39 = __f0.clone();
t_40 = k_std_map_entries_53c3aff2(v_36);
t_41 = v_39.f_6.clone();
t_42 = t_41;
t_44 = 0u64;
t_45 = (t_40.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.transition.refine_needs");
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = t_40[__nm_ix(t_44)].clone();
t_47 = t_43.f_1.clone();
t_48 = k_strata_kernel_types_Value_is_null_1f043704(t_47);
t_49 = ((t_48) ^ (1u8));
if (t_49) != 0 {
t_50 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_51 = t_43.f_0.clone();
t_52 = t_43.f_1.clone();
r_55 = k_std_map_insert_a112722b_u(t_50, t_42, t_51, t_52);
} else {
t_53 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_54 = t_43.f_0.clone();
r_55 = k_std_map_remove_2e3a8cee_u(t_53, t_42, t_54);
}
t_42 = r_55;
t_44 = (t_44).wrapping_add(1u64);
}
x_56 = t_42;
x_57 = k_std_set_empty_e303dcfe();
t_58 = v_3.f_5.clone();
t_59 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(t_58, x_57, v_34, x_56);
r_60 = k_std_set_elements_51b64cf8(t_59);
}
_ => {
__nm_trap();
}
}
}
r_102 = r_60;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
v_63 = __f2.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
v_66 = __f2.clone();
v_67 = __f3.clone();
v_68 = __f4.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
v_71 = __f2.clone();
v_72 = __f3.clone();
v_73 = __f4.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
v_76 = __f2.clone();
r_102 = k_strata_kernel_operations_refine_needs_94e8277f_u(v_3, v_74, v_75);
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_77 = __f0.clone();
t_78 = v_3.f_0.clone();
r_102 = k_strata_kernel_ledger_intent_needs_b95cc166_u(t_78, v_77);
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_79 = __f0.clone();
t_80 = v_3.f_0.clone();
r_102 = k_strata_kernel_ledger_transaction_needs_cf09ba1a_u(t_80, v_79);
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
r_102 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_81, v_82);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
v_89 = __f2.clone();
t_90 = k_strata_kernel_holds_intent_of_c57e0e9d(v_87);
r_102 = k_strata_kernel_transition_refine_needs_69ac52d8_u(cp_1, t_90);
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_91 = __f0.clone();
v_92 = __f1.clone();
v_93 = __f2.clone();
v_94 = __f3.clone();
t_95 = v_3.f_5.clone();
t_96 = k_strata_kernel_holds_needs_of_f44f386c_u(t_95, v_91);
{ let __nm_s = t_96;
match &*__nm_s.v {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_98 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
v_97 = __f0.clone();
r_98 = k_strata_kernel_transition_refine_needs_69ac52d8_u(cp_1, v_97);
}
_ => {
__nm_trap();
}
}
}
r_102 = r_98;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
v_101 = __f2.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
_ => {
__nm_trap();
}
}
}
r_103 = r_102;
}
_ => {
__nm_trap();
}
}
}
return r_103;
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

pub fn k_strata_kernel_world_World_hash_94f163f7(mut a0: Tstrata_kernel_world_World) -> Arc<str> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_strata_kernel_json_world_World_4d590fe9(a0);
return k_strata_kernel_canon_hash_of_d98d0076(t_0);
}

pub fn k_strata_kernel_world_World_tenant_hash_a419df17(mut a0: Tstrata_kernel_world_World) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<str>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<str> { k_strata_kernel_world_World_tenant_hash_a419df17_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<str>>) };
}

pub fn k_strata_kernel_world_World_tenant_hash_a419df17_l_0(mut cp_2: Tstrata_kernel_world_World, mut a0: Tstrata_types_TenantId) -> Arc<str> {
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantState| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json>);
let mut t_3: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_5d3037b4 = Tstd_Map_5d3037b4::__nm_zero();
let mut t_5: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantState| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantState_92d187fb(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { k_strata_types_TenantId_cmp_d2fee46c(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>) };
t_4 = cp_2.f_0.clone();
t_5 = k_std_map_get_ed2bccf9_u(t_3, t_4, a0);
t_6 = k_strata_kernel_json_option_e916e3b3_u(t_1, t_5);
return k_strata_kernel_canon_hash_of_d98d0076(t_6);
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

