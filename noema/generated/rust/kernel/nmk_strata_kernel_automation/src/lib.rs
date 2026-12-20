#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_types_1::*;

pub fn k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("automation:");
}

pub fn k_strata_kernel_automation_automation_name_41922c09(mut a0: Tstrata_types_PrincipalId) -> Tstd_Option_ac72a09a {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u8 = 0u8;
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Big = Big::default();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u64 = 0u64;
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
x_0 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_1 = a0.f_0.clone();
t_2 = k_std_str_starts_with_27c40306_u(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = a0.f_0.clone();
t_4 = __nm_bofu(((__nm_sblen(&*(x_0.clone()))) as u128));
t_5 = a0.f_0.clone();
t_6 = __nm_bofu(((__nm_sblen(&*(t_5))) as u128));
t_7 = __nm_bofu(((__nm_sblen(&*(x_0))) as u128));
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu(((__nm_sblen(&*(t_3.clone()))) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("strata.kernel.automation.automation_named", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_10 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(t_8.clone())) as u64));
if ((((((__nm_sbound(&*(t_3.clone()), ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_3.clone()), t_10)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.automation.automation_named", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_11 = __nm_sslice(&*(t_3), ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
} else {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
return r_12;
}

pub fn k_strata_kernel_automation_automation_prin_d898dc0a(mut a0: Tstrata_types_WorkflowId) -> Tstrata_types_PrincipalId {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_1 = a0.f_0.clone();
t_2 = __nm_cat(&*(t_0), &*(t_1));
return Tstrata_types_PrincipalId { f_0: t_2 };
}

pub fn k_strata_kernel_automation_automation_role_d889f745_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId) -> Tstd_Option_c3522f9c {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_3: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_6: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut v_7: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_8: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_9: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_12: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_13: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_14: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
t_0 = k_strata_kernel_automation_automation_name_41922c09(a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_11.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_13 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_3 = __f0.clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_5 = Tstrata_types_WorkflowId { f_0: v_1 };
t_6 = k_std_map_get_6bbdd595_u(t_4, v_3, t_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_83b42bd5::C0 => {
r_12 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
v_7 = __f0.clone();
t_8 = v_7.f_8.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
t_9 = v_7.f_2.clone();
r_11 = t_9.f_0.clone();
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_10 = __f0.clone();
r_11 = k_std_set_empty_1c7e9b02();
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
r_14 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C1(r_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

