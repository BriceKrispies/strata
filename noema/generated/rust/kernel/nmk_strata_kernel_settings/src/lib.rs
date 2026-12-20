#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_char_cyc_4::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_int::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_aggregates_cyc_1::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_declared_types::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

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
pub fn __nm_zero() -> Self { Tstd_Tuple2_8bd67f02 { f_0: Tstrata_types_SettingId { f_0: Arc::<str>::from("") }, f_1: Tstrata_kernel_settings_PlatformLevel { f_0: Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) }, f_1: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_settings_CopyDependency {
pub f_0: Tstrata_types_SettingId,
pub f_1: u64,
pub f_2: u64,
pub f_3: Tstrata_kernel_settings_Refinement,
}

impl Tstrata_kernel_settings_CopyDependency {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_settings_CopyDependency { f_0: Tstrata_types_SettingId { f_0: Arc::<str>::from("") }, f_1: 0u64, f_2: 0u64, f_3: Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) } } }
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

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_settings_Refinement {
C0,
C1(Tstrata_types_TeamId),
C2(Tstrata_types_PrincipalId),
}
#[derive(Clone)]
pub struct Tstrata_kernel_settings_Refinement { pub v: Arc<__nm_Tstrata_kernel_settings_Refinement> }

impl Tstrata_kernel_settings_Refinement {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_settings_SettingView {
pub f_0: Tstrata_types_SettingDef,
pub f_1: Tstrata_types_SettingResolution,
pub f_2: Tstd_Set_be3942e6,
pub f_3: u64,
pub f_4: u64,
}

impl Tstrata_kernel_settings_SettingView {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_settings_SettingView { f_0: Tstrata_types_SettingDef { f_0: Tstrata_types_SettingId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_SettingType { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) }, f_4: Tstd_Set_be3942e6 { f_0: Arc::new(Vec::new()) }, f_5: Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C0) }, f_6: Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) }, f_7: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_8: Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C0) } }, f_1: Tstrata_types_SettingResolution { f_0: Tstrata_types_SettingId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) }, f_2: Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C0) }, f_3: Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) }, f_4: 0u64, f_5: 0u64 }, f_2: Tstd_Set_be3942e6 { f_0: Arc::new(Vec::new()) }, f_3: 0u64, f_4: 0u64 } }
}

pub fn k_std_array_all_9f9adb6c_u(mut a0: Arc<dyn Fn(Tstrata_kernel_settings_CopyDependency) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_settings_CopyDependency>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_settings_CopyDependency = Tstrata_kernel_settings_CopyDependency::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 1u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.all");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = (&*(a0.clone()))(t_1);
} else {
r_5 = 0u8;
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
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
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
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
return a0.f_0.clone();
}

fn k_std_map_empty_5c451277__nm_init() -> Tstd_Map_86853304 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8bd67f02>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_8bd67f02>::new());
return Tstd_Map_86853304 { f_0: t_0 };
}

pub fn k_std_map_empty_5c451277() -> Tstd_Map_86853304 {
thread_local! { static __NM_C: Tstd_Map_86853304 = k_std_map_empty_5c451277__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_map_entries_6b513e65(mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstd_Tuple2_8bd67f02>> {
return a0.f_0.clone();
}

pub fn k_std_map_get_c51762f0_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_86853304, mut a2: Tstrata_types_SettingId) -> Tstd_Option_796ac884 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_8bd67f02>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_8bd67f02 = Tstd_Tuple2_8bd67f02::__nm_zero();
let mut t_6: Tstrata_kernel_settings_PlatformLevel = Tstrata_kernel_settings_PlatformLevel::__nm_zero();
let mut r_7: Tstd_Option_796ac884 = Tstd_Option_796ac884::__nm_zero();
x_0 = k_std_map_search_7c291d80_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_6b513e65(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_796ac884 { v: Arc::new(__nm_Tstd_Option_796ac884::C1(t_6)) };
} else {
r_7 = Tstd_Option_796ac884 { v: Arc::new(__nm_Tstd_Option_796ac884::C0) };
}
return r_7;
}

pub fn k_std_map_search_7c291d80_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_86853304, mut a2: Tstrata_types_SettingId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId> = (Arc::new(|_p0: Tstd_Tuple2_8bd67f02| -> Tstrata_types_SettingId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_8bd67f02>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_8bd67f02| -> Tstrata_types_SettingId { k_std_fst_330401c4(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>) };
t_1 = k_std_map_entries_6b513e65(a1);
return k_std_array_bsearch_be78482c_u(a0, t_0, t_1, a2);
}

pub fn k_strata_kernel_settings_CopyDependency_ke_1c039856(mut a0: Tstrata_kernel_settings_CopyDependency) -> Arc<str> {
let mut t_0: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u64 = 0u64;
let mut t_3: Big = Big::default();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u64 = 0u64;
let mut t_6: Big = Big::default();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
x_1 = t_0.f_0.clone();
t_2 = a0.f_1.clone();
t_3 = __nm_bofu(((t_2) as u128));
t_4 = __nm_bdec(t_3);
t_5 = a0.f_2.clone();
t_6 = __nm_bofu(((t_5) as u128));
t_7 = __nm_bdec(t_6);
t_8 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_7));
t_9 = __nm_cat(&*(t_4), &*(t_8));
t_10 = __nm_cat(&*(Arc::<str>::from("@")), &*(t_9));
return __nm_cat(&*(x_1), &*(t_10));
}

pub fn k_strata_kernel_settings_SETTING_DEFINE_338b7429(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("setting-define");
}

pub fn k_strata_kernel_settings_SETTING_READ_8daebf9f(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("setting-read");
}

pub fn k_strata_kernel_settings_SETTING_WRITE_PER_c405d8e6(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("setting-write-person");
}

pub fn k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("setting-write-team");
}

pub fn k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("setting-write-tenant");
}

pub fn k_strata_kernel_settings_all_definitions_5b01acd2(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_SettingDef>> {
let mut t_0: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut v_1: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut x_3: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut x_5: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_7: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_8: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_13: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut x_14: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
t_0 = a0.f_13.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_d569fa66::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_SettingDef>::new());
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_edc60eb6(v_1);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = k_strata_kernel_settings_platform_definiti_0b489131(0u8);
x_5 = k_std_array_concat_60d00c2e_u(t_4, x_3);
t_6 = k_std_map_empty_a2c469c7();
t_7 = t_6;
t_9 = 0u64;
t_10 = (x_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.settings.all_definitions");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = x_5[__nm_ix(t_9)].clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_13 = t_8.f_0.clone();
t_7 = k_std_map_insert_7019178c_u(t_12, t_7, t_13, t_8);
t_9 = (t_9).wrapping_add(1u64);
}
x_14 = t_7;
return k_std_map_values_edc60eb6(x_14);
}

pub fn k_strata_kernel_settings_apply_define_dee309ea_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingDef) -> Tstd_Tuple2_9bbf397c {
let mut x_0: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_1: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut v_2: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut r_3: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut x_4: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_6: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut x_7: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut x_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_11: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_12: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_13: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_14: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_15: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_16: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_17: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_18: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_19: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_20: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_21: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_22: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_23: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_24: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_25: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_26: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_27: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_28: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_29: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_30: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_31: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_32: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_33: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_34: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
x_0 = a1.f_0.clone();
t_1 = a0.f_13.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_d569fa66::C0 => {
r_3 = k_std_map_empty_a2c469c7();
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_2 = __f0.clone();
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
t_5 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_6 = k_std_map_insert_7019178c_u(t_5, x_4, x_0.clone(), a1);
x_7 = Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C1(x_6)) };
t_8 = x_0.f_0.clone();
x_9 = __nm_cat(&*(Arc::<str>::from("define setting ")), &*(t_8));
t_10 = a0.f_0.clone();
t_11 = a0.f_1.clone();
t_12 = a0.f_2.clone();
t_13 = a0.f_3.clone();
t_14 = a0.f_4.clone();
t_15 = a0.f_5.clone();
t_16 = a0.f_6.clone();
t_17 = a0.f_7.clone();
t_18 = a0.f_8.clone();
t_19 = a0.f_9.clone();
t_20 = a0.f_10.clone();
t_21 = a0.f_11.clone();
t_22 = a0.f_12.clone();
t_23 = a0.f_14.clone();
t_24 = a0.f_15.clone();
t_25 = a0.f_16.clone();
t_26 = a0.f_17.clone();
t_27 = a0.f_18.clone();
t_28 = a0.f_19.clone();
t_29 = a0.f_20.clone();
t_30 = a0.f_21.clone();
t_31 = a0.f_22.clone();
t_32 = a0.f_23.clone();
t_33 = a0.f_24.clone();
t_34 = Tstrata_types_TenantSchema { f_0: t_10, f_1: t_11, f_2: t_12, f_3: t_13, f_4: t_14, f_5: t_15, f_6: t_16, f_7: t_17, f_8: t_18, f_9: t_19, f_10: t_20, f_11: t_21, f_12: t_22, f_13: x_7, f_14: t_23, f_15: t_24, f_16: t_25, f_17: t_26, f_18: t_27, f_19: t_28, f_20: t_29, f_21: t_30, f_22: t_31, f_23: t_32, f_24: t_33 };
return Tstd_Tuple2_9bbf397c { f_0: x_9, f_1: t_34 };
}

pub fn k_strata_kernel_settings_apply_remove_481ecef8_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Tuple2_19b4253f {
let mut t_0: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut v_1: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut r_2: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut x_3: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_7: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: u8 = 0u8;
let mut r_11: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut x_12: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut x_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut x_17: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_18: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_19: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_20: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_21: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_22: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_23: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_24: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_25: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_26: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_27: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_28: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_29: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_30: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_31: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_32: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_33: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_34: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_35: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_36: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_37: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_38: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_39: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_40: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_41: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_42: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
t_0 = a0.f_13.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_d569fa66::C0 => {
r_2 = k_std_map_empty_a2c469c7();
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_5 = k_std_map_has_cfe66c13_u(t_4, x_3.clone(), a1.clone());
t_6 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4cd6658a_u(t_6, x_3, a1.clone());
t_8 = Big::S(0i64);
t_9 = k_std_map_size_335da5fe(x_7.clone());
x_10 = __nm_blt(t_8, t_9);
if (x_10) != 0 {
r_11 = Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C1(x_7)) };
} else {
r_11 = Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) };
}
x_12 = r_11;
x_13 = a1.f_0.clone();
if (x_5) != 0 {
t_14 = __nm_cat(&*(Arc::<str>::from("remove setting ")), &*(x_13));
r_16 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_14)) };
} else {
t_15 = __nm_cat(&*(Arc::<str>::from("no setting ")), &*(x_13));
r_16 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_15)) };
}
x_17 = r_16;
t_18 = a0.f_0.clone();
t_19 = a0.f_1.clone();
t_20 = a0.f_2.clone();
t_21 = a0.f_3.clone();
t_22 = a0.f_4.clone();
t_23 = a0.f_5.clone();
t_24 = a0.f_6.clone();
t_25 = a0.f_7.clone();
t_26 = a0.f_8.clone();
t_27 = a0.f_9.clone();
t_28 = a0.f_10.clone();
t_29 = a0.f_11.clone();
t_30 = a0.f_12.clone();
t_31 = a0.f_14.clone();
t_32 = a0.f_15.clone();
t_33 = a0.f_16.clone();
t_34 = a0.f_17.clone();
t_35 = a0.f_18.clone();
t_36 = a0.f_19.clone();
t_37 = a0.f_20.clone();
t_38 = a0.f_21.clone();
t_39 = a0.f_22.clone();
t_40 = a0.f_23.clone();
t_41 = a0.f_24.clone();
t_42 = Tstrata_types_TenantSchema { f_0: t_18, f_1: t_19, f_2: t_20, f_3: t_21, f_4: t_22, f_5: t_23, f_6: t_24, f_7: t_25, f_8: t_26, f_9: t_27, f_10: t_28, f_11: t_29, f_12: t_30, f_13: x_12, f_14: t_31, f_15: t_32, f_16: t_33, f_17: t_34, f_18: t_35, f_19: t_36, f_20: t_37, f_21: t_38, f_22: t_39, f_23: t_40, f_24: t_41 };
return Tstd_Tuple2_19b4253f { f_0: x_17, f_1: t_42 };
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>> { k_strata_kernel_settings_copy_dependencies_b1d0a440_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>>) };
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_l_0(mut cp_27: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>> {
return { let __c0 = cp_27; let __c1 = a0; (Arc::new(move |_a0: Tstd_Set_d0358b3b| -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> { k_strata_kernel_settings_copy_dependencies_b1d0a440_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>) };
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_l_1(mut cp_9: Tstrata_types_TenantState, mut cp_13: Tstrata_types_Principal, mut a0: Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> {
let mut t_2: Arc<Vec<Tstrata_types_SettingId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_10: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_11: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_12: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_14: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
let mut x_15: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_18: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_19: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_20: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut r_21: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_23: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut r_24: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut t_25: Tstrata_kernel_settings_CopyDependency = Tstrata_kernel_settings_CopyDependency::__nm_zero();
let mut r_26: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
t_2 = k_std_set_elements_171b1d66(a0);
t_3 = Arc::new(Vec::<Tstrata_kernel_settings_CopyDependency>::new());
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.settings.copy_dependencies");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_10 = cp_9.f_5.clone();
t_11 = k_strata_kernel_settings_definition_4873b07d_u(t_10, t_5.clone());
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
r_26 = t_4;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_12 = __f0.clone();
t_14 = k_std_map_empty_5c451277();
x_15 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_9.clone(), v_12, cp_13.clone(), t_14);
t_16 = x_15.f_4.clone();
t_17 = x_15.f_5.clone();
t_18 = x_15.f_2.clone();
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_SettingSource::C0 => {
r_24 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C1 => {
r_24 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C2 => {
r_24 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C3 => {
t_19 = x_15.f_3.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_55a4d743::C0 => {
r_21 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_20 = __f0.clone();
r_21 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_21;
}
__nm_Tstrata_types_SettingSource::C4 => {
{ let __nm_s = cp_13.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_23 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_23 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_22 = __f0.clone();
r_23 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C2(v_22)) };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_23;
}
_ => {
__nm_trap();
}
}
}
t_25 = Tstrata_kernel_settings_CopyDependency { f_0: t_5, f_1: t_16, f_2: t_17, f_3: r_24 };
r_26 = { let mut __t = t_4; let __v = t_25; __nm_push("strata.kernel.settings.copy_dependencies", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_26;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingId>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_8: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_9: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_10: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
let mut x_11: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_14: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_15: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_16: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut r_17: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut v_18: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_19: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut r_20: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut t_21: Tstrata_kernel_settings_CopyDependency = Tstrata_kernel_settings_CopyDependency::__nm_zero();
let mut r_22: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_171b1d66(a2);
t_1 = Arc::new(Vec::<Tstrata_kernel_settings_CopyDependency>::new());
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.settings.copy_dependencies");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = a0.f_5.clone();
t_8 = k_strata_kernel_settings_definition_4873b07d_u(t_7, t_3.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
r_22 = t_2;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_9 = __f0.clone();
t_10 = k_std_map_empty_5c451277();
x_11 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(a0.clone(), v_9, a1.clone(), t_10);
t_12 = x_11.f_4.clone();
t_13 = x_11.f_5.clone();
t_14 = x_11.f_2.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstrata_types_SettingSource::C0 => {
r_20 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C1 => {
r_20 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C2 => {
r_20 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C3 => {
t_15 = x_11.f_3.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_55a4d743::C0 => {
r_17 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_16 = __f0.clone();
r_17 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_17;
}
__nm_Tstrata_types_SettingSource::C4 => {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_19 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_19 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_18 = __f0.clone();
r_19 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C2(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
t_21 = Tstrata_kernel_settings_CopyDependency { f_0: t_3, f_1: t_12, f_2: t_13, f_3: r_20 };
r_22 = { let mut __t = t_2; let __v = t_21; __nm_push("strata.kernel.settings.copy_dependencies", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_22;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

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
let mut t_12: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_15: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_16: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_17: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_18: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
x_0 = a0.f_13.clone();
{ let __nm_s = x_0;
match &*__nm_s.v {
__nm_Tstd_Option_d569fa66::C0 => {
r_3 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C0) };
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_1 = __f0.clone();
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
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
t_5 = k_strata_kernel_settings_platform_definiti_0b489131(0u8);
t_6 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C0) };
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
t_12 = t_8.f_0.clone();
t_13 = k_strata_types_SettingId_eq_2c123bba_u(t_12, a1.clone());
if (t_13) != 0 {
r_14 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C1(t_8)) };
} else {
r_14 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C0) };
}
r_16 = r_14;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_15 = __f0.clone();
r_16 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_16;
t_9 = (t_9).wrapping_add(1u64);
}
r_18 = t_7;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_17 = __f0.clone();
r_18 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C1(v_17)) };
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_settings_is_open_4b796051_u(mut a0: Tstrata_types_SettingDef, mut a1: Tstrata_types_SettingLevel) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_1: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut v_4: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_1 = a0.f_4.clone();
t_2 = k_std_set_has_bc5e3875_u(t_0, t_1, a1.clone());
if (t_2) != 0 {
t_3 = a0.f_5.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_0a901e80::C0 => {
r_7 = 1u8;
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_settings_rank_94d462f4(a1);
t_6 = k_strata_kernel_settings_rank_94d462f4(v_4);
r_7 = (((t_5) <= (t_6)) as u8);
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
} else {
r_8 = 0u8;
}
return r_8;
}

pub fn k_strata_kernel_settings_may_read_effbd5bd(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_settings_may_read_effbd5bd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

pub fn k_strata_kernel_settings_may_read_effbd5bd_l_0(mut cp_2: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> u8 {
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_10: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_11: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_7 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_7 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_1 = __f0.clone();
t_3 = cp_2.f_5.clone();
t_4 = k_strata_kernel_automation_automation_role_d889f745_u(t_3, v_1);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_6 = 1u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_5 = __f0.clone();
r_6 = 0u8;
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
if (r_7) != 0 {
r_11 = 1u8;
} else {
t_8 = k_strata_kernel_settings_SETTING_READ_8daebf9f(0u8);
t_9 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_8)) };
t_10 = k_std_set_singleton_448112f6(t_9);
r_11 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_2, a0, t_10);
}
return r_11;
}

pub fn k_strata_kernel_settings_may_read_effbd5bd_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> u8 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_8: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_9: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_5 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_5 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0.clone();
t_1 = a0.f_5.clone();
t_2 = k_strata_kernel_automation_automation_role_d889f745_u(t_1, v_0);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_4 = 1u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_3 = __f0.clone();
r_4 = 0u8;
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
if (r_5) != 0 {
r_9 = 1u8;
} else {
t_6 = k_strata_kernel_settings_SETTING_READ_8daebf9f(0u8);
t_7 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_6)) };
t_8 = k_std_set_singleton_448112f6(t_7);
r_9 = k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_8);
}
return r_9;
}

pub fn k_strata_kernel_settings_open_levels_af3d69f1(mut a0: Tstrata_types_SettingDef) -> Tstd_Set_be3942e6 {
let mut t_0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>);
let mut t_4: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_3 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> u8 { k_strata_kernel_settings_open_levels_af3d69f1_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>) };
t_4 = a0.f_4.clone();
t_5 = k_std_set_elements_f70c683a(t_4);
t_6 = k_std_array_filter_6476f870_u(t_3, t_5);
return k_std_set_of_array_98c26e36_u(t_0, t_6);
}

pub fn k_strata_kernel_settings_open_levels_af3d69f1_l_1(mut cp_2: Tstrata_types_SettingDef, mut a0: Tstrata_types_SettingLevel) -> u8 {
return k_strata_kernel_settings_is_open_4b796051_u(cp_2, a0);
}

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u(mut a0: Tstrata_types_SettingId, mut a1: Tstrata_types_SettingLevel, mut a2: Arc<str>) -> Arc<str> {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut r_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
x_0 = a0.f_0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_1 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_1 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_1 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_1 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = __nm_cat(&*(Arc::<str>::from("/")), &*(a2));
t_4 = __nm_cat(&*(x_2), &*(t_3));
t_5 = __nm_cat(&*(Arc::<str>::from("/")), &*(t_4));
return __nm_cat(&*(x_0), &*(t_5));
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131(mut a0: u8) -> Arc<Vec<Tstrata_types_SettingDef>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_2: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_5: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_6: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut t_7: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
let mut t_17: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_18: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_SettingDef>::new());
t_1 = Tstrata_types_SettingId { f_0: Arc::<str>::from("member_names") };
t_2 = Tstrata_types_SettingType { f_0: Arc::<str>::from("string") };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("members"))) };
t_4 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_5 = k_std_set_singleton_787f1cf2(t_4);
t_6 = Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C0) };
t_7 = Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) };
t_8 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("Who may see the display names of the members a view names: members (signed-in readers, the default), everyone (anonymous readers too) or nobody. A reader always sees their own name."))) };
t_9 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("members"))) };
t_11 = { let mut __t = t_9; let __v = t_10; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_12 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("everyone"))) };
t_13 = { let mut __t = t_11; let __v = t_12; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_14 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("nobody"))) };
t_15 = { let mut __t = t_13; let __v = t_14; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_16 = Tstrata_types_SettingAllowed { v: Arc::new(__nm_Tstrata_types_SettingAllowed::C0(t_15)) };
t_17 = Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C1(t_16)) };
t_18 = Tstrata_types_SettingDef { f_0: t_1, f_1: Arc::<str>::from("Who sees member names"), f_2: t_2, f_3: t_3, f_4: t_5, f_5: t_6, f_6: t_7, f_7: t_8, f_8: t_17 };
return { let mut __t = t_0; let __v = t_18; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
}

pub fn k_strata_kernel_settings_platform_value_pr_df88270a(mut a0: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: u8 = 0u8;
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: i64 = 0i64;
let mut t_7: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_10: i64 = 0i64;
let mut t_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
t_1 = k_strata_kernel_types_Value_kind_9a8444fc(t_0);
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(" is not a value of a setting: a flag, a whole number or text is")));
t_3 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_2));
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_3)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_4 = __f0.clone();
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(v_4)) };
r_25 = k_strata_kernel_limits_value_problem_5fb13762(t_5);
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_6 = __f0.clone();
t_7 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_6)) };
r_25 = k_strata_kernel_limits_value_problem_5fb13762(t_7);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_8 = __f0.clone();
t_9 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_8)) };
r_25 = k_strata_kernel_limits_value_problem_5fb13762(t_9);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_10 = __f0.clone();
t_11 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_10)) };
t_12 = k_strata_kernel_types_Value_kind_9a8444fc(t_11);
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" is not a value of a setting: a flag, a whole number or text is")));
t_14 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_13));
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_14)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_15 = __f0.clone();
t_16 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_15)) };
t_17 = k_strata_kernel_types_Value_kind_9a8444fc(t_16);
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(" is not a value of a setting: a flag, a whole number or text is")));
t_19 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_18));
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_19)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_20 = __f0.clone();
t_21 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(v_20)) };
t_22 = k_strata_kernel_types_Value_kind_9a8444fc(t_21);
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" is not a value of a setting: a flag, a whole number or text is")));
t_24 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_23));
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

pub fn k_strata_kernel_settings_rank_94d462f4(mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut r_0: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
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

pub fn k_strata_kernel_settings_resolve_all_c2a7e261(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<Vec<Tstrata_types_SettingResolution>> { k_strata_kernel_settings_resolve_all_c2a7e261_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_c2a7e261_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_2: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_2 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_all_with_edc3588b_u(cp_1, a0, t_2);
}

pub fn k_strata_kernel_settings_resolve_all_c2a7e261_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_0: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_0 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_all_with_edc3588b_u(a0, a1, t_0);
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>> { k_strata_kernel_settings_resolve_all_with_edc3588b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_0(mut cp_15: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>> {
return { let __c0 = cp_15; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Arc<Vec<Tstrata_types_SettingResolution>> { k_strata_kernel_settings_resolve_all_with_edc3588b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_9: Tstrata_types_Principal, mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>);
let mut t_11: Arc<Vec<Tstrata_types_SettingResolution>> = Arc::new(Vec::new());
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
t_3 = cp_2.f_5.clone();
t_4 = k_strata_kernel_settings_all_definitions_5b01acd2(t_3);
t_10 = { let __c0 = cp_2; let __c1 = cp_9; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { k_strata_kernel_settings_resolve_all_with_edc3588b_l_5(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>) };
t_11 = Arc::new(Vec::<Tstrata_types_SettingResolution>::new());
t_12 = 0u64;
t_13 = (t_4.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.settings.resolve_all_with");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
{ let __v = (&*(t_10.clone()))(t_4[__nm_ix(t_12)].clone()); __nm_push("strata.kernel.settings.resolve_all_with", &mut t_11, __v); }
t_12 = (t_12).wrapping_add(1u64);
}
return t_11;
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_5(mut cp_6: Tstrata_types_TenantState, mut cp_7: Tstrata_types_Principal, mut cp_8: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution {
return k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_6, a0, cp_7, cp_8);
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_6: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>);
let mut t_7: Arc<Vec<Tstrata_types_SettingResolution>> = Arc::new(Vec::new());
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
t_0 = a0.f_5.clone();
t_1 = k_strata_kernel_settings_all_definitions_5b01acd2(t_0);
t_6 = { let __c0 = a0; let __c1 = a1; let __c2 = a2; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { k_strata_kernel_settings_resolve_all_with_edc3588b_u_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>) };
t_7 = Arc::new(Vec::<Tstrata_types_SettingResolution>::new());
t_8 = 0u64;
t_9 = (t_1.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.settings.resolve_all_with");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
{ let __v = (&*(t_6.clone()))(t_1[__nm_ix(t_8)].clone()); __nm_push("strata.kernel.settings.resolve_all_with", &mut t_7, __v); }
t_8 = (t_8).wrapping_add(1u64);
}
return t_7;
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_u_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Tstrata_types_Principal, mut cp_5: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution {
return k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_3, a0, cp_4, cp_5);
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingDef, mut a2: Tstrata_types_Principal, mut a3: Tstd_Map_86853304) -> Tstrata_types_SettingResolution {
let mut x_0: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_2: Tstd_Option_796ac884 = Tstd_Option_796ac884::__nm_zero();
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_4: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_7: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_8: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_9: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_10: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_14: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_15: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_16: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_18: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_19: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_20: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut x_21: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_22: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_25: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_26: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_27: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_28: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_32: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_33: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_34: u8 = 0u8;
let mut t_35: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut x_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_38: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_39: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_40: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_41: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut r_43: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_44: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_45: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_46: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_47: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_48: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_49: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_50: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_51: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut v_52: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_53: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_54: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut v_55: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_56: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_57: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut x_58: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_59: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_60: u8 = 0u8;
let mut t_61: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_62: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_63: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_64: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_65: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_66: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut r_69: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_70: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_71: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_72: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_73: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_74: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_75: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_76: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut v_77: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_78: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut x_79: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_80: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_81: u8 = 0u8;
let mut v_82: Tstrata_kernel_settings_PlatformLevel = Tstrata_kernel_settings_PlatformLevel::__nm_zero();
let mut t_83: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_84: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_85: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: u8 = 0u8;
let mut v_88: u8 = 0u8;
let mut v_89: i64 = 0i64;
let mut v_90: Arc<str> = Arc::<str>::from("");
let mut v_91: i64 = 0i64;
let mut v_92: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_93: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_94: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_95: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_96: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_97: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_100: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_101: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_102: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut v_103: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_104: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_105: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_106: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_107: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut v_108: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_109: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut x_110: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_111: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_112: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_113: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_114: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_115: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut x_116: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut t_117: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_118: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_119: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_120: Tstrata_kernel_settings_PlatformLevel = Tstrata_kernel_settings_PlatformLevel::__nm_zero();
let mut r_121: u64 = 0u64;
let mut t_122: u64 = 0u64;
x_0 = a1.f_0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_2 = k_std_map_get_c51762f0_u(t_1, a3, x_0.clone());
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_57 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_57 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_3 = __f0.clone();
t_4 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
t_5 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_4);
if (t_5) != 0 {
t_6 = a0.f_8.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_13 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_7 = __f0.clone();
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_9 = v_7.f_0.clone();
t_10 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
t_11 = v_3.f_0.clone();
t_12 = k_strata_kernel_settings_override_key_33b5d0f9_u(x_0.clone(), t_10, t_11);
r_13 = k_std_map_get_13336c4e_u(t_8, t_9, t_12);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_13;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_19 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_14 = __f0.clone();
t_15 = Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C4) };
t_16 = Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) };
t_17 = v_14.f_3.clone();
t_18 = Tstd_Tuple3_a67ea9f3 { f_0: t_15, f_1: t_16, f_2: t_17 };
r_19 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_18)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_19;
} else {
r_20 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}
x_21 = r_20;
{ let __nm_s = x_21.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
t_22 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C2) };
t_23 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_22);
if (t_23) != 0 {
t_24 = a0.f_5.clone();
t_25 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(t_24);
t_26 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.settings.resolve_definition");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
t_32 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_33 = t_28.f_2.clone();
t_34 = k_std_set_has_f7dc0dff_u(t_32, t_33, v_3.clone());
if (t_34) != 0 {
t_35 = t_28.f_0.clone();
x_36 = t_35.f_0.clone();
t_37 = a0.f_8.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_43 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_38 = __f0.clone();
t_39 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_40 = v_38.f_0.clone();
t_41 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C2) };
t_42 = k_strata_kernel_settings_override_key_33b5d0f9_u(x_0.clone(), t_41, x_36);
r_43 = k_std_map_get_13336c4e_u(t_39, t_40, t_42);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_43;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_50 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_44 = __f0.clone();
t_45 = Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C3) };
t_46 = t_28.f_0.clone();
t_47 = Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C1(t_46)) };
t_48 = v_44.f_3.clone();
t_49 = Tstd_Tuple3_a67ea9f3 { f_0: t_45, f_1: t_47, f_2: t_48 };
r_50 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_49)) };
}
_ => {
__nm_trap();
}
}
}
r_51 = r_50;
} else {
r_51 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}
r_53 = r_51;
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
v_52 = __f0.clone();
r_53 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_53;
t_29 = (t_29).wrapping_add(1u64);
}
r_54 = t_27;
} else {
r_54 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}
r_56 = r_54;
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
v_55 = __f0.clone();
r_56 = x_21;
}
_ => {
__nm_trap();
}
}
}
r_57 = r_56;
}
_ => {
__nm_trap();
}
}
}
x_58 = r_57;
{ let __nm_s = x_58.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
t_59 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_60 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_59);
if (t_60) != 0 {
t_61 = a0.f_8.clone();
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_69 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_62 = __f0.clone();
t_63 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_64 = v_62.f_0.clone();
t_65 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_66 = a0.f_0.clone();
t_67 = t_66.f_0.clone();
t_68 = k_strata_kernel_settings_override_key_33b5d0f9_u(x_0.clone(), t_65, t_67);
r_69 = k_std_map_get_13336c4e_u(t_63, t_64, t_68);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_69;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_75 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_70 = __f0.clone();
t_71 = Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C2) };
t_72 = Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) };
t_73 = v_70.f_3.clone();
t_74 = Tstd_Tuple3_a67ea9f3 { f_0: t_71, f_1: t_72, f_2: t_73 };
r_75 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_74)) };
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
} else {
r_76 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}
r_78 = r_76;
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
v_77 = __f0.clone();
r_78 = x_58;
}
_ => {
__nm_trap();
}
}
}
x_79 = r_78;
{ let __nm_s = x_79.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
t_80 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C0) };
t_81 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_80);
if (t_81) != 0 {
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_796ac884::C0 => {
r_106 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}
__nm_Tstd_Option_796ac884::C1(__f0) => {
v_82 = __f0.clone();
t_83 = v_82.f_0.clone();
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_105 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_84 = __f0.clone();
t_85 = a1.f_2.clone();
t_86 = t_85.f_0.clone();
t_87 = __nm_seq(&*(t_86), &*(Arc::<str>::from("timestamp")));
if (t_87) != 0 {
{ let __nm_s = v_84.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_94 = v_84;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_88 = __f0.clone();
r_94 = v_84;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_89 = __f0.clone();
r_94 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_89)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_90 = __f0.clone();
r_94 = v_84;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_91 = __f0.clone();
r_94 = v_84;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_92 = __f0.clone();
r_94 = v_84;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_93 = __f0.clone();
r_94 = v_84;
}
_ => {
__nm_trap();
}
}
}
r_95 = r_94;
} else {
r_95 = v_84;
}
x_96 = r_95;
t_97 = a1.f_2.clone();
t_98 = t_97.f_0.clone();
t_99 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_98, x_96.clone());
{ let __nm_s = t_99;
match &*__nm_s.v {
__nm_Tstd_Option_01f6520e::C0 => {
t_100 = Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C1) };
t_101 = Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) };
t_102 = Tstd_Tuple3_a67ea9f3 { f_0: t_100, f_1: t_101, f_2: x_96 };
r_104 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_102)) };
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_103 = __f0.clone();
r_104 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_104;
}
_ => {
__nm_trap();
}
}
}
r_106 = r_105;
}
_ => {
__nm_trap();
}
}
}
r_107 = r_106;
} else {
r_107 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}
r_109 = r_107;
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
v_108 = __f0.clone();
r_109 = x_79;
}
_ => {
__nm_trap();
}
}
}
x_110 = r_109;
{ let __nm_s = x_110;
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
t_111 = Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C0) };
t_112 = Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) };
t_113 = a1.f_3.clone();
r_115 = Tstd_Tuple3_a67ea9f3 { f_0: t_111, f_1: t_112, f_2: t_113 };
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
v_114 = __f0.clone();
r_115 = v_114;
}
_ => {
__nm_trap();
}
}
}
x_116 = r_115;
t_117 = x_116.f_2.clone();
t_118 = x_116.f_0.clone();
t_119 = x_116.f_1.clone();
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstd_Option_796ac884::C0 => {
r_121 = 0u64;
}
__nm_Tstd_Option_796ac884::C1(__f0) => {
v_120 = __f0.clone();
r_121 = v_120.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
t_122 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0, x_0.clone());
return Tstrata_types_SettingResolution { f_0: x_0, f_1: t_117, f_2: t_118, f_3: t_119, f_4: r_121, f_5: t_122 };
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800> { k_strata_kernel_settings_resolve_for_ea5a0c0f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>>) };
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_l_0(mut cp_5: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800> {
return { let __c0 = cp_5; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Tstrata_types_Result_f4719800 { k_strata_kernel_settings_resolve_for_ea5a0c0f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>) };
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_PrincipalId, mut a0: Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800 {
let mut t_4: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_4 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_for_with_10a75151_u(cp_2, cp_3, a0, t_4);
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800 {
let mut t_0: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_0 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_for_with_10a75151_u(a0, a1, a2, t_0);
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>> { k_strata_kernel_settings_resolve_for_with_10a75151_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_0(mut cp_32: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>> {
return { let __c0 = cp_32; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800> { k_strata_kernel_settings_resolve_for_with_10a75151_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_1(mut cp_30: Tstrata_types_TenantState, mut cp_31: Tstrata_types_PrincipalId, mut a0: Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800> {
return { let __c0 = cp_30; let __c1 = cp_31; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Tstrata_types_Result_f4719800 { k_strata_kernel_settings_resolve_for_with_10a75151_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_2(mut cp_4: Tstrata_types_TenantState, mut cp_6: Tstrata_types_PrincipalId, mut cp_18: Tstrata_types_SettingId, mut a0: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
let mut t_3: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_12: Arc<dyn Fn(Tstrata_types_TeamDef) -> u8> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>);
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_29: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
t_3 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_5 = cp_4.f_6.clone();
t_7 = k_std_map_has_364f4ccb_u(t_3, t_5, cp_6.clone());
t_12 = { let __c0 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_types_TeamDef| -> u8 { k_strata_kernel_settings_resolve_for_with_10a75151_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>) };
t_13 = cp_4.f_5.clone();
t_14 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(t_13);
t_15 = k_std_array_any_501939f6_u(t_12, t_14);
t_16 = ((t_7) | (t_15));
if (t_16) != 0 {
t_17 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(cp_6)) };
r_29 = k_strata_kernel_settings_resolve_with_e4981bfc_u(cp_4, t_17, cp_18, a0);
} else {
t_19 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_20 = cp_6.f_0.clone();
t_21 = __nm_cat(&*(Arc::<str>::from("the tenant has no principal ")), &*(t_20));
t_22 = k_strata_kernel_intent_DomainError_new_996df661_u(t_19, t_21);
t_23 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_24 = cp_6.f_0.clone();
t_25 = __nm_cat(&*(Arc::<str>::from("the tenant has no principal ")), &*(t_24));
t_26 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("setting:recipient_is_a_person"), t_25);
t_27 = { let mut __t = t_23; let __v = t_26; __nm_push("strata.kernel.settings.resolve_for_with", &mut __t, __v); __t };
t_28 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_22, t_27);
r_29 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C1(t_28)) };
}
return r_29;
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_8(mut cp_11: Tstrata_types_PrincipalId, mut a0: Tstrata_types_TeamDef) -> u8 {
let mut t_9: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_10: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
t_9 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
return k_std_set_has_f7dc0dff_u(t_9, t_10, cp_11);
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_SettingId, mut a3: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_TeamDef) -> u8> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>);
let mut t_8: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_23: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_1 = a0.f_6.clone();
t_2 = k_std_map_has_364f4ccb_u(t_0, t_1, a1.clone());
t_7 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_TeamDef| -> u8 { k_strata_kernel_settings_resolve_for_with_10a75151_u_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>) };
t_8 = a0.f_5.clone();
t_9 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(t_8);
t_10 = k_std_array_any_501939f6_u(t_7, t_9);
t_11 = ((t_2) | (t_10));
if (t_11) != 0 {
t_12 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1)) };
r_23 = k_strata_kernel_settings_resolve_with_e4981bfc_u(a0, t_12, a2, a3);
} else {
t_13 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_14 = a1.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("the tenant has no principal ")), &*(t_14));
t_16 = k_strata_kernel_intent_DomainError_new_996df661_u(t_13, t_15);
t_17 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_18 = a1.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("the tenant has no principal ")), &*(t_18));
t_20 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("setting:recipient_is_a_person"), t_19);
t_21 = { let mut __t = t_17; let __v = t_20; __nm_push("strata.kernel.settings.resolve_for_with", &mut __t, __v); __t };
t_22 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_16, t_21);
r_23 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C1(t_22)) };
}
return r_23;
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_u_l_3(mut cp_6: Tstrata_types_PrincipalId, mut a0: Tstrata_types_TeamDef) -> u8 {
let mut t_4: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
t_4 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_5 = a0.f_2.clone();
return k_std_set_has_f7dc0dff_u(t_4, t_5, cp_6);
}

pub fn k_strata_kernel_settings_resolve_with_e4981bfc_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_SettingId, mut a3: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_4: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut r_5: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
t_0 = a0.f_5.clone();
t_1 = k_strata_kernel_settings_definition_4873b07d_u(t_0, a2.clone());
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
t_2 = k_strata_kernel_settings_unknown_setting_dde98487(a2);
r_5 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C1(t_2)) };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(a0, v_3, a1, a3);
r_5 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C0(t_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_settings_shareable_88912117(mut a0: Arc<Vec<Tstrata_kernel_settings_CopyDependency>>) -> u8 {
let mut t_5: Arc<dyn Fn(Tstrata_kernel_settings_CopyDependency) -> u8> = (Arc::new(|_p0: Tstrata_kernel_settings_CopyDependency| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_settings_CopyDependency) -> u8>);
t_5 = { (Arc::new(move |_a0: Tstrata_kernel_settings_CopyDependency| -> u8 { k_strata_kernel_settings_shareable_88912117_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_settings_CopyDependency) -> u8>) };
return k_std_array_all_9f9adb6c_u(t_5, a0);
}

pub fn k_strata_kernel_settings_shareable_88912117_l_0(mut a0: Tstrata_kernel_settings_CopyDependency) -> u8 {
let mut t_1: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut v_2: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_4: u8 = 0u8;
t_1 = a0.f_3.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_kernel_settings_Refinement::C0 => {
r_4 = 1u8;
}
__nm_Tstrata_kernel_settings_Refinement::C1(__f0) => {
v_2 = __f0.clone();
r_4 = 1u8;
}
__nm_Tstrata_kernel_settings_Refinement::C2(__f0) => {
v_3 = __f0.clone();
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_settings_tenant_revision_e2978f36_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingId) -> u64 {
let mut t_0: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_1: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_4: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_5: u64 = 0u64;
let mut r_6: u64 = 0u64;
let mut r_7: u64 = 0u64;
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_7 = 0u64;
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_3 = v_1.f_1.clone();
t_4 = k_std_map_get_9c42037d_u(t_2, t_3, a1);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_6 = 0u64;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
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

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u(mut a0: Arc<str>, mut a1: Tstrata_types_Value) -> Tstd_Option_01f6520e {
let mut t_0: u8 = 0u8;
let mut v_1: u8 = 0u8;
let mut v_2: i64 = 0i64;
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut v_4: i64 = 0i64;
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_7: u8 = 0u8;
let mut t_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_12: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_19: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_20: u8 = 0u8;
let mut v_21: u8 = 0u8;
let mut v_22: i64 = 0i64;
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut v_24: i64 = 0i64;
let mut v_25: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_26: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_27: u8 = 0u8;
let mut t_28: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_31: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_32: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_39: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_40: u8 = 0u8;
let mut v_41: u8 = 0u8;
let mut v_42: i64 = 0i64;
let mut v_43: Arc<str> = Arc::<str>::from("");
let mut v_44: i64 = 0i64;
let mut v_45: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_47: u8 = 0u8;
let mut t_48: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_51: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_52: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_53: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_59: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_60: u8 = 0u8;
let mut v_61: u8 = 0u8;
let mut v_62: i64 = 0i64;
let mut v_63: Arc<str> = Arc::<str>::from("");
let mut v_64: i64 = 0i64;
let mut v_65: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_66: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_67: u8 = 0u8;
let mut t_68: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_71: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_72: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_73: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_79: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_80: Tstd_Option_19fb4d02 = Tstd_Option_19fb4d02::__nm_zero();
let mut t_81: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut v_84: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_85: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_86: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_89: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_90: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_93: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_94: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_95: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_96: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_97: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_98: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_99: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
t_0 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("bool")));
if (t_0) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1 = __f0.clone();
r_7 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_2 = __f0.clone();
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_3 = __f0.clone();
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_4 = __f0.clone();
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_5 = __f0.clone();
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_6 = __f0.clone();
r_7 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_7) != 0 {
t_8 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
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
t_13 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_14 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_15 = __nm_cat(&*(Arc::<str>::from(" is not a value of type ")), &*(a0));
t_16 = __nm_cat(&*(t_14), &*(t_15));
t_17 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_16));
t_18 = Tstd_Tuple2_72ac6b2c { f_0: t_13, f_1: t_17 };
r_19 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_18)) };
}
r_99 = r_19;
} else {
t_20 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("i64")));
if (t_20) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_21 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_22 = __f0.clone();
r_27 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_23 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_24 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_25 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_26 = __f0.clone();
r_27 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_27) != 0 {
t_28 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_32 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_29 = __f0.clone();
t_30 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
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
t_33 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_34 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_35 = __nm_cat(&*(Arc::<str>::from(" is not a value of type ")), &*(a0));
t_36 = __nm_cat(&*(t_34), &*(t_35));
t_37 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_36));
t_38 = Tstd_Tuple2_72ac6b2c { f_0: t_33, f_1: t_37 };
r_39 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_38)) };
}
r_98 = r_39;
} else {
t_40 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("string")));
if (t_40) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_41 = __f0.clone();
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_42 = __f0.clone();
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_43 = __f0.clone();
r_47 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_44 = __f0.clone();
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_45 = __f0.clone();
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_46 = __f0.clone();
r_47 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_47) != 0 {
t_48 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_48;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_52 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_49 = __f0.clone();
t_50 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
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
t_53 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_54 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_55 = __nm_cat(&*(Arc::<str>::from(" is not a value of type ")), &*(a0));
t_56 = __nm_cat(&*(t_54), &*(t_55));
t_57 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_56));
t_58 = Tstd_Tuple2_72ac6b2c { f_0: t_53, f_1: t_57 };
r_59 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_58)) };
}
r_97 = r_59;
} else {
t_60 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("timestamp")));
if (t_60) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_67 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_61 = __f0.clone();
r_67 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_62 = __f0.clone();
r_67 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_63 = __f0.clone();
r_67 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_64 = __f0.clone();
r_67 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_65 = __f0.clone();
r_67 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_66 = __f0.clone();
r_67 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_67) != 0 {
t_68 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_72 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_69 = __f0.clone();
t_70 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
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
t_73 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_74 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_75 = __nm_cat(&*(Arc::<str>::from(" is not a value of type ")), &*(a0));
t_76 = __nm_cat(&*(t_74), &*(t_75));
t_77 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_76));
t_78 = Tstd_Tuple2_72ac6b2c { f_0: t_73, f_1: t_77 };
r_79 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_78)) };
}
r_96 = r_79;
} else {
t_80 = k_strata_kernel_declared_types_lookup_5619b262(a0.clone());
{ let __nm_s = t_80;
match &*__nm_s.v {
__nm_Tstd_Option_19fb4d02::C0 => {
t_81 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_82 = k_strata_kernel_settings_unknown_type_34f4eaeb(a0);
t_83 = Tstd_Tuple2_72ac6b2c { f_0: t_81, f_1: t_82 };
r_95 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_83)) };
}
__nm_Tstd_Option_19fb4d02::C1(__f0) => {
v_84 = __f0.clone();
t_85 = k_strata_kernel_declared_types_value_probl_ddbc156d_u(v_84, a1.clone());
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_86 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_86;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_90 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_87 = __f0.clone();
t_88 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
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
v_91 = __f0.clone();
t_92 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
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
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_1 = a0.f_0.clone();
t_2 = __nm_cat(&*(Arc::<str>::from("no setting ")), &*(t_1));
t_3 = k_strata_kernel_intent_DomainError_new_996df661_u(t_0, t_2);
t_4 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_5 = a0.f_0.clone();
t_6 = __nm_cat(&*(Arc::<str>::from("no setting ")), &*(t_5));
t_7 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("setting:is_defined"), t_6);
t_8 = { let mut __t = t_4; let __v = t_7; __nm_push("strata.kernel.settings.unknown_setting", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_3, t_8);
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb(mut a0: Arc<str>) -> Arc<str> {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut r_5: Arc<str> = Arc::<str>::from("");
t_0 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("f64")));
if (t_0) != 0 {
r_5 = Arc::<str>::from("type f64 has no value in the kernel's value algebra, which holds no float");
} else {
t_1 = k_strata_kernel_declared_types_names_c08aecaf(0u8);
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(")")));
t_3 = __nm_cat(&*(Arc::<str>::from(" is not one the kernel holds: bool, i64, string, timestamp, or a declared type (")), &*(t_2));
t_4 = __nm_cat(&*(a0), &*(t_3));
r_5 = __nm_cat(&*(Arc::<str>::from("type ")), &*(t_4));
}
return r_5;
}

pub fn k_strata_kernel_settings_views_for_044f5176(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>> { k_strata_kernel_settings_views_for_044f5176_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>>) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_0(mut cp_77: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>> {
return { let __c0 = cp_77; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Arc<Vec<Tstrata_kernel_settings_SettingView>> { k_strata_kernel_settings_views_for_044f5176_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_71: Tstrata_types_Principal, mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>> {
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_72: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>);
let mut t_73: Arc<Vec<Tstrata_kernel_settings_SettingView>> = Arc::new(Vec::new());
let mut t_74: u64 = 0u64;
let mut t_75: u64 = 0u64;
t_3 = cp_2.f_5.clone();
t_4 = k_strata_kernel_settings_all_definitions_5b01acd2(t_3);
t_72 = { let __c0 = cp_2; let __c1 = cp_71; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { k_strata_kernel_settings_views_for_044f5176_l_5(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>) };
t_73 = Arc::new(Vec::<Tstrata_kernel_settings_SettingView>::new());
t_74 = 0u64;
t_75 = (t_4.len() as u64);
'l_L_76: loop {
__nm_tick("strata.kernel.settings.views_for");
if ((((t_74) >= (t_75)) as u8)) != 0 {
break 'l_L_76;
} else {
}
{ let __v = (&*(t_72.clone()))(t_4[__nm_ix(t_74)].clone()); __nm_push("strata.kernel.settings.views_for", &mut t_73, __v); }
t_74 = (t_74).wrapping_add(1u64);
}
return t_73;
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_11(mut cp_12: Tstrata_types_Principal, mut cp_17: Tstrata_types_TenantState, mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_14: u8 = 0u8;
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_19: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_23: u8 = 0u8;
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_27: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_28: u8 = 0u8;
let mut r_29: u8 = 0u8;
let mut v_30: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_31: u8 = 0u8;
let mut t_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_35: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
let mut v_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_39: u8 = 0u8;
let mut r_40: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
{ let __nm_s = cp_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_14 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_14 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_13 = __f0.clone();
r_14 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_14) != 0 {
t_15 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_20 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_16 = __f0.clone();
t_18 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_16)) };
t_19 = k_std_set_singleton_448112f6(t_18);
r_20 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_17, cp_12, t_19);
}
_ => {
__nm_trap();
}
}
}
r_21 = r_20;
} else {
r_21 = 0u8;
}
r_40 = r_21;
}
__nm_Tstrata_types_SettingLevel::C1 => {
{ let __nm_s = cp_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_23 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_23 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_22 = __f0.clone();
r_23 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_23) != 0 {
t_24 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_28 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_25 = __f0.clone();
t_26 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_25)) };
t_27 = k_std_set_singleton_448112f6(t_26);
r_28 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_17, cp_12, t_27);
}
_ => {
__nm_trap();
}
}
}
r_29 = r_28;
} else {
r_29 = 0u8;
}
r_40 = r_29;
}
__nm_Tstrata_types_SettingLevel::C2 => {
{ let __nm_s = cp_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_30 = __f0.clone();
r_31 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_31) != 0 {
t_32 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_36 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_33 = __f0.clone();
t_34 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_33)) };
t_35 = k_std_set_singleton_448112f6(t_34);
r_36 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_17, cp_12, t_35);
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
} else {
r_37 = 0u8;
}
r_40 = r_37;
}
__nm_Tstrata_types_SettingLevel::C3 => {
{ let __nm_s = cp_12;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_39 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_39 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_38 = __f0.clone();
r_39 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
return r_40;
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_5(mut cp_6: Tstrata_types_TenantState, mut cp_7: Tstrata_types_Principal, mut cp_8: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView {
let mut t_9: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_41: Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>);
let mut t_42: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_45: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_46: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_47: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_48: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_49: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_50: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_51: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_52: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut r_55: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_56: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_57: u64 = 0u64;
let mut v_58: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_59: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_60: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_61: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_62: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_64: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut r_67: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_68: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_69: u64 = 0u64;
let mut r_70: u64 = 0u64;
t_9 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_6.clone(), a0.clone(), cp_7.clone(), cp_8);
t_10 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_41 = { let __c0 = cp_7.clone(); let __c1 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> u8 { k_strata_kernel_settings_views_for_044f5176_l_11(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>) };
t_42 = k_strata_kernel_settings_open_levels_af3d69f1(a0.clone());
t_43 = k_std_set_elements_f70c683a(t_42);
t_44 = k_std_array_filter_6476f870_u(t_41, t_43);
t_45 = k_std_set_of_array_98c26e36_u(t_10, t_44);
t_46 = cp_6.f_8.clone();
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_55 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_47 = __f0.clone();
t_48 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_49 = v_47.f_0.clone();
t_50 = a0.f_0.clone();
t_51 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_52 = cp_6.f_0.clone();
t_53 = t_52.f_0.clone();
t_54 = k_strata_kernel_settings_override_key_33b5d0f9_u(t_50, t_51, t_53);
r_55 = k_std_map_get_13336c4e_u(t_48, t_49, t_54);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_55;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_57 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_56 = __f0.clone();
r_57 = v_56.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = cp_7;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_70 = 0u64;
}
__nm_Tstrata_types_Principal::C1 => {
r_70 = 0u64;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_58 = __f0.clone();
t_59 = cp_6.f_8.clone();
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_67 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_60 = __f0.clone();
t_61 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_62 = v_60.f_0.clone();
t_63 = a0.f_0.clone();
t_64 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
t_65 = v_58.f_0.clone();
t_66 = k_strata_kernel_settings_override_key_33b5d0f9_u(t_63, t_64, t_65);
r_67 = k_std_map_get_13336c4e_u(t_61, t_62, t_66);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_67;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_69 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_68 = __f0.clone();
r_69 = v_68.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
r_70 = r_69;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_settings_SettingView { f_0: a0, f_1: t_9, f_2: t_45, f_3: r_57, f_4: r_70 };
}

pub fn k_strata_kernel_settings_views_for_044f5176_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>> {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_68: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>);
let mut t_69: Arc<Vec<Tstrata_kernel_settings_SettingView>> = Arc::new(Vec::new());
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
t_0 = a0.f_5.clone();
t_1 = k_strata_kernel_settings_all_definitions_5b01acd2(t_0);
t_68 = { let __c0 = a0; let __c1 = a1; let __c2 = a2; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { k_strata_kernel_settings_views_for_044f5176_u_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>) };
t_69 = Arc::new(Vec::<Tstrata_kernel_settings_SettingView>::new());
t_70 = 0u64;
t_71 = (t_1.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.settings.views_for");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
{ let __v = (&*(t_68.clone()))(t_1[__nm_ix(t_70)].clone()); __nm_push("strata.kernel.settings.views_for", &mut t_69, __v); }
t_70 = (t_70).wrapping_add(1u64);
}
return t_69;
}

pub fn k_strata_kernel_settings_views_for_044f5176_u_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Tstrata_types_Principal, mut cp_5: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView {
let mut t_6: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_38: Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>);
let mut t_39: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_42: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_43: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_44: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_46: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_48: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_49: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_53: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_54: u64 = 0u64;
let mut v_55: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_56: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_57: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_58: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_59: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_60: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_61: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut r_64: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_65: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_66: u64 = 0u64;
let mut r_67: u64 = 0u64;
t_6 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_3.clone(), a0.clone(), cp_4.clone(), cp_5);
t_7 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_38 = { let __c0 = cp_4.clone(); let __c1 = cp_3.clone(); (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> u8 { k_strata_kernel_settings_views_for_044f5176_u_l_8(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>) };
t_39 = k_strata_kernel_settings_open_levels_af3d69f1(a0.clone());
t_40 = k_std_set_elements_f70c683a(t_39);
t_41 = k_std_array_filter_6476f870_u(t_38, t_40);
t_42 = k_std_set_of_array_98c26e36_u(t_7, t_41);
t_43 = cp_3.f_8.clone();
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_52 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_46 = v_44.f_0.clone();
t_47 = a0.f_0.clone();
t_48 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_49 = cp_3.f_0.clone();
t_50 = t_49.f_0.clone();
t_51 = k_strata_kernel_settings_override_key_33b5d0f9_u(t_47, t_48, t_50);
r_52 = k_std_map_get_13336c4e_u(t_45, t_46, t_51);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_52;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_54 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_53 = __f0.clone();
r_54 = v_53.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = cp_4;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_67 = 0u64;
}
__nm_Tstrata_types_Principal::C1 => {
r_67 = 0u64;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_55 = __f0.clone();
t_56 = cp_3.f_8.clone();
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_64 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_57 = __f0.clone();
t_58 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_59 = v_57.f_0.clone();
t_60 = a0.f_0.clone();
t_61 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
t_62 = v_55.f_0.clone();
t_63 = k_strata_kernel_settings_override_key_33b5d0f9_u(t_60, t_61, t_62);
r_64 = k_std_map_get_13336c4e_u(t_58, t_59, t_63);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_64;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_66 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_65 = __f0.clone();
r_66 = v_65.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
r_67 = r_66;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_settings_SettingView { f_0: a0, f_1: t_6, f_2: t_42, f_3: r_54, f_4: r_67 };
}

pub fn k_strata_kernel_settings_views_for_044f5176_u_l_8(mut cp_9: Tstrata_types_Principal, mut cp_14: Tstrata_types_TenantState, mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_11: u8 = 0u8;
let mut t_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_16: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut v_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_20: u8 = 0u8;
let mut t_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_24: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
let mut v_27: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_28: u8 = 0u8;
let mut t_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_32: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_33: u8 = 0u8;
let mut r_34: u8 = 0u8;
let mut v_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
{ let __nm_s = cp_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_11 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_11 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_10 = __f0.clone();
r_11 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_11) != 0 {
t_12 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
t_15 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_13)) };
t_16 = k_std_set_singleton_448112f6(t_15);
r_17 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_14, cp_9, t_16);
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
} else {
r_18 = 0u8;
}
r_37 = r_18;
}
__nm_Tstrata_types_SettingLevel::C1 => {
{ let __nm_s = cp_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_20 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_20 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_19 = __f0.clone();
r_20 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_20) != 0 {
t_21 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_22 = __f0.clone();
t_23 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_22)) };
t_24 = k_std_set_singleton_448112f6(t_23);
r_25 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_14, cp_9, t_24);
}
_ => {
__nm_trap();
}
}
}
r_26 = r_25;
} else {
r_26 = 0u8;
}
r_37 = r_26;
}
__nm_Tstrata_types_SettingLevel::C2 => {
{ let __nm_s = cp_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_28 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_28 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_27 = __f0.clone();
r_28 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_28) != 0 {
t_29 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_33 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_30 = __f0.clone();
t_31 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_30)) };
t_32 = k_std_set_singleton_448112f6(t_31);
r_33 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_14, cp_9, t_32);
}
_ => {
__nm_trap();
}
}
}
r_34 = r_33;
} else {
r_34 = 0u8;
}
r_37 = r_34;
}
__nm_Tstrata_types_SettingLevel::C3 => {
{ let __nm_s = cp_9;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_36 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_36 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_35 = __f0.clone();
r_36 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

pub fn k_strata_kernel_settings_write_capability_0a43624e(mut a0: Tstrata_types_SettingLevel) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
t_0 = k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c(0u8);
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_0)) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
t_1 = k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa(0u8);
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1)) };
}
__nm_Tstrata_types_SettingLevel::C3 => {
t_2 = k_strata_kernel_settings_SETTING_WRITE_PER_c405d8e6(0u8);
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

