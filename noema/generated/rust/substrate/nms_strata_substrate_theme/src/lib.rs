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
use nms_std_eq::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_declared_types::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_json_decodes::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_settings::*;
use nms_strata_kernel_types::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_substrate_theme_THEMES_beed5fb1(mut a0: u8) -> Arc<Vec<Arc<String>>> {
return k_strata_substrate_theme_THEMES_beed5fb1_k256eea0c();
}

fn k_strata_substrate_theme_THEMES_beed5fb1_k256eea0c__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_t3e87baf8ea111c21(); __nm_push("strata.substrate.theme.THEMES", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = __nm_t365b8df17c1c7c7c(); __nm_push("strata.substrate.theme.THEMES", &mut __t, __v); __t };
}

pub fn k_strata_substrate_theme_THEMES_beed5fb1_k256eea0c() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_theme_THEMES_beed5fb1_k256eea0c, k_strata_substrate_theme_THEMES_beed5fb1_k256eea0c__nm_init)) }

pub fn k_strata_substrate_theme_THEME_SETTING_390488f4(mut a0: u8) -> Arc<String> {
return __nm_t0e11936743ecd0ba();
}

pub fn k_strata_substrate_theme_known_theme_ab1e5e49(mut a0: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_substrate_theme_THEMES_beed5fb1(0u8);
t_1 = __nm_ce976b50b3a22bcf2();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.theme.known_theme");
let mut t_3: Arc<String>;
let mut r_10: Tstd_Option_ac72a09a;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_7: u8;
let mut r_8: Tstd_Option_ac72a09a;
t_7 = __nm_seq(&*{t_3.clone()}, &*{a0.clone()});
if (t_7) != 0 {
r_8 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_3)) };
} else {
r_8 = __nm_ce976b50b3a22bcf2();
}
r_10 = r_8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_10 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_10;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_substrate_theme_pick_fdf352aa_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Tstd_Option_c822ccc5) -> Tstd_Option_ac72a09a {
let mut r_14: Tstd_Option_ac72a09a;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_14 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_0: Tstrata_types_Value;
let mut t_1: Tstd_Option_ac72a09a;
let mut r_13: Tstd_Option_ac72a09a;
v_0 = __f0;
t_1 = k_strata_kernel_types_Value_as_str_0cf6370d(v_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_2: Arc<String>;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_4: Tstd_Option_ac72a09a;
let mut t_6: u64;
let mut t_7: u64;
v_2 = __f0;
t_3 = __nm_ce976b50b3a22bcf2();
t_4 = t_3;
t_6 = 0u64;
t_7 = (a0.len() as u64);
'l_L_8: loop {
__nm_tick("strata.substrate.theme.pick");
let mut t_5: Arc<String>;
let mut r_12: Tstd_Option_ac72a09a;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = a0[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_9: u8;
let mut r_10: Tstd_Option_ac72a09a;
t_9 = __nm_seq(&*{t_5.clone()}, &*{v_2.clone()});
if (t_9) != 0 {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_5)) };
} else {
r_10 = __nm_ce976b50b3a22bcf2();
}
r_12 = r_10;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_12 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_12;
t_6 = (t_6).wrapping_add(1u64);
}
r_13 = t_4;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_substrate_theme_record_theme_802e47aa(mut a0: Tstd_Map_53439446) -> Tstd_Option_ac72a09a {
let mut t_0: Tstrata_types_Result_b389dc1d;
let mut r_6: Tstd_Option_ac72a09a;
t_0 = k_strata_kernel_model_FieldId_new_e8fb91f0(__nm_td74ca09480098321());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_1: Tstrata_types_FieldId;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_4: Tstd_Option_c822ccc5;
v_1 = __f0;
t_2 = k_strata_substrate_theme_THEMES_beed5fb1(0u8);
t_3 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_3d9cea3a_u(t_3, a0, v_1);
r_6 = k_strata_substrate_theme_pick_fdf352aa_u(t_2, t_4);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
r_6 = __nm_ce976b50b3a22bcf2();
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_substrate_theme_tenant_theme_c267fe1b(mut a0: Tstrata_types_TenantState) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String>;
let mut t_1: Tstrata_types_Result_05a957b3;
let mut r_11: Tstd_Option_ac72a09a;
t_0 = k_strata_substrate_theme_THEME_SETTING_390488f4(0u8);
t_1 = k_strata_kernel_model_SettingId_new_27e44e8a(t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
let mut v_2: Tstrata_types_SettingId;
let mut t_3: Tstrata_types_Principal;
let mut t_4: Tstrata_types_Result_f4719800;
let mut r_9: Tstd_Option_ac72a09a;
v_2 = __f0;
t_3 = __nm_c77900374458a0d90();
t_4 = k_strata_kernel_settings_resolve_93b8e592_u(a0, t_3, v_2);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f4719800::C0(__f0) => {
let mut v_5: Tstrata_types_SettingResolution;
let mut t_6: Arc<Vec<Arc<String>>>;
let mut t_7: Tstd_Option_c822ccc5;
v_5 = __f0;
t_6 = k_strata_substrate_theme_THEMES_beed5fb1(0u8);
t_7 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_5.f_1)) };
r_9 = k_strata_substrate_theme_pick_fdf352aa_u(t_6, t_7);
}
__nm_Tstrata_types_Result_f4719800::C1(__f0) => {
r_9 = __nm_ce976b50b3a22bcf2();
}
_ => {
__nm_trap();
}
}
}
r_11 = r_9;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
r_11 = __nm_ce976b50b3a22bcf2();
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

struct __nm_Ks {
__nm_c77900374458a0d90: std::cell::RefCell<Option<Tstrata_types_Principal>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t0e11936743ecd0ba: std::cell::RefCell<Option<Arc<String>>>,
__nm_t365b8df17c1c7c7c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3e87baf8ea111c21: std::cell::RefCell<Option<Arc<String>>>,
__nm_td74ca09480098321: std::cell::RefCell<Option<Arc<String>>>,
k_strata_substrate_theme_THEMES_beed5fb1_k256eea0c: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c77900374458a0d90: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t0e11936743ecd0ba: std::cell::RefCell::new(None), __nm_t365b8df17c1c7c7c: std::cell::RefCell::new(None), __nm_t3e87baf8ea111c21: std::cell::RefCell::new(None), __nm_td74ca09480098321: std::cell::RefCell::new(None), k_strata_substrate_theme_THEMES_beed5fb1_k256eea0c: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c77900374458a0d90() -> Tstrata_types_Principal { __NM_KS.with(|k| __nm_kget(&k.__nm_c77900374458a0d90, || Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t0e11936743ecd0ba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0e11936743ecd0ba, || Arc::new(String::from("ui_theme")))) }
#[inline]
fn __nm_t365b8df17c1c7c7c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t365b8df17c1c7c7c, || Arc::new(String::from("neutral")))) }
#[inline]
fn __nm_t3e87baf8ea111c21() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3e87baf8ea111c21, || Arc::new(String::from("fieldnotes")))) }
#[inline]
fn __nm_td74ca09480098321() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td74ca09480098321, || Arc::new(String::from("theme")))) }

