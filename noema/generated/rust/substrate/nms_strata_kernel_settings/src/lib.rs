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
use nms_strata_kernel_types::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

#[derive(Clone)]
pub struct Tstd_Map_86853304 {
pub f_0: Arc<Vec<Tstd_Tuple2_8bd67f02>>,
}

impl Tstd_Map_86853304 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_86853304 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_796ac884 {
C0,
C1(Tstrata_kernel_settings_PlatformLevel),
}
#[derive(Clone)]
pub struct Tstd_Option_796ac884 { pub v: Arc<__nm_Tstd_Option_796ac884> }

impl Tstd_Option_796ac884 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_796ac884 { v: Arc::new(__nm_Tstd_Option_796ac884::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_8bd67f02 {
pub f_0: Tstrata_types_SettingId,
pub f_1: Tstrata_kernel_settings_PlatformLevel,
}

impl Tstd_Tuple2_8bd67f02 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8bd67f02 { f_0: Tstrata_types_SettingId { f_0: Arc::new(String::new()) }, f_1: Tstrata_kernel_settings_PlatformLevel { f_0: Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) }, f_1: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_settings_PlatformLevel {
pub f_0: Tstd_Option_c822ccc5,
pub f_1: u64,
}

impl Tstrata_kernel_settings_PlatformLevel {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_settings_PlatformLevel { f_0: Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) }, f_1: 0u64 } }
}

pub fn k_std_array_bsearch_be78482c_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>, mut a2: Arc<Vec<Tstd_Tuple2_8bd67f02>>, mut a3: Tstrata_types_SettingId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_cbd8acdc_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_cbd8acdc_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>, mut a2: Arc<Vec<Tstd_Tuple2_8bd67f02>>, mut a3: Tstrata_types_SettingId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_8bd67f02 = Tstd_Tuple2_8bd67f02::__nm_zero();
let mut t_8: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId> = (Arc::new(|_p0: Tstd_Tuple2_8bd67f02| -> Tstrata_types_SettingId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_8bd67f02>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_fst_330401c4(mut a0: Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId {
return a0.f_0;
}

fn k_std_map_empty_5c451277__nm_init() -> Tstd_Map_86853304 {
return k_std_map_empty_5c451277_k001ae533();
}

pub fn k_std_map_empty_5c451277() -> Tstd_Map_86853304 { __nm_konst(8201789530646084026u64, "k_std_map_empty_5c451277", k_std_map_empty_5c451277__nm_init) }

fn k_std_map_empty_5c451277_k001ae533__nm_init() -> Tstd_Map_86853304 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8bd67f02>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_8bd67f02>::new());
return Tstd_Map_86853304 { f_0: t_0 };
}

pub fn k_std_map_empty_5c451277_k001ae533() -> Tstd_Map_86853304 { __nm_konst(14275490430436258067u64, "k_std_map_empty_5c451277_k001ae533", k_std_map_empty_5c451277_k001ae533__nm_init) }

pub fn k_std_map_entries_6b513e65(mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstd_Tuple2_8bd67f02>> {
return a0.f_0;
}

pub fn k_std_map_get_c51762f0_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_86853304, mut a2: Tstrata_types_SettingId) -> Tstd_Option_796ac884 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_8bd67f02>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_8bd67f02 = Tstd_Tuple2_8bd67f02::__nm_zero();
let mut r_6: Tstd_Option_796ac884 = Tstd_Option_796ac884::__nm_zero();
x_0 = k_std_map_search_7c291d80_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_6b513e65(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_796ac884 { v: Arc::new(__nm_Tstd_Option_796ac884::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_c51762f0_u_k486b7266();
}
return r_6;
}

fn k_std_map_get_c51762f0_u_k486b7266__nm_init() -> Tstd_Option_796ac884 {
return Tstd_Option_796ac884 { v: Arc::new(__nm_Tstd_Option_796ac884::C0) };
}

pub fn k_std_map_get_c51762f0_u_k486b7266() -> Tstd_Option_796ac884 { __nm_konst(6343602747868873330u64, "k_std_map_get_c51762f0_u_k486b7266", k_std_map_get_c51762f0_u_k486b7266__nm_init) }

pub fn k_std_map_search_7c291d80_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_86853304, mut a2: Tstrata_types_SettingId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId> = (Arc::new(|_p0: Tstd_Tuple2_8bd67f02| -> Tstrata_types_SettingId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_8bd67f02>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_8bd67f02| -> Tstrata_types_SettingId { k_std_fst_330401c4(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>) };
t_1 = k_std_map_entries_6b513e65(a1);
return k_std_array_bsearch_be78482c_u(a0, t_0, t_1, a2);
}

pub fn k_strata_kernel_settings_SETTING_DEFINE_338b7429(mut a0: u8) -> Arc<String> {
return k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8();
}

fn k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8__nm_init() -> Arc<String> {
return Arc::new(String::from("setting-define"));
}

pub fn k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8() -> Arc<String> { __nm_konst(4271731950880858706u64, "k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8", k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8__nm_init) }

pub fn k_strata_kernel_settings_definition_4873b07d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Option_81423e43 {
let mut x_0: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut v_1: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut x_4: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_7: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_8: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_14: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_15: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_16: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_17: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
x_0 = a0.f_13;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d569fa66::C0 => {
r_3 = k_strata_kernel_settings_definition_4873b07d_u_k42c17bab();
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_074f7c47_u(t_2, v_1, a1.clone());
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
t_5 = k_strata_kernel_settings_platform_definiti_0b489131(0u8);
t_6 = k_strata_kernel_settings_definition_4873b07d_u_k42c17bab();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.settings.definition");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
t_12 = k_strata_types_SettingId_eq_2c123bba_u(t_8.f_0.clone(), a1.clone());
if (t_12) != 0 {
r_13 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C1(t_8)) };
} else {
r_13 = k_strata_kernel_settings_definition_4873b07d_u_k42c17bab();
}
r_15 = r_13;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_14 = __f0.clone();
r_15 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_15;
t_9 = (t_9).wrapping_add(1u64);
}
r_17 = t_7;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_16 = __f0;
r_17 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

fn k_strata_kernel_settings_definition_4873b07d_u_k42c17bab__nm_init() -> Tstd_Option_81423e43 {
return Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C0) };
}

pub fn k_strata_kernel_settings_definition_4873b07d_u_k42c17bab() -> Tstd_Option_81423e43 { __nm_konst(8298520881665469666u64, "k_strata_kernel_settings_definition_4873b07d_u_k42c17bab", k_strata_kernel_settings_definition_4873b07d_u_k42c17bab__nm_init) }

pub fn k_strata_kernel_settings_is_open_4b796051_u(mut a0: Tstrata_types_SettingDef, mut a1: Tstrata_types_SettingLevel) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_1: u8 = 0u8;
let mut v_2: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_1 = k_std_set_has_bc5e3875_u(t_0, a0.f_4, a1.clone());
if (t_1) != 0 {
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0a901e80::C0 => {
r_5 = 1u8;
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_settings_rank_94d462f4(a1);
t_4 = k_strata_kernel_settings_rank_94d462f4(v_2);
r_5 = (((t_3) <= (t_4)) as u8);
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
} else {
r_6 = 0u8;
}
return r_6;
}

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u(mut a0: Tstrata_types_SettingId, mut a1: Tstrata_types_SettingLevel, mut a2: Arc<String>) -> Arc<String> {
let mut x_0: Arc<String> = Arc::new(String::new());
let mut r_1: Arc<String> = Arc::new(String::new());
let mut x_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
x_0 = a0.f_0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_1 = k_strata_kernel_settings_override_key_33b5d0f9_u_kc3fbff7a();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_1 = k_strata_kernel_settings_override_key_33b5d0f9_u_kdedba5e6();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_1 = k_strata_kernel_settings_override_key_33b5d0f9_u_k1a7955b8();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_1 = k_strata_kernel_settings_override_key_33b5d0f9_u_kdd7b0547();
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = k_strata_kernel_settings_override_key_33b5d0f9_u_kf69e00f7();
t_4 = k_strata_kernel_settings_override_key_33b5d0f9_u_kf69e00f7();
t_5 = __nm_cat(t_4, &*{a2});
t_6 = __nm_cat(x_2, &*{t_5});
t_7 = __nm_cat(t_3, &*{t_6});
return __nm_cat(x_0, &*{t_7});
}

fn k_strata_kernel_settings_override_key_33b5d0f9_u_k1a7955b8__nm_init() -> Arc<String> {
return Arc::new(String::from("team"));
}

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u_k1a7955b8() -> Arc<String> { __nm_konst(3759719275251800973u64, "k_strata_kernel_settings_override_key_33b5d0f9_u_k1a7955b8", k_strata_kernel_settings_override_key_33b5d0f9_u_k1a7955b8__nm_init) }

fn k_strata_kernel_settings_override_key_33b5d0f9_u_kc3fbff7a__nm_init() -> Arc<String> {
return Arc::new(String::from("platform"));
}

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u_kc3fbff7a() -> Arc<String> { __nm_konst(8193423029718142135u64, "k_strata_kernel_settings_override_key_33b5d0f9_u_kc3fbff7a", k_strata_kernel_settings_override_key_33b5d0f9_u_kc3fbff7a__nm_init) }

fn k_strata_kernel_settings_override_key_33b5d0f9_u_kdd7b0547__nm_init() -> Arc<String> {
return Arc::new(String::from("person"));
}

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u_kdd7b0547() -> Arc<String> { __nm_konst(12658369662872242949u64, "k_strata_kernel_settings_override_key_33b5d0f9_u_kdd7b0547", k_strata_kernel_settings_override_key_33b5d0f9_u_kdd7b0547__nm_init) }

fn k_strata_kernel_settings_override_key_33b5d0f9_u_kdedba5e6__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant"));
}

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u_kdedba5e6() -> Arc<String> { __nm_konst(17260792161855516979u64, "k_strata_kernel_settings_override_key_33b5d0f9_u_kdedba5e6", k_strata_kernel_settings_override_key_33b5d0f9_u_kdedba5e6__nm_init) }

fn k_strata_kernel_settings_override_key_33b5d0f9_u_kf69e00f7__nm_init() -> Arc<String> {
return Arc::new(String::from("/"));
}

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u_kf69e00f7() -> Arc<String> { __nm_konst(13764474773224253003u64, "k_strata_kernel_settings_override_key_33b5d0f9_u_kf69e00f7", k_strata_kernel_settings_override_key_33b5d0f9_u_kf69e00f7__nm_init) }

pub fn k_strata_kernel_settings_platform_definiti_0b489131(mut a0: u8) -> Arc<Vec<Tstrata_types_SettingDef>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_5: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_6: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_7: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut t_8: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_10: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_11: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
t_0 = k_strata_kernel_settings_platform_definiti_0b489131_kead43e20();
t_1 = k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede();
t_2 = k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263();
t_3 = k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da();
t_4 = k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d();
t_5 = k_strata_kernel_settings_platform_definiti_0b489131_k60954f21();
t_6 = k_std_set_singleton_787f1cf2(t_5);
t_7 = k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23();
t_8 = k_strata_kernel_settings_platform_definiti_0b489131_k976c9351();
t_9 = k_strata_kernel_settings_platform_definiti_0b489131_k1404855c();
t_10 = k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3();
t_11 = Tstrata_types_SettingDef { f_0: t_1, f_1: t_2, f_2: t_3, f_3: t_4, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9, f_8: t_10 };
return { let mut __t = t_0; let __v = t_11; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
}

fn k_strata_kernel_settings_platform_definiti_0b489131_k1404855c__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("Who may see the display names of the members a view names: members (signed-in readers, the default), everyone (anonymous readers too) or nobody. A reader always sees their own name.")))) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k1404855c() -> Tstd_Option_ac72a09a { __nm_konst(17682782958468998271u64, "k_strata_kernel_settings_platform_definiti_0b489131_k1404855c", k_strata_kernel_settings_platform_definiti_0b489131_k1404855c__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23__nm_init() -> Tstd_Option_0a901e80 {
return Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C0) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23() -> Tstd_Option_0a901e80 { __nm_konst(18010674818694017256u64, "k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23", k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263__nm_init() -> Arc<String> {
return Arc::new(String::from("Who sees member names"));
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263() -> Arc<String> { __nm_konst(2303135257036636603u64, "k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263", k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3__nm_init() -> Tstd_Option_94b86190 {
let mut t_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("members")))) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("everyone")))) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("nobody")))) };
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_7 = Tstrata_types_SettingAllowed { v: Arc::new(__nm_Tstrata_types_SettingAllowed::C0(t_6)) };
return Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C1(t_7)) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3() -> Tstd_Option_94b86190 { __nm_konst(17101026195846528939u64, "k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3", k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k60954f21__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k60954f21() -> Tstrata_types_SettingLevel { __nm_konst(9695801474320242952u64, "k_strata_kernel_settings_platform_definiti_0b489131_k60954f21", k_strata_kernel_settings_platform_definiti_0b489131_k60954f21__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da__nm_init() -> Tstrata_types_SettingType {
return Tstrata_types_SettingType { f_0: Arc::new(String::from("string")) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da() -> Tstrata_types_SettingType { __nm_konst(12172482173137392403u64, "k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da", k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k976c9351__nm_init() -> Tstd_Option_3c059af0 {
return Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k976c9351() -> Tstd_Option_3c059af0 { __nm_konst(8784997234235849131u64, "k_strata_kernel_settings_platform_definiti_0b489131_k976c9351", k_strata_kernel_settings_platform_definiti_0b489131_k976c9351__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede__nm_init() -> Tstrata_types_SettingId {
return Tstrata_types_SettingId { f_0: Arc::new(String::from("member_names")) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede() -> Tstrata_types_SettingId { __nm_konst(3853123806959685156u64, "k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede", k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("members")))) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d() -> Tstrata_types_Value { __nm_konst(11003138168597399741u64, "k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d", k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_kead43e20__nm_init() -> Arc<Vec<Tstrata_types_SettingDef>> {
return Arc::new(Vec::<Tstrata_types_SettingDef>::new());
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_kead43e20() -> Arc<Vec<Tstrata_types_SettingDef>> { __nm_konst(12791437059552088268u64, "k_strata_kernel_settings_platform_definiti_0b489131_kead43e20", k_strata_kernel_settings_platform_definiti_0b489131_kead43e20__nm_init) }

pub fn k_strata_kernel_settings_rank_94d462f4(mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut r_0: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_0 = 0u8;
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_0 = 1u8;
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_0 = 2u8;
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_0 = 3u8;
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_settings_resolve_93b8e592_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800 {
let mut t_0: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_0 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_with_e4981bfc_u(a0, a1, a2, t_0);
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingDef, mut a2: Tstrata_types_Principal, mut a3: Tstd_Map_86853304) -> Tstrata_types_SettingResolution {
let mut x_0: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_2: Tstd_Option_796ac884 = Tstd_Option_796ac884::__nm_zero();
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_4: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_5: u8 = 0u8;
let mut v_6: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut r_10: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_11: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_12: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_13: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_14: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_15: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_16: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut x_17: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_18: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_21: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_22: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_23: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut t_27: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_28: u8 = 0u8;
let mut x_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_32: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_33: Arc<String> = Arc::new(String::new());
let mut r_34: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_35: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_36: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_37: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_38: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_39: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_40: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut v_41: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_42: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_43: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut v_44: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_45: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_46: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut x_47: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_48: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_49: u8 = 0u8;
let mut v_50: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_51: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut r_55: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_56: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_57: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_58: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_59: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_60: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_61: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut v_62: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_63: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut x_64: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_65: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_66: u8 = 0u8;
let mut v_67: Tstrata_kernel_settings_PlatformLevel = Tstrata_kernel_settings_PlatformLevel::__nm_zero();
let mut v_68: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: u8 = 0u8;
let mut v_72: u8 = 0u8;
let mut v_73: i64 = 0i64;
let mut v_74: Arc<String> = Arc::new(String::new());
let mut v_75: i64 = 0i64;
let mut v_76: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_77: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_78: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_79: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_80: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_83: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_84: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_85: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut v_86: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_87: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_88: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_89: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_90: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut v_91: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_92: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut x_93: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_94: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_95: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_96: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_97: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut x_98: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut v_99: Tstrata_kernel_settings_PlatformLevel = Tstrata_kernel_settings_PlatformLevel::__nm_zero();
let mut r_100: u64 = 0u64;
let mut t_101: u64 = 0u64;
x_0 = a1.f_0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_2 = k_std_map_get_c51762f0_u(t_1, a3, x_0.clone());
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_46 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstrata_types_Principal::C1 => {
r_46 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k07dc79c7();
t_5 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_4);
if (t_5) != 0 {
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_10 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k07dc79c7();
t_9 = k_strata_kernel_settings_override_key_33b5d0f9_u(x_0.clone(), t_8, v_3.f_0.clone());
r_10 = k_std_map_get_13336c4e_u(t_7, v_6.f_0, t_9);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_15 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_11 = __f0;
t_12 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k4b5e779f();
t_13 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638();
t_14 = Tstd_Tuple3_a67ea9f3 { f_0: t_12, f_1: t_13, f_2: v_11.f_3 };
r_15 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_14)) };
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
} else {
r_16 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
x_17 = r_16;
{ let __nm_s = x_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
t_18 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k453f1e66();
t_19 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_18);
if (t_19) != 0 {
t_20 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a0.f_5.clone());
t_21 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_20.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.settings.resolve_definition");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_20[__nm_ix(t_24)].clone();
{ let __nm_s = t_22.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
t_27 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_28 = k_std_set_has_f7dc0dff_u(t_27, t_23.f_2, v_3.clone());
if (t_28) != 0 {
x_29 = t_23.f_0.f_0.clone();
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_34 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_30 = __f0.clone();
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k453f1e66();
t_33 = k_strata_kernel_settings_override_key_33b5d0f9_u(x_0.clone(), t_32, x_29);
r_34 = k_std_map_get_13336c4e_u(t_31, v_30.f_0, t_33);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_39 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_35 = __f0;
t_36 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdcc81422();
t_37 = Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C1(t_23.f_0)) };
t_38 = Tstd_Tuple3_a67ea9f3 { f_0: t_36, f_1: t_37, f_2: v_35.f_3 };
r_39 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_38)) };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_39;
} else {
r_40 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
r_42 = r_40;
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
v_41 = __f0.clone();
r_42 = t_22;
}
_ => {
__nm_trap();
}
}
}
t_22 = r_42;
t_24 = (t_24).wrapping_add(1u64);
}
r_43 = t_22;
} else {
r_43 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
r_45 = r_43;
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
v_44 = __f0.clone();
r_45 = x_17;
}
_ => {
__nm_trap();
}
}
}
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
x_47 = r_46;
{ let __nm_s = x_47.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
t_48 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907();
t_49 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_48);
if (t_49) != 0 {
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_55 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_50 = __f0.clone();
t_51 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_52 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907();
t_53 = a0.f_0.f_0.clone();
t_54 = k_strata_kernel_settings_override_key_33b5d0f9_u(x_0.clone(), t_52, t_53);
r_55 = k_std_map_get_13336c4e_u(t_51, v_50.f_0, t_54);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_60 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_56 = __f0;
t_57 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k22f3de75();
t_58 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638();
t_59 = Tstd_Tuple3_a67ea9f3 { f_0: t_57, f_1: t_58, f_2: v_56.f_3 };
r_60 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_59)) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_60;
} else {
r_61 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
r_63 = r_61;
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
v_62 = __f0.clone();
r_63 = x_47;
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
{ let __nm_s = x_64.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
t_65 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k6bd81603();
t_66 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_65);
if (t_66) != 0 {
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_796ac884::C0 => {
r_89 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstd_Option_796ac884::C1(__f0) => {
v_67 = __f0.clone();
{ let __nm_s = v_67.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_88 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_68 = __f0;
t_69 = a1.f_2.f_0.clone();
t_70 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k0a65de6d();
t_71 = __nm_seq(&*{t_69}, &*{t_70});
if (t_71) != 0 {
{ let __nm_s = v_68.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_78 = v_68;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_72 = __f0.clone();
r_78 = v_68;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_73 = __f0.clone();
r_78 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_73)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_74 = __f0.clone();
r_78 = v_68;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_75 = __f0.clone();
r_78 = v_68;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_76 = __f0.clone();
r_78 = v_68;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_77 = __f0.clone();
r_78 = v_68;
}
_ => {
__nm_trap();
}
}
}
r_79 = r_78;
} else {
r_79 = v_68;
}
x_80 = r_79;
t_81 = a1.f_2.f_0;
t_82 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_81, x_80.clone());
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
t_83 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k85798d61();
t_84 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638();
t_85 = Tstd_Tuple3_a67ea9f3 { f_0: t_83, f_1: t_84, f_2: x_80 };
r_87 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_85)) };
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_86 = __f0;
r_87 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
_ => {
__nm_trap();
}
}
}
r_88 = r_87;
}
_ => {
__nm_trap();
}
}
}
r_89 = r_88;
}
_ => {
__nm_trap();
}
}
}
r_90 = r_89;
} else {
r_90 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
r_92 = r_90;
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
v_91 = __f0.clone();
r_92 = x_64;
}
_ => {
__nm_trap();
}
}
}
x_93 = r_92;
{ let __nm_s = x_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78fcc30a::C0 => {
t_94 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kd1098630();
t_95 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638();
r_97 = Tstd_Tuple3_a67ea9f3 { f_0: t_94, f_1: t_95, f_2: a1.f_3 };
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
v_96 = __f0;
r_97 = v_96;
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_796ac884::C0 => {
r_100 = 0u64;
}
__nm_Tstd_Option_796ac884::C1(__f0) => {
v_99 = __f0;
r_100 = v_99.f_1;
}
_ => {
__nm_trap();
}
}
}
t_101 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0, x_0.clone());
return Tstrata_types_SettingResolution { f_0: x_0, f_1: x_98.f_2, f_2: x_98.f_0, f_3: x_98.f_1, f_4: r_100, f_5: t_101 };
}

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k07dc79c7__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k07dc79c7() -> Tstrata_types_SettingLevel { __nm_konst(8591030167542018845u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k07dc79c7", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k07dc79c7__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k0a65de6d__nm_init() -> Arc<String> {
return Arc::new(String::from("timestamp"));
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k0a65de6d() -> Arc<String> { __nm_konst(15843652889406554300u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k0a65de6d", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k0a65de6d__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k22f3de75__nm_init() -> Tstrata_types_SettingSource {
return Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C2) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k22f3de75() -> Tstrata_types_SettingSource { __nm_konst(16888800018177775080u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k22f3de75", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k22f3de75__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k453f1e66__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C2) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k453f1e66() -> Tstrata_types_SettingLevel { __nm_konst(15931888420734620114u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k453f1e66", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k453f1e66__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907() -> Tstrata_types_SettingLevel { __nm_konst(6383900990370036212u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k4b5e779f__nm_init() -> Tstrata_types_SettingSource {
return Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C4) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k4b5e779f() -> Tstrata_types_SettingSource { __nm_konst(9135873083940609920u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k4b5e779f", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k4b5e779f__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k6bd81603__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C0) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k6bd81603() -> Tstrata_types_SettingLevel { __nm_konst(10773940628153465063u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k6bd81603", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k6bd81603__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k85798d61__nm_init() -> Tstrata_types_SettingSource {
return Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C1) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k85798d61() -> Tstrata_types_SettingSource { __nm_konst(16113075333767347477u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k85798d61", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k85798d61__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13__nm_init() -> Tstd_Option_78fcc30a {
return Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13() -> Tstd_Option_78fcc30a { __nm_konst(4520545302249758228u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca__nm_init() -> Tstd_Option_deb35bda {
return Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca() -> Tstd_Option_deb35bda { __nm_konst(5043635894018928981u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kd1098630__nm_init() -> Tstrata_types_SettingSource {
return Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C0) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kd1098630() -> Tstrata_types_SettingSource { __nm_konst(14306845445165203367u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kd1098630", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kd1098630__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdcc81422__nm_init() -> Tstrata_types_SettingSource {
return Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C3) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdcc81422() -> Tstrata_types_SettingSource { __nm_konst(12983879942379846727u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdcc81422", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdcc81422__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638__nm_init() -> Tstd_Option_55a4d743 {
return Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638() -> Tstd_Option_55a4d743 { __nm_konst(1089303901081848252u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638__nm_init) }

pub fn k_strata_kernel_settings_resolve_with_e4981bfc_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_SettingId, mut a3: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
let mut t_0: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_1: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_2: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_3: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut r_4: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
t_0 = k_strata_kernel_settings_definition_4873b07d_u(a0.f_5.clone(), a2.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
t_1 = k_strata_kernel_settings_unknown_setting_dde98487(a2);
r_4 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C1(t_1)) };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(a0, v_2, a1, a3);
r_4 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C0(t_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_settings_tenant_revision_e2978f36_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingId) -> u64 {
let mut v_0: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_3: u64 = 0u64;
let mut r_4: u64 = 0u64;
let mut r_5: u64 = 0u64;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_5 = 0u64;
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_9c42037d_u(t_1, v_0.f_1, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_4 = 0u64;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_3 = __f0;
r_4 = v_3;
}
_ => {
__nm_trap();
}
}
}
r_5 = r_4;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u(mut a0: Arc<String>, mut a1: Tstrata_types_Value) -> Tstd_Option_01f6520e {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut v_2: u8 = 0u8;
let mut v_3: i64 = 0i64;
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: i64 = 0i64;
let mut v_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_7: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_8: u8 = 0u8;
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_13: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_14: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_22: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: u8 = 0u8;
let mut v_25: u8 = 0u8;
let mut v_26: i64 = 0i64;
let mut v_27: Arc<String> = Arc::new(String::new());
let mut v_28: i64 = 0i64;
let mut v_29: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_30: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_31: u8 = 0u8;
let mut t_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_33: Arc<String> = Arc::new(String::new());
let mut t_34: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_35: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_36: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_37: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_45: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: u8 = 0u8;
let mut v_48: u8 = 0u8;
let mut v_49: i64 = 0i64;
let mut v_50: Arc<String> = Arc::new(String::new());
let mut v_51: i64 = 0i64;
let mut v_52: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_53: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_54: u8 = 0u8;
let mut t_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_58: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_59: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_60: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_68: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: u8 = 0u8;
let mut v_71: u8 = 0u8;
let mut v_72: i64 = 0i64;
let mut v_73: Arc<String> = Arc::new(String::new());
let mut v_74: i64 = 0i64;
let mut v_75: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_76: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_77: u8 = 0u8;
let mut t_78: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_81: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_82: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_83: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_91: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_92: Tstd_Option_19fb4d02 = Tstd_Option_19fb4d02::__nm_zero();
let mut t_93: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut v_96: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_97: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_98: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_99: Arc<String> = Arc::new(String::new());
let mut t_100: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_101: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_102: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_103: Arc<String> = Arc::new(String::new());
let mut t_104: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_105: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_106: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_107: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_108: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_109: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_110: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_111: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
t_0 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_2 = __f0.clone();
r_8 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_3 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_6 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_7 = __f0.clone();
r_8 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_8) != 0 {
t_9 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_12 = Tstd_Tuple2_72ac6b2c { f_0: t_11, f_1: v_10 };
r_13 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_13;
} else {
t_14 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_15 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9();
t_16 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_17 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff();
t_18 = __nm_cat(t_17, &*{a0});
t_19 = __nm_cat(t_16, &*{t_18});
t_20 = __nm_cat(t_15, &*{t_19});
t_21 = Tstd_Tuple2_72ac6b2c { f_0: t_14, f_1: t_20 };
r_22 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_21)) };
}
r_111 = r_22;
} else {
t_23 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4();
t_24 = __nm_seq(&*{a0.clone()}, &*{t_23});
if (t_24) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_25 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_26 = __f0.clone();
r_31 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_27 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_28 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_29 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_30 = __f0.clone();
r_31 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_31) != 0 {
t_32 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_36 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_33 = __f0;
t_34 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_35 = Tstd_Tuple2_72ac6b2c { f_0: t_34, f_1: v_33 };
r_36 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_35)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_36;
} else {
t_37 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_38 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9();
t_39 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_40 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff();
t_41 = __nm_cat(t_40, &*{a0});
t_42 = __nm_cat(t_39, &*{t_41});
t_43 = __nm_cat(t_38, &*{t_42});
t_44 = Tstd_Tuple2_72ac6b2c { f_0: t_37, f_1: t_43 };
r_45 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_44)) };
}
r_110 = r_45;
} else {
t_46 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383();
t_47 = __nm_seq(&*{a0.clone()}, &*{t_46});
if (t_47) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_48 = __f0.clone();
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_49 = __f0.clone();
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_50 = __f0.clone();
r_54 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_51 = __f0.clone();
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_52 = __f0.clone();
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_53 = __f0.clone();
r_54 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_54) != 0 {
t_55 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_59 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_56 = __f0;
t_57 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_58 = Tstd_Tuple2_72ac6b2c { f_0: t_57, f_1: v_56 };
r_59 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_58)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_59;
} else {
t_60 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_61 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9();
t_62 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_63 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff();
t_64 = __nm_cat(t_63, &*{a0});
t_65 = __nm_cat(t_62, &*{t_64});
t_66 = __nm_cat(t_61, &*{t_65});
t_67 = Tstd_Tuple2_72ac6b2c { f_0: t_60, f_1: t_66 };
r_68 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_67)) };
}
r_109 = r_68;
} else {
t_69 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c();
t_70 = __nm_seq(&*{a0.clone()}, &*{t_69});
if (t_70) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_71 = __f0.clone();
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_72 = __f0.clone();
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_73 = __f0.clone();
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_74 = __f0.clone();
r_77 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_75 = __f0.clone();
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_76 = __f0.clone();
r_77 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_77) != 0 {
t_78 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_82 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_79 = __f0;
t_80 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_81 = Tstd_Tuple2_72ac6b2c { f_0: t_80, f_1: v_79 };
r_82 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_81)) };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_82;
} else {
t_83 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_84 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9();
t_85 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_86 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff();
t_87 = __nm_cat(t_86, &*{a0});
t_88 = __nm_cat(t_85, &*{t_87});
t_89 = __nm_cat(t_84, &*{t_88});
t_90 = Tstd_Tuple2_72ac6b2c { f_0: t_83, f_1: t_89 };
r_91 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_90)) };
}
r_108 = r_91;
} else {
t_92 = k_strata_kernel_declared_types_lookup_5619b262(a0.clone());
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19fb4d02::C0 => {
t_93 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_94 = k_strata_kernel_settings_unknown_type_34f4eaeb(a0);
t_95 = Tstd_Tuple2_72ac6b2c { f_0: t_93, f_1: t_94 };
r_107 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_95)) };
}
__nm_Tstd_Option_19fb4d02::C1(__f0) => {
v_96 = __f0;
t_97 = k_strata_kernel_declared_types_value_probl_ddbc156d_u(v_96, a1.clone());
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_98 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_102 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_99 = __f0;
t_100 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_101 = Tstd_Tuple2_72ac6b2c { f_0: t_100, f_1: v_99 };
r_102 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_101)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_102;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_103 = __f0;
t_104 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_105 = Tstd_Tuple2_72ac6b2c { f_0: t_104, f_1: v_103 };
r_106 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_105)) };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_106;
}
_ => {
__nm_trap();
}
}
}
r_108 = r_107;
}
r_109 = r_108;
}
r_110 = r_109;
}
r_111 = r_110;
}
return r_111;
}

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383__nm_init() -> Arc<String> {
return Arc::new(String::from("string"));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383() -> Arc<String> { __nm_konst(17879189283242352381u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b__nm_init() -> Arc<String> {
return Arc::new(String::from("bool"));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b() -> Arc<String> { __nm_konst(1892131475710108671u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a value of type "));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff() -> Arc<String> { __nm_konst(10219615477496368650u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4__nm_init() -> Arc<String> {
return Arc::new(String::from("i64"));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4() -> Arc<String> { __nm_konst(2111805060209646632u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432() -> Tstrata_types_ErrorKind { __nm_konst(15668001000350112952u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9__nm_init() -> Arc<String> {
return Arc::new(String::from("a "));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9() -> Arc<String> { __nm_konst(9191766233748561461u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d() -> Tstrata_types_ErrorKind { __nm_konst(2937605135372268360u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d", k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590__nm_init() -> Tstd_Option_01f6520e {
return Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590() -> Tstd_Option_01f6520e { __nm_konst(5686928530742359705u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590", k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c__nm_init() -> Arc<String> {
return Arc::new(String::from("timestamp"));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c() -> Arc<String> { __nm_konst(16958707652976867934u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c", k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c__nm_init) }

pub fn k_strata_kernel_settings_unknown_setting_dde98487(mut a0: Tstrata_types_SettingId) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_settings_unknown_setting_dde98487_k90db2066();
t_1 = k_strata_kernel_settings_unknown_setting_dde98487_k27f1aa17();
t_2 = __nm_cat(t_1, &*{a0.f_0.clone()});
t_3 = k_strata_kernel_intent_DomainError_new_996df661_u(t_0, t_2);
t_4 = k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c();
t_5 = k_strata_kernel_settings_unknown_setting_dde98487_kccd945a8();
t_6 = k_strata_kernel_settings_unknown_setting_dde98487_k27f1aa17();
t_7 = __nm_cat(t_6, &*{a0.f_0});
t_8 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_5, t_7);
t_9 = { let mut __t = t_4; let __v = t_8; __nm_push("strata.kernel.settings.unknown_setting", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_3, t_9);
}

fn k_strata_kernel_settings_unknown_setting_dde98487_k27f1aa17__nm_init() -> Arc<String> {
return Arc::new(String::from("no setting "));
}

pub fn k_strata_kernel_settings_unknown_setting_dde98487_k27f1aa17() -> Arc<String> { __nm_konst(2208327896448904799u64, "k_strata_kernel_settings_unknown_setting_dde98487_k27f1aa17", k_strata_kernel_settings_unknown_setting_dde98487_k27f1aa17__nm_init) }

fn k_strata_kernel_settings_unknown_setting_dde98487_k90db2066__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_settings_unknown_setting_dde98487_k90db2066() -> Tstrata_types_ErrorKind { __nm_konst(17342933960842293692u64, "k_strata_kernel_settings_unknown_setting_dde98487_k90db2066", k_strata_kernel_settings_unknown_setting_dde98487_k90db2066__nm_init) }

fn k_strata_kernel_settings_unknown_setting_dde98487_kccd945a8__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:is_defined"));
}

pub fn k_strata_kernel_settings_unknown_setting_dde98487_kccd945a8() -> Arc<String> { __nm_konst(13940189168656570027u64, "k_strata_kernel_settings_unknown_setting_dde98487_kccd945a8", k_strata_kernel_settings_unknown_setting_dde98487_kccd945a8__nm_init) }

fn k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(9926310458492590457u64, "k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c", k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c__nm_init) }

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut r_9: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
r_9 = k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e();
} else {
t_2 = k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035();
t_3 = k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06();
t_4 = k_strata_kernel_declared_types_names_c08aecaf(0u8);
t_5 = k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = __nm_cat(t_3, &*{t_6});
t_8 = __nm_cat(a0, &*{t_7});
r_9 = __nm_cat(t_2, &*{t_8});
}
return r_9;
}

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69() -> Arc<String> { __nm_konst(16481556945514971462u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69", k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69__nm_init) }

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627__nm_init() -> Arc<String> {
return Arc::new(String::from("f64"));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627() -> Arc<String> { __nm_konst(14656252707253105503u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627", k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627__nm_init) }

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e__nm_init() -> Arc<String> {
return Arc::new(String::from("type f64 has no value in the kernel's value algebra, which holds no float"));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e() -> Arc<String> { __nm_konst(4028235093341273679u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e", k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e__nm_init) }

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035__nm_init() -> Arc<String> {
return Arc::new(String::from("type "));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035() -> Arc<String> { __nm_konst(16816417689536067577u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035", k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035__nm_init) }

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not one the kernel holds: bool, i64, string, timestamp, or a declared type ("));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06() -> Arc<String> { __nm_konst(2691686832747903662u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06", k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06__nm_init) }

