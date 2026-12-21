#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_types_1::*;

pub fn k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(mut a0: u8) -> Arc<String> {
return __nm_te81c311aa928f18e();
}

pub fn k_strata_kernel_automation_automation_name_41922c09(mut a0: Tstrata_types_PrincipalId) -> Tstd_Option_ac72a09a {
let mut x_0: Arc<String>;
let mut t_1: u8;
let mut r_9: Tstd_Option_ac72a09a;
x_0 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_1 = k_std_str_starts_with_27c40306_u(a0.f_0.clone(), x_0.clone());
if (t_1) != 0 {
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: u64;
let mut t_8: Arc<String>;
t_2 = __nm_bofu(((__nm_sblen(&*{x_0.as_str()})) as u128));
t_3 = __nm_bofu(((__nm_sblen(&*{a0.f_0.as_str()})) as u128));
t_4 = __nm_bofu(((__nm_sblen(&*{x_0})) as u128));
t_5 = __nm_bsub(t_3, t_4);
t_6 = __nm_bofu(((__nm_sblen(&*{a0.f_0.as_str()})) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_2.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_2.clone()), t_5.clone())))))))) != 0 {
__nm_fail("strata.kernel.automation.automation_named", &*{"str.slice: range out of bounds"});
} else {
}
t_7 = (((__nm_btos(t_2.clone())) as u64)).wrapping_add(((__nm_btos(t_5.clone())) as u64));
if ((((((__nm_sbound(&*{a0.f_0.as_str()}, ((__nm_btos(t_2.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.f_0.as_str()}, t_7)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.automation.automation_named", &*{"str.slice: not on character boundaries"});
} else {
}
t_8 = __nm_sslice(&*{a0.f_0}, ((__nm_btos(t_2)) as u64), ((__nm_btos(t_5)) as u64));
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_8)) };
} else {
r_9 = __nm_ce976b50b3a22bcf2();
}
return r_9;
}

pub fn k_strata_kernel_automation_automation_role_d889f745_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId) -> Tstd_Option_c3522f9c {
let mut t_0: Tstd_Option_ac72a09a;
let mut r_11: Tstd_Option_c3522f9c;
t_0 = k_strata_kernel_automation_automation_name_41922c09(a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = __nm_c983bbe54bab08cd4();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_1: Arc<String>;
let mut r_10: Tstd_Set_a4e5261e;
v_1 = __f0;
{ let __nm_s = a0.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_10 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_2: Tstd_Map_2d8a65c3;
let mut t_3: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_4: Tstrata_types_WorkflowId;
let mut t_5: Tstd_Option_83b42bd5;
let mut r_9: Tstd_Set_a4e5261e;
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
let mut v_6: Tstrata_types_AutomationDef;
let mut r_8: Tstd_Set_a4e5261e;
v_6 = __f0;
{ let __nm_s = v_6.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
r_8 = v_6.f_2.f_0;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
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

struct __nm_Ks {
__nm_c983bbe54bab08cd4: std::cell::RefCell<Option<Tstd_Option_c3522f9c>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_te81c311aa928f18e: std::cell::RefCell<Option<Arc<String>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c983bbe54bab08cd4: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_te81c311aa928f18e: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c983bbe54bab08cd4() -> Tstd_Option_c3522f9c { __NM_KS.with(|k| __nm_kget(&k.__nm_c983bbe54bab08cd4, || Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_te81c311aa928f18e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te81c311aa928f18e, || Arc::new(String::from("automation:")))) }

