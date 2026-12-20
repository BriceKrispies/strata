#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_int::*;
use nmk_std_set::*;
use nmk_std_str_cyc_1::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_canon_cyc::*;
use nmk_strata_kernel_model::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_audience_AudienceClass {
C0,
C1(Tstd_Set_a4e5261e),
C2(Tstrata_types_Principal),
}
#[derive(Clone)]
pub struct Tstrata_kernel_audience_AudienceClass { pub v: Arc<__nm_Tstrata_kernel_audience_AudienceClass> }

impl Tstrata_kernel_audience_AudienceClass {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_audience_AudienceClass { v: Arc::new(__nm_Tstrata_kernel_audience_AudienceClass::C0) } }
}

pub fn k_strata_kernel_audience_AudienceClass_is__f341b0cc(mut a0: Tstrata_kernel_audience_AudienceClass) -> u8 {
let mut v_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut r_2: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_audience_AudienceClass::C0 => {
r_2 = 1u8;
}
__nm_Tstrata_kernel_audience_AudienceClass::C1(__f0) => {
v_0 = __f0.clone();
r_2 = 1u8;
}
__nm_Tstrata_kernel_audience_AudienceClass::C2(__f0) => {
v_1 = __f0.clone();
r_2 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_audience_AudienceClass_key_4165a991(mut a0: Tstrata_kernel_audience_AudienceClass) -> Tstd_Option_ac72a09a {
let mut v_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_2: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut r_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_audience_AudienceClass::C0 => {
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("system"))) };
}
__nm_Tstrata_kernel_audience_AudienceClass::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_2 = k_strata_kernel_json_set_31bb4736_u(t_1, v_0);
t_3 = k_strata_kernel_json_text_9f83c7e0(t_2);
t_4 = __nm_cat(&*(Arc::<str>::from("roles:")), &*(t_3));
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_4)) };
}
__nm_Tstrata_kernel_audience_AudienceClass::C2(__f0) => {
v_5 = __f0.clone();
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

