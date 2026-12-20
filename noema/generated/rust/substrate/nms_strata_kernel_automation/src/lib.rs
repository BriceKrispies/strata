#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_types_1::*;

pub fn k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(mut a0: u8) -> Arc<String> {
return k_strata_kernel_automation_AUTOMATION_PREF_5af374f8_k945f295d();
}

fn k_strata_kernel_automation_AUTOMATION_PREF_5af374f8_k945f295d__nm_init() -> Arc<String> {
return Arc::new(String::from("automation:"));
}

pub fn k_strata_kernel_automation_AUTOMATION_PREF_5af374f8_k945f295d() -> Arc<String> { __nm_konst(18313222469351335551u64, "k_strata_kernel_automation_AUTOMATION_PREF_5af374f8_k945f295d", k_strata_kernel_automation_AUTOMATION_PREF_5af374f8_k945f295d__nm_init) }

pub fn k_strata_kernel_automation_automation_name_41922c09(mut a0: Tstrata_types_PrincipalId) -> Tstd_Option_ac72a09a {
let mut x_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut r_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
x_0 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_1 = k_std_str_starts_with_27c40306_u(a0.f_0.clone(), x_0.clone());
if (t_1) != 0 {
t_2 = __nm_bofu(((__nm_sblen(&*{x_0.clone()})) as u128));
t_3 = __nm_bofu(((__nm_sblen(&*{a0.f_0.clone()})) as u128));
t_4 = __nm_bofu(((__nm_sblen(&*{x_0})) as u128));
t_5 = __nm_bsub(t_3, t_4);
t_6 = __nm_bofu(((__nm_sblen(&*{a0.f_0.clone()})) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_2.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_2.clone()), t_5.clone())))))))) != 0 {
__nm_fail("strata.kernel.automation.automation_named", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_7 = (((__nm_btos(t_2.clone())) as u64)).wrapping_add(((__nm_btos(t_5.clone())) as u64));
if ((((((__nm_sbound(&*{a0.f_0.clone()}, ((__nm_btos(t_2.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.f_0.clone()}, t_7)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.automation.automation_named", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_8 = __nm_sslice(&*{a0.f_0}, ((__nm_btos(t_2)) as u64), ((__nm_btos(t_5)) as u64));
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_8)) };
} else {
r_9 = k_strata_kernel_automation_automation_name_41922c09_kc924defb();
}
return r_9;
}

fn k_strata_kernel_automation_automation_name_41922c09_kc924defb__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_automation_automation_name_41922c09_kc924defb() -> Tstd_Option_ac72a09a { __nm_konst(17944977196442978819u64, "k_strata_kernel_automation_automation_name_41922c09_kc924defb", k_strata_kernel_automation_automation_name_41922c09_kc924defb__nm_init) }

pub fn k_strata_kernel_automation_automation_role_d889f745_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId) -> Tstd_Option_c3522f9c {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_5: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut v_6: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_8: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_10: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_11: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
t_0 = k_strata_kernel_automation_automation_name_41922c09(a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = k_strata_kernel_automation_automation_role_d889f745_u_k5ce3bcc6();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1 = __f0;
{ let __nm_s = a0.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_10 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_2 = __f0;
t_3 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_4 = Tstrata_types_WorkflowId { f_0: v_1 };
t_5 = k_std_map_get_6bbdd595_u(t_3, v_2, t_4);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_83b42bd5::C0 => {
r_9 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
v_6 = __f0;
{ let __nm_s = v_6.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
r_8 = v_6.f_2.f_0;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_7 = __f0;
r_8 = k_std_set_empty_1c7e9b02();
}
_ => {
__nm_trap();
}
}
}
r_9 = r_8;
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
r_11 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C1(r_10)) };
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

fn k_strata_kernel_automation_automation_role_d889f745_u_k5ce3bcc6__nm_init() -> Tstd_Option_c3522f9c {
return Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C0) };
}

pub fn k_strata_kernel_automation_automation_role_d889f745_u_k5ce3bcc6() -> Tstd_Option_c3522f9c { __nm_konst(17981851020325222045u64, "k_strata_kernel_automation_automation_role_d889f745_u_k5ce3bcc6", k_strata_kernel_automation_automation_role_d889f745_u_k5ce3bcc6__nm_init) }

