#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;

pub fn k_strata_kernel_activation_activated_e6d5e91a(mut a0: Tstrata_types_AutomationDef) -> Tstrata_types_AutomationDef {
let mut t_0: Tstd_Option_7689685b;
t_0 = k_strata_kernel_activation_activated_e6d5e91a_k18774c13();
return Tstrata_types_AutomationDef { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: t_0 };
}

fn k_strata_kernel_activation_activated_e6d5e91a_k18774c13__nm_init() -> Tstd_Option_7689685b {
let mut t_0: Tstrata_types_AutomationState;
t_0 = __nm_c5b4083321005efa4();
return Tstd_Option_7689685b { v: Arc::new(__nm_Tstd_Option_7689685b::C1(t_0)) };
}

pub fn k_strata_kernel_activation_activated_e6d5e91a_k18774c13() -> Tstd_Option_7689685b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_activation_activated_e6d5e91a_k18774c13, k_strata_kernel_activation_activated_e6d5e91a_k18774c13__nm_init)) }

pub fn k_strata_kernel_activation_inactive_detail_6fd0121a(mut a0: Tstrata_types_AutomationDef) -> Arc<String> {
let mut x_0: Arc<String>;
let mut t_1: Tstrata_types_AutomationState;
let mut r_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
x_0 = a0.f_0.f_0.clone();
t_1 = k_strata_kernel_activation_state_of_a060d0f5(a0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationState::C0 => {
r_2 = __nm_t73e1ba5feb5a9c4d();
}
__nm_Tstrata_types_AutomationState::C1 => {
r_2 = __nm_t5dc2340eacd63a81();
}
__nm_Tstrata_types_AutomationState::C2 => {
r_2 = __nm_te92e624d141b2a03();
}
_ => {
__nm_trap();
}
}
}
t_3 = __nm_cat(r_2, &*{", not active"});
t_4 = __nm_cat(__nm_t37ff06bfdfdc9b43(), &*{t_3});
t_5 = __nm_cat(x_0, &*{t_4});
return __nm_cat(__nm_t46d131d99258791c(), &*{t_5});
}

pub fn k_strata_kernel_activation_is_active_34143fdf(mut a0: Tstrata_types_AutomationDef) -> u8 {
let mut t_0: Tstrata_types_AutomationState;
let mut t_1: Tstrata_types_AutomationState;
t_0 = k_strata_kernel_activation_state_of_a060d0f5(a0);
t_1 = __nm_c5b4083321005efa4();
return k_strata_types_AutomationState_eq_8be894b7_u(t_0, t_1);
}

pub fn k_strata_kernel_activation_state_of_a060d0f5(mut a0: Tstrata_types_AutomationDef) -> Tstrata_types_AutomationState {
let mut r_3: Tstrata_types_AutomationState;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
let mut r_1: Tstrata_types_AutomationState;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7689685b::C0 => {
r_1 = __nm_c5b4083321005efa4();
}
__nm_Tstd_Option_7689685b::C1(__f0) => {
let mut v_0: Tstrata_types_AutomationState;
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
r_3 = r_1;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
r_3 = __nm_c02285805665b8fe8();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

struct __nm_Ks {
__nm_c02285805665b8fe8: std::cell::RefCell<Option<Tstrata_types_AutomationState>>,
__nm_c5b4083321005efa4: std::cell::RefCell<Option<Tstrata_types_AutomationState>>,
__nm_t37ff06bfdfdc9b43: std::cell::RefCell<Option<Arc<String>>>,
__nm_t46d131d99258791c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5dc2340eacd63a81: std::cell::RefCell<Option<Arc<String>>>,
__nm_t73e1ba5feb5a9c4d: std::cell::RefCell<Option<Arc<String>>>,
__nm_te92e624d141b2a03: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_activation_activated_e6d5e91a_k18774c13: std::cell::RefCell<Option<Tstd_Option_7689685b>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c02285805665b8fe8: std::cell::RefCell::new(None), __nm_c5b4083321005efa4: std::cell::RefCell::new(None), __nm_t37ff06bfdfdc9b43: std::cell::RefCell::new(None), __nm_t46d131d99258791c: std::cell::RefCell::new(None), __nm_t5dc2340eacd63a81: std::cell::RefCell::new(None), __nm_t73e1ba5feb5a9c4d: std::cell::RefCell::new(None), __nm_te92e624d141b2a03: std::cell::RefCell::new(None), k_strata_kernel_activation_activated_e6d5e91a_k18774c13: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c02285805665b8fe8() -> Tstrata_types_AutomationState { __NM_KS.with(|k| __nm_kget(&k.__nm_c02285805665b8fe8, || Tstrata_types_AutomationState { v: Arc::new(__nm_Tstrata_types_AutomationState::C2) })) }
#[inline]
fn __nm_c5b4083321005efa4() -> Tstrata_types_AutomationState { __NM_KS.with(|k| __nm_kget(&k.__nm_c5b4083321005efa4, || Tstrata_types_AutomationState { v: Arc::new(__nm_Tstrata_types_AutomationState::C1) })) }
#[inline]
fn __nm_t37ff06bfdfdc9b43() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t37ff06bfdfdc9b43, || Arc::new(String::from(" is ")))) }
#[inline]
fn __nm_t46d131d99258791c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t46d131d99258791c, || Arc::new(String::from("automation ")))) }
#[inline]
fn __nm_t5dc2340eacd63a81() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5dc2340eacd63a81, || Arc::new(String::from("active")))) }
#[inline]
fn __nm_t73e1ba5feb5a9c4d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t73e1ba5feb5a9c4d, || Arc::new(String::from("draft")))) }
#[inline]
fn __nm_te92e624d141b2a03() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te92e624d141b2a03, || Arc::new(String::from("suspended")))) }

