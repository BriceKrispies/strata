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
let mut t_0: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut t_1: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
t_0 = Tstrata_types_AutomationState { v: Arc::new(__nm_Tstrata_types_AutomationState::C1) };
t_1 = Tstd_Option_7689685b { v: Arc::new(__nm_Tstd_Option_7689685b::C1(t_0)) };
return Tstrata_types_AutomationDef { f_9: t_1, ..a0 };
}

pub fn k_strata_kernel_activation_inactive_detail_6fd0121a(mut a0: Tstrata_types_AutomationDef) -> Arc<str> {
let mut t_0: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut r_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
x_1 = t_0.f_0.clone();
t_2 = k_strata_kernel_activation_state_of_a060d0f5(a0);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationState::C0 => {
r_3 = Arc::<str>::from("draft");
}
__nm_Tstrata_types_AutomationState::C1 => {
r_3 = Arc::<str>::from("active");
}
__nm_Tstrata_types_AutomationState::C2 => {
r_3 = Arc::<str>::from("suspended");
}
_ => {
__nm_trap();
}
}
}
t_4 = __nm_cat(&*(r_3), &*(Arc::<str>::from(", not active")));
t_5 = __nm_cat(&*(Arc::<str>::from(" is ")), &*(t_4));
t_6 = __nm_cat(&*(x_1), &*(t_5));
return __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_6));
}

pub fn k_strata_kernel_activation_is_active_34143fdf(mut a0: Tstrata_types_AutomationDef) -> u8 {
let mut t_0: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut t_1: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
t_0 = k_strata_kernel_activation_state_of_a060d0f5(a0);
t_1 = Tstrata_types_AutomationState { v: Arc::new(__nm_Tstrata_types_AutomationState::C1) };
return k_strata_types_AutomationState_eq_8be894b7_u(t_0, t_1);
}

pub fn k_strata_kernel_activation_state_of_a060d0f5(mut a0: Tstrata_types_AutomationDef) -> Tstrata_types_AutomationState {
let mut t_0: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_1: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut v_2: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut r_3: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut v_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_5: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
t_1 = a0.f_9.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_7689685b::C0 => {
r_3 = Tstrata_types_AutomationState { v: Arc::new(__nm_Tstrata_types_AutomationState::C1) };
}
__nm_Tstd_Option_7689685b::C1(__f0) => {
v_2 = __f0.clone();
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
r_5 = r_3;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_4 = __f0.clone();
r_5 = Tstrata_types_AutomationState { v: Arc::new(__nm_Tstrata_types_AutomationState::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

