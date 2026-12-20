#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_ui_elements_69a404f6(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8c469107>> {
let mut v_0: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut r_1: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_edc7e578::C0 => {
r_1 = k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca();
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_entries_c6eef0b2(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca__nm_init() -> Arc<Vec<Tstd_Tuple2_8c469107>> {
return Arc::new(Vec::<Tstd_Tuple2_8c469107>::new());
}

pub fn k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca() -> Arc<Vec<Tstd_Tuple2_8c469107>> { __nm_konst(12542018627790834533u64, "k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca", k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca__nm_init) }

pub fn k_strata_kernel_ui_presentation_of_79e1ccba_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Tstd_Option_15e9a4e0 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut t_2: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_8: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_9: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_10: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_11: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_12: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut r_15: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut v_16: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_17: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
t_0 = k_strata_kernel_ui_elements_69a404f6(a0);
t_1 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ui.presentation_of");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_15e9a4e0::C0 => {
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_7 = __f0;
r_15 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_8 = __f0;
r_15 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_9 = __f0;
r_15 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_10 = __f0;
r_15 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_11 = __f0;
r_15 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_12 = __f0;
t_13 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_12.f_0.clone(), a1.clone());
if (t_13) != 0 {
r_14 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C1(v_12)) };
} else {
r_14 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
v_16 = __f0.clone();
r_17 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_17;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8__nm_init() -> Tstd_Option_15e9a4e0 {
return Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}

pub fn k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8() -> Tstd_Option_15e9a4e0 { __nm_konst(8483880147375776346u64, "k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8", k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8__nm_init) }

