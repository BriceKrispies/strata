#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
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
pub fn __nm_zero() -> Self { __nm_cc285c3798e5f7666() }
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
let mut t_0: Big;
let mut t_1: i64;
let mut t_2: i64;
t_0 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_0.clone())))) != 0 {
__nm_fail("std.array.bsearch", &*{"i64 out of range"});
} else {
}
t_1 = ((__nm_btos(t_0)) as i64);
t_2 = k_std_array_bsearch_go_cbd8acdc_u(a0, a1, a2, a3, (0u64 as i64), t_1);
return __nm_bofs(((t_2) as i128));
}

pub fn k_std_array_bsearch_go_cbd8acdc_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>, mut a2: Arc<Vec<Tstd_Tuple2_8bd67f02>>, mut a3: Tstrata_types_SettingId, mut a4: i64, mut a5: i64) -> i64 {
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
let mut t_0: u8;
let mut r_10: i64;
t_0 = (((a5) <= (a4)) as u8);
if (t_0) != 0 {
let mut t_1: i64;
t_1 = ((0u64 as i64)).wrapping_sub(a4);
r_10 = (t_1).wrapping_sub((1u64 as i64));
} else {
let mut t_2: i64;
let mut x_3: i64;
let mut t_4: Tstd_Tuple2_8bd67f02;
let mut t_5: Tstrata_types_SettingId;
let mut t_6: Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>;
let mut t_7: Tstd_Ordering;
let mut r_9: i64;
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_8bd67f02>>;
let mut tcp_a3: Tstrata_types_SettingId;
let mut tcp_a4: i64;
let mut tcp_a5: i64;
t_2 = (a4).wrapping_add(a5);
if (((((2u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("std.array.bsearch_go", &*{"division by zero"});
} else {
}
if ((((((t_2) == ((9223372036854775808u64 as i64))) as u8)) & (((((2u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("std.array.bsearch_go", &*{"signed division overflow"});
} else {
}
x_3 = ((t_2) / ((2u64 as i64)));
if (((((a2.len() as u64)) <= (((x_3) as u64))) as u8)) != 0 {
__nm_fail("std.array.bsearch_go", &*{"array: out of bounds"});
} else {
}
t_4 = a2[__nm_ix(((x_3) as u64))].clone();
t_5 = (&*(a1.clone()))(t_4);
t_6 = (&*(a0.clone()))(t_5);
t_7 = (&*(t_6))(a3.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
let mut t_8: i64;
t_8 = (x_3).wrapping_add((1u64 as i64));
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_8;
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
r_9 = x_3;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_3;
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
r_10 = r_9;
}
return r_10;
}
}

pub fn k_std_fst_330401c4(mut a0: Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId {
return a0.f_0;
}

fn k_std_map_empty_5c451277__nm_init() -> Tstd_Map_86853304 {
return k_std_map_empty_5c451277_k001ae533();
}

pub fn k_std_map_empty_5c451277() -> Tstd_Map_86853304 { __NM_KS.with(|k| __nm_kget(&k.k_std_map_empty_5c451277, k_std_map_empty_5c451277__nm_init)) }

fn k_std_map_empty_5c451277_k001ae533__nm_init() -> Tstd_Map_86853304 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8bd67f02>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_8bd67f02>::new());
return Tstd_Map_86853304 { f_0: t_0 };
}

pub fn k_std_map_empty_5c451277_k001ae533() -> Tstd_Map_86853304 { __NM_KS.with(|k| __nm_kget(&k.k_std_map_empty_5c451277_k001ae533, k_std_map_empty_5c451277_k001ae533__nm_init)) }

pub fn k_std_map_entries_6b513e65(mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstd_Tuple2_8bd67f02>> {
return a0.f_0;
}

pub fn k_std_map_get_c51762f0_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_86853304, mut a2: Tstrata_types_SettingId) -> Tstd_Option_796ac884 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_796ac884;
x_0 = k_std_map_search_7c291d80_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_8bd67f02>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_8bd67f02;
t_3 = k_std_map_entries_6b513e65(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{"array: out of bounds"});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_796ac884 { v: Arc::new(__nm_Tstd_Option_796ac884::C1(t_5.f_1)) };
} else {
r_6 = __nm_cc285c3798e5f7666();
}
return r_6;
}

pub fn k_std_map_search_7c291d80_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_86853304, mut a2: Tstrata_types_SettingId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>;
let mut t_1: Arc<Vec<Tstd_Tuple2_8bd67f02>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_8bd67f02| -> Tstrata_types_SettingId { k_std_fst_330401c4(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>) };
t_1 = k_std_map_entries_6b513e65(a1);
return k_std_array_bsearch_be78482c_u(a0, t_0, t_1, a2);
}

pub fn k_strata_kernel_settings_SETTING_DEFINE_338b7429(mut a0: u8) -> Arc<String> {
return __nm_t4d6ead9822c637fb();
}

pub fn k_strata_kernel_settings_definition_4873b07d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Option_81423e43 {
let mut x_0: Tstd_Option_d569fa66;
let mut r_3: Tstd_Option_81423e43;
let mut x_4: Tstd_Option_81423e43;
let mut r_17: Tstd_Option_81423e43;
x_0 = a0.f_13;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d569fa66::C0 => {
r_3 = __nm_c871aec1a1a9a6304();
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
let mut v_1: Tstd_Map_ca3cda9c;
let mut t_2: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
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
let mut t_5: Arc<Vec<Tstrata_types_SettingDef>>;
let mut t_6: Tstd_Option_81423e43;
let mut t_7: Tstd_Option_81423e43;
let mut t_9: u64;
let mut t_10: u64;
t_5 = k_strata_kernel_settings_platform_definiti_0b489131(0u8);
t_6 = __nm_c871aec1a1a9a6304();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.settings.definition");
let mut t_8: Tstrata_types_SettingDef;
let mut r_15: Tstd_Option_81423e43;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
let mut t_12: u8;
let mut r_13: Tstd_Option_81423e43;
t_12 = k_strata_types_SettingId_eq_2c123bba_u(t_8.f_0.clone(), a1.clone());
if (t_12) != 0 {
r_13 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C1(t_8)) };
} else {
r_13 = __nm_c871aec1a1a9a6304();
}
r_15 = r_13;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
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
let mut v_16: Tstrata_types_SettingDef;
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

pub fn k_strata_kernel_settings_is_open_4b796051_u(mut a0: Tstrata_types_SettingDef, mut a1: Tstrata_types_SettingLevel) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>;
let mut t_1: u8;
let mut r_6: u8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_1 = k_std_set_has_bc5e3875_u(t_0, a0.f_4, a1.clone());
if (t_1) != 0 {
let mut r_5: u8;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0a901e80::C0 => {
r_5 = 1u8;
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
let mut v_2: Tstrata_types_SettingLevel;
let mut t_3: u8;
let mut t_4: u8;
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
let mut x_0: Arc<String>;
let mut r_1: Arc<String>;
let mut x_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
x_0 = a0.f_0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_1 = __nm_t34cf85d360ae5d95();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_1 = __nm_tbe051deeedb51398();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_1 = __nm_t6430f730a91e5fe3();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_1 = __nm_tacf0b59b6e907f81();
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = __nm_cat(__nm_t1e6a7ad1038bccc8(), &*{a2});
t_4 = __nm_cat(x_2, &*{t_3});
t_5 = __nm_cat(__nm_t1e6a7ad1038bccc8(), &*{t_4});
return __nm_cat(x_0, &*{t_5});
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131(mut a0: u8) -> Arc<Vec<Tstrata_types_SettingDef>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingDef>>;
let mut t_1: Tstrata_types_SettingId;
let mut t_2: Tstrata_types_SettingType;
let mut t_3: Tstrata_types_Value;
let mut t_4: Tstrata_types_SettingLevel;
let mut t_5: Tstd_Set_be3942e6;
let mut t_6: Tstd_Option_0a901e80;
let mut t_7: Tstd_Option_3c059af0;
let mut t_8: Tstd_Option_ac72a09a;
let mut t_9: Tstd_Option_94b86190;
let mut t_10: Tstrata_types_SettingDef;
t_0 = k_strata_kernel_settings_platform_definiti_0b489131_kead43e20();
t_1 = k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede();
t_2 = k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da();
t_3 = k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d();
t_4 = __nm_c2986d3af662507f1();
t_5 = k_std_set_singleton_787f1cf2(t_4);
t_6 = __nm_c5e63f3db2ecfa848();
t_7 = __nm_cde4340c1c9893ec4();
t_8 = k_strata_kernel_settings_platform_definiti_0b489131_k1404855c();
t_9 = k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3();
t_10 = Tstrata_types_SettingDef { f_0: t_1, f_1: __nm_t58edbe793f7fdb23(), f_2: t_2, f_3: t_3, f_4: t_5, f_5: t_6, f_6: t_7, f_7: t_8, f_8: t_9 };
return { let mut __t = t_0; let __v = t_10; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
}

fn k_strata_kernel_settings_platform_definiti_0b489131_k1404855c__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_t564a82427d0282d5())) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k1404855c() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_settings_platform_definiti_0b489131_k1404855c, k_strata_kernel_settings_platform_definiti_0b489131_k1404855c__nm_init)) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3__nm_init() -> Tstd_Option_94b86190 {
let mut t_0: Arc<Vec<Tstrata_types_Value>>;
let mut t_1: Tstrata_types_Value;
let mut t_2: Arc<Vec<Tstrata_types_Value>>;
let mut t_3: Tstrata_types_Value;
let mut t_4: Arc<Vec<Tstrata_types_Value>>;
let mut t_5: Tstrata_types_Value;
let mut t_6: Arc<Vec<Tstrata_types_Value>>;
let mut t_7: Tstrata_types_SettingAllowed;
t_0 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_t8d671446ca39de9a())) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_t5155b764bc38acfe())) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_t715dfd3366e19706())) };
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_7 = Tstrata_types_SettingAllowed { v: Arc::new(__nm_Tstrata_types_SettingAllowed::C0(t_6)) };
return Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C1(t_7)) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3() -> Tstd_Option_94b86190 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3, k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3__nm_init)) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da__nm_init() -> Tstrata_types_SettingType {
return Tstrata_types_SettingType { f_0: __nm_ta59d23c59408040f() };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da() -> Tstrata_types_SettingType { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da, k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da__nm_init)) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede__nm_init() -> Tstrata_types_SettingId {
return Tstrata_types_SettingId { f_0: __nm_t454e03c018c58cd4() };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede() -> Tstrata_types_SettingId { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede, k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede__nm_init)) }

fn k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_t8d671446ca39de9a())) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d, k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d__nm_init)) }

fn k_strata_kernel_settings_platform_definiti_0b489131_kead43e20__nm_init() -> Arc<Vec<Tstrata_types_SettingDef>> {
return Arc::new(Vec::<Tstrata_types_SettingDef>::new());
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_kead43e20() -> Arc<Vec<Tstrata_types_SettingDef>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_settings_platform_definiti_0b489131_kead43e20, k_strata_kernel_settings_platform_definiti_0b489131_kead43e20__nm_init)) }

pub fn k_strata_kernel_settings_rank_94d462f4(mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut r_0: u8;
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
let mut t_0: Tstd_Map_86853304;
t_0 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_with_e4981bfc_u(a0, a1, a2, t_0);
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingDef, mut a2: Tstrata_types_Principal, mut a3: Tstd_Map_86853304) -> Tstrata_types_SettingResolution {
let mut x_0: Tstrata_types_SettingId;
let mut t_1: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut x_2: Tstd_Option_796ac884;
let mut r_46: Tstd_Option_78fcc30a;
let mut x_47: Tstd_Option_78fcc30a;
let mut r_63: Tstd_Option_78fcc30a;
let mut x_64: Tstd_Option_78fcc30a;
let mut r_91: Tstd_Option_78fcc30a;
let mut x_92: Tstd_Option_78fcc30a;
let mut r_96: Tstd_Tuple3_a67ea9f3;
let mut x_97: Tstd_Tuple3_a67ea9f3;
let mut r_99: u64;
let mut t_100: u64;
x_0 = a1.f_0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_2 = k_std_map_get_c51762f0_u(t_1, a3, x_0.clone());
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_3: Tstrata_types_PrincipalId;
v_3 = __f0;
r_46 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_o0(a1.clone(), a0.clone(), x_0.clone(), v_3);
}
_ => {
r_46 = __nm_ce98ea8af7e7bb2c3();
}
}
}
x_47 = r_46;
{ let __nm_s = x_47.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
r_63 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_o1(a1.clone(), a0.clone(), x_0.clone());
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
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
r_91 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_o2(a1.clone(), x_2.clone());
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
r_91 = x_64;
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
{ let __nm_s = x_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78fcc30a::C0 => {
let mut t_93: Tstrata_types_SettingSource;
let mut t_94: Tstd_Option_55a4d743;
t_93 = __nm_c738da718df005ba4();
t_94 = __nm_c6b2a31fee67e3456();
r_96 = Tstd_Tuple3_a67ea9f3 { f_0: t_93, f_1: t_94, f_2: a1.f_3 };
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
let mut v_95: Tstd_Tuple3_a67ea9f3;
v_95 = __f0;
r_96 = v_95;
}
_ => {
__nm_trap();
}
}
}
x_97 = r_96;
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_796ac884::C0 => {
r_99 = 0u64;
}
__nm_Tstd_Option_796ac884::C1(__f0) => {
let mut v_98: Tstrata_kernel_settings_PlatformLevel;
v_98 = __f0;
r_99 = v_98.f_1;
}
_ => {
__nm_trap();
}
}
}
t_100 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0, x_0.clone());
return Tstrata_types_SettingResolution { f_0: x_0, f_1: x_97.f_2, f_2: x_97.f_0, f_3: x_97.f_1, f_4: r_99, f_5: t_100 };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_o0(mut a1: Tstrata_types_SettingDef, mut a0: Tstrata_types_TenantState, mut x_0: Tstrata_types_SettingId, mut v_3: Tstrata_types_PrincipalId) -> Tstd_Option_78fcc30a {
let mut t_4: Tstrata_types_SettingLevel;
let mut t_5: u8;
let mut r_16: Tstd_Option_78fcc30a;
let mut x_17: Tstd_Option_78fcc30a;
let mut r_45: Tstd_Option_78fcc30a;
let mut r_46: Tstd_Option_78fcc30a;
t_4 = __nm_c23da749e11f1c0d4();
t_5 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_4);
if (t_5) != 0 {
let mut r_10: Tstd_Option_deb35bda;
let mut r_15: Tstd_Option_78fcc30a;
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_10 = __nm_c1094cfaf83fb3079();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_6: Tstrata_types_SettingValues;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstrata_types_SettingLevel;
let mut t_9: Arc<String>;
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = __nm_c23da749e11f1c0d4();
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
r_15 = __nm_ce98ea8af7e7bb2c3();
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_11: Tstrata_types_SettingOverride;
let mut t_12: Tstrata_types_SettingSource;
let mut t_13: Tstd_Option_55a4d743;
let mut t_14: Tstd_Tuple3_a67ea9f3;
v_11 = __f0;
t_12 = __nm_c251b60f518b6e776();
t_13 = __nm_c6b2a31fee67e3456();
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
r_16 = __nm_ce98ea8af7e7bb2c3();
}
x_17 = r_16;
{ let __nm_s = x_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
let mut t_18: Tstrata_types_SettingLevel;
let mut t_19: u8;
let mut r_43: Tstd_Option_78fcc30a;
t_18 = __nm_c0310264e99d91913();
t_19 = k_strata_kernel_settings_is_open_4b796051_u(a1, t_18);
if (t_19) != 0 {
let mut t_20: Arc<Vec<Tstrata_types_TeamDef>>;
let mut t_21: Tstd_Option_78fcc30a;
let mut t_22: Tstd_Option_78fcc30a;
let mut t_24: u64;
let mut t_25: u64;
t_20 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a0.f_5);
t_21 = __nm_ce98ea8af7e7bb2c3();
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_20.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.settings.resolve_definition");
let mut t_23: Tstrata_types_TeamDef;
let mut r_42: Tstd_Option_78fcc30a;
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_20[__nm_ix(t_24)].clone();
{ let __nm_s = t_22.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
let mut t_27: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_28: u8;
let mut r_40: Tstd_Option_78fcc30a;
t_27 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_28 = k_std_set_has_f7dc0dff_u(t_27, t_23.f_2, v_3.clone());
if (t_28) != 0 {
let mut x_29: Arc<String>;
let mut r_34: Tstd_Option_deb35bda;
let mut r_39: Tstd_Option_78fcc30a;
x_29 = t_23.f_0.f_0.clone();
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_34 = __nm_c1094cfaf83fb3079();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_30: Tstrata_types_SettingValues;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_32: Tstrata_types_SettingLevel;
let mut t_33: Arc<String>;
v_30 = __f0.clone();
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = __nm_c0310264e99d91913();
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
r_39 = __nm_ce98ea8af7e7bb2c3();
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_35: Tstrata_types_SettingOverride;
let mut t_36: Tstrata_types_SettingSource;
let mut t_37: Tstd_Option_55a4d743;
let mut t_38: Tstd_Tuple3_a67ea9f3;
v_35 = __f0;
t_36 = __nm_c1652b9c5ffe48444();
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
r_40 = __nm_ce98ea8af7e7bb2c3();
}
r_42 = r_40;
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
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
r_43 = __nm_ce98ea8af7e7bb2c3();
}
r_45 = r_43;
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
r_45 = x_17;
}
_ => {
__nm_trap();
}
}
}
r_46 = r_45;
return r_46;
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_o1(mut a1: Tstrata_types_SettingDef, mut a0: Tstrata_types_TenantState, mut x_0: Tstrata_types_SettingId) -> Tstd_Option_78fcc30a {
let mut t_48: Tstrata_types_SettingLevel;
let mut t_49: u8;
let mut r_61: Tstd_Option_78fcc30a;
let mut r_63: Tstd_Option_78fcc30a;
t_48 = __nm_c2986d3af662507f1();
t_49 = k_strata_kernel_settings_is_open_4b796051_u(a1, t_48);
if (t_49) != 0 {
let mut r_55: Tstd_Option_deb35bda;
let mut r_60: Tstd_Option_78fcc30a;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_55 = __nm_c1094cfaf83fb3079();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_50: Tstrata_types_SettingValues;
let mut t_51: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_52: Tstrata_types_SettingLevel;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
v_50 = __f0;
t_51 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_52 = __nm_c2986d3af662507f1();
t_53 = a0.f_0.f_0;
t_54 = k_strata_kernel_settings_override_key_33b5d0f9_u(x_0, t_52, t_53);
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
r_60 = __nm_ce98ea8af7e7bb2c3();
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_56: Tstrata_types_SettingOverride;
let mut t_57: Tstrata_types_SettingSource;
let mut t_58: Tstd_Option_55a4d743;
let mut t_59: Tstd_Tuple3_a67ea9f3;
v_56 = __f0;
t_57 = __nm_c3ddb805023b37ab0();
t_58 = __nm_c6b2a31fee67e3456();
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
r_61 = __nm_ce98ea8af7e7bb2c3();
}
r_63 = r_61;
return r_63;
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_o2(mut a1: Tstrata_types_SettingDef, mut x_2: Tstd_Option_796ac884) -> Tstd_Option_78fcc30a {
let mut t_65: Tstrata_types_SettingLevel;
let mut t_66: u8;
let mut r_89: Tstd_Option_78fcc30a;
let mut r_91: Tstd_Option_78fcc30a;
t_65 = __nm_c037467ddd6893e5c();
t_66 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_65);
if (t_66) != 0 {
let mut r_88: Tstd_Option_78fcc30a;
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_796ac884::C0 => {
r_88 = __nm_ce98ea8af7e7bb2c3();
}
__nm_Tstd_Option_796ac884::C1(__f0) => {
let mut v_67: Tstrata_kernel_settings_PlatformLevel;
let mut r_87: Tstd_Option_78fcc30a;
v_67 = __f0;
{ let __nm_s = v_67.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_87 = __nm_ce98ea8af7e7bb2c3();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_68: Tstrata_types_Value;
let mut t_69: Arc<String>;
let mut t_70: u8;
let mut r_78: Tstrata_types_Value;
let mut x_79: Tstrata_types_Value;
let mut t_80: Arc<String>;
let mut t_81: Tstd_Option_01f6520e;
let mut r_86: Tstd_Option_78fcc30a;
v_68 = __f0;
t_69 = a1.f_2.f_0.clone();
t_70 = __nm_seq(&*{t_69}, &*{"timestamp"});
if (t_70) != 0 {
let mut r_77: Tstrata_types_Value;
{ let __nm_s = v_68.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_72: i64;
v_72 = __f0.clone();
r_77 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_72)) };
}
_ => {
r_77 = v_68;
}
}
}
r_78 = r_77;
} else {
r_78 = v_68;
}
x_79 = r_78;
t_80 = a1.f_2.f_0;
t_81 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_80, x_79.clone());
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
let mut t_82: Tstrata_types_SettingSource;
let mut t_83: Tstd_Option_55a4d743;
let mut t_84: Tstd_Tuple3_a67ea9f3;
t_82 = __nm_c0c0339d8e1796a98();
t_83 = __nm_c6b2a31fee67e3456();
t_84 = Tstd_Tuple3_a67ea9f3 { f_0: t_82, f_1: t_83, f_2: x_79 };
r_86 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_84)) };
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
r_86 = __nm_ce98ea8af7e7bb2c3();
}
_ => {
__nm_trap();
}
}
}
r_87 = r_86;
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
} else {
r_89 = __nm_ce98ea8af7e7bb2c3();
}
r_91 = r_89;
return r_91;
}

pub fn k_strata_kernel_settings_resolve_with_e4981bfc_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_SettingId, mut a3: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
let mut t_0: Tstd_Option_81423e43;
let mut r_4: Tstrata_types_Result_f4719800;
t_0 = k_strata_kernel_settings_definition_4873b07d_u(a0.f_5.clone(), a2.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
let mut t_1: Tstrata_types_DomainError;
t_1 = k_strata_kernel_settings_unknown_setting_dde98487(a2);
r_4 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C1(t_1)) };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
let mut v_2: Tstrata_types_SettingDef;
let mut t_3: Tstrata_types_SettingResolution;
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
let mut r_5: u64;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_5 = 0u64;
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_0: Tstrata_types_SettingValues;
let mut t_1: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_dc91a3d8;
let mut r_4: u64;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_9c42037d_u(t_1, v_0.f_1, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_4 = 0u64;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_3: u64;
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
let mut t_0: u8;
let mut r_99: Tstd_Option_01f6520e;
t_0 = __nm_seq(&*{a0.as_str()}, &*{"bool"});
if (t_0) != 0 {
let mut r_7: u8;
let mut r_19: Tstd_Option_01f6520e;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C1(__f0) => {
r_7 = 1u8;
}
_ => {
r_7 = 0u8;
}
}
}
if (r_7) != 0 {
let mut t_8: Tstd_Option_ac72a09a;
let mut r_12: Tstd_Option_01f6520e;
t_8 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = __nm_caaf593154e975700();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: Tstrata_types_ErrorKind;
let mut t_11: Tstd_Tuple2_72ac6b2c;
v_9 = __f0;
t_10 = __nm_cfa2c4bd5bbabe6f5();
t_11 = Tstd_Tuple2_72ac6b2c { f_0: t_10, f_1: v_9 };
r_12 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
r_19 = r_12;
} else {
let mut t_13: Tstrata_types_ErrorKind;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Tstd_Tuple2_72ac6b2c;
t_13 = __nm_cedad97b5008aef71();
t_14 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_15 = __nm_cat(__nm_t73783b2464963079(), &*{a0});
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(__nm_t8488a049f9c039d3(), &*{t_16});
t_18 = Tstd_Tuple2_72ac6b2c { f_0: t_13, f_1: t_17 };
r_19 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_18)) };
}
r_99 = r_19;
} else {
let mut t_20: u8;
let mut r_98: Tstd_Option_01f6520e;
t_20 = __nm_seq(&*{a0.as_str()}, &*{"i64"});
if (t_20) != 0 {
let mut r_27: u8;
let mut r_39: Tstd_Option_01f6520e;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
r_27 = 1u8;
}
_ => {
r_27 = 0u8;
}
}
}
if (r_27) != 0 {
let mut t_28: Tstd_Option_ac72a09a;
let mut r_32: Tstd_Option_01f6520e;
t_28 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_32 = __nm_caaf593154e975700();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_29: Arc<String>;
let mut t_30: Tstrata_types_ErrorKind;
let mut t_31: Tstd_Tuple2_72ac6b2c;
v_29 = __f0;
t_30 = __nm_cfa2c4bd5bbabe6f5();
t_31 = Tstd_Tuple2_72ac6b2c { f_0: t_30, f_1: v_29 };
r_32 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_31)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_32;
} else {
let mut t_33: Tstrata_types_ErrorKind;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Tstd_Tuple2_72ac6b2c;
t_33 = __nm_cedad97b5008aef71();
t_34 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_35 = __nm_cat(__nm_t73783b2464963079(), &*{a0});
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = __nm_cat(__nm_t8488a049f9c039d3(), &*{t_36});
t_38 = Tstd_Tuple2_72ac6b2c { f_0: t_33, f_1: t_37 };
r_39 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_38)) };
}
r_98 = r_39;
} else {
let mut t_40: u8;
let mut r_97: Tstd_Option_01f6520e;
t_40 = __nm_seq(&*{a0.as_str()}, &*{"string"});
if (t_40) != 0 {
let mut r_47: u8;
let mut r_59: Tstd_Option_01f6520e;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C3(__f0) => {
r_47 = 1u8;
}
_ => {
r_47 = 0u8;
}
}
}
if (r_47) != 0 {
let mut t_48: Tstd_Option_ac72a09a;
let mut r_52: Tstd_Option_01f6520e;
t_48 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_52 = __nm_caaf593154e975700();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_49: Arc<String>;
let mut t_50: Tstrata_types_ErrorKind;
let mut t_51: Tstd_Tuple2_72ac6b2c;
v_49 = __f0;
t_50 = __nm_cfa2c4bd5bbabe6f5();
t_51 = Tstd_Tuple2_72ac6b2c { f_0: t_50, f_1: v_49 };
r_52 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_51)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_52;
} else {
let mut t_53: Tstrata_types_ErrorKind;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Tuple2_72ac6b2c;
t_53 = __nm_cedad97b5008aef71();
t_54 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_55 = __nm_cat(__nm_t73783b2464963079(), &*{a0});
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = __nm_cat(__nm_t8488a049f9c039d3(), &*{t_56});
t_58 = Tstd_Tuple2_72ac6b2c { f_0: t_53, f_1: t_57 };
r_59 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_58)) };
}
r_97 = r_59;
} else {
let mut t_60: u8;
let mut r_96: Tstd_Option_01f6520e;
t_60 = __nm_seq(&*{a0.as_str()}, &*{"timestamp"});
if (t_60) != 0 {
let mut r_67: u8;
let mut r_79: Tstd_Option_01f6520e;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C4(__f0) => {
r_67 = 1u8;
}
_ => {
r_67 = 0u8;
}
}
}
if (r_67) != 0 {
let mut t_68: Tstd_Option_ac72a09a;
let mut r_72: Tstd_Option_01f6520e;
t_68 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_72 = __nm_caaf593154e975700();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_69: Arc<String>;
let mut t_70: Tstrata_types_ErrorKind;
let mut t_71: Tstd_Tuple2_72ac6b2c;
v_69 = __f0;
t_70 = __nm_cfa2c4bd5bbabe6f5();
t_71 = Tstd_Tuple2_72ac6b2c { f_0: t_70, f_1: v_69 };
r_72 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_71)) };
}
_ => {
__nm_trap();
}
}
}
r_79 = r_72;
} else {
let mut t_73: Tstrata_types_ErrorKind;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Tstd_Tuple2_72ac6b2c;
t_73 = __nm_cedad97b5008aef71();
t_74 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_75 = __nm_cat(__nm_t73783b2464963079(), &*{a0});
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = __nm_cat(__nm_t8488a049f9c039d3(), &*{t_76});
t_78 = Tstd_Tuple2_72ac6b2c { f_0: t_73, f_1: t_77 };
r_79 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_78)) };
}
r_96 = r_79;
} else {
let mut t_80: Tstd_Option_19fb4d02;
let mut r_95: Tstd_Option_01f6520e;
t_80 = k_strata_kernel_declared_types_lookup_5619b262(a0.clone());
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19fb4d02::C0 => {
let mut t_81: Tstrata_types_ErrorKind;
let mut t_82: Arc<String>;
let mut t_83: Tstd_Tuple2_72ac6b2c;
t_81 = __nm_cedad97b5008aef71();
t_82 = k_strata_kernel_settings_unknown_type_34f4eaeb(a0);
t_83 = Tstd_Tuple2_72ac6b2c { f_0: t_81, f_1: t_82 };
r_95 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_83)) };
}
__nm_Tstd_Option_19fb4d02::C1(__f0) => {
let mut v_84: Tstrata_kernel_declared_types_DeclaredType;
let mut t_85: Tstd_Option_ac72a09a;
let mut r_94: Tstd_Option_01f6520e;
v_84 = __f0;
t_85 = k_strata_kernel_declared_types_value_probl_ddbc156d_u(v_84, a1.clone());
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_86: Tstd_Option_ac72a09a;
let mut r_90: Tstd_Option_01f6520e;
t_86 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_90 = __nm_caaf593154e975700();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_87: Arc<String>;
let mut t_88: Tstrata_types_ErrorKind;
let mut t_89: Tstd_Tuple2_72ac6b2c;
v_87 = __f0;
t_88 = __nm_cfa2c4bd5bbabe6f5();
t_89 = Tstd_Tuple2_72ac6b2c { f_0: t_88, f_1: v_87 };
r_90 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_89)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_90;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_91: Arc<String>;
let mut t_92: Tstrata_types_ErrorKind;
let mut t_93: Tstd_Tuple2_72ac6b2c;
v_91 = __f0;
t_92 = __nm_cedad97b5008aef71();
t_93 = Tstd_Tuple2_72ac6b2c { f_0: t_92, f_1: v_91 };
r_94 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_93)) };
}
_ => {
__nm_trap();
}
}
}
r_95 = r_94;
}
_ => {
__nm_trap();
}
}
}
r_96 = r_95;
}
r_97 = r_96;
}
r_98 = r_97;
}
r_99 = r_98;
}
return r_99;
}

pub fn k_strata_kernel_settings_unknown_setting_dde98487(mut a0: Tstrata_types_SettingId) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<String>;
let mut t_2: Tstrata_types_DomainError;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_types_Check;
let mut t_6: Arc<Vec<Tstrata_types_Check>>;
t_0 = __nm_cfff64f15c99268f9();
t_1 = __nm_cat(__nm_t329b580e2c04af57(), &*{a0.f_0.as_str()});
t_2 = k_strata_kernel_intent_DomainError_new_996df661_u(t_0, t_1);
t_3 = k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c();
t_4 = __nm_cat(__nm_t329b580e2c04af57(), &*{a0.f_0});
t_5 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_te6de69a2207960ac(), t_4);
t_6 = { let mut __t = t_3; let __v = t_5; __nm_push("strata.kernel.settings.unknown_setting", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_2, t_6);
}

fn k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c, k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c__nm_init)) }

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: u8;
let mut r_5: Arc<String>;
t_0 = __nm_seq(&*{a0.as_str()}, &*{"f64"});
if (t_0) != 0 {
r_5 = __nm_t431a9f8989153c4c();
} else {
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
t_1 = k_strata_kernel_declared_types_names_c08aecaf(0u8);
t_2 = __nm_cat(t_1, &*{")"});
t_3 = __nm_cat(__nm_tc0f75b516d6491d0(), &*{t_2});
t_4 = __nm_cat(a0, &*{t_3});
r_5 = __nm_cat(__nm_t209553b4138aadae(), &*{t_4});
}
return r_5;
}

struct __nm_Ks {
__nm_c0310264e99d91913: std::cell::RefCell<Option<Tstrata_types_SettingLevel>>,
__nm_c037467ddd6893e5c: std::cell::RefCell<Option<Tstrata_types_SettingLevel>>,
__nm_c0c0339d8e1796a98: std::cell::RefCell<Option<Tstrata_types_SettingSource>>,
__nm_c1094cfaf83fb3079: std::cell::RefCell<Option<Tstd_Option_deb35bda>>,
__nm_c1652b9c5ffe48444: std::cell::RefCell<Option<Tstrata_types_SettingSource>>,
__nm_c23da749e11f1c0d4: std::cell::RefCell<Option<Tstrata_types_SettingLevel>>,
__nm_c251b60f518b6e776: std::cell::RefCell<Option<Tstrata_types_SettingSource>>,
__nm_c2986d3af662507f1: std::cell::RefCell<Option<Tstrata_types_SettingLevel>>,
__nm_c3ddb805023b37ab0: std::cell::RefCell<Option<Tstrata_types_SettingSource>>,
__nm_c5e63f3db2ecfa848: std::cell::RefCell<Option<Tstd_Option_0a901e80>>,
__nm_c6b2a31fee67e3456: std::cell::RefCell<Option<Tstd_Option_55a4d743>>,
__nm_c738da718df005ba4: std::cell::RefCell<Option<Tstrata_types_SettingSource>>,
__nm_c871aec1a1a9a6304: std::cell::RefCell<Option<Tstd_Option_81423e43>>,
__nm_caaf593154e975700: std::cell::RefCell<Option<Tstd_Option_01f6520e>>,
__nm_cc285c3798e5f7666: std::cell::RefCell<Option<Tstd_Option_796ac884>>,
__nm_cde4340c1c9893ec4: std::cell::RefCell<Option<Tstd_Option_3c059af0>>,
__nm_ce98ea8af7e7bb2c3: std::cell::RefCell<Option<Tstd_Option_78fcc30a>>,
__nm_cedad97b5008aef71: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cfa2c4bd5bbabe6f5: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cfff64f15c99268f9: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_t1e6a7ad1038bccc8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t209553b4138aadae: std::cell::RefCell<Option<Arc<String>>>,
__nm_t329b580e2c04af57: std::cell::RefCell<Option<Arc<String>>>,
__nm_t34cf85d360ae5d95: std::cell::RefCell<Option<Arc<String>>>,
__nm_t431a9f8989153c4c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t454e03c018c58cd4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4d6ead9822c637fb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5155b764bc38acfe: std::cell::RefCell<Option<Arc<String>>>,
__nm_t564a82427d0282d5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t58edbe793f7fdb23: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6430f730a91e5fe3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t715dfd3366e19706: std::cell::RefCell<Option<Arc<String>>>,
__nm_t73783b2464963079: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8488a049f9c039d3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8d671446ca39de9a: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta59d23c59408040f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tacf0b59b6e907f81: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbe051deeedb51398: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc0f75b516d6491d0: std::cell::RefCell<Option<Arc<String>>>,
__nm_te6de69a2207960ac: std::cell::RefCell<Option<Arc<String>>>,
k_std_map_empty_5c451277: std::cell::RefCell<Option<Tstd_Map_86853304>>,
k_std_map_empty_5c451277_k001ae533: std::cell::RefCell<Option<Tstd_Map_86853304>>,
k_strata_kernel_settings_platform_definiti_0b489131_k1404855c: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3: std::cell::RefCell<Option<Tstd_Option_94b86190>>,
k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da: std::cell::RefCell<Option<Tstrata_types_SettingType>>,
k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede: std::cell::RefCell<Option<Tstrata_types_SettingId>>,
k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d: std::cell::RefCell<Option<Tstrata_types_Value>>,
k_strata_kernel_settings_platform_definiti_0b489131_kead43e20: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SettingDef>>>>,
k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c0310264e99d91913: std::cell::RefCell::new(None), __nm_c037467ddd6893e5c: std::cell::RefCell::new(None), __nm_c0c0339d8e1796a98: std::cell::RefCell::new(None), __nm_c1094cfaf83fb3079: std::cell::RefCell::new(None), __nm_c1652b9c5ffe48444: std::cell::RefCell::new(None), __nm_c23da749e11f1c0d4: std::cell::RefCell::new(None), __nm_c251b60f518b6e776: std::cell::RefCell::new(None), __nm_c2986d3af662507f1: std::cell::RefCell::new(None), __nm_c3ddb805023b37ab0: std::cell::RefCell::new(None), __nm_c5e63f3db2ecfa848: std::cell::RefCell::new(None), __nm_c6b2a31fee67e3456: std::cell::RefCell::new(None), __nm_c738da718df005ba4: std::cell::RefCell::new(None), __nm_c871aec1a1a9a6304: std::cell::RefCell::new(None), __nm_caaf593154e975700: std::cell::RefCell::new(None), __nm_cc285c3798e5f7666: std::cell::RefCell::new(None), __nm_cde4340c1c9893ec4: std::cell::RefCell::new(None), __nm_ce98ea8af7e7bb2c3: std::cell::RefCell::new(None), __nm_cedad97b5008aef71: std::cell::RefCell::new(None), __nm_cfa2c4bd5bbabe6f5: std::cell::RefCell::new(None), __nm_cfff64f15c99268f9: std::cell::RefCell::new(None), __nm_t1e6a7ad1038bccc8: std::cell::RefCell::new(None), __nm_t209553b4138aadae: std::cell::RefCell::new(None), __nm_t329b580e2c04af57: std::cell::RefCell::new(None), __nm_t34cf85d360ae5d95: std::cell::RefCell::new(None), __nm_t431a9f8989153c4c: std::cell::RefCell::new(None), __nm_t454e03c018c58cd4: std::cell::RefCell::new(None), __nm_t4d6ead9822c637fb: std::cell::RefCell::new(None), __nm_t5155b764bc38acfe: std::cell::RefCell::new(None), __nm_t564a82427d0282d5: std::cell::RefCell::new(None), __nm_t58edbe793f7fdb23: std::cell::RefCell::new(None), __nm_t6430f730a91e5fe3: std::cell::RefCell::new(None), __nm_t715dfd3366e19706: std::cell::RefCell::new(None), __nm_t73783b2464963079: std::cell::RefCell::new(None), __nm_t8488a049f9c039d3: std::cell::RefCell::new(None), __nm_t8d671446ca39de9a: std::cell::RefCell::new(None), __nm_ta59d23c59408040f: std::cell::RefCell::new(None), __nm_tacf0b59b6e907f81: std::cell::RefCell::new(None), __nm_tbe051deeedb51398: std::cell::RefCell::new(None), __nm_tc0f75b516d6491d0: std::cell::RefCell::new(None), __nm_te6de69a2207960ac: std::cell::RefCell::new(None), k_std_map_empty_5c451277: std::cell::RefCell::new(None), k_std_map_empty_5c451277_k001ae533: std::cell::RefCell::new(None), k_strata_kernel_settings_platform_definiti_0b489131_k1404855c: std::cell::RefCell::new(None), k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3: std::cell::RefCell::new(None), k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da: std::cell::RefCell::new(None), k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede: std::cell::RefCell::new(None), k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d: std::cell::RefCell::new(None), k_strata_kernel_settings_platform_definiti_0b489131_kead43e20: std::cell::RefCell::new(None), k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c0310264e99d91913() -> Tstrata_types_SettingLevel { __NM_KS.with(|k| __nm_kget(&k.__nm_c0310264e99d91913, || Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C2) })) }
#[inline]
fn __nm_c037467ddd6893e5c() -> Tstrata_types_SettingLevel { __NM_KS.with(|k| __nm_kget(&k.__nm_c037467ddd6893e5c, || Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C0) })) }
#[inline]
fn __nm_c0c0339d8e1796a98() -> Tstrata_types_SettingSource { __NM_KS.with(|k| __nm_kget(&k.__nm_c0c0339d8e1796a98, || Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C1) })) }
#[inline]
fn __nm_c1094cfaf83fb3079() -> Tstd_Option_deb35bda { __NM_KS.with(|k| __nm_kget(&k.__nm_c1094cfaf83fb3079, || Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) })) }
#[inline]
fn __nm_c1652b9c5ffe48444() -> Tstrata_types_SettingSource { __NM_KS.with(|k| __nm_kget(&k.__nm_c1652b9c5ffe48444, || Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C3) })) }
#[inline]
fn __nm_c23da749e11f1c0d4() -> Tstrata_types_SettingLevel { __NM_KS.with(|k| __nm_kget(&k.__nm_c23da749e11f1c0d4, || Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) })) }
#[inline]
fn __nm_c251b60f518b6e776() -> Tstrata_types_SettingSource { __NM_KS.with(|k| __nm_kget(&k.__nm_c251b60f518b6e776, || Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C4) })) }
#[inline]
fn __nm_c2986d3af662507f1() -> Tstrata_types_SettingLevel { __NM_KS.with(|k| __nm_kget(&k.__nm_c2986d3af662507f1, || Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) })) }
#[inline]
fn __nm_c3ddb805023b37ab0() -> Tstrata_types_SettingSource { __NM_KS.with(|k| __nm_kget(&k.__nm_c3ddb805023b37ab0, || Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C2) })) }
#[inline]
fn __nm_c5e63f3db2ecfa848() -> Tstd_Option_0a901e80 { __NM_KS.with(|k| __nm_kget(&k.__nm_c5e63f3db2ecfa848, || Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C0) })) }
#[inline]
fn __nm_c6b2a31fee67e3456() -> Tstd_Option_55a4d743 { __NM_KS.with(|k| __nm_kget(&k.__nm_c6b2a31fee67e3456, || Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) })) }
#[inline]
fn __nm_c738da718df005ba4() -> Tstrata_types_SettingSource { __NM_KS.with(|k| __nm_kget(&k.__nm_c738da718df005ba4, || Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C0) })) }
#[inline]
fn __nm_c871aec1a1a9a6304() -> Tstd_Option_81423e43 { __NM_KS.with(|k| __nm_kget(&k.__nm_c871aec1a1a9a6304, || Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C0) })) }
#[inline]
fn __nm_caaf593154e975700() -> Tstd_Option_01f6520e { __NM_KS.with(|k| __nm_kget(&k.__nm_caaf593154e975700, || Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) })) }
#[inline]
fn __nm_cc285c3798e5f7666() -> Tstd_Option_796ac884 { __NM_KS.with(|k| __nm_kget(&k.__nm_cc285c3798e5f7666, || Tstd_Option_796ac884 { v: Arc::new(__nm_Tstd_Option_796ac884::C0) })) }
#[inline]
fn __nm_cde4340c1c9893ec4() -> Tstd_Option_3c059af0 { __NM_KS.with(|k| __nm_kget(&k.__nm_cde4340c1c9893ec4, || Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) })) }
#[inline]
fn __nm_ce98ea8af7e7bb2c3() -> Tstd_Option_78fcc30a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce98ea8af7e7bb2c3, || Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) })) }
#[inline]
fn __nm_cedad97b5008aef71() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cedad97b5008aef71, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) })) }
#[inline]
fn __nm_cfa2c4bd5bbabe6f5() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cfa2c4bd5bbabe6f5, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) })) }
#[inline]
fn __nm_cfff64f15c99268f9() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cfff64f15c99268f9, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) })) }
#[inline]
fn __nm_t1e6a7ad1038bccc8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1e6a7ad1038bccc8, || Arc::new(String::from("/")))) }
#[inline]
fn __nm_t209553b4138aadae() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t209553b4138aadae, || Arc::new(String::from("type ")))) }
#[inline]
fn __nm_t329b580e2c04af57() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t329b580e2c04af57, || Arc::new(String::from("no setting ")))) }
#[inline]
fn __nm_t34cf85d360ae5d95() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t34cf85d360ae5d95, || Arc::new(String::from("platform")))) }
#[inline]
fn __nm_t431a9f8989153c4c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t431a9f8989153c4c, || Arc::new(String::from("type f64 has no value in the kernel's value algebra, which holds no float")))) }
#[inline]
fn __nm_t454e03c018c58cd4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t454e03c018c58cd4, || Arc::new(String::from("member_names")))) }
#[inline]
fn __nm_t4d6ead9822c637fb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4d6ead9822c637fb, || Arc::new(String::from("setting-define")))) }
#[inline]
fn __nm_t5155b764bc38acfe() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5155b764bc38acfe, || Arc::new(String::from("everyone")))) }
#[inline]
fn __nm_t564a82427d0282d5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t564a82427d0282d5, || Arc::new(String::from("Who may see the display names of the members a view names: members (signed-in readers, the default), everyone (anonymous readers too) or nobody. A reader always sees their own name.")))) }
#[inline]
fn __nm_t58edbe793f7fdb23() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t58edbe793f7fdb23, || Arc::new(String::from("Who sees member names")))) }
#[inline]
fn __nm_t6430f730a91e5fe3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6430f730a91e5fe3, || Arc::new(String::from("team")))) }
#[inline]
fn __nm_t715dfd3366e19706() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t715dfd3366e19706, || Arc::new(String::from("nobody")))) }
#[inline]
fn __nm_t73783b2464963079() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t73783b2464963079, || Arc::new(String::from(" is not a value of type ")))) }
#[inline]
fn __nm_t8488a049f9c039d3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8488a049f9c039d3, || Arc::new(String::from("a ")))) }
#[inline]
fn __nm_t8d671446ca39de9a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8d671446ca39de9a, || Arc::new(String::from("members")))) }
#[inline]
fn __nm_ta59d23c59408040f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta59d23c59408040f, || Arc::new(String::from("string")))) }
#[inline]
fn __nm_tacf0b59b6e907f81() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tacf0b59b6e907f81, || Arc::new(String::from("person")))) }
#[inline]
fn __nm_tbe051deeedb51398() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbe051deeedb51398, || Arc::new(String::from("tenant")))) }
#[inline]
fn __nm_tc0f75b516d6491d0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc0f75b516d6491d0, || Arc::new(String::from(" is not one the kernel holds: bool, i64, string, timestamp, or a declared type (")))) }
#[inline]
fn __nm_te6de69a2207960ac() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te6de69a2207960ac, || Arc::new(String::from("setting:is_defined")))) }

