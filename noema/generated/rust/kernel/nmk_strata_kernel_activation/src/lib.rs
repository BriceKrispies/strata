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
use nmk_strata_types_3::*;

pub fn k_strata_kernel_activation_activated_e6d5e91a(mut a0: Tstrata_types_AutomationDef) -> Tstrata_types_AutomationDef {
let mut t_0: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
t_0 = k_strata_kernel_activation_activated_e6d5e91a_k18774c13();
return Tstrata_types_AutomationDef { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: t_0 };
}

fn k_strata_kernel_activation_activated_e6d5e91a_k18774c13__nm_init() -> Tstd_Option_7689685b {
let mut t_0: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
t_0 = Tstrata_types_AutomationState { v: Arc::new(__nm_Tstrata_types_AutomationState::C1) };
return Tstd_Option_7689685b { v: Arc::new(__nm_Tstd_Option_7689685b::C1(t_0)) };
}

pub fn k_strata_kernel_activation_activated_e6d5e91a_k18774c13() -> Tstd_Option_7689685b { __nm_konst(2586461792971957903u64, "k_strata_kernel_activation_activated_e6d5e91a_k18774c13", k_strata_kernel_activation_activated_e6d5e91a_k18774c13__nm_init) }

pub fn k_strata_kernel_activation_inactive_detail_6fd0121a(mut a0: Tstrata_types_AutomationDef) -> Arc<String> {
let mut x_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut r_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
x_0 = a0.f_0.f_0.clone();
t_1 = k_strata_kernel_activation_inactive_detail_6fd0121a_k063d91b4();
t_2 = k_strata_kernel_activation_inactive_detail_6fd0121a_keb0b4c0d();
t_3 = k_strata_kernel_activation_state_of_a060d0f5(a0);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationState::C0 => {
r_4 = k_strata_kernel_activation_inactive_detail_6fd0121a_ka4c65095();
}
__nm_Tstrata_types_AutomationState::C1 => {
r_4 = k_strata_kernel_activation_inactive_detail_6fd0121a_k99fbb9c1();
}
__nm_Tstrata_types_AutomationState::C2 => {
r_4 = k_strata_kernel_activation_inactive_detail_6fd0121a_k0302f3dd();
}
_ => {
__nm_trap();
}
}
}
t_5 = k_strata_kernel_activation_inactive_detail_6fd0121a_k6d810fb0();
t_6 = __nm_cat(r_4, &*{t_5});
t_7 = __nm_cat(t_2, &*{t_6});
t_8 = __nm_cat(x_0, &*{t_7});
return __nm_cat(t_1, &*{t_8});
}

fn k_strata_kernel_activation_inactive_detail_6fd0121a_k0302f3dd__nm_init() -> Arc<String> {
return Arc::new(String::from("suspended"));
}

pub fn k_strata_kernel_activation_inactive_detail_6fd0121a_k0302f3dd() -> Arc<String> { __nm_konst(8113324452903626463u64, "k_strata_kernel_activation_inactive_detail_6fd0121a_k0302f3dd", k_strata_kernel_activation_inactive_detail_6fd0121a_k0302f3dd__nm_init) }

fn k_strata_kernel_activation_inactive_detail_6fd0121a_k063d91b4__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_activation_inactive_detail_6fd0121a_k063d91b4() -> Arc<String> { __nm_konst(415411130053700818u64, "k_strata_kernel_activation_inactive_detail_6fd0121a_k063d91b4", k_strata_kernel_activation_inactive_detail_6fd0121a_k063d91b4__nm_init) }

fn k_strata_kernel_activation_inactive_detail_6fd0121a_k6d810fb0__nm_init() -> Arc<String> {
return Arc::new(String::from(", not active"));
}

pub fn k_strata_kernel_activation_inactive_detail_6fd0121a_k6d810fb0() -> Arc<String> { __nm_konst(5653960472784477931u64, "k_strata_kernel_activation_inactive_detail_6fd0121a_k6d810fb0", k_strata_kernel_activation_inactive_detail_6fd0121a_k6d810fb0__nm_init) }

fn k_strata_kernel_activation_inactive_detail_6fd0121a_k99fbb9c1__nm_init() -> Arc<String> {
return Arc::new(String::from("active"));
}

pub fn k_strata_kernel_activation_inactive_detail_6fd0121a_k99fbb9c1() -> Arc<String> { __nm_konst(3656002714724961154u64, "k_strata_kernel_activation_inactive_detail_6fd0121a_k99fbb9c1", k_strata_kernel_activation_inactive_detail_6fd0121a_k99fbb9c1__nm_init) }

fn k_strata_kernel_activation_inactive_detail_6fd0121a_ka4c65095__nm_init() -> Arc<String> {
return Arc::new(String::from("draft"));
}

pub fn k_strata_kernel_activation_inactive_detail_6fd0121a_ka4c65095() -> Arc<String> { __nm_konst(3168745814629632430u64, "k_strata_kernel_activation_inactive_detail_6fd0121a_ka4c65095", k_strata_kernel_activation_inactive_detail_6fd0121a_ka4c65095__nm_init) }

fn k_strata_kernel_activation_inactive_detail_6fd0121a_keb0b4c0d__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_activation_inactive_detail_6fd0121a_keb0b4c0d() -> Arc<String> { __nm_konst(2990637918240211726u64, "k_strata_kernel_activation_inactive_detail_6fd0121a_keb0b4c0d", k_strata_kernel_activation_inactive_detail_6fd0121a_keb0b4c0d__nm_init) }

pub fn k_strata_kernel_activation_is_active_34143fdf(mut a0: Tstrata_types_AutomationDef) -> u8 {
let mut t_0: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut t_1: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
t_0 = k_strata_kernel_activation_state_of_a060d0f5(a0);
t_1 = k_strata_kernel_activation_is_active_34143fdf_kc00b8806();
return k_strata_types_AutomationState_eq_8be894b7_u(t_0, t_1);
}

fn k_strata_kernel_activation_is_active_34143fdf_kc00b8806__nm_init() -> Tstrata_types_AutomationState {
return Tstrata_types_AutomationState { v: Arc::new(__nm_Tstrata_types_AutomationState::C1) };
}

pub fn k_strata_kernel_activation_is_active_34143fdf_kc00b8806() -> Tstrata_types_AutomationState { __nm_konst(11517661830822848080u64, "k_strata_kernel_activation_is_active_34143fdf_kc00b8806", k_strata_kernel_activation_is_active_34143fdf_kc00b8806__nm_init) }

pub fn k_strata_kernel_activation_state_of_a060d0f5(mut a0: Tstrata_types_AutomationDef) -> Tstrata_types_AutomationState {
let mut v_0: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut r_1: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut v_2: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_3: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7689685b::C0 => {
r_1 = k_strata_kernel_activation_state_of_a060d0f5_k1b1236c0();
}
__nm_Tstd_Option_7689685b::C1(__f0) => {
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
v_2 = __f0;
r_3 = k_strata_kernel_activation_state_of_a060d0f5_k272fdaae();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

fn k_strata_kernel_activation_state_of_a060d0f5_k1b1236c0__nm_init() -> Tstrata_types_AutomationState {
return Tstrata_types_AutomationState { v: Arc::new(__nm_Tstrata_types_AutomationState::C1) };
}

pub fn k_strata_kernel_activation_state_of_a060d0f5_k1b1236c0() -> Tstrata_types_AutomationState { __nm_konst(9447784392440653527u64, "k_strata_kernel_activation_state_of_a060d0f5_k1b1236c0", k_strata_kernel_activation_state_of_a060d0f5_k1b1236c0__nm_init) }

fn k_strata_kernel_activation_state_of_a060d0f5_k272fdaae__nm_init() -> Tstrata_types_AutomationState {
return Tstrata_types_AutomationState { v: Arc::new(__nm_Tstrata_types_AutomationState::C2) };
}

pub fn k_strata_kernel_activation_state_of_a060d0f5_k272fdaae() -> Tstrata_types_AutomationState { __nm_konst(7909030630826589860u64, "k_strata_kernel_activation_state_of_a060d0f5_k272fdaae", k_strata_kernel_activation_state_of_a060d0f5_k272fdaae__nm_init) }

