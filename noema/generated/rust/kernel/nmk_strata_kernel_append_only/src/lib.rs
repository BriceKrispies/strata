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

pub fn k_strata_kernel_append_only_is_append_only_1ab4676b(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_kernel_append_only_is_append_only_1ab4676b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
}

pub fn k_strata_kernel_append_only_is_append_only_1ab4676b_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_4: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_6: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = cp_1.f_1.clone();
t_4 = k_std_map_get_72d7be2b_u(t_2, t_3, a0);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0.clone();
t_6 = v_5.f_10.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_8 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_7 = __f0.clone();
r_8 = v_7;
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
return r_9;
}

pub fn k_strata_kernel_append_only_is_append_only_1ab4676b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_10.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_6 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5;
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
return r_7;
}

