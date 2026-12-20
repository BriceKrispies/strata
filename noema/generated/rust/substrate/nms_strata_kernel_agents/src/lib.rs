#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_kernel_approvals::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_declared_types::*;
use nms_strata_kernel_definitions::*;
use nms_strata_kernel_expr_cyc::*;
use nms_strata_kernel_holds::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_json::*;
use nms_strata_kernel_ledger::*;
use nms_strata_kernel_ledger_policy::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_products::*;
use nms_strata_kernel_read::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_scoped::*;
use nms_strata_kernel_segments::*;
use nms_strata_kernel_settings::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d(mut a0: u8) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4();
t_1 = k_strata_kernel_holds_HOLDS_DEFINE_1028fd36(0u8);
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_3 = k_strata_kernel_settings_SETTING_DEFINE_338b7429(0u8);
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_5 = k_strata_kernel_products_BUNDLE_INSTALL_83de7545(0u8);
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_7 = k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601(0u8);
t_8 = { let mut __t = t_6; let __v = t_7; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_9 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_10 = { let mut __t = t_8; let __v = t_9; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_11 = k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(0u8);
t_12 = { let mut __t = t_10; let __v = t_11; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_13 = k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363(0u8);
t_14 = { let mut __t = t_12; let __v = t_13; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_15 = k_strata_kernel_agents_AGENT_APPROVE_16b40a8b(0u8);
return { let mut __t = t_14; let __v = t_15; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
}

fn k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4() -> Arc<Vec<Arc<String>>> { __nm_konst(6027451208701783645u64, "k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4", k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4__nm_init) }

pub fn k_strata_kernel_agents_AGENT_APPROVE_16b40a8b(mut a0: u8) -> Arc<String> {
return k_strata_kernel_agents_AGENT_APPROVE_16b40a8b_kd59079d7();
}

fn k_strata_kernel_agents_AGENT_APPROVE_16b40a8b_kd59079d7__nm_init() -> Arc<String> {
return Arc::new(String::from("agent-approve"));
}

pub fn k_strata_kernel_agents_AGENT_APPROVE_16b40a8b_kd59079d7() -> Arc<String> { __nm_konst(14377487970727300898u64, "k_strata_kernel_agents_AGENT_APPROVE_16b40a8b_kd59079d7", k_strata_kernel_agents_AGENT_APPROVE_16b40a8b_kd59079d7__nm_init) }

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_284063f7 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_3: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut r_9: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_10: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_11: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_24: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_26: u8 = 0u8;
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_31: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_32: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_37: u8 = 0u8;
let mut t_38: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_39: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_46: Arc<String> = Arc::new(String::new());
let mut v_47: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_48: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_49: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
x_0 = k_strata_kernel_agents_roles_held_72ca4d00_u(a0, a1.clone(), a2);
t_1 = k_std_map_values_8f64977d(a1.f_6.clone());
t_2 = k_std_set_elements_7ed4fff1(x_0.clone());
t_3 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_4 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_5 = k_std_set_has_4580e789_u(t_3, x_0.clone(), t_4);
if (t_5) != 0 {
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_std_set_empty_f00da84b();
t_8 = k_strata_kernel_agents_admin_powers_9aa32daf_u_k8d892fe1();
r_9 = k_std_set_insert_9d1a40e7_u(t_6, t_7, t_8);
} else {
r_9 = k_std_set_empty_f00da84b();
}
t_10 = r_9;
t_12 = 0u64;
t_13 = (t_2.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.agents.admin_powers");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_2[__nm_ix(t_12)].clone();
t_15 = k_strata_kernel_rules_role_capabilities_72752e36_u(a1.clone(), t_11);
t_16 = k_std_set_elements_d9bfcab4(t_15);
t_17 = t_10;
t_19 = 0u64;
t_20 = (t_16.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.agents.admin_powers");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = t_16[__nm_ix(t_19)].clone();
t_24 = { let __c0 = t_18.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_agents_admin_powers_9aa32daf_u_l_22(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_25 = k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d(0u8);
t_26 = k_std_array_any_2cbde623_u(t_24, t_25);
if (t_26) != 0 {
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_agents_admin_powers_9aa32daf_u_k0f1bff1b();
t_29 = __nm_cat(t_28, &*{t_18});
r_30 = k_std_set_insert_9d1a40e7_u(t_27, t_17, t_29);
} else {
r_30 = t_17;
}
t_17 = r_30;
t_19 = (t_19).wrapping_add(1u64);
}
t_10 = t_17;
t_12 = (t_12).wrapping_add(1u64);
}
t_31 = t_10;
t_33 = 0u64;
t_34 = (t_1.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.agents.admin_powers");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_1[__nm_ix(t_33)].clone();
t_36 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_37 = k_std_set_has_4580e789_u(t_36, x_0.clone(), t_32.f_1);
t_38 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_39 = k_strata_kernel_agents_admin_powers_9aa32daf_u_k713f25f5();
t_40 = k_std_set_has_996aac9e_u(t_38, t_32.f_3, t_39);
t_41 = ((t_37) & (t_40));
if (t_41) != 0 {
{ let __nm_s = t_32.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_42 = __f0;
r_48 = t_31;
}
__nm_Tstrata_types_Resource::C1 => {
r_48 = t_31;
}
__nm_Tstrata_types_Resource::C2 => {
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_strata_kernel_agents_admin_powers_9aa32daf_u_k9dc6733e();
r_48 = k_std_set_insert_9d1a40e7_u(t_43, t_31, t_44);
}
__nm_Tstrata_types_Resource::C3 => {
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_strata_kernel_agents_admin_powers_9aa32daf_u_k6992cd98();
r_48 = k_std_set_insert_9d1a40e7_u(t_45, t_31, t_46);
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_47 = __f0;
r_48 = t_31;
}
_ => {
__nm_trap();
}
}
}
r_49 = r_48;
} else {
r_49 = t_31;
}
t_31 = r_49;
t_33 = (t_33).wrapping_add(1u64);
}
return t_31;
}

fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k0f1bff1b__nm_init() -> Arc<String> {
return Arc::new(String::from("capability "));
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k0f1bff1b() -> Arc<String> { __nm_konst(10393615774847714526u64, "k_strata_kernel_agents_admin_powers_9aa32daf_u_k0f1bff1b", k_strata_kernel_agents_admin_powers_9aa32daf_u_k0f1bff1b__nm_init) }

fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k6992cd98__nm_init() -> Arc<String> {
return Arc::new(String::from("manage members"));
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k6992cd98() -> Arc<String> { __nm_konst(2425940670241885892u64, "k_strata_kernel_agents_admin_powers_9aa32daf_u_k6992cd98", k_strata_kernel_agents_admin_powers_9aa32daf_u_k6992cd98__nm_init) }

fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k713f25f5__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k713f25f5() -> Tstrata_types_Action { __nm_konst(9778014194588104905u64, "k_strata_kernel_agents_admin_powers_9aa32daf_u_k713f25f5", k_strata_kernel_agents_admin_powers_9aa32daf_u_k713f25f5__nm_init) }

fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k8d892fe1__nm_init() -> Arc<String> {
return Arc::new(String::from("the owner role"));
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k8d892fe1() -> Arc<String> { __nm_konst(6974745352344074507u64, "k_strata_kernel_agents_admin_powers_9aa32daf_u_k8d892fe1", k_strata_kernel_agents_admin_powers_9aa32daf_u_k8d892fe1__nm_init) }

fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k9dc6733e__nm_init() -> Arc<String> {
return Arc::new(String::from("manage the schema"));
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k9dc6733e() -> Arc<String> { __nm_konst(4001595606990266993u64, "k_strata_kernel_agents_admin_powers_9aa32daf_u_k9dc6733e", k_strata_kernel_agents_admin_powers_9aa32daf_u_k9dc6733e__nm_init) }

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_l_22(mut cp_23: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_23});
}

pub fn k_strata_kernel_agents_may_invoke_d72525f1_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_TenantOperationDef) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
t_0 = a2.f_3.f_0.clone();
t_1 = Big::S(0i64);
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_3 = a2.f_3.f_1;
t_4 = k_strata_kernel_rules_roles_of_b70b3808_u(a0, a1);
t_5 = k_std_set_inter_a80d9909_u(t_2, t_3, t_4);
t_6 = k_std_set_size_906a4d9b(t_5);
t_7 = __nm_blt(t_1, t_6);
return ((t_0) | (t_7));
}

pub fn k_strata_kernel_agents_roles_held_72ca4d00_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_a4e5261e {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_3: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
x_0 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(a0, a1.clone(), a2.clone());
t_1 = k_strata_kernel_scoped_of_8d431571_u(a1, a2);
t_2 = x_0;
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.agents.roles_held");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_1[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_2 = k_std_set_insert_d807bca6_u(t_7, t_2, t_3.f_1);
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_agents_visible_operations_713587f8_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId) -> Arc<Vec<Tstd_Tuple2_075b27df>> {
let mut t_0: Big = Big::default();
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_5: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_6: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut t_9: Tstd_Tuple2_91c38160 = Tstd_Tuple2_91c38160::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstd_Option_f2a84d40 = Tstd_Option_f2a84d40::__nm_zero();
let mut v_14: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut r_15: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut x_16: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_17: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Tstd_Tuple2_075b27df = Tstd_Tuple2_075b27df::__nm_zero();
let mut r_24: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut r_25: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut r_26: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = k_strata_kernel_agents_admin_powers_9aa32daf_u(a0.f_6.clone(), a0.f_5.clone(), a1.clone());
t_2 = k_std_set_size_09cafd70(t_1);
t_3 = __nm_blt(t_0, t_2);
if (t_3) != 0 {
r_26 = k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab();
} else {
t_4 = a0.f_5.f_12.clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_25 = k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_5 = __f0;
t_6 = k_std_map_entries_b25383ff(v_5);
t_7 = k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab();
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.agents.visible_operations");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
t_13 = t_9.f_1.f_7.clone();
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2a84d40::C0 => {
r_15 = k_strata_kernel_agents_visible_operations_713587f8_u_kbb7eaeaa();
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
v_14 = __f0;
r_15 = v_14;
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
t_17 = k_strata_kernel_agents_visible_operations_713587f8_u_kbb7eaeaa();
t_18 = k_strata_types_AgentPolicy_eq_8cc71127_u(x_16.clone(), t_17);
t_19 = ((t_18) ^ (1u8));
t_20 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_21 = k_strata_kernel_agents_may_invoke_d72525f1_u(a0.clone(), t_20, t_9.f_1);
t_22 = ((t_19) & (t_21));
if (t_22) != 0 {
t_23 = Tstd_Tuple2_075b27df { f_0: t_9.f_0, f_1: x_16 };
r_24 = { let mut __t = t_8; let __v = t_23; __nm_push("strata.kernel.agents.visible_operations", &mut __t, __v); __t };
} else {
r_24 = t_8;
}
t_8 = r_24;
t_10 = (t_10).wrapping_add(1u64);
}
r_25 = t_8;
}
_ => {
__nm_trap();
}
}
}
r_26 = r_25;
}
return r_26;
}

fn k_strata_kernel_agents_visible_operations_713587f8_u_kbb7eaeaa__nm_init() -> Tstrata_types_AgentPolicy {
return Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}

pub fn k_strata_kernel_agents_visible_operations_713587f8_u_kbb7eaeaa() -> Tstrata_types_AgentPolicy { __nm_konst(1845183718914752783u64, "k_strata_kernel_agents_visible_operations_713587f8_u_kbb7eaeaa", k_strata_kernel_agents_visible_operations_713587f8_u_kbb7eaeaa__nm_init) }

fn k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab__nm_init() -> Arc<Vec<Tstd_Tuple2_075b27df>> {
return Arc::new(Vec::<Tstd_Tuple2_075b27df>::new());
}

pub fn k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab() -> Arc<Vec<Tstd_Tuple2_075b27df>> { __nm_konst(2368371342341633847u64, "k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab", k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab__nm_init) }

