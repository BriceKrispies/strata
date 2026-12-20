#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_declared_types::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_json::*;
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
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("fieldnotes")); __nm_push("strata.substrate.theme.THEMES", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("neutral")); __nm_push("strata.substrate.theme.THEMES", &mut __t, __v); __t };
}

pub fn k_strata_substrate_theme_THEMES_beed5fb1_k256eea0c() -> Arc<Vec<Arc<String>>> { __nm_konst(13854649546747593799u64, "k_strata_substrate_theme_THEMES_beed5fb1_k256eea0c", k_strata_substrate_theme_THEMES_beed5fb1_k256eea0c__nm_init) }

pub fn k_strata_substrate_theme_THEME_SETTING_390488f4(mut a0: u8) -> Arc<String> {
return k_strata_substrate_theme_THEME_SETTING_390488f4_k95fb21af();
}

fn k_strata_substrate_theme_THEME_SETTING_390488f4_k95fb21af__nm_init() -> Arc<String> {
return Arc::new(String::from("ui_theme"));
}

pub fn k_strata_substrate_theme_THEME_SETTING_390488f4_k95fb21af() -> Arc<String> { __nm_konst(10696236340514787459u64, "k_strata_substrate_theme_THEME_SETTING_390488f4_k95fb21af", k_strata_substrate_theme_THEME_SETTING_390488f4_k95fb21af__nm_init) }

pub fn k_strata_substrate_theme_known_theme_ab1e5e49(mut a0: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut r_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_9: Arc<String> = Arc::new(String::new());
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_substrate_theme_THEMES_beed5fb1(0u8);
t_1 = k_strata_substrate_theme_known_theme_ab1e5e49_ka4990757();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.theme.known_theme");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_7 = __nm_seq(&*{t_3.clone()}, &*{a0.clone()});
if (t_7) != 0 {
r_8 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_3)) };
} else {
r_8 = k_strata_substrate_theme_known_theme_ab1e5e49_ka4990757();
}
r_10 = r_8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_9 = __f0.clone();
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

fn k_strata_substrate_theme_known_theme_ab1e5e49_ka4990757__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_theme_known_theme_ab1e5e49_ka4990757() -> Tstd_Option_ac72a09a { __nm_konst(14980786404316327434u64, "k_strata_substrate_theme_known_theme_ab1e5e49_ka4990757", k_strata_substrate_theme_known_theme_ab1e5e49_ka4990757__nm_init) }

pub fn k_strata_substrate_theme_pick_fdf352aa_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Tstd_Option_c822ccc5) -> Tstd_Option_ac72a09a {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_14 = k_strata_substrate_theme_pick_fdf352aa_u_k0db40690();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_types_Value_as_str_0cf6370d(v_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = k_strata_substrate_theme_pick_fdf352aa_u_k0db40690();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_2 = __f0;
t_3 = k_strata_substrate_theme_pick_fdf352aa_u_k0db40690();
t_4 = t_3;
t_6 = 0u64;
t_7 = (a0.len() as u64);
'l_L_8: loop {
__nm_tick("strata.substrate.theme.pick");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = a0[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_9 = __nm_seq(&*{t_5.clone()}, &*{v_2.clone()});
if (t_9) != 0 {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_5)) };
} else {
r_10 = k_strata_substrate_theme_pick_fdf352aa_u_k0db40690();
}
r_12 = r_10;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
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

fn k_strata_substrate_theme_pick_fdf352aa_u_k0db40690__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_theme_pick_fdf352aa_u_k0db40690() -> Tstd_Option_ac72a09a { __nm_konst(9349986205629340609u64, "k_strata_substrate_theme_pick_fdf352aa_u_k0db40690", k_strata_substrate_theme_pick_fdf352aa_u_k0db40690__nm_init) }

pub fn k_strata_substrate_theme_record_theme_802e47aa(mut a0: Tstd_Map_53439446) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_6: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_substrate_theme_record_theme_802e47aa_k0a2ed2a5();
t_1 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_2 = __f0;
t_3 = k_strata_substrate_theme_THEMES_beed5fb1(0u8);
t_4 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_5 = k_std_map_get_3d9cea3a_u(t_4, a0, v_2);
r_7 = k_strata_substrate_theme_pick_fdf352aa_u(t_3, t_5);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_6 = __f0;
r_7 = k_strata_substrate_theme_record_theme_802e47aa_k771a4c29();
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_substrate_theme_record_theme_802e47aa_k0a2ed2a5__nm_init() -> Arc<String> {
return Arc::new(String::from("theme"));
}

pub fn k_strata_substrate_theme_record_theme_802e47aa_k0a2ed2a5() -> Arc<String> { __nm_konst(7278951539758776767u64, "k_strata_substrate_theme_record_theme_802e47aa_k0a2ed2a5", k_strata_substrate_theme_record_theme_802e47aa_k0a2ed2a5__nm_init) }

fn k_strata_substrate_theme_record_theme_802e47aa_k771a4c29__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_theme_record_theme_802e47aa_k771a4c29() -> Tstd_Option_ac72a09a { __nm_konst(509385620016010291u64, "k_strata_substrate_theme_record_theme_802e47aa_k771a4c29", k_strata_substrate_theme_record_theme_802e47aa_k771a4c29__nm_init) }

pub fn k_strata_substrate_theme_tenant_theme_c267fe1b(mut a0: Tstrata_types_TenantState) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstrata_types_Result_05a957b3 = Tstrata_types_Result_05a957b3::__nm_zero();
let mut v_2: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_3: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_4: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
let mut v_5: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_7: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_10: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_substrate_theme_THEME_SETTING_390488f4(0u8);
t_1 = k_strata_kernel_model_SettingId_new_27e44e8a(t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
v_2 = __f0;
t_3 = k_strata_substrate_theme_tenant_theme_c267fe1b_k211c8f0a();
t_4 = k_strata_kernel_settings_resolve_93b8e592_u(a0, t_3, v_2);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f4719800::C0(__f0) => {
v_5 = __f0;
t_6 = k_strata_substrate_theme_THEMES_beed5fb1(0u8);
t_7 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_5.f_1)) };
r_9 = k_strata_substrate_theme_pick_fdf352aa_u(t_6, t_7);
}
__nm_Tstrata_types_Result_f4719800::C1(__f0) => {
v_8 = __f0;
r_9 = k_strata_substrate_theme_tenant_theme_c267fe1b_kbac08b99();
}
_ => {
__nm_trap();
}
}
}
r_11 = r_9;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
v_10 = __f0;
r_11 = k_strata_substrate_theme_tenant_theme_c267fe1b_kbac08b99();
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

fn k_strata_substrate_theme_tenant_theme_c267fe1b_k211c8f0a__nm_init() -> Tstrata_types_Principal {
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
}

pub fn k_strata_substrate_theme_tenant_theme_c267fe1b_k211c8f0a() -> Tstrata_types_Principal { __nm_konst(1445585816797087006u64, "k_strata_substrate_theme_tenant_theme_c267fe1b_k211c8f0a", k_strata_substrate_theme_tenant_theme_c267fe1b_k211c8f0a__nm_init) }

fn k_strata_substrate_theme_tenant_theme_c267fe1b_kbac08b99__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_theme_tenant_theme_c267fe1b_kbac08b99() -> Tstd_Option_ac72a09a { __nm_konst(4481156042925892914u64, "k_strata_substrate_theme_tenant_theme_c267fe1b_kbac08b99", k_strata_substrate_theme_tenant_theme_c267fe1b_kbac08b99__nm_init) }

