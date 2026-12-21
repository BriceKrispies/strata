#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
use nms_std_char_cyc_4::*;
use nms_std_cmp::*;
use nms_std_crypto::*;
use nms_std_eq::*;
use nms_std_int::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_approvals::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_declared_types::*;
use nms_strata_kernel_definitions::*;
use nms_strata_kernel_expr_cyc::*;
use nms_strata_kernel_holds::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_json_decodes::*;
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
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<String>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<String>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<String>;
let mut t_6: Arc<Vec<Arc<String>>>;
let mut t_7: Arc<String>;
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_9: Arc<String>;
let mut t_10: Arc<Vec<Arc<String>>>;
let mut t_11: Arc<String>;
let mut t_12: Arc<Vec<Arc<String>>>;
let mut t_13: Arc<String>;
let mut t_14: Arc<Vec<Arc<String>>>;
let mut t_15: Arc<String>;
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

pub fn k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4, k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4__nm_init)) }

pub fn k_strata_kernel_agents_AGENT_APPROVE_16b40a8b(mut a0: u8) -> Arc<String> {
return __nm_t33deacaf9b8309be();
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_284063f7 {
let mut x_0: Tstd_Set_a4e5261e;
let mut t_1: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_2: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_3: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_4: Tstrata_types_RoleId;
let mut t_5: u8;
let mut r_8: Tstd_Set_284063f7;
let mut t_9: Tstd_Set_284063f7;
let mut t_11: u64;
let mut t_12: u64;
let mut t_29: Tstd_Set_284063f7;
let mut t_31: u64;
let mut t_32: u64;
x_0 = k_strata_kernel_agents_roles_held_72ca4d00_u(a0, a1.clone(), a2);
t_1 = k_std_map_values_8f64977d(a1.f_6.clone());
t_2 = k_std_set_elements_7ed4fff1(x_0.clone());
t_3 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_4 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_5 = k_std_set_has_4580e789_u(t_3, x_0.clone(), t_4);
if (t_5) != 0 {
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_7: Tstd_Set_284063f7;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_std_set_empty_f00da84b();
r_8 = k_std_set_insert_9d1a40e7_u(t_6, t_7, __nm_tf62b7c476818f567());
} else {
r_8 = k_std_set_empty_f00da84b();
}
t_9 = r_8;
t_11 = 0u64;
t_12 = (t_2.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.agents.admin_powers");
let mut t_10: Tstrata_types_RoleId;
let mut t_14: Tstd_Set_284063f7;
let mut t_15: Arc<Vec<Arc<String>>>;
let mut t_16: Tstd_Set_284063f7;
let mut t_18: u64;
let mut t_19: u64;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_2[__nm_ix(t_11)].clone();
t_14 = k_strata_kernel_rules_role_capabilities_72752e36_u(a1.clone(), t_10);
t_15 = k_std_set_elements_d9bfcab4(t_14);
t_16 = t_9;
t_18 = 0u64;
t_19 = (t_15.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.agents.admin_powers");
let mut t_17: Arc<String>;
let mut t_23: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_24: Arc<Vec<Arc<String>>>;
let mut t_25: u8;
let mut r_28: Tstd_Set_284063f7;
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_15[__nm_ix(t_18)].clone();
t_23 = { let __c0 = t_17.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_agents_admin_powers_9aa32daf_u_l_21(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_24 = k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d(0u8);
t_25 = k_std_array_any_2cbde623_u(t_23, t_24);
if (t_25) != 0 {
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_27: Arc<String>;
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = __nm_cat(__nm_t8a5ffd82d9816364(), &*{t_17});
r_28 = k_std_set_insert_9d1a40e7_u(t_26, t_16, t_27);
} else {
r_28 = t_16;
}
t_16 = r_28;
t_18 = (t_18).wrapping_add(1u64);
}
t_9 = t_16;
t_11 = (t_11).wrapping_add(1u64);
}
t_29 = t_9;
t_31 = 0u64;
t_32 = (t_1.len() as u64);
'l_L_33: loop {
__nm_tick("strata.kernel.agents.admin_powers");
let mut t_30: Tstrata_types_PolicyDef;
let mut t_34: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_35: u8;
let mut t_36: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_37: Tstrata_types_Action;
let mut t_38: u8;
let mut t_39: u8;
let mut r_45: Tstd_Set_284063f7;
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
t_30 = t_1[__nm_ix(t_31)].clone();
t_34 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_35 = k_std_set_has_4580e789_u(t_34, x_0.clone(), t_30.f_1);
t_36 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_37 = __nm_c8d067e32915063b8();
t_38 = k_std_set_has_996aac9e_u(t_36, t_30.f_3, t_37);
t_39 = ((t_35) & (t_38));
if (t_39) != 0 {
let mut r_44: Tstd_Set_284063f7;
{ let __nm_s = t_30.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C2 => {
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_44 = k_std_set_insert_9d1a40e7_u(t_41, t_29, __nm_t475b5314e5e55712());
}
__nm_Tstrata_types_Resource::C3 => {
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
t_42 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_44 = k_std_set_insert_9d1a40e7_u(t_42, t_29, __nm_t3e511fe5dab1147c());
}
_ => {
r_44 = t_29;
}
}
}
r_45 = r_44;
} else {
r_45 = t_29;
}
t_29 = r_45;
t_31 = (t_31).wrapping_add(1u64);
}
return t_29;
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_l_21(mut cp_22: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_22});
}

pub fn k_strata_kernel_agents_may_invoke_d72525f1_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_TenantOperationDef) -> u8 {
let mut t_0: u8;
let mut t_1: Big;
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Set_a4e5261e;
let mut t_4: Tstd_Set_a4e5261e;
let mut t_5: Tstd_Set_a4e5261e;
let mut t_6: Big;
let mut t_7: u8;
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
let mut x_0: Tstd_Set_a4e5261e;
let mut t_1: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_2: Tstd_Set_a4e5261e;
let mut t_4: u64;
let mut t_5: u64;
x_0 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(a0, a1.clone(), a2.clone());
t_1 = k_strata_kernel_scoped_of_8d431571_u(a1, a2);
t_2 = x_0;
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.agents.roles_held");
let mut t_3: Tstrata_types_ScopedRole;
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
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
let mut t_0: Big;
let mut t_1: Tstd_Set_284063f7;
let mut t_2: Big;
let mut t_3: u8;
let mut r_26: Arc<Vec<Tstd_Tuple2_075b27df>>;
t_0 = Big::S(0i64);
t_1 = k_strata_kernel_agents_admin_powers_9aa32daf_u(a0.f_6.clone(), a0.f_5.clone(), a1.clone());
t_2 = k_std_set_size_09cafd70(t_1);
t_3 = __nm_blt(t_0, t_2);
if (t_3) != 0 {
r_26 = k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab();
} else {
let mut t_4: Tstd_Option_3723395b;
let mut r_25: Arc<Vec<Tstd_Tuple2_075b27df>>;
t_4 = a0.f_5.f_12.clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_25 = k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_5: Tstd_Map_4319e4a8;
let mut t_6: Arc<Vec<Tstd_Tuple2_91c38160>>;
let mut t_7: Arc<Vec<Tstd_Tuple2_075b27df>>;
let mut t_8: Arc<Vec<Tstd_Tuple2_075b27df>>;
let mut t_10: u64;
let mut t_11: u64;
v_5 = __f0;
t_6 = k_std_map_entries_b25383ff(v_5);
t_7 = k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab();
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.agents.visible_operations");
let mut t_9: Tstd_Tuple2_91c38160;
let mut t_13: Tstd_Option_f2a84d40;
let mut r_15: Tstrata_types_AgentPolicy;
let mut x_16: Tstrata_types_AgentPolicy;
let mut t_17: Tstrata_types_AgentPolicy;
let mut t_18: u8;
let mut t_19: u8;
let mut t_20: Tstrata_types_Principal;
let mut t_21: u8;
let mut t_22: u8;
let mut r_24: Arc<Vec<Tstd_Tuple2_075b27df>>;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
t_13 = t_9.f_1.f_7.clone();
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2a84d40::C0 => {
r_15 = __nm_c2b8ecf17c007b687();
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
let mut v_14: Tstrata_types_AgentPolicy;
v_14 = __f0;
r_15 = v_14;
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
t_17 = __nm_c2b8ecf17c007b687();
t_18 = k_strata_types_AgentPolicy_eq_8cc71127_u(x_16.clone(), t_17);
t_19 = ((t_18) ^ (1u8));
t_20 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_21 = k_strata_kernel_agents_may_invoke_d72525f1_u(a0.clone(), t_20, t_9.f_1);
t_22 = ((t_19) & (t_21));
if (t_22) != 0 {
let mut t_23: Tstd_Tuple2_075b27df;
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

fn k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab__nm_init() -> Arc<Vec<Tstd_Tuple2_075b27df>> {
return Arc::new(Vec::<Tstd_Tuple2_075b27df>::new());
}

pub fn k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab() -> Arc<Vec<Tstd_Tuple2_075b27df>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab, k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab__nm_init)) }

struct __nm_Ks {
__nm_c2b8ecf17c007b687: std::cell::RefCell<Option<Tstrata_types_AgentPolicy>>,
__nm_c8d067e32915063b8: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_t33deacaf9b8309be: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3e511fe5dab1147c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t475b5314e5e55712: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8a5ffd82d9816364: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf62b7c476818f567: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_075b27df>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c2b8ecf17c007b687: std::cell::RefCell::new(None), __nm_c8d067e32915063b8: std::cell::RefCell::new(None), __nm_t33deacaf9b8309be: std::cell::RefCell::new(None), __nm_t3e511fe5dab1147c: std::cell::RefCell::new(None), __nm_t475b5314e5e55712: std::cell::RefCell::new(None), __nm_t8a5ffd82d9816364: std::cell::RefCell::new(None), __nm_tf62b7c476818f567: std::cell::RefCell::new(None), k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4: std::cell::RefCell::new(None), k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c2b8ecf17c007b687() -> Tstrata_types_AgentPolicy { __NM_KS.with(|k| __nm_kget(&k.__nm_c2b8ecf17c007b687, || Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) })) }
#[inline]
fn __nm_c8d067e32915063b8() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_c8d067e32915063b8, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) })) }
#[inline]
fn __nm_t33deacaf9b8309be() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t33deacaf9b8309be, || Arc::new(String::from("agent-approve")))) }
#[inline]
fn __nm_t3e511fe5dab1147c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3e511fe5dab1147c, || Arc::new(String::from("manage members")))) }
#[inline]
fn __nm_t475b5314e5e55712() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t475b5314e5e55712, || Arc::new(String::from("manage the schema")))) }
#[inline]
fn __nm_t8a5ffd82d9816364() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8a5ffd82d9816364, || Arc::new(String::from("capability ")))) }
#[inline]
fn __nm_tf62b7c476818f567() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf62b7c476818f567, || Arc::new(String::from("the owner role")))) }

