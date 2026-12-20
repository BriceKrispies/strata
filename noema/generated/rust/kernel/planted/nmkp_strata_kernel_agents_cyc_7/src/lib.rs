#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_2::*;
use nmkp_std_char_cyc_3::*;
use nmkp_std_char_cyc_4::*;
use nmkp_std_char_cyc_5::*;
use nmkp_std_char_cyc_6::*;
use nmkp_std_char_cyc_7::*;
use nmkp_std_char_cyc_8::*;
use nmkp_std_cmp::*;
use nmkp_std_crypto::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_fn::*;
use nmkp_strata_kernel_activation::*;
use nmkp_strata_kernel_agents_cyc_1::*;
use nmkp_strata_kernel_agents_cyc_2::*;
use nmkp_strata_kernel_agents_cyc_3::*;
use nmkp_strata_kernel_agents_cyc_4::*;
use nmkp_strata_kernel_agents_cyc_5::*;
use nmkp_strata_kernel_agents_cyc_6::*;
use nmkp_strata_kernel_append_only::*;
use nmkp_strata_kernel_approvals::*;
use nmkp_strata_kernel_automation::*;
use nmkp_strata_kernel_blocks::*;
use nmkp_strata_kernel_canon::*;
use nmkp_strata_kernel_capabilities::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_kernel_debug_cyc_2::*;
use nmkp_strata_kernel_declared_types::*;
use nmkp_strata_kernel_intent::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_ledger_chain::*;
use nmkp_strata_kernel_ledger_policy::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_kernel_normalise::*;
use nmkp_strata_kernel_products::*;
use nmkp_strata_kernel_query_plan::*;
use nmkp_strata_kernel_search::*;
use nmkp_strata_kernel_segments::*;
use nmkp_strata_kernel_state::*;
use nmkp_strata_kernel_templates::*;
use nmkp_strata_kernel_types::*;
use nmkp_strata_kernel_ui::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

#[derive(Clone)]
pub struct Tstd_Map_70813393 {
pub f_0: Arc<Vec<Tstd_Tuple2_5136176b>>,
}

impl Tstd_Map_70813393 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_70813393 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_86853304 {
pub f_0: Arc<Vec<Tstd_Tuple2_8bd67f02>>,
}

impl Tstd_Map_86853304 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_86853304 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_35bbee93 {
C0,
C1(Tstrata_kernel_summary_Recount),
}
#[derive(Clone)]
pub struct Tstd_Option_35bbee93 { pub v: Arc<__nm_Tstd_Option_35bbee93> }

impl Tstd_Option_35bbee93 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_35bbee93 { v: Arc::new(__nm_Tstd_Option_35bbee93::C0) } }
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
pub enum __nm_Tstd_Option_f4e30456 {
C0,
C1(Tstrata_kernel_summary_Acc),
}
#[derive(Clone)]
pub struct Tstd_Option_f4e30456 { pub v: Arc<__nm_Tstd_Option_f4e30456> }

impl Tstd_Option_f4e30456 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_f4e30456 { v: Arc::new(__nm_Tstd_Option_f4e30456::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_5136176b {
pub f_0: Arc<Vec<Tstrata_types_Value>>,
pub f_1: Tstrata_kernel_summary_Acc,
}

impl Tstd_Tuple2_5136176b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_5136176b { f_0: Arc::new(Vec::new()), f_1: Tstrata_kernel_summary_Acc { f_0: 0i128, f_1: 0i128, f_2: 0i128, f_3: Tstd_Map_787012b6 { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_5c771781 {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstd_Map_70813393,
}

impl Tstd_Tuple2_5c771781 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_5c771781 { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstd_Map_70813393 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_800c42c3 {
pub f_0: Tstrata_kernel_computed_Recomputed,
pub f_1: u64,
}

impl Tstd_Tuple2_800c42c3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_800c42c3 { f_0: Tstrata_kernel_computed_Recomputed { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) }, f_1: 0u64 } }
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
pub struct Tstrata_kernel_settings_PlatformLevel {
pub f_0: Tstd_Option_c822ccc5,
pub f_1: u64,
}

impl Tstrata_kernel_settings_PlatformLevel {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_settings_PlatformLevel { f_0: Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) }, f_1: 0u64 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_summary_Recount {
pub f_0: Tstrata_kernel_summary_Declared,
pub f_1: Tstd_Map_a09e0c29,
pub f_2: Tstd_Map_70813393,
pub f_3: u64,
pub f_4: Big,
}

impl Tstrata_kernel_summary_Recount {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_summary_Recount { f_0: Tstrata_kernel_summary_Declared { f_0: Tstrata_types_QueryDef { f_0: Tstrata_types_QueryId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_3: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_4: Arc::new(Vec::new()), f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) }, f_7: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_8: Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) } }, f_1: Tstrata_types_AggregateDef { f_0: Tstrata_types_AggregateId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) }, f_2: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_3: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_4: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: 0u8, f_7: 0u32, f_8: Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) }, f_9: Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) } }, f_2: Tstrata_types_SummaryDecl { f_0: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) } } }, f_1: Tstd_Map_a09e0c29 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_70813393 { f_0: Arc::new(Vec::new()) }, f_3: 0u64, f_4: Big::default() } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_1a555407 {
C0(Tstd_Tuple2_800c42c3),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_1a555407 { pub v: Arc<__nm_Tstrata_types_Result_1a555407> }

impl Tstrata_types_Result_1a555407 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C0(Tstd_Tuple2_800c42c3 { f_0: Tstrata_kernel_computed_Recomputed { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) }, f_1: 0u64 })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_b549d27f {
C0(Tstd_Map_70813393),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_b549d27f { pub v: Arc<__nm_Tstrata_types_Result_b549d27f> }

impl Tstrata_types_Result_b549d27f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(Tstd_Map_70813393 { f_0: Arc::new(Vec::new()) })) } }
}

pub fn k_std_array_bsearch_5987092e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>, mut a2: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a3: Arc<Vec<Tstrata_types_Value>>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_ec0dc7fe_u(a0, a1, a2, a3, t_0, t_1);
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

pub fn k_std_array_bsearch_go_ec0dc7fe_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>, mut a2: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a3: Arc<Vec<Tstrata_types_Value>>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>> = (Arc::new(|_p0: Tstd_Tuple2_5136176b| -> Arc<Vec<Tstrata_types_Value>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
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

pub fn k_std_array_concat_f118d8b3_u(mut a0: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a1: Arc<Vec<Tstd_Tuple2_5136176b>>) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_filter_778c3f36_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_5136176b>>) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_5136176b>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = (&*(a0.clone()))(t_2.clone());
if (t_6) != 0 {
r_7 = { let mut __t = t_1; let __v = t_2; __nm_push("std.array.filter", &mut __t, __v); __t };
} else {
r_7 = t_1;
}
t_1 = r_7;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_array_insert_at_3af9d128_u(mut a0: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a1: Big, mut a2: Tstd_Tuple2_5136176b) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_f118d8b3_u(t_3, t_7);
}

pub fn k_std_fst_330401c4(mut a0: Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId {
return a0.f_0.clone();
}

pub fn k_std_fst_bbfb9977(mut a0: Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>> {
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

fn k_std_map_empty_dce0a4cc__nm_init() -> Tstd_Map_70813393 {
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_5136176b>::new());
return Tstd_Map_70813393 { f_0: t_0 };
}

pub fn k_std_map_empty_dce0a4cc() -> Tstd_Map_70813393 {
thread_local! { static __NM_C: Tstd_Map_70813393 = k_std_map_empty_dce0a4cc__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_map_entries_3d74ce94(mut a0: Tstd_Map_70813393) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_6b513e65(mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstd_Tuple2_8bd67f02>> {
return a0.f_0.clone();
}

pub fn k_std_map_get_22c543c1_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>) -> Tstd_Option_f4e30456 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut t_6: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut r_7: Tstd_Option_f4e30456 = Tstd_Option_f4e30456::__nm_zero();
x_0 = k_std_map_search_1e9c4c68_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_3d74ce94(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_f4e30456 { v: Arc::new(__nm_Tstd_Option_f4e30456::C1(t_6)) };
} else {
r_7 = Tstd_Option_f4e30456 { v: Arc::new(__nm_Tstd_Option_f4e30456::C0) };
}
return r_7;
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

pub fn k_std_map_has_0cafb61a_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<str>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_a86fbae0_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_0cc4fda7_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>, mut a3: Tstrata_kernel_summary_Acc) -> Tstd_Map_70813393 {
let mut x_0: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_3d74ce94(a1.clone());
x_1 = k_std_map_search_1e9c4c68_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_5136176b { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_5136176b { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_3af9d128_u(x_0, t_8, t_9);
}
return Tstd_Map_70813393 { f_0: r_10 };
}

pub fn k_std_map_keys_de534487(mut a0: Tstd_Map_e838bb02) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_adeac801| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>>);
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_0733fae9(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_adeac801| -> Arc<str> { k_std_fst_0cc6cba2(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>>) };
t_2 = Arc::new(Vec::<Arc<str>>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.keys");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.keys", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_search_1e9c4c68_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>> = (Arc::new(|_p0: Tstd_Tuple2_5136176b| -> Arc<Vec<Tstrata_types_Value>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_5136176b| -> Arc<Vec<Tstrata_types_Value>> { k_std_fst_bbfb9977(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>) };
t_1 = k_std_map_entries_3d74ce94(a1);
return k_std_array_bsearch_5987092e_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_7c291d80_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_86853304, mut a2: Tstrata_types_SettingId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId> = (Arc::new(|_p0: Tstd_Tuple2_8bd67f02| -> Tstrata_types_SettingId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_8bd67f02>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_8bd67f02| -> Tstrata_types_SettingId { k_std_fst_330401c4(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>) };
t_1 = k_std_map_entries_6b513e65(a1);
return k_std_array_bsearch_be78482c_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_size_69493af4(mut a0: Tstd_Map_e838bb02) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_0733fae9(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_strata_kernel_agents_recheck_7d5b1f0e_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Intent) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut r_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a0.f_6.clone();
t_1 = a0.f_5.clone();
t_2 = k_strata_kernel_agents_admin_powers_9aa32daf_u(t_0, t_1, a1.clone());
t_3 = k_std_set_elements_d9bfcab4(t_2);
t_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.agents.recheck");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_6)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_10 = __f0.clone();
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_10)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_11;
t_7 = (t_7).wrapping_add(1u64);
}
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u(a0, a1, a2);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_12 = __f0.clone();
t_13 = a1.f_0.clone();
t_14 = __nm_cat(&*(Arc::<str>::from(" holds an administration power: ")), &*(v_12));
t_15 = __nm_cat(&*(t_13), &*(t_14));
t_16 = __nm_cat(&*(Arc::<str>::from("the agent ")), &*(t_15));
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_16)) };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

pub fn k_strata_kernel_aggregates_run_aae142fb(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> { k_strata_kernel_aggregates_run_aae142fb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_0(mut cp_322: Tstrata_types_State, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> {
return { let __c0 = cp_322; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3a3c1d24 { k_strata_kernel_aggregates_run_aae142fb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1(mut cp_2: Tstrata_types_State, mut cp_19: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut t_3: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_4: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_9: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_12: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_13: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_14: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_17: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_18: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_20: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_21: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_22: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_23: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_24: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_28: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_29: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_33: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_35: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_36: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_37: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_41: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_42: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_43: u8 = 0u8;
let mut r_44: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_45: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_46: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_47: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_55: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_56: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_58: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_59: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_64: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_65: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut r_68: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_69: Arc<str> = Arc::<str>::from("");
let mut r_70: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_71: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_72: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_74: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_75: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_81: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_82: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_83: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_84: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_86: u64 = 0u64;
let mut t_87: u64 = 0u64;
let mut t_89: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_90: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_91: u8 = 0u8;
let mut t_92: u8 = 0u8;
let mut t_93: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_106: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_107: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_108: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_109: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut t_110: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_111: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_112: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_113: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_114: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_115: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_116: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_117: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_118: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_119: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_120: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_121: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_122: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_123: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_124: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_125: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_126: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_127: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_128: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_129: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_130: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_131: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_132: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_133: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut t_134: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut t_135: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_136: u64 = 0u64;
let mut t_137: u64 = 0u64;
let mut v_139: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_140: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_141: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_142: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_143: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_144: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_150: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_151: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_152: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_153: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_154: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_155: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut v_156: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_157: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_158: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut r_159: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_160: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut r_161: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut v_162: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_163: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut v_164: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_165: u32 = 0u32;
let mut t_166: Big = Big::default();
let mut t_167: u32 = 0u32;
let mut t_168: Big = Big::default();
let mut t_169: u8 = 0u8;
let mut t_170: u32 = 0u32;
let mut t_171: u32 = 0u32;
let mut r_172: Big = Big::default();
let mut x_173: Big = Big::default();
let mut t_174: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_175: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_176: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_177: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_178: u32 = 0u32;
let mut t_179: u32 = 0u32;
let mut t_180: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_181: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_182: u32 = 0u32;
let mut t_183: Big = Big::default();
let mut t_184: Big = Big::default();
let mut t_185: u8 = 0u8;
let mut t_186: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: u32 = 0u32;
let mut t_200: Big = Big::default();
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut t_203: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_204: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_205: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_206: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_207: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_208: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_209: u32 = 0u32;
let mut t_210: u32 = 0u32;
let mut t_211: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_212: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_213: u32 = 0u32;
let mut t_214: Big = Big::default();
let mut t_215: Big = Big::default();
let mut t_216: u8 = 0u8;
let mut t_217: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: u32 = 0u32;
let mut t_231: Big = Big::default();
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_235: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_236: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_237: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_238: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_239: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_240: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_241: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_242: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_243: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_244: u64 = 0u64;
let mut t_245: u64 = 0u64;
let mut v_247: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_248: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_249: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_250: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_251: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_252: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_253: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_254: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_255: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_256: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_257: u32 = 0u32;
let mut t_258: Big = Big::default();
let mut t_259: Big = Big::default();
let mut t_260: u8 = 0u8;
let mut t_261: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Big = Big::default();
let mut t_271: Arc<str> = Arc::<str>::from("");
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: u32 = 0u32;
let mut t_278: Big = Big::default();
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_287: Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>);
let mut t_288: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut r_289: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_290: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_291: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut r_292: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_293: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_294: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_295: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_296: Big = Big::default();
let mut t_297: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_298: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_299: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_300: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_301: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_302: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_303: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_304: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_305: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_306: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_307: Arc<str> = Arc::<str>::from("");
let mut t_308: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_314: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_315: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_316: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_317: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_318: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_319: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_320: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_321: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
t_3 = cp_2.f_0.clone();
t_4 = a0.f_0.clone();
t_5 = k_strata_types_TenantId_eq_dc38ce95_u(t_3, t_4);
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, Arc::<str>::from("snapshot is of another tenant"));
r_321 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_8)) };
} else {
t_9 = cp_2.f_1.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_10 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_11 = k_strata_kernel_intent_DomainError_new_996df661_u(t_10, Arc::<str>::from("no such tenant"));
r_320 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_11)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_12 = __f0.clone();
t_13 = v_12.f_0.clone();
t_14 = a0.f_0.clone();
t_15 = k_strata_types_TenantId_eq_dc38ce95_u(t_13, t_14);
if (t_15) != 0 {
t_16 = cp_2.f_2.clone();
x_17 = Tstrata_kernel_rules_Lookup { f_0: v_12.clone(), f_1: t_16 };
x_18 = v_12.f_5.clone();
x_20 = cp_19.f_0.clone();
x_21 = a0.f_1.clone();
x_22 = a0.f_3.clone();
x_23 = cp_19.f_2.clone();
t_24 = a0.f_1.clone();
x_25 = k_strata_kernel_rules_roles_of_b70b3808_u(v_12.clone(), t_24);
t_26 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_27 = x_18.f_8.clone();
t_28 = k_std_map_get_44a7418e_u(t_26, t_27, x_20.clone());
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
t_29 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
t_30 = x_20.f_0.clone();
t_31 = __nm_cat(&*(Arc::<str>::from("no query ")), &*(t_30));
t_32 = k_strata_kernel_intent_DomainError_new_996df661_u(t_29, t_31);
r_316 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_32)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_33 = __f0.clone();
t_34 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_33.clone());
t_35 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
t_36 = t_35;
t_38 = 0u64;
t_39 = (t_34.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_34[__nm_ix(t_38)].clone();
{ let __nm_s = t_36.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_41 = t_37.f_0.clone();
t_42 = cp_19.f_1.clone();
t_43 = k_strata_types_AggregateId_eq_ff20ac64_u(t_41, t_42);
if (t_43) != 0 {
r_44 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_37)) };
} else {
r_44 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}
r_46 = r_44;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_45 = __f0.clone();
r_46 = t_36;
}
_ => {
__nm_trap();
}
}
}
t_36 = r_46;
t_38 = (t_38).wrapping_add(1u64);
}
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_47 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
t_48 = x_20.f_0.clone();
t_49 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_48));
t_50 = __nm_cat(&*(t_49), &*(Arc::<str>::from(" declares no aggregate ")));
t_51 = cp_19.f_1.clone();
t_52 = t_51.f_0.clone();
t_53 = __nm_cat(&*(t_50), &*(t_52));
t_54 = k_strata_kernel_intent_DomainError_new_996df661_u(t_47, t_53);
r_315 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_54)) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_55 = __f0.clone();
t_56 = cp_19.f_2.clone();
t_57 = k_std_map_keys_28cb092c(t_56);
t_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_59 = t_58;
t_61 = 0u64;
t_62 = (t_57.len() as u64);
'l_L_63: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_61) >= (t_62)) as u8)) != 0 {
break 'l_L_63;
} else {
}
t_60 = t_57[__nm_ix(t_61)].clone();
{ let __nm_s = t_59.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_64 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_65 = v_33.f_3.clone();
t_66 = k_std_set_has_d3ea80de_u(t_64, t_65, t_60.clone());
t_67 = ((t_66) ^ (1u8));
if (t_67) != 0 {
r_68 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_60)) };
} else {
r_68 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_70 = r_68;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_69 = __f0.clone();
r_70 = t_59;
}
_ => {
__nm_trap();
}
}
}
t_59 = r_70;
t_61 = (t_61).wrapping_add(1u64);
}
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_71 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_72 = x_18.f_1.clone();
t_73 = v_33.f_1.clone();
t_74 = k_std_map_get_72d7be2b_u(t_71, t_72, t_73);
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_75 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_76 = v_33.f_1.clone();
t_77 = t_76.f_0.clone();
t_78 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_77));
t_79 = k_strata_kernel_intent_DomainError_new_996df661_u(t_75, t_78);
r_306 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_79)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_80 = __f0.clone();
t_81 = cp_19.f_3.clone();
t_82 = k_std_map_keys_4df52101(t_81);
t_83 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_84 = t_83;
t_86 = 0u64;
t_87 = (t_82.len() as u64);
'l_L_88: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = t_82[__nm_ix(t_86)].clone();
{ let __nm_s = t_84.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_89 = k_strata_types_FieldId_eq_929a38f5(t_85.clone());
t_90 = k_strata_kernel_aggregates_declared_of_bb9a615b(v_33.clone());
t_91 = k_std_array_any_5fb98682_u(t_89, t_90);
t_92 = ((t_91) ^ (1u8));
if (t_92) != 0 {
t_93 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_94 = x_20.f_0.clone();
t_95 = __nm_cat(&*(Arc::<str>::from("aggregate-filter:")), &*(t_94));
t_96 = __nm_cat(&*(t_95), &*(Arc::<str>::from(".")));
t_97 = t_85.f_0.clone();
t_98 = __nm_cat(&*(t_96), &*(t_97));
t_99 = x_20.f_0.clone();
t_100 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_99));
t_101 = __nm_cat(&*(t_100), &*(Arc::<str>::from(" does not declare ")));
t_102 = t_85.f_0.clone();
t_103 = __nm_cat(&*(t_101), &*(t_102));
t_104 = __nm_cat(&*(t_103), &*(Arc::<str>::from(" as a field to filter on")));
t_105 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_93, t_98, t_104);
r_106 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_105)) };
} else {
r_106 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_108 = r_106;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_107 = __f0.clone();
r_108 = t_84;
}
_ => {
__nm_trap();
}
}
}
t_84 = r_108;
t_86 = (t_86).wrapping_add(1u64);
}
{ let __nm_s = t_84;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_109 = k_strata_kernel_summary_answer_94a35133_u(cp_2, cp_19.clone(), a0);
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstd_Option_a43afa2c::C0 => {
t_110 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_111 = cp_19.f_3.clone();
t_112 = k_std_map_keys_4df52101(t_111);
t_113 = v_55.f_2.clone();
{ let __nm_s = t_113;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_116 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_114 = __f0.clone();
t_115 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_116 = { let mut __t = t_115; let __v = v_114; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_117 = k_std_array_concat_02eb6597_u(t_112, r_116);
t_118 = v_55.f_3.clone();
{ let __nm_s = t_118;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_121 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_119 = __f0.clone();
t_120 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_121 = { let mut __t = t_120; let __v = v_119; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_122 = k_std_array_concat_02eb6597_u(t_117, r_121);
t_123 = v_55.f_4.clone();
{ let __nm_s = t_123;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_126 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_124 = __f0.clone();
t_125 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_126 = { let mut __t = t_125; let __v = v_124; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_127 = k_std_array_concat_02eb6597_u(t_122, r_126);
t_128 = k_std_set_of_array_9490bc44_u(t_110, t_127);
t_129 = k_std_set_elements_78e553b6(t_128);
t_130 = k_std_map_empty_7d07b3a5();
t_131 = Arc::new(Vec::<Tstd_Tuple2_a2ca5eaf>::new());
t_132 = Tstd_Tuple2_a62a8eea { f_0: t_130, f_1: t_131 };
t_133 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_132)) };
t_134 = t_133;
t_136 = 0u64;
t_137 = (t_129.len() as u64);
'l_L_138: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_136) >= (t_137)) as u8)) != 0 {
break 'l_L_138;
} else {
}
t_135 = t_129[__nm_ix(t_136)].clone();
{ let __nm_s = t_134.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
v_139 = __f0.clone();
t_140 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_141 = v_80.f_2.clone();
t_142 = k_std_map_get_57f6cd71_u(t_140, t_141, t_135.clone());
{ let __nm_s = t_142;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_143 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C5) };
t_144 = v_80.f_0.clone();
t_145 = t_144.f_0.clone();
t_146 = __nm_cat(&*(t_145), &*(Arc::<str>::from(" has no field ")));
t_147 = t_135.f_0.clone();
t_148 = __nm_cat(&*(t_146), &*(t_147));
t_149 = k_strata_kernel_intent_DomainError_new_996df661_u(t_143, t_148);
r_161 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C1(t_149)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_150 = __f0.clone();
x_151 = v_150.f_2.clone();
x_152 = v_150.f_6.clone();
t_153 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_154 = v_139.f_0.clone();
t_155 = k_std_map_insert_2ccd6ed1_u(t_153, t_154, t_135.clone(), x_151);
{ let __nm_s = x_152;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_159 = v_139.f_1.clone();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_156 = __f0.clone();
t_157 = v_139.f_1.clone();
t_158 = Tstd_Tuple2_a2ca5eaf { f_0: t_135, f_1: v_156 };
r_159 = { let mut __t = t_157; let __v = t_158; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_160 = Tstd_Tuple2_a62a8eea { f_0: t_155, f_1: r_159 };
r_161 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_160)) };
}
_ => {
__nm_trap();
}
}
}
r_163 = r_161;
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
v_162 = __f0.clone();
r_163 = t_134;
}
_ => {
__nm_trap();
}
}
}
t_134 = r_163;
t_136 = (t_136).wrapping_add(1u64);
}
{ let __nm_s = t_134;
match &*__nm_s.v {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
v_164 = __f0.clone();
t_165 = v_55.f_7.clone();
t_166 = __nm_bofu(((t_165) as u128));
t_167 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_168 = __nm_bofu(((t_167) as u128));
t_169 = __nm_blt(t_166, t_168);
if (t_169) != 0 {
t_170 = v_55.f_7.clone();
r_172 = __nm_bofu(((t_170) as u128));
} else {
t_171 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
r_172 = __nm_bofu(((t_171) as u128));
}
x_173 = r_172;
t_174 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_21.clone())) };
t_175 = k_strata_kernel_query_plan_filter_access_441a7a56_u(x_18.clone(), v_33.clone(), x_23.clone(), t_174);
{ let __nm_s = t_175;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_FilterAccess::C0 => {
t_176 = v_33.f_1.clone();
t_177 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_178 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_179 = (t_178).wrapping_add(1u32);
t_180 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_17.clone(), t_176, t_177, t_179);
{ let __nm_s = t_180;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_181 = __f0.clone();
t_182 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_183 = __nm_bofu(((t_182) as u128));
t_184 = __nm_bofu((((v_181.len() as u64)) as u128));
t_185 = __nm_blt(t_183, t_184);
if (t_185) != 0 {
t_186 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_187 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_188 = v_55.f_0.clone();
t_189 = t_188.f_0.clone();
t_190 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_189));
t_191 = __nm_cat(&*(t_190), &*(Arc::<str>::from(" of query ")));
t_192 = x_20.f_0.clone();
t_193 = __nm_cat(&*(t_191), &*(t_192));
t_194 = __nm_cat(&*(t_193), &*(Arc::<str>::from(" reads ")));
t_195 = v_33.f_1.clone();
t_196 = t_195.f_0.clone();
t_197 = __nm_cat(&*(t_194), &*(t_196));
t_198 = __nm_cat(&*(t_197), &*(Arc::<str>::from(", which holds more records than the scan window of ")));
t_199 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_200 = __nm_bofu(((t_199) as u128));
t_201 = __nm_bdec(t_200);
t_202 = __nm_cat(&*(t_198), &*(t_201));
t_203 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_186, t_187, t_202);
r_204 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_203)) };
} else {
r_204 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_181)) };
}
r_206 = r_204;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_205 = __f0.clone();
r_206 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_205)) };
}
_ => {
__nm_trap();
}
}
}
r_292 = r_206;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C1 => {
t_207 = v_33.f_1.clone();
t_208 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_209 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_210 = (t_209).wrapping_add(1u32);
t_211 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_17.clone(), t_207, t_208, t_210);
{ let __nm_s = t_211;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_212 = __f0.clone();
t_213 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_214 = __nm_bofu(((t_213) as u128));
t_215 = __nm_bofu((((v_212.len() as u64)) as u128));
t_216 = __nm_blt(t_214, t_215);
if (t_216) != 0 {
t_217 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_218 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_219 = v_55.f_0.clone();
t_220 = t_219.f_0.clone();
t_221 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_220));
t_222 = __nm_cat(&*(t_221), &*(Arc::<str>::from(" of query ")));
t_223 = x_20.f_0.clone();
t_224 = __nm_cat(&*(t_222), &*(t_223));
t_225 = __nm_cat(&*(t_224), &*(Arc::<str>::from(" reads ")));
t_226 = v_33.f_1.clone();
t_227 = t_226.f_0.clone();
t_228 = __nm_cat(&*(t_225), &*(t_227));
t_229 = __nm_cat(&*(t_228), &*(Arc::<str>::from(", which holds more records than the scan window of ")));
t_230 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_231 = __nm_bofu(((t_230) as u128));
t_232 = __nm_bdec(t_231);
t_233 = __nm_cat(&*(t_229), &*(t_232));
t_234 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_217, t_218, t_233);
r_235 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_234)) };
} else {
r_235 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_212)) };
}
r_237 = r_235;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_236 = __f0.clone();
r_237 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_236)) };
}
_ => {
__nm_trap();
}
}
}
r_292 = r_237;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
v_238 = __f0.clone();
v_239 = __f1.clone();
t_240 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_241 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_240)) };
t_242 = t_241;
t_244 = 0u64;
t_245 = (v_239.len() as u64);
'l_L_246: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_244) >= (t_245)) as u8)) != 0 {
break 'l_L_246;
} else {
}
t_243 = v_239[__nm_ix(t_244)].clone();
{ let __nm_s = t_242.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_247 = __f0.clone();
t_248 = v_33.f_1.clone();
t_249 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(x_17.clone(), t_248, v_238.clone(), t_243);
{ let __nm_s = t_249;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_250 = __f0.clone();
t_251 = k_std_array_concat_4edfa6b5_u(v_247, v_250);
r_253 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_251)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_252 = __f0.clone();
r_253 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_252)) };
}
_ => {
__nm_trap();
}
}
}
r_255 = r_253;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_254 = __f0.clone();
r_255 = t_242;
}
_ => {
__nm_trap();
}
}
}
t_242 = r_255;
t_244 = (t_244).wrapping_add(1u64);
}
{ let __nm_s = t_242;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_256 = __f0.clone();
t_257 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_258 = __nm_bofu(((t_257) as u128));
t_259 = __nm_bofu((((v_256.len() as u64)) as u128));
t_260 = __nm_blt(t_258, t_259);
if (t_260) != 0 {
t_261 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_262 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_263 = v_55.f_0.clone();
t_264 = t_263.f_0.clone();
t_265 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_264));
t_266 = __nm_cat(&*(t_265), &*(Arc::<str>::from(" of query ")));
t_267 = x_20.f_0.clone();
t_268 = __nm_cat(&*(t_266), &*(t_267));
t_269 = __nm_cat(&*(t_268), &*(Arc::<str>::from(" matches ")));
t_270 = __nm_bofu((((v_256.len() as u64)) as u128));
t_271 = __nm_bdec(t_270);
t_272 = __nm_cat(&*(t_269), &*(t_271));
t_273 = __nm_cat(&*(t_272), &*(Arc::<str>::from(" records through the index of ")));
t_274 = v_238.f_0.clone();
t_275 = __nm_cat(&*(t_273), &*(t_274));
t_276 = __nm_cat(&*(t_275), &*(Arc::<str>::from(", more than the scan window of ")));
t_277 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_278 = __nm_bofu(((t_277) as u128));
t_279 = __nm_bdec(t_278);
t_280 = __nm_cat(&*(t_276), &*(t_279));
t_281 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_261, t_262, t_280);
r_289 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_281)) };
} else {
t_287 = { (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { k_strata_kernel_aggregates_run_aae142fb_l_282(_a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>) };
t_288 = k_std_array_sort_35bf9234_u(t_287, v_256);
r_289 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_288)) };
}
r_291 = r_289;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_290 = __f0.clone();
r_291 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_290)) };
}
_ => {
__nm_trap();
}
}
}
r_292 = r_291;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_292;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_293 = __f0.clone();
t_294 = v_164.f_1.clone();
t_295 = v_164.f_0.clone();
t_296 = Big::S(0i64);
t_297 = Arc::new(Vec::<Tstrata_types_Record>::new());
r_299 = k_strata_kernel_aggregates_run_loop0_16b6b066_u(v_293, x_173, t_294, t_295, v_55, v_33, x_25, x_23, x_22, x_21, x_20, x_18, x_17, v_12, cp_19, t_296, t_297);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_298 = __f0.clone();
r_299 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_298)) };
}
_ => {
__nm_trap();
}
}
}
r_301 = r_299;
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
v_300 = __f0.clone();
r_301 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_300)) };
}
_ => {
__nm_trap();
}
}
}
r_303 = r_301;
}
__nm_Tstd_Option_a43afa2c::C1(__f0) => {
v_302 = __f0.clone();
r_303 = v_302;
}
_ => {
__nm_trap();
}
}
}
r_305 = r_303;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_304 = __f0.clone();
r_305 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_304)) };
}
_ => {
__nm_trap();
}
}
}
r_306 = r_305;
}
_ => {
__nm_trap();
}
}
}
r_314 = r_306;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_307 = __f0.clone();
t_308 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_309 = x_20.f_0.clone();
t_310 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_309));
t_311 = __nm_cat(&*(t_310), &*(Arc::<str>::from(" has no parameter ")));
t_312 = __nm_cat(&*(t_311), &*(v_307));
t_313 = k_strata_kernel_intent_DomainError_new_996df661_u(t_308, t_312);
r_314 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_313)) };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_314;
}
_ => {
__nm_trap();
}
}
}
r_316 = r_315;
}
_ => {
__nm_trap();
}
}
}
r_319 = r_316;
} else {
t_317 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_318 = k_strata_kernel_intent_DomainError_new_996df661_u(t_317, Arc::<str>::from("no such tenant"));
r_319 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_318)) };
}
r_320 = r_319;
}
_ => {
__nm_trap();
}
}
}
r_321 = r_320;
}
return r_321;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_282(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Ordering { k_strata_kernel_aggregates_run_aae142fb_l_283(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_283(mut cp_284: Tstrata_types_Record, mut a0: Tstrata_types_Record) -> Tstd_Ordering {
let mut t_285: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_286: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
t_285 = cp_284.f_0.clone();
t_286 = a0.f_0.clone();
return k_strata_types_RecordId_cmp_56318dd7_u(t_285, t_286);
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Context, mut a3: Tstrata_types_ObjectTypeId, mut a4: Tstd_Option_9c2dd50d) -> Tstrata_types_Result_c341a8c7 {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_3: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>);
let mut t_14: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_28: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_29: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_30: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_31: Big = Big::default();
let mut t_32: u32 = 0u32;
let mut t_33: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_34: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut x_37: u8 = 0u8;
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_46: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_47: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut r_48: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut x_49: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_50: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_53: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut t_54: Tstd_Tuple2_800c42c3 = Tstd_Tuple2_800c42c3::__nm_zero();
let mut t_55: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut t_56: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut t_57: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_58: u64 = 0u64;
let mut t_59: u64 = 0u64;
let mut v_61: Tstd_Tuple2_800c42c3 = Tstd_Tuple2_800c42c3::__nm_zero();
let mut t_62: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_63: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_64: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_65: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_71: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_72: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_73: u8 = 0u8;
let mut t_74: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: Tstd_Tuple2_800c42c3 = Tstd_Tuple2_800c42c3::__nm_zero();
let mut t_77: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut x_78: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_79: u64 = 0u64;
let mut t_80: u64 = 0u64;
let mut t_81: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_82: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_83: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_84: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_85: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_86: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_87: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_89: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_90: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_91: u8 = 0u8;
let mut t_92: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_93: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_94: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_95: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_96: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_97: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_98: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_99: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_100: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut t_101: u64 = 0u64;
let mut t_102: u64 = 0u64;
let mut t_103: Tstd_Tuple2_800c42c3 = Tstd_Tuple2_800c42c3::__nm_zero();
let mut v_104: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_105: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut v_106: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_107: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut r_108: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut v_109: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_110: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut v_111: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_112: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut x_113: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut v_114: Tstd_Tuple2_800c42c3 = Tstd_Tuple2_800c42c3::__nm_zero();
let mut t_115: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut t_116: u64 = 0u64;
let mut t_117: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_118: Tstrata_kernel_computed_Refresh = Tstrata_kernel_computed_Refresh::__nm_zero();
let mut v_119: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_120: Tstrata_types_Result_c341a8c7 = Tstrata_types_Result_c341a8c7::__nm_zero();
let mut v_121: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_122: Tstrata_types_Result_c341a8c7 = Tstrata_types_Result_c341a8c7::__nm_zero();
let mut r_123: Tstrata_types_Result_c341a8c7 = Tstrata_types_Result_c341a8c7::__nm_zero();
let mut r_124: Tstrata_types_Result_c341a8c7 = Tstrata_types_Result_c341a8c7::__nm_zero();
let mut t_125: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_126: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_127: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_128: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_134: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_135: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_136: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_137: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_138: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_139: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_140: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_146: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_147: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_148: Tstrata_types_Result_c341a8c7 = Tstrata_types_Result_c341a8c7::__nm_zero();
t_0 = a2.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = a1.f_1.clone();
t_3 = k_std_map_get_72d7be2b_u(t_1, t_2, a3.clone());
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_4 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_5 = a3.f_0.clone();
t_6 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_5));
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_4, t_6);
r_124 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C1(t_7)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_8 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_kernel_computed_decide_refresh_04657cd8_u_l_9(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_14 = v_8.f_2.clone();
t_15 = k_std_map_values_e3472a93(t_14);
t_16 = k_std_array_any_8517e7e8_u(t_13, t_15);
t_17 = ((t_16) ^ (1u8));
if (t_17) != 0 {
t_18 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_19 = a3.f_0.clone();
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" has no time-dependent computed field")));
t_21 = k_strata_kernel_intent_DomainError_new_996df661_u(t_18, t_20);
t_22 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_23 = a3.f_0.clone();
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(" declares no computed field that reads now")));
t_25 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("computed:time_dependent"), t_24);
t_26 = { let mut __t = t_22; let __v = t_25; __nm_push("strata.kernel.computed.decide_refresh", &mut __t, __v); __t };
t_27 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_21, t_26);
r_123 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C1(t_27)) };
} else {
t_28 = a0.f_0.clone();
t_29 = a2.f_1.clone();
x_30 = k_strata_kernel_rules_roles_of_b70b3808_u(t_28, t_29);
t_31 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_31.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_31.clone())))) != 0 {
__nm_fail("strata.kernel.computed.decide_refresh", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_32 = ((__nm_btos(t_31)) as u32);
t_33 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(a0.clone(), a3, a4, t_32);
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_34 = __f0.clone();
t_35 = __nm_bofu((((v_34.len() as u64)) as u128));
t_36 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
x_37 = __nm_beq(t_35, t_36);
if (x_37) != 0 {
t_38 = __nm_bofu((((v_34.len() as u64)) as u128));
t_39 = Big::S(0i64);
t_40 = __nm_beq(t_38, t_39);
if (t_40) != 0 {
r_47 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
} else {
t_41 = __nm_bofu((((v_34.len() as u64)) as u128));
t_42 = Big::S(1i64);
t_43 = __nm_bsub(t_41, t_42);
t_44 = __nm_bofu((((v_34.len() as u64)) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_ble(t_44, t_43.clone())))) != 0 {
__nm_fail("strata.kernel.computed.decide_refresh", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_45 = v_34[__nm_ix(((__nm_btos(t_43)) as u64))].clone();
t_46 = t_45.f_0.clone();
r_47 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_46)) };
}
r_48 = r_47;
} else {
r_48 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
x_49 = r_48;
t_50 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_51 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_52 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_53 = Tstrata_kernel_computed_Recomputed { f_0: t_50, f_1: t_51, f_2: t_52 };
t_54 = Tstd_Tuple2_800c42c3 { f_0: t_53, f_1: 0u64 };
t_55 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C0(t_54)) };
t_56 = t_55;
t_58 = 0u64;
t_59 = (v_34.len() as u64);
'l_L_60: loop {
__nm_tick("strata.kernel.computed.decide_refresh");
if ((((t_58) >= (t_59)) as u8)) != 0 {
break 'l_L_60;
} else {
}
t_57 = v_34[__nm_ix(t_58)].clone();
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstrata_types_Result_1a555407::C0(__f0) => {
v_61 = __f0.clone();
t_62 = a2.f_1.clone();
t_63 = a2.f_3.clone();
t_64 = k_strata_kernel_computed_values_d7eb0ede_u(a0.clone(), v_8.clone(), t_57.clone(), t_62, x_30.clone(), t_63);
{ let __nm_s = t_64;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_65 = __f0.clone();
t_71 = { let __c0 = t_57.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_computed_decide_refresh_04657cd8_u_l_66(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_72 = k_std_map_entries_53c3aff2(v_65.clone());
t_73 = k_std_array_all_ed145705_u(t_71, t_72);
if (t_73) != 0 {
t_74 = v_61.f_0.clone();
t_75 = v_61.f_1.clone();
t_76 = Tstd_Tuple2_800c42c3 { f_0: t_74, f_1: t_75 };
r_108 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C0(t_76)) };
} else {
t_77 = v_61.f_0.clone();
x_78 = k_strata_kernel_computed_store_9b29c6db_u(t_57.clone(), v_65);
t_79 = t_57.f_2.clone();
t_80 = (t_79).wrapping_add(1u64);
t_81 = a2.f_3.clone();
x_82 = Tstrata_types_Record { f_2: t_80, f_5: t_81, ..x_78 };
t_83 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_57.clone())) };
t_84 = a2.f_1.clone();
t_85 = a2.f_3.clone();
t_86 = k_strata_kernel_rules_validate_record_0aafab07_u(a0.clone(), a1.clone(), v_8.clone(), x_82.clone(), t_83, t_84, t_85);
{ let __nm_s = t_86;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_87 = __f0.clone();
t_88 = t_77.f_2.clone();
t_89 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_87, t_88);
t_90 = t_89.f_0.clone();
{ let __nm_s = t_90;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_91 = __f0.clone();
t_92 = t_77.f_0.clone();
t_93 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_82.clone())) };
t_94 = { let mut __t = t_92; let __v = t_93; __nm_push("strata.kernel.computed.decide_refresh", &mut __t, __v); __t };
t_95 = t_77.f_1.clone();
t_96 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
t_97 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(t_57, x_82, t_96)) };
t_98 = { let mut __t = t_95; let __v = t_97; __nm_push("strata.kernel.computed.decide_refresh", &mut __t, __v); __t };
t_99 = t_89.f_1.clone();
t_100 = Tstrata_kernel_computed_Recomputed { f_0: t_94, f_1: t_98, f_2: t_99 };
t_101 = v_61.f_1.clone();
t_102 = (t_101).wrapping_add(1u64);
t_103 = Tstd_Tuple2_800c42c3 { f_0: t_100, f_1: t_102 };
r_105 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C0(t_103)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_104 = __f0.clone();
r_105 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C1(v_104)) };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_105;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_106 = __f0.clone();
r_107 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C1(v_106)) };
}
_ => {
__nm_trap();
}
}
}
r_108 = r_107;
}
r_110 = r_108;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_109 = __f0.clone();
r_110 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C1(v_109)) };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_110;
}
__nm_Tstrata_types_Result_1a555407::C1(__f0) => {
v_111 = __f0.clone();
r_112 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C1(v_111)) };
}
_ => {
__nm_trap();
}
}
}
t_56 = r_112;
t_58 = (t_58).wrapping_add(1u64);
}
x_113 = t_56;
{ let __nm_s = x_113;
match &*__nm_s.v {
__nm_Tstrata_types_Result_1a555407::C0(__f0) => {
v_114 = __f0.clone();
t_115 = v_114.f_0.clone();
t_116 = v_114.f_1.clone();
t_117 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C6(t_116, x_37, x_49)) };
t_118 = Tstrata_kernel_computed_Refresh { f_0: t_115, f_1: t_117 };
r_120 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C0(t_118)) };
}
__nm_Tstrata_types_Result_1a555407::C1(__f0) => {
v_119 = __f0.clone();
r_120 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_121 = __f0.clone();
r_122 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
}
r_124 = r_123;
}
_ => {
__nm_trap();
}
}
}
r_148 = r_124;
}
__nm_Tstrata_types_Principal::C1 => {
t_125 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_126 = k_strata_kernel_intent_DomainError_new_996df661_u(t_125, Arc::<str>::from("only the system refreshes computed fields"));
t_127 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_128 = a2.f_1.clone();
t_129 = k_strata_kernel_debug_types_Principal_e782b42d(t_128);
t_130 = a3.f_0.clone();
t_131 = __nm_cat(&*(Arc::<str>::from(" may not refresh ")), &*(t_130));
t_132 = __nm_cat(&*(t_129), &*(t_131));
t_133 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("computed:refresh_by_system"), t_132);
t_134 = { let mut __t = t_127; let __v = t_133; __nm_push("strata.kernel.computed.decide_refresh", &mut __t, __v); __t };
t_135 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_126, t_134);
r_148 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C1(t_135)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_136 = __f0.clone();
t_137 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_138 = k_strata_kernel_intent_DomainError_new_996df661_u(t_137, Arc::<str>::from("only the system refreshes computed fields"));
t_139 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_140 = a2.f_1.clone();
t_141 = k_strata_kernel_debug_types_Principal_e782b42d(t_140);
t_142 = a3.f_0.clone();
t_143 = __nm_cat(&*(Arc::<str>::from(" may not refresh ")), &*(t_142));
t_144 = __nm_cat(&*(t_141), &*(t_143));
t_145 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("computed:refresh_by_system"), t_144);
t_146 = { let mut __t = t_139; let __v = t_145; __nm_push("strata.kernel.computed.decide_refresh", &mut __t, __v); __t };
t_147 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_138, t_146);
r_148 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C1(t_147)) };
}
_ => {
__nm_trap();
}
}
}
return r_148;
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_l_66(mut cp_67: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_69: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_70: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_68 = a0.f_0.clone();
t_69 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_67, t_68);
t_70 = a0.f_1.clone();
return k_strata_types_Value_eq_f48447d0_u(t_69, t_70);
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_l_9(mut a0: Tstrata_types_FieldDef) -> u8 {
let mut t_10: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_12: u8 = 0u8;
t_10 = a0.f_9.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_12 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_11 = __f0.clone();
r_12 = k_strata_kernel_computed_reads_now_5ee80c17(v_11);
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_computed_reads_now_5ee80c17(mut a0: Tstrata_types_Expr) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_3: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
t_2 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_computed_reads_now_5ee80c17_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_3 = k_strata_kernel_computed_nodes_bcc8bc0d(a0);
return k_std_array_any_69022441_u(t_2, t_3);
}

pub fn k_strata_kernel_computed_reads_now_5ee80c17_l_0(mut a0: Tstrata_types_Expr) -> u8 {
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C4) };
return k_strata_types_Expr_eq_d8adcf0d_u(a0, t_1);
}

pub fn k_strata_kernel_definitions_posts_ledger_t_a4030f28(mut a0: Tstrata_types_TenantOperationDef) -> u8 {
let mut t_43: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>);
let mut t_44: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
t_43 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_posts_ledger_t_a4030f28_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_44 = a0.f_6.clone();
t_45 = k_strata_kernel_definitions_all_steps_a0492d2e(t_44);
return k_std_array_any_ffc70134_u(t_43, t_45);
}

pub fn k_strata_kernel_definitions_posts_ledger_t_a4030f28_l_0(mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_7: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_13: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_14: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut v_23: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut v_35: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_36: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_37: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut v_39: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_40: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_42: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
v_3 = __f2.clone();
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
v_7 = __f3.clone();
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
v_14 = __f3.clone();
v_15 = __f4.clone();
v_16 = __f5.clone();
v_17 = __f6.clone();
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
v_20 = __f2.clone();
v_21 = __f3.clone();
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
v_24 = __f2.clone();
v_25 = __f3.clone();
r_42 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
v_29 = __f3.clone();
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
v_33 = __f3.clone();
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
v_37 = __f3.clone();
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
v_41 = __f3.clone();
r_42 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldOperationId, mut a5: Tstrata_types_HoldDecision, mut a6: u64, mut a7: Tstd_Option_ac72a09a) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_2: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut r_4: Tstd_Option_e85340a8 = Tstd_Option_e85340a8::__nm_zero();
let mut x_5: Tstd_Option_e85340a8 = Tstd_Option_e85340a8::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_11: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_12: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_14: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut r_22: u8 = 0u8;
let mut t_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut r_25: u8 = 0u8;
let mut t_26: Tstd_Option_b1f4c429 = Tstd_Option_b1f4c429::__nm_zero();
let mut v_27: Tstrata_types_AgentCall = Tstrata_types_AgentCall::__nm_zero();
let mut r_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_34: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_35: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_36: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_39: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_44: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_45: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_46: u8 = 0u8;
let mut t_47: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_48: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_49: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut r_50: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut x_51: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_52: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_53: u8 = 0u8;
let mut t_54: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_55: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_56: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_57: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_58: u8 = 0u8;
let mut t_59: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_60: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_72: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_73: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_74: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_75: u8 = 0u8;
let mut t_76: u8 = 0u8;
let mut t_77: u64 = 0u64;
let mut t_78: u8 = 0u8;
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
let mut t_81: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: u64 = 0u64;
let mut t_86: Big = Big::default();
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Big = Big::default();
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_97: Big = Big::default();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_100: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_101: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_102: i64 = 0i64;
let mut t_103: Big = Big::default();
let mut t_104: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_105: i64 = 0i64;
let mut t_106: Big = Big::default();
let mut t_107: u8 = 0u8;
let mut t_108: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_111: i64 = 0i64;
let mut t_112: Big = Big::default();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_117: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_118: i64 = 0i64;
let mut t_119: Big = Big::default();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_122: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_123: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut t_124: u8 = 0u8;
let mut t_125: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_126: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_127: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_128: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut r_129: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_130: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_131: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_132: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut t_133: u8 = 0u8;
let mut t_134: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_135: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_138: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_139: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_140: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_141: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut t_142: u8 = 0u8;
let mut t_143: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_144: Tstd_Option_f944c8a9 = Tstd_Option_f944c8a9::__nm_zero();
let mut t_145: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_146: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_147: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_148: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_149: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_150: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: u64 = 0u64;
let mut t_153: u64 = 0u64;
let mut t_154: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_155: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_156: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_157: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_158: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_159: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_160: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_161: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_162: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_163: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_164: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_165: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_166: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_167: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_168: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_169: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_170: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_171: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_172: u64 = 0u64;
let mut t_173: u64 = 0u64;
let mut t_174: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_175: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_176: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_177: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_178: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_179: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: u8 = 0u8;
let mut t_183: u8 = 0u8;
let mut t_184: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_191: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_192: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_193: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_194: Tstd_Option_a1cfebd0 = Tstd_Option_a1cfebd0::__nm_zero();
let mut x_195: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_196: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_197: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut x_198: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_199: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_200: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_201: Tstd_Option_f944c8a9 = Tstd_Option_f944c8a9::__nm_zero();
let mut t_202: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_203: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_204: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_205: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_206: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_207: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: u64 = 0u64;
let mut t_210: u64 = 0u64;
let mut t_211: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_212: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_213: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_214: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_215: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_216: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut x_217: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut x_218: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_219: Big = Big::default();
let mut t_220: Big = Big::default();
let mut t_221: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_222: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_223: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_224: Big = Big::default();
let mut t_225: u64 = 0u64;
let mut t_226: u64 = 0u64;
let mut t_228: Big = Big::default();
let mut t_229: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut v_230: Arc<str> = Arc::<str>::from("");
let mut v_231: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_232: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_233: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_234: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_235: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_236: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_237: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_238: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_239: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_240: Arc<str> = Arc::<str>::from("");
let mut v_241: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_242: u64 = 0u64;
let mut v_243: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_244: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_245: u8 = 0u8;
let mut r_246: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut x_247: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_248: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_249: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_250: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_251: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_252: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_253: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_254: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_255: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_256: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_257: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_258: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut v_259: Big = Big::default();
let mut t_260: Big = Big::default();
let mut t_261: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut v_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Big = Big::default();
let mut v_264: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_265: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_266: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_267: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_268: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_269: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_270: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_271: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_272: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_273: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_274: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_275: Big = Big::default();
let mut v_276: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_277: Big = Big::default();
let mut v_278: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_279: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_280: Big = Big::default();
let mut v_281: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_282: Big = Big::default();
let mut v_283: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_284: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Big = Big::default();
let mut v_287: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_288: u64 = 0u64;
let mut t_289: Big = Big::default();
let mut v_290: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_291: Big = Big::default();
let mut v_292: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_293: Big = Big::default();
let mut r_294: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_295: Big = Big::default();
let mut r_296: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_297: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_298: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_299: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_300: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_301: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_302: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_303: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_304: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_305: u64 = 0u64;
let mut t_306: u64 = 0u64;
let mut t_307: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_308: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_309: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_310: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_311: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_312: u8 = 0u8;
let mut t_313: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_314: Arc<str> = Arc::<str>::from("");
let mut t_315: Arc<str> = Arc::<str>::from("");
let mut t_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_319: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_320: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_321: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_322: Arc<str> = Arc::<str>::from("");
let mut t_323: Arc<str> = Arc::<str>::from("");
let mut t_324: Arc<str> = Arc::<str>::from("");
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_328: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_329: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_330: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_331: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_332: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_333: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_334: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_335: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_336: Arc<str> = Arc::<str>::from("");
let mut t_337: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_338: Arc<str> = Arc::<str>::from("");
let mut t_339: Arc<str> = Arc::<str>::from("");
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_342: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_343: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_344: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_345: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_346: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_347: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_348: Arc<str> = Arc::<str>::from("");
let mut t_349: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_350: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_351: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_352: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_353: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut t_354: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_355: Arc<str> = Arc::<str>::from("");
let mut t_356: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_357: Arc<str> = Arc::<str>::from("");
let mut t_358: Arc<str> = Arc::<str>::from("");
let mut t_359: Arc<str> = Arc::<str>::from("");
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut t_361: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_362: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut t_363: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_364: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_365: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_366: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_367: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_368: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
t_0 = a1.f_5.clone();
t_1 = t_0.f_23.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_4 = Tstd_Option_e85340a8 { v: Arc::new(__nm_Tstd_Option_e85340a8::C0) };
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_2 = __f0.clone();
t_3 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
r_4 = k_std_map_get_6b3d96d6_u(t_3, v_2, a4.clone());
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
{ let __nm_s = x_5;
match &*__nm_s.v {
__nm_Tstd_Option_e85340a8::C0 => {
t_6 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_8 = a4.f_0.clone();
t_9 = __nm_cat(&*(Arc::<str>::from("no held operation ")), &*(t_8));
t_10 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_6, t_7, Arc::<str>::from("hold:exists"), t_9);
r_368 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_10)) };
}
__nm_Tstd_Option_e85340a8::C1(__f0) => {
v_11 = __f0.clone();
t_12 = a2.f_1.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_13 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_14 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C31) };
t_15 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_13, t_14, Arc::<str>::from("hold:decider_is_a_person"), Arc::<str>::from("only a signed-in person decides a held operation"));
r_367 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_15)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_16 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_17 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C31) };
t_18 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_16, t_17, Arc::<str>::from("hold:decider_is_a_person"), Arc::<str>::from("only a signed-in person decides a held operation"));
r_367 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_18)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_19 = __f0.clone();
t_20 = k_strata_kernel_automation_automation_name_41922c09(v_19.clone());
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_22 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_21 = __f0.clone();
r_22 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_23 = k_strata_kernel_agents_agent_named_60dd6bb0(v_19.clone());
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_25 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_24 = __f0.clone();
r_25 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_26 = a2.f_9.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_28 = 1u8;
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
v_27 = __f0.clone();
r_28 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_29 = ((r_25) & (r_28));
t_30 = ((r_22) & (t_29));
if (t_30) != 0 {
t_31 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_32 = v_19.f_0.clone();
t_33 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("hold:decider_is_a_person"), t_32);
x_34 = { let mut __t = t_31; let __v = t_33; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_35 = a2.f_1.clone();
t_36 = v_11.f_2.clone();
t_37 = t_36.f_0.clone();
t_38 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_37)) };
t_39 = k_std_set_singleton_448112f6(t_38);
t_40 = k_strata_kernel_rules_holds_any_eacfda35_u(a1.clone(), t_35, t_39);
if (t_40) != 0 {
t_41 = v_11.f_2.clone();
t_42 = t_41.f_0.clone();
t_43 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("hold:approver_permission"), t_42);
x_44 = { let mut __t = x_34; let __v = t_43; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_45 = v_11.f_3.clone();
t_46 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), t_45);
if (t_46) != 0 {
t_47 = a2.f_1.clone();
t_48 = v_11.f_4.clone();
t_49 = v_11.f_5.clone();
r_50 = k_strata_kernel_ledger_transaction_approva_8343325b_u(t_47, t_48, t_49);
} else {
r_50 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
x_51 = r_50;
{ let __nm_s = x_51;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_52 = v_11.f_3.clone();
t_53 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), t_52);
if (t_53) != 0 {
t_54 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:self-approval"), Arc::<str>::from("the approver is neither the actor of the held transaction nor the person it was made for"));
r_55 = { let mut __t = x_44; let __v = t_54; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
} else {
r_55 = x_44;
}
x_56 = r_55;
t_57 = v_11.f_4.clone();
t_58 = k_strata_types_PrincipalId_eq_f32e258b_u(v_19.clone(), t_57);
t_59 = v_11.f_5.clone();
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_61 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_60 = __f0.clone();
r_61 = k_strata_types_PrincipalId_eq_f32e258b_u(v_60, v_19.clone());
}
_ => {
__nm_trap();
}
}
}
t_62 = ((t_58) | (r_61));
if (t_62) != 0 {
t_63 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C25) };
t_64 = v_19.f_0.clone();
t_65 = a4.f_0.clone();
t_66 = __nm_cat(&*(t_65), &*(Arc::<str>::from(" or is the person it acts for")));
t_67 = __nm_cat(&*(Arc::<str>::from(" filed ")), &*(t_66));
t_68 = __nm_cat(&*(t_64), &*(t_67));
t_69 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_56, t_63, Arc::<str>::from("hold:not_the_requester"), t_68);
r_345 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_69)) };
} else {
t_70 = v_19.f_0.clone();
t_71 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("hold:not_the_requester"), t_70);
x_72 = { let mut __t = x_56; let __v = t_71; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_73 = v_11.f_10.clone();
t_74 = Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C0) };
t_75 = k_strata_types_HoldState_eq_953db6cf_u(t_73, t_74);
t_76 = ((t_75) ^ (1u8));
t_77 = v_11.f_9.clone();
t_78 = (((t_77) == (a6)) as u8);
t_79 = ((t_78) ^ (1u8));
t_80 = ((t_76) | (t_79));
if (t_80) != 0 {
t_81 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
t_82 = a4.f_0.clone();
t_83 = v_11.f_10.clone();
t_84 = k_strata_kernel_debug_types_HoldState_b4a637c5(t_83);
t_85 = v_11.f_9.clone();
t_86 = __nm_bofu(((t_85) as u128));
t_87 = __nm_bdec(t_86);
t_88 = __nm_bofu(((a6) as u128));
t_89 = __nm_bdec(t_88);
t_90 = __nm_cat(&*(Arc::<str>::from(", not pending at revision ")), &*(t_89));
t_91 = __nm_cat(&*(t_87), &*(t_90));
t_92 = __nm_cat(&*(Arc::<str>::from(" at revision ")), &*(t_91));
t_93 = __nm_cat(&*(t_84), &*(t_92));
t_94 = __nm_cat(&*(Arc::<str>::from(" is ")), &*(t_93));
t_95 = __nm_cat(&*(t_82), &*(t_94));
t_96 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_72, t_81, Arc::<str>::from("hold:revision"), t_95);
r_344 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_96)) };
} else {
t_97 = __nm_bofu(((a6) as u128));
t_98 = __nm_bdec(t_97);
t_99 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("hold:revision"), t_98);
x_100 = { let mut __t = x_72; let __v = t_99; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_101 = v_11.f_7.clone();
t_102 = t_101.f_0.clone();
t_103 = __nm_bofs(((t_102) as i128));
t_104 = a2.f_3.clone();
t_105 = t_104.f_0.clone();
t_106 = __nm_bofs(((t_105) as i128));
t_107 = __nm_blt(t_103, t_106);
if (t_107) != 0 {
t_108 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C32) };
t_109 = a4.f_0.clone();
t_110 = v_11.f_7.clone();
t_111 = t_110.f_0.clone();
t_112 = __nm_bofs(((t_111) as i128));
t_113 = __nm_bdec(t_112);
t_114 = __nm_cat(&*(Arc::<str>::from(" expired at ")), &*(t_113));
t_115 = __nm_cat(&*(t_109), &*(t_114));
t_116 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_100, t_108, Arc::<str>::from("hold:expiry"), t_115);
r_343 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_116)) };
} else {
t_117 = v_11.f_7.clone();
t_118 = t_117.f_0.clone();
t_119 = __nm_bofs(((t_118) as i128));
t_120 = __nm_bdec(t_119);
t_121 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("hold:expiry"), t_120);
x_122 = { let mut __t = x_100; let __v = t_121; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_123 = Tstrata_types_HoldDecision { v: Arc::new(__nm_Tstrata_types_HoldDecision::C0) };
t_124 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_123);
if (t_124) != 0 {
t_125 = v_11.f_14.clone();
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_129 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_126 = __f0.clone();
t_127 = v_11.f_3.clone();
t_128 = k_strata_kernel_holds_intent_of_c57e0e9d(t_127);
r_129 = k_strata_kernel_agents_recheck_7d5b1f0e_u(a1.clone(), v_126, t_128);
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
} else {
r_130 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
x_131 = r_130;
{ let __nm_s = x_131;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_132 = Tstrata_types_HoldDecision { v: Arc::new(__nm_Tstrata_types_HoldDecision::C0) };
t_133 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_132);
if (t_133) != 0 {
t_134 = v_11.f_14.clone();
{ let __nm_s = t_134;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_138 = x_122;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_135 = __f0.clone();
t_136 = v_135.f_0.clone();
t_137 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("hold:agent_ceiling"), t_136);
r_138 = { let mut __t = x_122; let __v = t_137; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_139 = r_138;
} else {
r_139 = x_122;
}
x_140 = r_139;
t_141 = Tstrata_types_HoldDecision { v: Arc::new(__nm_Tstrata_types_HoldDecision::C1) };
t_142 = k_strata_types_HoldDecision_eq_7f08681b_u(a5, t_141);
if (t_142) != 0 {
t_143 = v_11.f_0.clone();
t_144 = v_11.f_1.clone();
t_145 = v_11.f_2.clone();
t_146 = v_11.f_3.clone();
t_147 = v_11.f_4.clone();
t_148 = v_11.f_5.clone();
t_149 = v_11.f_6.clone();
t_150 = v_11.f_7.clone();
t_151 = v_11.f_8.clone();
t_152 = v_11.f_9.clone();
t_153 = (t_152).wrapping_add(1u64);
if ((((t_153) < (t_152)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_154 = Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C2) };
t_155 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_19)) };
t_156 = a2.f_3.clone();
t_157 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_156)) };
t_158 = v_11.f_14.clone();
x_159 = Tstrata_types_HeldOperation { f_0: t_143, f_1: t_144, f_2: t_145, f_3: t_146, f_4: t_147, f_5: t_148, f_6: t_149, f_7: t_150, f_8: t_151, f_9: t_153, f_10: t_154, f_11: t_155, f_12: t_157, f_13: a7, f_14: t_158 };
t_160 = a1.f_5.clone();
t_161 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_162 = a1.f_5.clone();
t_163 = t_162.f_23.clone();
{ let __nm_s = t_163;
match &*__nm_s.v {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_165 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_164 = __f0.clone();
r_165 = v_164;
}
_ => {
__nm_trap();
}
}
}
t_166 = v_11.f_0.clone();
t_167 = k_std_map_insert_391452eb_u(t_161, r_165, t_166, x_159);
t_168 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_167)) };
t_169 = Tstrata_types_TenantSchema { f_23: t_168, ..t_160 };
t_170 = v_11.f_0.clone();
t_171 = Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C2) };
t_172 = v_11.f_9.clone();
t_173 = (t_172).wrapping_add(1u64);
if ((((t_173) < (t_172)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_174 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C12(t_170, t_171, t_173)) };
t_175 = k_strata_kernel_holds_schema_transition_47fcf75e_u(a1, t_169, x_140, t_174);
r_335 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_175)) };
} else {
t_176 = a0.f_2.clone();
t_177 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: t_176 };
t_178 = v_11.f_3.clone();
t_179 = k_strata_kernel_holds_input_hash_829adf54_u(t_177, t_178);
{ let __nm_s = t_179;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_180 = __f0.clone();
t_181 = v_11.f_8.clone();
t_182 = __nm_seq(&*(v_180), &*(t_181));
t_183 = ((t_182) ^ (1u8));
if (t_183) != 0 {
t_184 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C33) };
t_185 = a4.f_0.clone();
t_186 = __nm_cat(&*(t_185), &*(Arc::<str>::from(" read has changed since it was filed")));
t_187 = __nm_cat(&*(Arc::<str>::from("the state ")), &*(t_186));
t_188 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_140, t_184, Arc::<str>::from("hold:input_hash"), t_187);
r_332 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_188)) };
} else {
t_189 = v_11.f_8.clone();
t_190 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("hold:input_hash"), t_189);
x_191 = { let mut __t = x_140; let __v = t_190; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_192 = v_11.f_4.clone();
t_193 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(t_192)) };
t_194 = Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) };
x_195 = Tstrata_types_Context { f_1: t_193, f_2: t_194, ..a2.clone() };
t_196 = v_11.f_3.clone();
t_197 = k_strata_kernel_holds_intent_of_c57e0e9d(t_196);
x_198 = k_strata_kernel_transition_transition_unhe_f2afef14_u(a0, t_197, x_195, a3);
{ let __nm_s = x_198;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_199 = __f0.clone();
t_200 = v_11.f_0.clone();
t_201 = v_11.f_1.clone();
t_202 = v_11.f_2.clone();
t_203 = v_11.f_3.clone();
t_204 = v_11.f_4.clone();
t_205 = v_11.f_5.clone();
t_206 = v_11.f_6.clone();
t_207 = v_11.f_7.clone();
t_208 = v_11.f_8.clone();
t_209 = v_11.f_9.clone();
t_210 = (t_209).wrapping_add(1u64);
if ((((t_210) < (t_209)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_211 = Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C1) };
t_212 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_19)) };
t_213 = a2.f_3.clone();
t_214 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_213)) };
t_215 = v_11.f_14.clone();
x_216 = Tstrata_types_HeldOperation { f_0: t_200, f_1: t_201, f_2: t_202, f_3: t_203, f_4: t_204, f_5: t_205, f_6: t_206, f_7: t_207, f_8: t_208, f_9: t_210, f_10: t_211, f_11: t_212, f_12: t_214, f_13: a7, f_14: t_215 };
x_217 = v_199.f_0.clone();
x_218 = x_217.f_5.clone();
t_219 = Big::S(0i64);
t_220 = __nm_bofu((((x_218.len() as u64)) as u128));
t_221 = k_std_array_range_b5e8a0dd_u(t_219, t_220);
t_222 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
t_223 = t_222;
t_225 = 0u64;
t_226 = (t_221.len() as u64);
'l_L_227: loop {
__nm_tick("strata.kernel.holds.decide");
if ((((t_225) >= (t_226)) as u8)) != 0 {
break 'l_L_227;
} else {
}
t_224 = t_221[__nm_ix(t_225)].clone();
t_228 = __nm_bofu((((x_218.len() as u64)) as u128));
if (((__nm_blt(t_224.clone(), Big::S(0i64))) | (__nm_ble(t_228, t_224.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_229 = x_218[__nm_ix(((__nm_btos(t_224.clone())) as u64))].clone();
{ let __nm_s = t_229;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_230 = __f0.clone();
r_245 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_231 = __f0.clone();
r_245 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_232 = __f0.clone();
v_233 = __f1.clone();
r_245 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_234 = __f0.clone();
r_245 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_235 = __f0.clone();
v_236 = __f1.clone();
r_245 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_237 = __f0.clone();
r_245 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_238 = __f0.clone();
v_239 = __f1.clone();
v_240 = __f2.clone();
r_245 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_241 = __f0.clone();
v_242 = __f1.clone();
r_245 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_243 = __f0.clone();
r_245 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_244 = __f0.clone();
r_245 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_245) != 0 {
r_246 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_224)) };
} else {
r_246 = t_223;
}
t_223 = r_246;
t_225 = (t_225).wrapping_add(1u64);
}
x_247 = t_223;
{ let __nm_s = x_247;
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
t_248 = a1.f_5.clone();
t_249 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_250 = a1.f_5.clone();
t_251 = t_250.f_23.clone();
{ let __nm_s = t_251;
match &*__nm_s.v {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_253 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_252 = __f0.clone();
r_253 = v_252;
}
_ => {
__nm_trap();
}
}
}
t_254 = v_11.f_0.clone();
t_255 = k_std_map_insert_391452eb_u(t_249, r_253, t_254, x_216);
t_256 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_255)) };
t_257 = Tstrata_types_TenantSchema { f_23: t_256, ..t_248 };
t_258 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_257)) };
r_296 = { let mut __t = x_218; let __v = t_258; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_259 = __f0.clone();
t_260 = __nm_bofu((((x_218.len() as u64)) as u128));
if (((__nm_blt(v_259.clone(), Big::S(0i64))) | (__nm_ble(t_260, v_259.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_261 = x_218[__nm_ix(((__nm_btos(v_259.clone())) as u64))].clone();
{ let __nm_s = t_261;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_262 = __f0.clone();
t_263 = __nm_bofu((((x_218.len() as u64)) as u128));
if (((__nm_blt(v_259.clone(), Big::S(0i64))) | (__nm_ble(t_263, v_259.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_294 = x_218[__nm_ix(((__nm_btos(v_259.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_264 = __f0.clone();
t_265 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_266 = v_264.f_23.clone();
{ let __nm_s = t_266;
match &*__nm_s.v {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_268 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_267 = __f0.clone();
r_268 = v_267;
}
_ => {
__nm_trap();
}
}
}
t_269 = v_11.f_0.clone();
t_270 = k_std_map_insert_391452eb_u(t_265, r_268, t_269, x_216);
t_271 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_270)) };
t_272 = Tstrata_types_TenantSchema { f_23: t_271, ..v_264 };
r_294 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_272)) };
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_273 = __f0.clone();
v_274 = __f1.clone();
t_275 = __nm_bofu((((x_218.len() as u64)) as u128));
if (((__nm_blt(v_259.clone(), Big::S(0i64))) | (__nm_ble(t_275, v_259.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_294 = x_218[__nm_ix(((__nm_btos(v_259.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_276 = __f0.clone();
t_277 = __nm_bofu((((x_218.len() as u64)) as u128));
if (((__nm_blt(v_259.clone(), Big::S(0i64))) | (__nm_ble(t_277, v_259.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_294 = x_218[__nm_ix(((__nm_btos(v_259.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_278 = __f0.clone();
v_279 = __f1.clone();
t_280 = __nm_bofu((((x_218.len() as u64)) as u128));
if (((__nm_blt(v_259.clone(), Big::S(0i64))) | (__nm_ble(t_280, v_259.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_294 = x_218[__nm_ix(((__nm_btos(v_259.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_281 = __f0.clone();
t_282 = __nm_bofu((((x_218.len() as u64)) as u128));
if (((__nm_blt(v_259.clone(), Big::S(0i64))) | (__nm_ble(t_282, v_259.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_294 = x_218[__nm_ix(((__nm_btos(v_259.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_283 = __f0.clone();
v_284 = __f1.clone();
v_285 = __f2.clone();
t_286 = __nm_bofu((((x_218.len() as u64)) as u128));
if (((__nm_blt(v_259.clone(), Big::S(0i64))) | (__nm_ble(t_286, v_259.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_294 = x_218[__nm_ix(((__nm_btos(v_259.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_287 = __f0.clone();
v_288 = __f1.clone();
t_289 = __nm_bofu((((x_218.len() as u64)) as u128));
if (((__nm_blt(v_259.clone(), Big::S(0i64))) | (__nm_ble(t_289, v_259.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_294 = x_218[__nm_ix(((__nm_btos(v_259.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_290 = __f0.clone();
t_291 = __nm_bofu((((x_218.len() as u64)) as u128));
if (((__nm_blt(v_259.clone(), Big::S(0i64))) | (__nm_ble(t_291, v_259.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_294 = x_218[__nm_ix(((__nm_btos(v_259.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_292 = __f0.clone();
t_293 = __nm_bofu((((x_218.len() as u64)) as u128));
if (((__nm_blt(v_259.clone(), Big::S(0i64))) | (__nm_ble(t_293, v_259.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_294 = x_218[__nm_ix(((__nm_btos(v_259.clone())) as u64))].clone();
}
_ => {
__nm_trap();
}
}
}
t_295 = __nm_bofu((((x_218.len() as u64)) as u128));
if (((__nm_blt(v_259.clone(), Big::S(0i64))) | (__nm_ble(t_295, v_259.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_296 = { let mut __t = x_218; let __i = __nm_ix(((__nm_btos(v_259)) as u64)); let __v = r_294; __nm_set("strata.kernel.holds.decide", &mut __t, __i, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_297 = r_296;
t_298 = Tstrata_types_StateDelta { f_5: x_297, ..x_217 };
t_299 = v_199.f_1.clone();
t_300 = v_199.f_2.clone();
t_301 = v_199.f_3.clone();
t_302 = k_std_array_concat_a022c4f7_u(x_191, t_301);
t_303 = v_11.f_0.clone();
t_304 = Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C1) };
t_305 = v_11.f_9.clone();
t_306 = (t_305).wrapping_add(1u64);
if ((((t_306) < (t_305)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_307 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C12(t_303, t_304, t_306)) };
t_308 = Tstrata_types_TransitionResult { f_0: t_298, f_1: t_299, f_2: t_300, f_3: t_302, f_4: t_307 };
r_331 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_308)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_309 = __f0.clone();
t_310 = v_309.f_0.clone();
t_311 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_312 = k_strata_types_ErrorKind_eq_2f326402_u(t_310, t_311);
if (t_312) != 0 {
r_330 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_309)) };
} else {
t_313 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C33) };
t_314 = a4.f_0.clone();
t_315 = v_309.f_1.clone();
t_316 = __nm_cat(&*(Arc::<str>::from(" no longer applies: ")), &*(t_315));
t_317 = __nm_cat(&*(t_314), &*(t_316));
t_318 = k_strata_kernel_intent_DomainError_new_996df661_u(t_313, t_317);
t_319 = v_309.f_2.clone();
t_320 = k_std_array_concat_a022c4f7_u(x_191, t_319);
t_321 = v_11.f_4.clone();
t_322 = t_321.f_0.clone();
t_323 = v_309.f_1.clone();
t_324 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_323));
t_325 = __nm_cat(&*(t_322), &*(t_324));
t_326 = __nm_cat(&*(Arc::<str>::from("the change no longer applies as ")), &*(t_325));
t_327 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("hold:requester_authority"), t_326);
t_328 = { let mut __t = t_320; let __v = t_327; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_329 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_318, t_328);
r_330 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_329)) };
}
r_331 = r_330;
}
_ => {
__nm_trap();
}
}
}
r_332 = r_331;
}
r_334 = r_332;
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_333 = __f0.clone();
r_334 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_333)) };
}
_ => {
__nm_trap();
}
}
}
r_335 = r_334;
}
r_342 = r_335;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_336 = __f0.clone();
t_337 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C33) };
t_338 = a4.f_0.clone();
t_339 = __nm_cat(&*(Arc::<str>::from(" no longer applies: ")), &*(v_336));
t_340 = __nm_cat(&*(t_338), &*(t_339));
t_341 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_122, t_337, Arc::<str>::from("hold:agent_ceiling"), t_340);
r_342 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_341)) };
}
_ => {
__nm_trap();
}
}
}
r_343 = r_342;
}
r_344 = r_343;
}
r_345 = r_344;
}
r_353 = r_345;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_346 = __f0.clone();
t_347 = v_346.f_0.clone();
t_348 = v_346.f_1.clone();
t_349 = v_346.f_2.clone();
t_350 = k_std_array_concat_a022c4f7_u(x_44, t_349);
t_351 = v_346.f_3.clone();
t_352 = Tstrata_types_DomainError { f_0: t_347, f_1: t_348, f_2: t_350, f_3: t_351 };
r_353 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_352)) };
}
_ => {
__nm_trap();
}
}
}
r_362 = r_353;
} else {
t_354 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C31) };
t_355 = a4.f_0.clone();
t_356 = v_11.f_2.clone();
t_357 = t_356.f_0.clone();
t_358 = __nm_cat(&*(Arc::<str>::from(" needs the permission ")), &*(t_357));
t_359 = __nm_cat(&*(t_355), &*(t_358));
t_360 = __nm_cat(&*(Arc::<str>::from("deciding ")), &*(t_359));
t_361 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_34, t_354, Arc::<str>::from("hold:approver_permission"), t_360);
r_362 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_361)) };
}
r_366 = r_362;
} else {
t_363 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_364 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C31) };
t_365 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_363, t_364, Arc::<str>::from("hold:decider_is_a_person"), Arc::<str>::from("only a signed-in person decides a held operation"));
r_366 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_365)) };
}
r_367 = r_366;
}
_ => {
__nm_trap();
}
}
}
r_368 = r_367;
}
_ => {
__nm_trap();
}
}
}
return r_368;
}

pub fn k_strata_kernel_holds_file_a8909d19_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldChange, mut a5: Tstrata_types_CapabilityName, mut a6: Tstd_Option_f944c8a9, mut a7: Tstd_Option_1e1b3699) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Option_b1f4c429 = Tstd_Option_b1f4c429::__nm_zero();
let mut v_1: Tstrata_types_AgentCall = Tstrata_types_AgentCall::__nm_zero();
let mut t_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_3: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_4: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_5: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_16: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_22: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_23: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_24: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_25: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut x_26: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut t_30: Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8> = (Arc::new(|_p0: Tstrata_types_HeldOperation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>);
let mut t_31: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut x_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_39: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_40: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_41: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_42: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_43: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_44: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_45: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_46: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_49: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_50: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_51: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut x_52: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_53: Arc<Vec<Tstrata_types_HeldOperationId>> = Arc::new(Vec::new());
let mut t_54: u64 = 0u64;
let mut t_55: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_56: u64 = 0u64;
let mut t_57: u64 = 0u64;
let mut x_59: u64 = 0u64;
let mut t_60: u8 = 0u8;
let mut r_61: u64 = 0u64;
let mut x_62: u64 = 0u64;
let mut t_63: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_87: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_e6fda874| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>);
let mut t_88: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_89: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut x_90: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_91: u64 = 0u64;
let mut t_92: Big = Big::default();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Tstrata_types_Result_07e2054f = Tstrata_types_Result_07e2054f::__nm_zero();
let mut v_96: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_97: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_98: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut r_99: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut x_100: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_101: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_102: i64 = 0i64;
let mut t_103: Big = Big::default();
let mut t_104: i64 = 0i64;
let mut t_105: Big = Big::default();
let mut x_106: Big = Big::default();
let mut t_107: Big = Big::default();
let mut t_108: u8 = 0u8;
let mut t_109: Big = Big::default();
let mut t_110: Big = Big::default();
let mut t_111: u8 = 0u8;
let mut t_112: Big = Big::default();
let mut r_113: Big = Big::default();
let mut r_114: Big = Big::default();
let mut x_115: Big = Big::default();
let mut t_116: i64 = 0i64;
let mut x_117: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: i64 = 0i64;
let mut t_123: Big = Big::default();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_134: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_135: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_136: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_137: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_138: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_139: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_140: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_141: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_142: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_143: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_144: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_145: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_146: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_147: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_148: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_149: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_150: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_151: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_152: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_153: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_154: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_155: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_156: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_157: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_160: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_161: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_162: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
t_0 = a2.f_9.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_3 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_0.clone();
r_3 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_2)) };
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
t_5 = a2.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_6 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_8 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_6, t_7, Arc::<str>::from("hold:requester_is_a_person"), Arc::<str>::from("only a signed-in person files a change for approval"));
r_162 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_8)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_9 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_10 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_11 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_9, t_10, Arc::<str>::from("hold:requester_is_a_person"), Arc::<str>::from("only a signed-in person files a change for approval"));
r_162 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_11)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_12 = __f0.clone();
t_13 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_14 = v_12.f_0.clone();
t_15 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("hold:requester_is_a_person"), t_14);
x_16 = { let mut __t = t_13; let __v = t_15; __nm_push("strata.kernel.holds.file", &mut __t, __v); __t };
{ let __nm_s = a6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f944c8a9::C0 => {
t_17 = a1.f_5.clone();
t_18 = a5.f_0.clone();
r_20 = k_strata_kernel_holds_approver_problem_c6c0a820_u(t_17, t_18);
}
__nm_Tstd_Option_f944c8a9::C1(__f0) => {
v_19 = __f0.clone();
r_20 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
x_21 = r_20;
{ let __nm_s = x_21;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_22 = a1.f_5.clone();
t_23 = t_22.f_23.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_25 = Arc::new(Vec::<Tstrata_types_HeldOperation>::new());
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_24 = __f0.clone();
r_25 = k_std_map_values_074bcf29(v_24);
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
t_30 = { (Arc::new(move |_a0: Tstrata_types_HeldOperation| -> u8 { k_strata_kernel_holds_file_a8909d19_u_l_27(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>) };
t_31 = k_std_array_filter_006e2f36_u(t_30, x_26);
x_32 = __nm_bofu((((t_31.len() as u64)) as u128));
t_33 = k_strata_kernel_holds_MAX_PENDING_HOLDS_9b3aa698(0u8);
t_34 = __nm_ble(t_33, x_32.clone());
if (t_34) != 0 {
t_35 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_36 = __nm_bdec(x_32);
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(" holds wait for a decision, the most a tenant keeps")));
t_38 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_16, t_35, Arc::<str>::from("hold:limit"), t_37);
r_157 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_38)) };
} else {
t_39 = k_strata_kernel_holds_intent_of_c57e0e9d(a4.clone());
t_40 = k_strata_kernel_transition_transition_unhe_f2afef14_u(a0.clone(), t_39, a2.clone(), a3);
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_41 = __f0.clone();
t_42 = v_41.f_3.clone();
x_43 = k_std_array_concat_a022c4f7_u(x_16, t_42);
t_44 = a0.f_2.clone();
t_45 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: t_44 };
t_46 = k_strata_kernel_holds_input_hash_829adf54_u(t_45, a4.clone());
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_47 = __f0.clone();
t_48 = a1.f_5.clone();
t_49 = t_48.f_23.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_51 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_50 = __f0.clone();
r_51 = v_50;
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
t_53 = k_std_map_keys_5249b320(x_52.clone());
t_54 = 0u64;
t_56 = 0u64;
t_57 = (t_53.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.holds.file");
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = t_53[__nm_ix(t_56)].clone();
x_59 = k_strata_kernel_holds_number_of_8700ed1c(t_55);
t_60 = (((t_54) < (x_59)) as u8);
if (t_60) != 0 {
r_61 = x_59;
} else {
r_61 = t_54;
}
t_54 = r_61;
t_56 = (t_56).wrapping_add(1u64);
}
x_62 = t_54;
t_63 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_87 = { let __c0 = x_62; let __c1 = a2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_e6fda874| -> u8 { k_strata_kernel_holds_file_a8909d19_u_l_64(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>) };
t_88 = k_std_map_entries_8e3646ce(x_52);
t_89 = k_std_array_filter_3eb33eb5_u(t_87, t_88);
x_90 = k_std_map_of_entries_752415e7_u(t_63, t_89);
t_91 = (x_62).wrapping_add(1u64);
if ((((t_91) < (x_62)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.file", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_92 = __nm_bofu(((t_91) as u128));
t_93 = __nm_bdec(t_92);
t_94 = __nm_cat(&*(Arc::<str>::from("h-")), &*(t_93));
t_95 = k_strata_kernel_model_HeldOperationId_new_11c7084d(t_94);
{ let __nm_s = t_95;
match &*__nm_s.v {
__nm_Tstrata_types_Result_07e2054f::C0(__f0) => {
v_96 = __f0.clone();
r_99 = v_96;
}
__nm_Tstrata_types_Result_07e2054f::C1(__f0) => {
v_97 = __f0.clone();
__nm_fail("strata.kernel.holds.file", &*(Arc::<str>::from("h-<n> is a hold id")));
r_99 = r_98;
}
_ => {
__nm_trap();
}
}
}
x_100 = r_99;
t_101 = a2.f_3.clone();
t_102 = t_101.f_0.clone();
t_103 = __nm_bofs(((t_102) as i128));
t_104 = k_strata_kernel_holds_HOLD_LIFETIME_MS_9701f018(0u8);
t_105 = __nm_bofs(((t_104) as i128));
x_106 = __nm_badd(t_103, t_105);
t_107 = Big::S(9223372036854775807i64);
t_108 = __nm_blt(t_107, x_106.clone());
if (t_108) != 0 {
r_114 = Big::S(9223372036854775807i64);
} else {
t_109 = __nm_blit("9223372036854775808");
t_110 = __nm_bneg(t_109);
t_111 = __nm_blt(x_106.clone(), t_110);
if (t_111) != 0 {
t_112 = __nm_blit("9223372036854775808");
r_113 = __nm_bneg(t_112);
} else {
r_113 = x_106;
}
r_114 = r_113;
}
x_115 = r_114;
if (((__nm_blt(x_115.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_115.clone())))) != 0 {
__nm_fail("strata.kernel.holds.file", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_116 = ((__nm_btos(x_115)) as i64);
x_117 = Tstrata_types_Timestamp { f_0: t_116 };
t_118 = x_100.f_0.clone();
t_119 = v_12.f_0.clone();
t_120 = k_strata_kernel_holds_intent_name_02dcf8c8(a4.clone());
t_121 = a5.f_0.clone();
t_122 = x_117.f_0.clone();
t_123 = __nm_bofs(((t_122) as i128));
t_124 = __nm_bdec(t_123);
t_125 = __nm_cat(&*(Arc::<str>::from(", expires at ")), &*(t_124));
t_126 = __nm_cat(&*(t_121), &*(t_125));
t_127 = __nm_cat(&*(Arc::<str>::from(", approver ")), &*(t_126));
t_128 = __nm_cat(&*(t_120), &*(t_127));
t_129 = __nm_cat(&*(Arc::<str>::from(" files ")), &*(t_128));
t_130 = __nm_cat(&*(t_119), &*(t_129));
t_131 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_130));
t_132 = __nm_cat(&*(t_118), &*(t_131));
t_133 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("hold:filed"), t_132);
x_134 = { let mut __t = x_43; let __v = t_133; __nm_push("strata.kernel.holds.file", &mut __t, __v); __t };
{ let __nm_s = a7;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_136 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_135 = __f0.clone();
r_136 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_12.clone())) };
}
_ => {
__nm_trap();
}
}
}
r_138 = r_136;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_137 = __f0.clone();
r_138 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_137)) };
}
_ => {
__nm_trap();
}
}
}
x_139 = r_138;
t_140 = a1.f_5.clone();
t_141 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_142 = a2.f_3.clone();
t_143 = Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C0) };
t_144 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
t_145 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
t_146 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_147 = Tstrata_types_HeldOperation { f_0: x_100.clone(), f_1: a6, f_2: a5.clone(), f_3: a4, f_4: v_12, f_5: x_139, f_6: t_142, f_7: x_117.clone(), f_8: v_47, f_9: 1u64, f_10: t_143, f_11: t_144, f_12: t_145, f_13: t_146, f_14: x_4 };
t_148 = k_std_map_insert_391452eb_u(t_141, x_90, x_100.clone(), t_147);
t_149 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_148)) };
t_150 = Tstrata_types_TenantSchema { f_23: t_149, ..t_140 };
t_151 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C11(x_100, a5, x_117)) };
t_152 = k_strata_kernel_holds_schema_transition_47fcf75e_u(a1, t_150, x_134, t_151);
r_154 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_152)) };
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_153 = __f0.clone();
r_154 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_153)) };
}
_ => {
__nm_trap();
}
}
}
r_156 = r_154;
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_155 = __f0.clone();
r_156 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_155)) };
}
_ => {
__nm_trap();
}
}
}
r_157 = r_156;
}
r_161 = r_157;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_158 = __f0.clone();
t_159 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_160 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_16, t_159, Arc::<str>::from("hold:approver_is_declared"), v_158);
r_161 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_160)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_161;
}
_ => {
__nm_trap();
}
}
}
return r_162;
}

pub fn k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_HeldChange) -> u8 {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_5: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_8: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_26: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_27: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_28: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_29: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_30: u64 = 0u64;
let mut r_31: u8 = 0u8;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
t_3 = a0.f_5.clone();
t_4 = t_3.f_12.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_086d788b_u(t_6, v_5, v_0);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_8 = __f0.clone();
r_9 = k_strata_kernel_definitions_posts_ledger_t_a4030f28(v_8);
}
_ => {
__nm_trap();
}
}
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
r_31 = r_10;
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
v_29 = __f3.clone();
v_30 = __f4.clone();
r_31 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_LedgerPostingRequest>>, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut x_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_9: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Big = Big::default();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_33: Tstd_Tuple4_fa92821b = Tstd_Tuple4_fa92821b::__nm_zero();
let mut t_34: Tstrata_types_Result_4e089ef6 = Tstrata_types_Result_4e089ef6::__nm_zero();
let mut t_35: Tstrata_types_Result_4e089ef6 = Tstrata_types_Result_4e089ef6::__nm_zero();
let mut t_36: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut v_40: Tstd_Tuple4_fa92821b = Tstd_Tuple4_fa92821b::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_42: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_43: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut t_44: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_54: Tstrata_types_LedgerPostingResult = Tstrata_types_LedgerPostingResult::__nm_zero();
let mut t_55: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_56: Tstd_Tuple4_fa92821b = Tstd_Tuple4_fa92821b::__nm_zero();
let mut v_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_58: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_61: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_62: Tstrata_types_Result_4e089ef6 = Tstrata_types_Result_4e089ef6::__nm_zero();
let mut v_63: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_64: Tstrata_types_Result_4e089ef6 = Tstrata_types_Result_4e089ef6::__nm_zero();
let mut x_65: Tstrata_types_Result_4e089ef6 = Tstrata_types_Result_4e089ef6::__nm_zero();
let mut v_66: Tstd_Tuple4_fa92821b = Tstd_Tuple4_fa92821b::__nm_zero();
let mut t_67: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_68: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_69: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_71: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_72: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut v_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_74: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_75: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut t_76: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_83: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_84: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_85: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_86: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_87: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_1, Arc::<str>::from("tenant:exists"), Arc::<str>::from("no such tenant"));
r_87 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
x_5 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(t_4));
t_6 = a2.f_1.clone();
t_7 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_8 = k_strata_kernel_ledger_holds_d112e576_u(v_3, t_6, t_7);
if (t_8) != 0 {
t_9 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_10 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_11 = __nm_cat(&*(Arc::<str>::from("holds ")), &*(t_10));
t_12 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_5, t_11);
x_13 = { let mut __t = t_9; let __v = t_12; __nm_push("strata.kernel.ledger.decide_intent", &mut __t, __v); __t };
t_14 = __nm_bofu((((a1.len() as u64)) as u128));
t_15 = Big::S(0i64);
t_16 = __nm_beq(t_14, t_15);
t_17 = k_strata_kernel_limits_MAX_LEDGER_POSTINGS_8a61abba(0u8);
t_18 = __nm_bofu((((a1.len() as u64)) as u128));
t_19 = __nm_blt(t_17, t_18);
t_20 = ((t_16) | (t_19));
if (t_20) != 0 {
t_21 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_22 = k_strata_kernel_limits_MAX_LEDGER_POSTINGS_8a61abba(0u8);
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(&*(Arc::<str>::from("a posting change names 1 to ")), &*(t_23));
t_25 = __nm_cat(&*(t_24), &*(Arc::<str>::from(" postings, not ")));
t_26 = __nm_bofu((((a1.len() as u64)) as u128));
t_27 = __nm_bdec(t_26);
t_28 = __nm_cat(&*(t_25), &*(t_27));
t_29 = k_strata_kernel_ledger_refused_831dfb7b_u(x_13, t_21, Arc::<str>::from("ledger:postings"), t_28);
r_75 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_29)) };
} else {
t_30 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_31 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_32 = Arc::new(Vec::<Tstrata_types_LedgerPostingResult>::new());
t_33 = Tstd_Tuple4_fa92821b { f_0: t_30, f_1: t_31, f_2: x_13, f_3: t_32 };
t_34 = Tstrata_types_Result_4e089ef6 { v: Arc::new(__nm_Tstrata_types_Result_4e089ef6::C0(t_33)) };
t_35 = t_34;
t_37 = 0u64;
t_38 = (a1.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.ledger.decide_intent");
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
t_36 = a1[__nm_ix(t_37)].clone();
{ let __nm_s = t_35.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_4e089ef6::C0(__f0) => {
v_40 = __f0.clone();
t_41 = v_40.f_0.clone();
t_42 = k_strata_kernel_ledger_post_after_999b81e7_u(a0.clone(), t_41, t_36, a2.clone());
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e2eba7b7::C0(__f0) => {
v_43 = __f0.clone();
t_44 = v_40.f_0.clone();
t_45 = v_43.f_0.clone();
t_46 = k_std_array_concat_a6e108f0_u(t_44, t_45);
t_47 = v_40.f_1.clone();
t_48 = v_43.f_1.clone();
t_49 = k_std_array_concat_9aadabf5_u(t_47, t_48);
t_50 = v_40.f_2.clone();
t_51 = v_43.f_3.clone();
t_52 = k_std_array_concat_a022c4f7_u(t_50, t_51);
t_53 = v_40.f_3.clone();
t_54 = v_43.f_2.clone();
t_55 = { let mut __t = t_53; let __v = t_54; __nm_push("strata.kernel.ledger.decide_intent", &mut __t, __v); __t };
t_56 = Tstd_Tuple4_fa92821b { f_0: t_46, f_1: t_49, f_2: t_52, f_3: t_55 };
r_62 = Tstrata_types_Result_4e089ef6 { v: Arc::new(__nm_Tstrata_types_Result_4e089ef6::C0(t_56)) };
}
__nm_Tstrata_types_Result_e2eba7b7::C1(__f0) => {
v_57 = __f0.clone();
t_58 = v_40.f_2.clone();
t_59 = v_57.f_2.clone();
t_60 = k_std_array_concat_a022c4f7_u(t_58, t_59);
t_61 = Tstrata_types_DomainError { f_2: t_60, ..v_57 };
r_62 = Tstrata_types_Result_4e089ef6 { v: Arc::new(__nm_Tstrata_types_Result_4e089ef6::C1(t_61)) };
}
_ => {
__nm_trap();
}
}
}
r_64 = r_62;
}
__nm_Tstrata_types_Result_4e089ef6::C1(__f0) => {
v_63 = __f0.clone();
r_64 = t_35;
}
_ => {
__nm_trap();
}
}
}
t_35 = r_64;
t_37 = (t_37).wrapping_add(1u64);
}
x_65 = t_35;
{ let __nm_s = x_65;
match &*__nm_s.v {
__nm_Tstrata_types_Result_4e089ef6::C0(__f0) => {
v_66 = __f0.clone();
t_67 = v_66.f_0.clone();
t_68 = v_66.f_1.clone();
t_69 = v_66.f_2.clone();
t_70 = v_66.f_3.clone();
t_71 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C9(t_70)) };
t_72 = Tstrata_kernel_ledger_Decided { f_0: t_67, f_1: t_68, f_2: t_69, f_3: t_71 };
r_74 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(t_72)) };
}
__nm_Tstrata_types_Result_4e089ef6::C1(__f0) => {
v_73 = __f0.clone();
r_74 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_73)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_74;
}
r_86 = r_75;
} else {
t_76 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_77 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_78 = __nm_cat(&*(Arc::<str>::from("a posting needs the capability ")), &*(t_77));
t_79 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_80 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_81 = __nm_cat(&*(Arc::<str>::from("does not hold ")), &*(t_80));
t_82 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_5, t_81);
t_83 = { let mut __t = t_79; let __v = t_82; __nm_push("strata.kernel.ledger.decide_intent", &mut __t, __v); __t };
t_84 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_85 = Tstrata_types_DomainError { f_0: t_76, f_1: t_78, f_2: t_83, f_3: t_84 };
r_86 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_85)) };
}
r_87 = r_86;
}
_ => {
__nm_trap();
}
}
}
return r_87;
}

pub fn k_strata_kernel_ledger_entry_by_key_023798ef_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerAccountId, mut a3: Arc<str>) -> Tstrata_types_Result_dbc2092e {
let mut t_0: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_1: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_2: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_10: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_13: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_14: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_15: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_18: u64 = 0u64;
let mut v_19: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_20: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut v_21: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_22: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut r_27: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_28: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_29: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_30: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_31: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_32: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_33: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_34: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_35: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut r_36: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_37: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_38: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_39: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_40: u8 = 0u8;
let mut t_41: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_42: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_44: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_45: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_46: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: u8 = 0u8;
let mut r_52: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_53: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut r_54: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut r_55: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_56: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_57: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
let mut v_58: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_59: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut r_60: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
t_0 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger.entry_by_key");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_6 = __f0.clone();
r_34 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_7 = __f0.clone();
r_34 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_34 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_10 = __f0.clone();
r_34 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_34 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_13 = __f0.clone();
r_34 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
v_16 = __f2.clone();
r_34 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_34 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_19 = __f0.clone();
{ let __nm_s = v_19;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDelta::C0(__f0) => {
v_20 = __f0.clone();
r_32 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
v_21 = __f0.clone();
t_22 = v_21.f_0.clone();
t_23 = k_strata_types_LedgerAccountId_eq_9271b7db_u(t_22, a2.clone());
t_24 = v_21.f_3.clone();
t_25 = __nm_seq(&*(t_24), &*(a3.clone()));
t_26 = ((t_23) & (t_25));
if (t_26) != 0 {
r_27 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(v_21)) };
} else {
r_27 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
r_32 = r_27;
}
__nm_Tstrata_types_LedgerDelta::C2(__f0) => {
v_28 = __f0.clone();
r_32 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_LedgerDelta::C3(__f0, __f1, __f2) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
r_32 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_33 = __f0.clone();
r_34 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
_ => {
__nm_trap();
}
}
}
r_36 = r_34;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_35 = __f0.clone();
r_36 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_36;
t_3 = (t_3).wrapping_add(1u64);
}
x_37 = t_1;
{ let __nm_s = x_37;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_38 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C1(a2.clone(), a3.clone())) };
t_39 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0.clone(), t_38);
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_40 = __f0.clone();
t_41 = a0.f_1.clone();
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_55 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_42 = __f0.clone();
t_43 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_42, a2);
t_44 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
t_45 = t_44;
t_47 = 0u64;
t_48 = (t_43.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.ledger.entry_by_key");
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = t_43[__nm_ix(t_47)].clone();
{ let __nm_s = t_45.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_50 = t_46.f_3.clone();
t_51 = __nm_seq(&*(t_50), &*(a3.clone()));
if (t_51) != 0 {
r_52 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(t_46)) };
} else {
r_52 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
r_54 = r_52;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_53 = __f0.clone();
r_54 = t_45;
}
_ => {
__nm_trap();
}
}
}
t_45 = r_54;
t_47 = (t_47).wrapping_add(1u64);
}
r_55 = t_45;
}
_ => {
__nm_trap();
}
}
}
r_57 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C0(r_55)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_56 = __f0.clone();
r_57 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C1(v_56)) };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_57;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_58 = __f0.clone();
t_59 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(v_58)) };
r_60 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C0(t_59)) };
}
_ => {
__nm_trap();
}
}
}
return r_60;
}

pub fn k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_ledger_expiry_EXPIRY_BATCH_6413affb(mut a0: u8) -> u32 {
return 100u32;
}

pub fn k_strata_kernel_ledger_expiry_EXPIRY_REASO_2a77ffd7(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("expiry");
}

pub fn k_strata_kernel_ledger_expiry_HOUR_MS_77d697b1(mut a0: u8) -> i64 {
return (3600000u64 as i64);
}

pub fn k_strata_kernel_ledger_expiry_cutoff_598e452d_u(mut a0: Tstrata_types_LedgerExpiry, mut a1: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_0: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_1: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_2: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_3: u32 = 0u32;
let mut t_4: i64 = 0i64;
let mut t_5: i64 = 0i64;
t_0 = a0.f_0.clone();
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_ledger_period_start_7e1c52fb_u(t_1, a1);
t_3 = a0.f_1.clone();
t_4 = ((t_3) as i64);
t_5 = ((0u64 as i64)).wrapping_sub(t_4);
return k_strata_kernel_ledger_expiry_shift_period_5284a5ca_u(t_0, t_2, t_5);
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_7: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_13: Tstrata_types_LedgerExpiry = Tstrata_types_LedgerExpiry::__nm_zero();
let mut t_14: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_15: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_16: i64 = 0i64;
let mut x_17: i64 = 0i64;
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Big = Big::default();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_28: u32 = 0u32;
let mut x_29: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_30: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_31: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_34: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_35: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_36: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_37: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_38: u32 = 0u32;
let mut t_39: Big = Big::default();
let mut x_40: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_41: Big = Big::default();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Big = Big::default();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut x_47: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_51: Tstd_Tuple3_801ba4cc = Tstd_Tuple3_801ba4cc::__nm_zero();
let mut t_52: Tstd_Tuple3_801ba4cc = Tstd_Tuple3_801ba4cc::__nm_zero();
let mut t_53: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_57: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut v_58: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_66: Arc<dyn Fn(Tstrata_types_LedgerBucket) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerBucket| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerBucket) -> u8>);
let mut r_67: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut x_68: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_69: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_71: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_72: Tstd_Tuple4_e7ca5142 = Tstd_Tuple4_e7ca5142::__nm_zero();
let mut t_73: Tstd_Tuple4_e7ca5142 = Tstd_Tuple4_e7ca5142::__nm_zero();
let mut t_74: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_78: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_79: u64 = 0u64;
let mut t_80: i64 = 0i64;
let mut x_81: i64 = 0i64;
let mut t_82: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_83: i64 = 0i64;
let mut x_84: i64 = 0i64;
let mut t_85: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut v_86: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_87: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut x_88: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_89: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_90: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_91: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_92: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_93: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_94: Arc<str> = Arc::<str>::from("");
let mut t_95: u64 = 0u64;
let mut x_96: u64 = 0u64;
let mut x_97: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_98: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_99: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_100: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut t_101: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_102: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_106: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_107: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_108: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_109: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_110: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_111: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut x_112: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut x_113: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_114: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_115: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_116: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_117: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_118: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_119: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut x_120: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_121: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_122: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_124: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_125: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut r_128: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_129: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_130: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_131: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_132: Tstrata_types_LedgerPostingResult = Tstrata_types_LedgerPostingResult::__nm_zero();
let mut x_133: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_134: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_135: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_136: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_137: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_138: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_139: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut x_140: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_141: Tstd_Tuple4_e7ca5142 = Tstd_Tuple4_e7ca5142::__nm_zero();
let mut t_142: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_144: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut x_145: Tstd_Tuple3_801ba4cc = Tstd_Tuple3_801ba4cc::__nm_zero();
let mut t_146: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_147: Big = Big::default();
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut x_150: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_151: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_153: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_154: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_155: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_156: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_157: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_158: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_159: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_160: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_161: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_162: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_163: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut t_164: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_168: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_174: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_175: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_176: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_177: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_ledger_expiry_refuse_with_db919004_u(t_1, Arc::<str>::from("tenant:exists"), Arc::<str>::from("no such tenant"));
r_177 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = a3.f_1.clone();
t_5 = k_strata_kernel_ledger_expiry_may_expire_f039dac1_u(v_3.clone(), t_4);
if (t_5) != 0 {
t_6 = v_3.f_5.clone();
t_7 = k_strata_kernel_ledger_expiry_expiry_of_37085838_u(t_6, a1.clone());
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_28ed1865::C0 => {
t_8 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_9 = a1.f_0.clone();
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(" declares no expiry")));
t_11 = __nm_cat(&*(Arc::<str>::from("the unit ")), &*(t_10));
t_12 = k_strata_kernel_ledger_expiry_refuse_with_db919004_u(t_8, Arc::<str>::from("ledger:no-expiry"), t_11);
r_163 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_12)) };
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
v_13 = __f0.clone();
t_14 = a3.f_3.clone();
x_15 = k_strata_kernel_ledger_expiry_cutoff_598e452d_u(v_13.clone(), t_14);
x_16 = x_15.f_0.clone();
x_17 = a2.f_0.clone();
t_18 = (((x_16) < (x_17)) as u8);
if (t_18) != 0 {
t_19 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_20 = __nm_bofs(((x_17) as i128));
t_21 = __nm_bdec(t_20);
t_22 = __nm_bofs(((x_16) as i128));
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(&*(Arc::<str>::from(" has not ended its life; the latest that has starts at ")), &*(t_23));
t_25 = __nm_cat(&*(t_21), &*(t_24));
t_26 = __nm_cat(&*(Arc::<str>::from("the bucket that starts at ")), &*(t_25));
t_27 = k_strata_kernel_ledger_expiry_refuse_with_db919004_u(t_19, Arc::<str>::from("ledger:bucket-alive"), t_26);
r_162 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_27)) };
} else {
t_28 = k_strata_kernel_ledger_expiry_EXPIRY_BATCH_6413affb(0u8);
x_29 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C8(a1.clone(), x_17, t_28)) };
t_30 = a0.f_2.clone();
t_31 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(x_29.clone())) };
t_32 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_30, t_31);
if (t_32) != 0 {
t_33 = v_3.f_9.clone();
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_36 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_34 = __f0.clone();
t_35 = v_34.f_0.clone();
r_36 = k_std_map_values_0d00efc3(t_35);
}
_ => {
__nm_trap();
}
}
}
x_37 = r_36;
t_38 = k_strata_kernel_ledger_expiry_EXPIRY_BATCH_6413affb(0u8);
t_39 = __nm_bofu(((t_38) as u128));
x_40 = k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u(x_37, a1.clone(), a2, t_39);
t_41 = __nm_bofu((((x_40.len() as u64)) as u128));
t_42 = __nm_bdec(t_41);
t_43 = __nm_bofs(((x_17) as i128));
t_44 = __nm_bdec(t_43);
t_45 = __nm_cat(&*(Arc::<str>::from(" account(s) hold credit in buckets that started at or before ")), &*(t_44));
t_46 = __nm_cat(&*(t_42), &*(t_45));
x_47 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:expiry"), t_46);
t_48 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_49 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_50 = Arc::new(Vec::<Tstrata_types_LedgerPostingResult>::new());
t_51 = Tstd_Tuple3_801ba4cc { f_0: t_48, f_1: t_49, f_2: t_50 };
t_52 = t_51;
t_54 = 0u64;
t_55 = (x_40.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.ledger_expiry.decide");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = x_40[__nm_ix(t_54)].clone();
t_57 = t_53.f_8.clone();
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_3b775134::C0 => {
r_67 = Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
v_58 = __f0.clone();
t_66 = { let __c0 = x_17; (Arc::new(move |_a0: Tstrata_types_LedgerBucket| -> u8 { k_strata_kernel_ledger_expiry_decide_3899c10b_u_l_59(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerBucket) -> u8>) };
r_67 = k_std_array_filter_1af93640_u(t_66, v_58);
}
_ => {
__nm_trap();
}
}
}
x_68 = r_67;
t_69 = t_52.f_0.clone();
t_70 = t_52.f_1.clone();
t_71 = t_52.f_2.clone();
t_72 = Tstd_Tuple4_e7ca5142 { f_0: t_53, f_1: t_69, f_2: t_70, f_3: t_71 };
t_73 = t_72;
t_75 = 0u64;
t_76 = (x_68.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.ledger_expiry.decide");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = x_68[__nm_ix(t_75)].clone();
t_78 = t_73.f_0.clone();
t_79 = t_74.f_1.clone();
t_80 = ((t_79) as i64);
x_81 = ((0u64 as i64)).wrapping_sub(t_80);
t_82 = t_78.f_4.clone();
x_83 = t_82.f_0.clone();
x_84 = (x_83).wrapping_add(x_81);
t_85 = t_78.f_8.clone();
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_3b775134::C0 => {
r_87 = Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
v_86 = __f0.clone();
r_87 = v_86;
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
t_89 = a3.f_3.clone();
x_90 = k_strata_kernel_ledger_expiry_apply_entry_6c429075_u(x_88, x_83, x_81, t_89, v_13.clone());
t_91 = t_73.f_0.clone();
t_92 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_91)) };
t_93 = t_78.f_0.clone();
x_94 = k_strata_kernel_ledger_chain_previous_of_a6667eca_u(t_92, t_93);
t_95 = t_78.f_5.clone();
x_96 = (t_95).wrapping_add(1u64);
x_97 = Tstrata_types_LedgerAmount { f_0: x_81 };
x_98 = Tstrata_types_LedgerAmount { f_0: x_83 };
x_99 = Tstrata_types_LedgerAmount { f_0: x_84 };
x_100 = k_strata_kernel_ledger_expiry_header_bucke_48b95898(x_90);
t_101 = t_78.f_0.clone();
t_102 = t_74.f_0.clone();
t_103 = k_strata_kernel_ledger_expiry_expiry_key_823a0633(t_102);
t_104 = k_strata_kernel_ledger_expiry_EXPIRY_REASO_2a77ffd7(0u8);
t_105 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
t_106 = a3.f_3.clone();
t_107 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_108 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_109 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_110 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
x_111 = Tstrata_types_LedgerEntry { f_0: t_101, f_1: x_96, f_2: x_97.clone(), f_3: t_103, f_4: t_104, f_5: t_105, f_6: t_106, f_7: t_107, f_8: t_108, f_9: t_109, f_10: t_110 };
x_112 = k_strata_kernel_ledger_chain_seal_d53f28e4_u(x_111, x_94);
x_113 = x_112.f_10.clone();
t_114 = t_78.f_0.clone();
t_115 = t_78.f_1.clone();
t_116 = t_78.f_2.clone();
t_117 = t_78.f_3.clone();
t_118 = t_78.f_6.clone();
t_119 = t_78.f_7.clone();
x_120 = Tstrata_types_LedgerAccount { f_0: t_114, f_1: t_115, f_2: t_116, f_3: t_117, f_4: x_99.clone(), f_5: x_96, f_6: t_118, f_7: t_119, f_8: x_100, f_9: x_113 };
t_121 = t_78.f_1.clone();
{ let __nm_s = t_121;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_128 = t_73.f_2.clone();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_122 = __f0.clone();
t_123 = t_73.f_2.clone();
t_124 = t_78.f_0.clone();
t_125 = t_78.f_3.clone();
t_126 = k_strata_kernel_ledger_expiry_EXPIRY_REASO_2a77ffd7(0u8);
t_127 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C8(t_124, v_122, a1.clone(), t_125, x_97, x_99, x_98, x_96, t_126)) };
r_128 = { let mut __t = t_123; let __v = t_127; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_129 = r_128;
t_130 = t_73.f_3.clone();
t_131 = k_strata_kernel_ledger_balance_of_39f03729(x_120.clone());
t_132 = Tstrata_types_LedgerPostingResult { f_0: x_112.clone(), f_1: t_131, f_2: 0u8 };
x_133 = { let mut __t = t_130; let __v = t_132; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
t_134 = t_73.f_1.clone();
t_135 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C0(x_120.clone())) };
t_136 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_135)) };
t_137 = { let mut __t = t_134; let __v = t_136; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
t_138 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C1(x_112)) };
t_139 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_138)) };
x_140 = { let mut __t = t_137; let __v = t_139; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
t_73 = Tstd_Tuple4_e7ca5142 { f_0: x_120, f_1: x_140, f_2: x_129, f_3: x_133 };
t_75 = (t_75).wrapping_add(1u64);
}
x_141 = t_73;
t_142 = x_141.f_1.clone();
t_143 = x_141.f_2.clone();
t_144 = x_141.f_3.clone();
t_52 = Tstd_Tuple3_801ba4cc { f_0: t_142, f_1: t_143, f_2: t_144 };
t_54 = (t_54).wrapping_add(1u64);
}
x_145 = t_52;
t_146 = x_145.f_2.clone();
t_147 = __nm_bofu((((t_146.len() as u64)) as u128));
t_148 = __nm_bdec(t_147);
t_149 = __nm_cat(&*(t_148), &*(Arc::<str>::from(" entr(ies) of expiry")));
x_150 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:expired"), t_149);
t_151 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_152 = { let mut __t = t_151; let __v = x_47; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
x_153 = { let mut __t = t_152; let __v = x_150; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
t_154 = x_145.f_0.clone();
t_155 = x_145.f_1.clone();
t_156 = x_145.f_2.clone();
t_157 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C9(t_156)) };
t_158 = Tstrata_kernel_ledger_Decided { f_0: t_154, f_1: t_155, f_2: x_153, f_3: t_157 };
r_161 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(t_158)) };
} else {
t_159 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(x_29)) };
t_160 = k_strata_kernel_rules_insufficient_f1fa08ec(t_159);
r_161 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_160)) };
}
r_162 = r_161;
}
r_163 = r_162;
}
_ => {
__nm_trap();
}
}
}
r_176 = r_163;
} else {
t_164 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_165 = k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(0u8);
t_166 = __nm_cat(&*(Arc::<str>::from("the expiry of credits needs the system or ")), &*(t_165));
t_167 = k_strata_kernel_intent_DomainError_new_996df661_u(t_164, t_166);
t_168 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_169 = k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(0u8);
t_170 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(t_169));
t_171 = k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(0u8);
t_172 = __nm_cat(&*(Arc::<str>::from("does not hold ")), &*(t_171));
t_173 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_170, t_172);
t_174 = { let mut __t = t_168; let __v = t_173; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
t_175 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_167, t_174);
r_176 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_175)) };
}
r_177 = r_176;
}
_ => {
__nm_trap();
}
}
}
return r_177;
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_l_59(mut cp_62: i64, mut a0: Tstrata_types_LedgerBucket) -> u8 {
let mut t_60: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_61: i64 = 0i64;
let mut t_63: u8 = 0u8;
let mut t_64: u64 = 0u64;
let mut t_65: u8 = 0u8;
t_60 = a0.f_0.clone();
t_61 = t_60.f_0.clone();
t_63 = (((t_61) <= (cp_62)) as u8);
t_64 = a0.f_1.clone();
t_65 = (((0u64) < (t_64)) as u8);
return ((t_63) & (t_65));
}

pub fn k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u(mut a0: Arc<Vec<Tstrata_types_LedgerAccount>>, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstrata_types_Timestamp, mut a3: Big) -> Arc<Vec<Tstrata_types_LedgerAccount>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_9: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut t_12: u8 = 0u8;
let mut t_13: Tstd_Tuple2_4b7f28fd = Tstd_Tuple2_4b7f28fd::__nm_zero();
let mut r_14: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut r_15: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut r_16: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_20: Tstd_Tuple2_4b7f28fd = Tstd_Tuple2_4b7f28fd::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Tstd_Tuple2_4b7f28fd = Tstd_Tuple2_4b7f28fd::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_31: i64 = 0i64;
let mut t_32: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_33: i64 = 0i64;
let mut t_34: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut x_35: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_36: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut x_37: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
let mut r_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut r_45: Big = Big::default();
let mut x_46: Big = Big::default();
let mut x_47: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_48: Big = Big::default();
let mut t_49: u8 = 0u8;
let mut r_50: Big = Big::default();
let mut x_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut x_54: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_56: Arc<dyn Fn(Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount> = (Arc::new(|_p0: Tstd_Tuple2_4b7f28fd| -> Tstrata_types_LedgerAccount { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount>);
let mut t_57: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_58: u64 = 0u64;
let mut t_59: u64 = 0u64;
t_0 = Arc::new(Vec::<Tstd_Tuple2_4b7f28fd>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = t_2.f_2.clone();
t_7 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_6, a1.clone());
if (t_7) != 0 {
t_8 = k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5(t_2.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_15 = t_1;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_0.clone();
t_11 = a2.f_0.clone();
t_12 = (((t_10) <= (t_11)) as u8);
if (t_12) != 0 {
t_13 = Tstd_Tuple2_4b7f28fd { f_0: t_2, f_1: v_9 };
r_14 = { let mut __t = t_1; let __v = t_13; __nm_push("strata.kernel.ledger_expiry.due_accounts", &mut __t, __v); __t };
} else {
r_14 = t_1;
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
} else {
r_16 = t_1;
}
t_1 = r_16;
t_3 = (t_3).wrapping_add(1u64);
}
x_17 = t_1;
t_18 = Arc::new(Vec::<Tstd_Tuple2_4b7f28fd>::new());
t_19 = t_18;
t_21 = 0u64;
t_22 = (x_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = x_17[__nm_ix(t_21)].clone();
t_24 = Big::S(0i64);
t_25 = t_24;
t_27 = 0u64;
t_28 = (t_19.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = t_19[__nm_ix(t_27)].clone();
t_30 = t_26.f_1.clone();
x_31 = t_30.f_0.clone();
t_32 = t_20.f_1.clone();
x_33 = t_32.f_0.clone();
t_34 = t_26.f_0.clone();
x_35 = t_34.f_0.clone();
t_36 = t_20.f_0.clone();
x_37 = t_36.f_0.clone();
t_38 = (((x_31) < (x_33)) as u8);
if (t_38) != 0 {
r_43 = 1u8;
} else {
t_39 = (((x_33) < (x_31)) as u8);
if (t_39) != 0 {
r_42 = 0u8;
} else {
t_40 = k_strata_types_LedgerAccountId_cmp_fdb30c32_u(x_35, x_37);
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_41 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_41 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_41 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
r_43 = r_42;
}
if (r_43) != 0 {
t_44 = Big::S(1i64);
r_45 = __nm_badd(t_25, t_44);
} else {
r_45 = t_25;
}
t_25 = r_45;
t_27 = (t_27).wrapping_add(1u64);
}
x_46 = t_25;
t_19 = k_std_array_insert_at_b818da3b_u(t_19, x_46, t_20);
t_21 = (t_21).wrapping_add(1u64);
}
x_47 = t_19;
t_48 = __nm_bofu((((x_47.len() as u64)) as u128));
t_49 = __nm_blt(a3.clone(), t_48);
if (t_49) != 0 {
r_50 = a3;
} else {
r_50 = __nm_bofu((((x_47.len() as u64)) as u128));
}
x_51 = r_50;
t_52 = Big::S(0i64);
t_53 = __nm_bofu((((x_47.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (((__nm_blt(x_51.clone(), Big::S(0i64))) | (((__nm_blt(t_53.clone(), t_52.clone())) | (__nm_blt(__nm_bsub(t_53.clone(), t_52.clone()), x_51.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.due_accounts", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_54 = __nm_arr_slice("strata.kernel.ledger_expiry.due_accounts", x_47, ((__nm_btos(t_52)) as u64), ((__nm_btos(x_51)) as u64));
t_56 = { (Arc::new(move |_a0: Tstd_Tuple2_4b7f28fd| -> Tstrata_types_LedgerAccount { k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_l_55(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount>) };
t_57 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
t_58 = 0u64;
t_59 = (x_54.len() as u64);
'l_L_60: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_58) >= (t_59)) as u8)) != 0 {
break 'l_L_60;
} else {
}
{ let __v = (&*(t_56.clone()))(x_54[__nm_ix(t_58)].clone()); __nm_push("strata.kernel.ledger_expiry.due_accounts", &mut t_57, __v); }
t_58 = (t_58).wrapping_add(1u64);
}
return t_57;
}

pub fn k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_l_55(mut a0: Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount {
return a0.f_0.clone();
}

pub fn k_strata_kernel_ledger_expiry_expiry_key_823a0633(mut a0: Tstrata_types_Timestamp) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: i64 = 0i64;
let mut t_2: Big = Big::default();
let mut t_3: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23(0u8);
t_1 = a0.f_0.clone();
t_2 = __nm_bofs(((t_1) as i128));
t_3 = __nm_bdec(t_2);
return __nm_cat(&*(t_0), &*(t_3));
}

pub fn k_strata_kernel_ledger_expiry_may_expire_f039dac1_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> u8 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_2: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut x_3: u8 = 0u8;
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_5: u8 = 0u8;
t_0 = k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(0u8);
t_1 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_0)) };
t_2 = k_std_set_singleton_448112f6(t_1);
x_3 = k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1.clone(), t_2);
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_5 = x_3;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_4 = __f0.clone();
r_5 = x_3;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5(mut a0: Tstrata_types_LedgerAccount) -> Tstd_Option_b2614e51 {
let mut t_0: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_8: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_9: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut r_10: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_3b775134::C0 => {
r_10 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
v_1 = __f0.clone();
t_2 = __nm_bofu((((v_1.len() as u64)) as u128));
t_3 = Big::S(0i64);
t_4 = __nm_beq(t_2, t_3);
if (t_4) != 0 {
r_9 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
} else {
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((v_1.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.oldest_bucket", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = v_1[__nm_ix(((__nm_btos(t_5)) as u64))].clone();
t_8 = t_7.f_0.clone();
r_9 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_8)) };
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_kernel_ledger_expiry_refuse_with_db919004_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<str>, mut a2: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(": ")));
t_1 = __nm_cat(&*(t_0), &*(a2.clone()));
t_2 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, t_1);
t_3 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_4 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_5 = { let mut __t = t_3; let __v = t_4; __nm_push("strata.kernel.ledger_expiry.refuse_with", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_2, t_5);
}

pub fn k_strata_kernel_ledger_expiry_shift_period_5284a5ca_u(mut a0: Tstrata_types_LedgerPeriod, mut a1: Tstrata_types_Timestamp, mut a2: i64) -> Tstrata_types_Timestamp {
let mut t_0: i64 = 0i64;
let mut t_1: i64 = 0i64;
let mut t_2: i64 = 0i64;
let mut t_3: i64 = 0i64;
let mut t_4: i64 = 0i64;
let mut t_5: i64 = 0i64;
let mut t_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_9: i64 = 0i64;
let mut t_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut t_12: i64 = 0i64;
let mut t_13: i64 = 0i64;
let mut t_14: Big = Big::default();
let mut t_15: i64 = 0i64;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut x_18: i64 = 0i64;
let mut x_19: Tstd_Tuple2_ebe226a8 = Tstd_Tuple2_ebe226a8::__nm_zero();
let mut t_20: i64 = 0i64;
let mut t_21: i64 = 0i64;
let mut t_22: i64 = 0i64;
let mut t_23: i64 = 0i64;
let mut t_24: i64 = 0i64;
let mut x_25: i64 = 0i64;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut x_29: i64 = 0i64;
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: i64 = 0i64;
let mut x_34: i64 = 0i64;
let mut t_35: i64 = 0i64;
let mut t_36: i64 = 0i64;
let mut t_37: i64 = 0i64;
let mut r_38: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
t_0 = a1.f_0.clone();
t_1 = k_strata_kernel_ledger_expiry_HOUR_MS_77d697b1(0u8);
t_2 = (a2).wrapping_mul(t_1);
t_3 = (t_0).wrapping_add(t_2);
r_38 = Tstrata_types_Timestamp { f_0: t_3 };
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
t_4 = a1.f_0.clone();
t_5 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_6 = (a2).wrapping_mul(t_5);
t_7 = (t_4).wrapping_add(t_6);
r_38 = Tstrata_types_Timestamp { f_0: t_7 };
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
t_8 = a1.f_0.clone();
t_9 = (a2).wrapping_mul((7u64 as i64));
t_10 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_11 = (t_9).wrapping_mul(t_10);
t_12 = (t_8).wrapping_add(t_11);
r_38 = Tstrata_types_Timestamp { f_0: t_12 };
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
t_13 = a1.f_0.clone();
t_14 = __nm_bofs(((t_13) as i128));
t_15 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_16 = __nm_bofs(((t_15) as i128));
t_17 = k_std_int_div_euclid_e279a2e8_u(t_14, t_16);
if (((__nm_blt(t_17.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.shift_periods", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_18 = ((__nm_btos(t_17)) as i64);
x_19 = k_strata_kernel_ledger_civil_month_40a95737(x_18);
t_20 = x_19.f_0.clone();
t_21 = (t_20).wrapping_mul((12u64 as i64));
t_22 = x_19.f_1.clone();
t_23 = (t_22).wrapping_sub((1u64 as i64));
t_24 = (t_21).wrapping_add(t_23);
x_25 = (t_24).wrapping_add(a2);
t_26 = __nm_bofs(((x_25) as i128));
t_27 = Big::S(12i64);
t_28 = k_std_int_div_euclid_e279a2e8_u(t_26, t_27);
if (((__nm_blt(t_28.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_28.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.shift_periods", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_29 = ((__nm_btos(t_28)) as i64);
t_30 = __nm_bofs(((x_25) as i128));
t_31 = Big::S(12i64);
t_32 = k_std_int_rem_euclid_cb15806e_u(t_30, t_31);
if (((__nm_blt(t_32.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_32.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.shift_periods", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_33 = ((__nm_btos(t_32)) as i64);
x_34 = (t_33).wrapping_add((1u64 as i64));
t_35 = k_strata_kernel_ledger_days_from_civil_6236a38d_u(x_29, x_34, (1u64 as i64));
t_36 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_37 = (t_35).wrapping_mul(t_36);
r_38 = Tstrata_types_Timestamp { f_0: t_37 };
}
_ => {
__nm_trap();
}
}
}
return r_38;
}

pub fn k_strata_kernel_ledger_holds_d112e576_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_1: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_0 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a2)) };
t_1 = k_std_set_singleton_448112f6(t_0);
return k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_1);
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Option_93418ad5, mut a2: Tstrata_types_LedgerUnit) -> Tstrata_kernel_ledger_Limits {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_1: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_2: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_3: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut v_4: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_7: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_8: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_9: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: u8 = 0u8;
let mut t_16: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_17: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut r_20: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_21: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_22: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut x_23: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_24: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_25: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_26: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_27: i64 = 0i64;
let mut r_28: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_29: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_30: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_31: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_32: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_33: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_34: i64 = 0i64;
let mut r_35: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_36: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_37: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_38: i64 = 0i64;
let mut r_39: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_40: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_41: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_42: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_43: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_44: i64 = 0i64;
let mut r_45: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_46: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_47: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_48: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_49: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_50: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_51: i64 = 0i64;
let mut r_52: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_53: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_54: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_55: i64 = 0i64;
let mut r_56: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_57: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_58: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_59: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_60: u64 = 0u64;
let mut t_61: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut v_62: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_63: Tstd_Tuple2_5da6abea = Tstd_Tuple2_5da6abea::__nm_zero();
let mut r_64: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut r_65: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut r_66: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut x_67: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut v_68: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_69: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_70: u64 = 0u64;
let mut t_71: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut v_72: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_73: Tstd_Tuple2_5da6abea = Tstd_Tuple2_5da6abea::__nm_zero();
let mut r_74: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut r_75: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut r_76: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut x_77: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut v_78: Tstd_Tuple2_5da6abea = Tstd_Tuple2_5da6abea::__nm_zero();
let mut r_79: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut x_80: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut v_81: Tstd_Tuple2_5da6abea = Tstd_Tuple2_5da6abea::__nm_zero();
let mut r_82: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut x_83: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_84: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_85: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_86: u8 = 0u8;
let mut r_87: u8 = 0u8;
let mut r_88: u8 = 0u8;
let mut x_89: u8 = 0u8;
let mut r_90: Tstrata_kernel_ledger_Limits = Tstrata_kernel_ledger_Limits::__nm_zero();
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_1 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
t_2 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
t_3 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
r_90 = Tstrata_kernel_ledger_Limits { f_0: t_1, f_1: t_2, f_2: t_3, f_3: 0u8 };
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_4 = __f0.clone();
x_5 = a2.f_0.clone();
t_6 = v_4.f_2.clone();
t_7 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.ledger.limits_of");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
t_13 = t_9.f_0.clone();
t_14 = t_13.f_0.clone();
t_15 = __nm_seq(&*(t_14), &*(x_5.clone()));
t_16 = t_9.f_1.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_18 = 1u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_17 = __f0.clone();
r_18 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_19 = ((t_15) & (r_18));
if (t_19) != 0 {
r_20 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C1(t_9)) };
} else {
r_20 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}
r_22 = r_20;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_21 = __f0.clone();
r_22 = t_8;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_22;
t_10 = (t_10).wrapping_add(1u64);
}
x_23 = t_8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_29 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_24 = __f0.clone();
t_25 = v_24.f_2.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_28 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_26 = __f0.clone();
t_27 = v_26.f_0.clone();
r_28 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_27)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_28;
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
{ let __nm_s = x_23.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_36 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_31 = __f0.clone();
t_32 = v_31.f_2.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_35 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_33 = __f0.clone();
t_34 = v_33.f_0.clone();
r_35 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_34)) };
}
_ => {
__nm_trap();
}
}
}
r_36 = r_35;
}
_ => {
__nm_trap();
}
}
}
x_37 = r_36;
{ let __nm_s = x_30.clone();
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_39 = x_37;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_38 = __f0.clone();
r_39 = x_30;
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_46 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_41 = __f0.clone();
t_42 = v_41.f_3.clone();
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_45 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_43 = __f0.clone();
t_44 = v_43.f_0.clone();
r_45 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_44)) };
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
{ let __nm_s = x_23.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_53 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_48 = __f0.clone();
t_49 = v_48.f_3.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_52 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_50 = __f0.clone();
t_51 = v_50.f_0.clone();
r_52 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_51)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
{ let __nm_s = x_47.clone();
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_56 = x_54;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_55 = __f0.clone();
r_56 = x_47;
}
_ => {
__nm_trap();
}
}
}
x_57 = r_56;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_66 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_58 = __f0.clone();
t_59 = v_58.f_4.clone();
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_65 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_60 = __f0.clone();
t_61 = v_58.f_5.clone();
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_64 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_62 = __f0.clone();
t_63 = Tstd_Tuple2_5da6abea { f_0: v_60, f_1: v_62 };
r_64 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C1(t_63)) };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
{ let __nm_s = x_23.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_76 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_68 = __f0.clone();
t_69 = v_68.f_4.clone();
{ let __nm_s = t_69;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_75 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_70 = __f0.clone();
t_71 = v_68.f_5.clone();
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_74 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_72 = __f0.clone();
t_73 = Tstd_Tuple2_5da6abea { f_0: v_70, f_1: v_72 };
r_74 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C1(t_73)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
x_77 = r_76;
{ let __nm_s = x_67.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f4e579db::C0 => {
r_79 = x_77;
}
__nm_Tstd_Option_f4e579db::C1(__f0) => {
v_78 = __f0.clone();
r_79 = x_67.clone();
}
_ => {
__nm_trap();
}
}
}
x_80 = r_79;
{ let __nm_s = x_67;
match &*__nm_s.v {
__nm_Tstd_Option_f4e579db::C0 => {
r_82 = x_23;
}
__nm_Tstd_Option_f4e579db::C1(__f0) => {
v_81 = __f0.clone();
r_82 = a1;
}
_ => {
__nm_trap();
}
}
}
x_83 = r_82;
{ let __nm_s = x_83;
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_88 = 0u8;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_84 = __f0.clone();
t_85 = v_84.f_7.clone();
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_87 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_86 = __f0.clone();
r_87 = v_86;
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
x_89 = r_88;
r_90 = Tstrata_kernel_ledger_Limits { f_0: x_40, f_1: x_57, f_2: x_80, f_3: x_89 };
}
_ => {
__nm_trap();
}
}
}
return r_90;
}

pub fn k_strata_kernel_ledger_post_after_999b81e7_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerPostingRequest, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return k_strata_kernel_ledger_post_in_4e9ada9d_u(a0, a1, a2, t_0, a3);
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerPostingRequest, mut a3: Tstd_Option_ac72a09a, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut x_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_7: i64 = 0i64;
let mut x_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_10: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_18: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_23: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_25: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_34: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_35: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_36: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_43: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_44: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut x_45: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_46: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_47: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_48: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_49: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_50: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_51: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: u8 = 0u8;
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_59: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_66: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_67: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_68: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_69: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut x_70: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_71: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_72: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_73: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_74: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: u8 = 0u8;
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: u8 = 0u8;
let mut r_79: u8 = 0u8;
let mut v_80: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_81: u8 = 0u8;
let mut t_82: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_83: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_84: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_85: u8 = 0u8;
let mut t_86: i64 = 0i64;
let mut t_87: Big = Big::default();
let mut t_88: Big = Big::default();
let mut t_89: u8 = 0u8;
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: i64 = 0i64;
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut t_95: u8 = 0u8;
let mut t_96: u8 = 0u8;
let mut t_97: u8 = 0u8;
let mut t_98: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_99: i64 = 0i64;
let mut t_100: Big = Big::default();
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: i64 = 0i64;
let mut t_105: Big = Big::default();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Big = Big::default();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: u8 = 0u8;
let mut t_115: Big = Big::default();
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Big = Big::default();
let mut t_118: u8 = 0u8;
let mut t_119: u8 = 0u8;
let mut t_120: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_121: Big = Big::default();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: u8 = 0u8;
let mut t_129: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_134: Big = Big::default();
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Big = Big::default();
let mut t_137: u8 = 0u8;
let mut t_138: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_139: Big = Big::default();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_144: Big = Big::default();
let mut t_145: Big = Big::default();
let mut t_146: u8 = 0u8;
let mut t_147: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_148: Big = Big::default();
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_153: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_154: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_155: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut x_156: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_157: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_158: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_159: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_160: u64 = 0u64;
let mut t_161: u64 = 0u64;
let mut v_163: Arc<str> = Arc::<str>::from("");
let mut v_164: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_165: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_166: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_167: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_169: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_170: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_171: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_172: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_173: Arc<str> = Arc::<str>::from("");
let mut v_174: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_175: u64 = 0u64;
let mut v_176: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_177: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_178: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_179: u8 = 0u8;
let mut r_180: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_181: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut v_182: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_183: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_184: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_185: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_186: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_187: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_188: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut x_189: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_190: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_191: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_192: u8 = 0u8;
let mut t_193: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_194: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_195: Tstrata_types_Result_480696e4 = Tstrata_types_Result_480696e4::__nm_zero();
let mut v_196: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_197: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut r_198: Tstrata_types_Result_480696e4 = Tstrata_types_Result_480696e4::__nm_zero();
let mut v_199: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_200: Tstd_Option_3b8476c3 = Tstd_Option_3b8476c3::__nm_zero();
let mut v_201: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_202: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_203: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_204: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_205: u64 = 0u64;
let mut t_206: u64 = 0u64;
let mut v_208: Arc<str> = Arc::<str>::from("");
let mut v_209: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_210: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_211: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_212: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_213: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_214: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_215: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_216: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_217: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_218: Arc<str> = Arc::<str>::from("");
let mut v_219: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_220: u64 = 0u64;
let mut v_221: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_222: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut v_223: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_224: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_225: u8 = 0u8;
let mut t_226: Arc<str> = Arc::<str>::from("");
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: u8 = 0u8;
let mut t_229: u8 = 0u8;
let mut r_230: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_231: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_232: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_233: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_234: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_235: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_236: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_237: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_238: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut r_239: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_240: u64 = 0u64;
let mut t_241: u8 = 0u8;
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_244: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_245: u8 = 0u8;
let mut t_246: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_247: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_248: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_249: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_250: u64 = 0u64;
let mut t_251: u64 = 0u64;
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: u8 = 0u8;
let mut r_256: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_257: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut r_258: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_259: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_260: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
let mut t_261: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut r_262: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
let mut v_263: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_264: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut r_265: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
let mut v_266: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_267: Tstd_Option_3b8476c3 = Tstd_Option_3b8476c3::__nm_zero();
let mut v_268: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_269: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_270: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_271: u8 = 0u8;
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: u8 = 0u8;
let mut t_275: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_276: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_277: u64 = 0u64;
let mut r_278: u8 = 0u8;
let mut v_279: u64 = 0u64;
let mut t_280: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_281: u64 = 0u64;
let mut r_282: u8 = 0u8;
let mut r_283: u8 = 0u8;
let mut t_284: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_285: Arc<str> = Arc::<str>::from("");
let mut r_286: u8 = 0u8;
let mut v_287: Arc<str> = Arc::<str>::from("");
let mut v_288: Arc<str> = Arc::<str>::from("");
let mut r_289: u8 = 0u8;
let mut r_290: u8 = 0u8;
let mut t_291: u8 = 0u8;
let mut t_292: u8 = 0u8;
let mut t_293: u8 = 0u8;
let mut t_294: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_295: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_296: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_297: Tstrata_types_LedgerPostingResult = Tstrata_types_LedgerPostingResult::__nm_zero();
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Arc<str> = Arc::<str>::from("");
let mut t_300: Arc<str> = Arc::<str>::from("");
let mut t_301: u64 = 0u64;
let mut t_302: Big = Big::default();
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_306: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_307: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut t_308: Tstd_Option_3b8476c3 = Tstd_Option_3b8476c3::__nm_zero();
let mut t_309: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: u64 = 0u64;
let mut t_314: Big = Big::default();
let mut t_315: Arc<str> = Arc::<str>::from("");
let mut t_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_319: Tstrata_types_Result_edcafb61 = Tstrata_types_Result_edcafb61::__nm_zero();
let mut r_320: Tstrata_types_Result_edcafb61 = Tstrata_types_Result_edcafb61::__nm_zero();
let mut v_321: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_322: Tstrata_types_Result_edcafb61 = Tstrata_types_Result_edcafb61::__nm_zero();
let mut r_323: Tstrata_types_Result_edcafb61 = Tstrata_types_Result_edcafb61::__nm_zero();
let mut v_324: Tstd_Option_3b8476c3 = Tstd_Option_3b8476c3::__nm_zero();
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Arc<str> = Arc::<str>::from("");
let mut t_328: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_329: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_330: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_331: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_332: i64 = 0i64;
let mut x_333: i64 = 0i64;
let mut v_334: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_335: u64 = 0u64;
let mut x_336: u64 = 0u64;
let mut t_337: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_338: u64 = 0u64;
let mut t_339: u8 = 0u8;
let mut t_340: u8 = 0u8;
let mut t_341: u8 = 0u8;
let mut t_342: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_343: Big = Big::default();
let mut t_344: Arc<str> = Arc::<str>::from("");
let mut t_345: Arc<str> = Arc::<str>::from("");
let mut t_346: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_347: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_348: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut x_349: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_350: Big = Big::default();
let mut t_351: Big = Big::default();
let mut x_352: Big = Big::default();
let mut t_353: i64 = 0i64;
let mut t_354: Big = Big::default();
let mut t_355: u8 = 0u8;
let mut t_356: Big = Big::default();
let mut t_357: i64 = 0i64;
let mut t_358: Big = Big::default();
let mut t_359: Big = Big::default();
let mut t_360: u8 = 0u8;
let mut t_361: u8 = 0u8;
let mut t_362: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_363: i64 = 0i64;
let mut t_364: Big = Big::default();
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: i64 = 0i64;
let mut t_369: Big = Big::default();
let mut t_370: Arc<str> = Arc::<str>::from("");
let mut t_371: Arc<str> = Arc::<str>::from("");
let mut t_372: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_373: i64 = 0i64;
let mut t_374: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_375: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_376: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_377: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_378: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_379: u8 = 0u8;
let mut t_380: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_381: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_382: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_383: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_384: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut x_385: Tstrata_kernel_ledger_Limits = Tstrata_kernel_ledger_Limits::__nm_zero();
let mut t_386: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_387: i64 = 0i64;
let mut t_388: u8 = 0u8;
let mut t_389: u8 = 0u8;
let mut t_390: u8 = 0u8;
let mut t_391: u8 = 0u8;
let mut t_392: u8 = 0u8;
let mut t_393: u8 = 0u8;
let mut t_394: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_395: Big = Big::default();
let mut t_396: Arc<str> = Arc::<str>::from("");
let mut t_397: Arc<str> = Arc::<str>::from("");
let mut t_398: Arc<str> = Arc::<str>::from("");
let mut t_399: Big = Big::default();
let mut t_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Arc<str> = Arc::<str>::from("");
let mut t_402: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_403: Big = Big::default();
let mut t_404: Arc<str> = Arc::<str>::from("");
let mut t_405: Arc<str> = Arc::<str>::from("");
let mut t_406: Big = Big::default();
let mut t_407: Arc<str> = Arc::<str>::from("");
let mut t_408: Arc<str> = Arc::<str>::from("");
let mut t_409: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_410: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_411: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_412: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_413: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_414: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_415: i64 = 0i64;
let mut t_416: u8 = 0u8;
let mut t_417: u8 = 0u8;
let mut t_418: u8 = 0u8;
let mut t_419: u8 = 0u8;
let mut t_420: u8 = 0u8;
let mut t_421: u8 = 0u8;
let mut t_422: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_423: Big = Big::default();
let mut t_424: Arc<str> = Arc::<str>::from("");
let mut t_425: Arc<str> = Arc::<str>::from("");
let mut t_426: Arc<str> = Arc::<str>::from("");
let mut t_427: Big = Big::default();
let mut t_428: Arc<str> = Arc::<str>::from("");
let mut t_429: Arc<str> = Arc::<str>::from("");
let mut t_430: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_431: Big = Big::default();
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut t_434: Big = Big::default();
let mut t_435: Arc<str> = Arc::<str>::from("");
let mut t_436: Arc<str> = Arc::<str>::from("");
let mut t_437: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_438: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_439: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_440: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_441: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_442: u8 = 0u8;
let mut t_443: u8 = 0u8;
let mut t_444: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_445: u64 = 0u64;
let mut r_446: u8 = 0u8;
let mut t_447: u8 = 0u8;
let mut t_448: u8 = 0u8;
let mut x_449: u8 = 0u8;
let mut t_450: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut v_451: Tstd_Tuple2_5da6abea = Tstd_Tuple2_5da6abea::__nm_zero();
let mut v_452: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_453: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_454: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_455: u64 = 0u64;
let mut x_456: u64 = 0u64;
let mut t_457: Big = Big::default();
let mut t_458: Big = Big::default();
let mut x_459: Big = Big::default();
let mut t_460: Big = Big::default();
let mut t_461: u8 = 0u8;
let mut r_462: Big = Big::default();
let mut x_463: u64 = 0u64;
let mut t_464: u64 = 0u64;
let mut t_465: u8 = 0u8;
let mut t_466: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_467: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut r_468: Arc<str> = Arc::<str>::from("");
let mut t_469: Arc<str> = Arc::<str>::from("");
let mut t_470: Arc<str> = Arc::<str>::from("");
let mut t_471: Big = Big::default();
let mut t_472: Arc<str> = Arc::<str>::from("");
let mut t_473: Arc<str> = Arc::<str>::from("");
let mut t_474: Arc<str> = Arc::<str>::from("");
let mut t_475: u64 = 0u64;
let mut t_476: Big = Big::default();
let mut t_477: Arc<str> = Arc::<str>::from("");
let mut t_478: Arc<str> = Arc::<str>::from("");
let mut t_479: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_480: Big = Big::default();
let mut t_481: Arc<str> = Arc::<str>::from("");
let mut t_482: Arc<str> = Arc::<str>::from("");
let mut t_483: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut r_484: Arc<str> = Arc::<str>::from("");
let mut t_485: Arc<str> = Arc::<str>::from("");
let mut t_486: Arc<str> = Arc::<str>::from("");
let mut t_487: u64 = 0u64;
let mut t_488: Big = Big::default();
let mut t_489: Arc<str> = Arc::<str>::from("");
let mut t_490: Arc<str> = Arc::<str>::from("");
let mut t_491: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_492: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_493: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_494: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_495: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_496: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_497: Arc<Vec<Tstrata_types_LedgerPeriod>> = Arc::new(Vec::new());
let mut t_514: Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstrata_types_LedgerPeriodTotal> = (Arc::new(|_p0: Tstrata_types_LedgerPeriod| -> Tstrata_types_LedgerPeriodTotal { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstrata_types_LedgerPeriodTotal>);
let mut t_515: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut t_516: u64 = 0u64;
let mut t_517: u64 = 0u64;
let mut x_519: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut t_520: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_521: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_522: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut v_523: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_524: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut v_525: Tstrata_types_LedgerExpiry = Tstrata_types_LedgerExpiry::__nm_zero();
let mut v_526: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_527: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut v_528: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_529: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_530: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_531: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_532: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_533: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut x_534: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut t_535: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_536: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_537: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut x_538: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_539: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_540: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_541: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_542: u64 = 0u64;
let mut x_543: Arc<str> = Arc::<str>::from("");
let mut t_544: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_545: Arc<str> = Arc::<str>::from("");
let mut t_546: Arc<str> = Arc::<str>::from("");
let mut t_547: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_548: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_549: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_550: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_551: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_552: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_553: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_554: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut x_555: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut x_556: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_557: u64 = 0u64;
let mut t_558: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_559: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_560: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_561: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_562: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_563: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_564: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_565: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_566: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_567: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_568: Arc<str> = Arc::<str>::from("");
let mut x_569: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_570: Big = Big::default();
let mut t_571: Arc<str> = Arc::<str>::from("");
let mut t_572: Arc<str> = Arc::<str>::from("");
let mut t_573: Arc<str> = Arc::<str>::from("");
let mut t_574: Big = Big::default();
let mut t_575: Arc<str> = Arc::<str>::from("");
let mut t_576: Arc<str> = Arc::<str>::from("");
let mut t_577: Arc<str> = Arc::<str>::from("");
let mut t_578: Big = Big::default();
let mut t_579: Arc<str> = Arc::<str>::from("");
let mut t_580: Arc<str> = Arc::<str>::from("");
let mut t_581: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_582: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_583: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_584: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_585: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_586: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_587: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_588: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_589: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_590: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_591: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_592: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_593: Tstrata_types_LedgerPostingResult = Tstrata_types_LedgerPostingResult::__nm_zero();
let mut t_594: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut v_595: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_596: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_597: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_598: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_599: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_600: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_601: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_602: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_603: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_604: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_605: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_606: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut r_607: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_608: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_609: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_610: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_611: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_612: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_613: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_614: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_615: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_616: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_617: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_618: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_619: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_620: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_621: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_622: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_1, Arc::<str>::from("tenant:exists"), Arc::<str>::from("no such tenant"));
r_622 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = a2.f_6.clone();
x_5 = k_strata_kernel_ledger_scope_text_dc8db58d(t_4);
t_6 = a2.f_2.clone();
x_7 = t_6.f_0.clone();
x_8 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_9 = v_3.f_5.clone();
t_10 = a2.f_1.clone();
t_11 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_9, t_10);
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
t_13 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_14 = a2.f_1.clone();
t_15 = t_14.f_0.clone();
t_16 = __nm_cat(&*(Arc::<str>::from("the tenant declares no ledger unit ")), &*(t_15));
t_17 = k_strata_kernel_ledger_refused_831dfb7b_u(x_8, t_13, Arc::<str>::from("ledger:unknown-unit"), t_16);
r_621 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_17)) };
} else {
t_18 = a2.f_1.clone();
t_19 = t_18.f_0.clone();
t_20 = __nm_cat(&*(Arc::<str>::from("unit ")), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(" is declared")));
t_22 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:unit"), t_21);
x_23 = { let mut __t = x_8; let __v = t_22; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_24 = a2.f_0.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_27 = v_3.f_6.clone();
t_28 = k_std_map_has_364f4ccb_u(t_26, t_27, v_25.clone());
t_29 = ((t_28) ^ (1u8));
if (t_29) != 0 {
t_30 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_31 = v_25.f_0.clone();
t_32 = __nm_cat(&*(Arc::<str>::from("the tenant has no principal ")), &*(t_31));
t_33 = k_strata_kernel_ledger_refused_831dfb7b_u(x_23.clone(), t_30, Arc::<str>::from("ledger:unknown-owner"), t_32);
r_34 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_33)) };
} else {
r_34 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_44 = r_34;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_35 = __f0.clone();
t_36 = v_3.f_5.clone();
t_37 = k_strata_kernel_ledger_pool_declared_83f7135b_u(t_36, v_35.clone());
t_38 = ((t_37) ^ (1u8));
if (t_38) != 0 {
t_39 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_40 = v_35.f_0.clone();
t_41 = __nm_cat(&*(Arc::<str>::from("the tenant declares no ledger pool ")), &*(t_40));
t_42 = k_strata_kernel_ledger_refused_831dfb7b_u(x_23.clone(), t_39, Arc::<str>::from("ledger:unknown-owner"), t_41);
r_43 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_42)) };
} else {
r_43 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
{ let __nm_s = x_45;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_46 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:owner"), Arc::<str>::from("the owner exists"));
x_47 = { let mut __t = x_23; let __v = t_46; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_48 = a2.f_0.clone();
{ let __nm_s = t_48;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_49 = __f0.clone();
t_50 = a4.f_1.clone();
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_67 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_67 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_51 = __f0.clone();
t_52 = a2.f_4.clone();
t_53 = __nm_seq(&*(t_52), &*(Arc::<str>::from("adjust")));
t_54 = a2.f_4.clone();
t_55 = __nm_seq(&*(t_54), &*(Arc::<str>::from("reverse")));
t_56 = ((t_53) | (t_55));
t_57 = k_strata_types_PrincipalId_eq_f32e258b_u(v_49, v_51.clone());
t_58 = ((t_56) & (t_57));
if (t_58) != 0 {
t_59 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C25) };
t_60 = v_51.f_0.clone();
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(" does not post an ")));
t_62 = a2.f_4.clone();
t_63 = __nm_cat(&*(t_61), &*(t_62));
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" to their own account")));
t_65 = k_strata_kernel_ledger_refused_831dfb7b_u(x_47.clone(), t_59, Arc::<str>::from("ledger:self_action"), t_64);
r_66 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_65)) };
} else {
r_66 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_67 = r_66;
}
_ => {
__nm_trap();
}
}
}
r_69 = r_67;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_68 = __f0.clone();
r_69 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
_ => {
__nm_trap();
}
}
}
x_70 = r_69;
{ let __nm_s = x_70;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_71 = a2.f_0.clone();
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_72 = __f0.clone();
t_73 = a4.f_1.clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_79 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_79 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_74 = __f0.clone();
t_75 = a2.f_4.clone();
t_76 = __nm_seq(&*(t_75), &*(Arc::<str>::from("adjust")));
t_77 = a2.f_4.clone();
t_78 = __nm_seq(&*(t_77), &*(Arc::<str>::from("reverse")));
r_79 = ((t_76) | (t_78));
}
_ => {
__nm_trap();
}
}
}
r_81 = r_79;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_80 = __f0.clone();
r_81 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_81) != 0 {
t_82 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:self_action"), Arc::<str>::from("the actor does not correct their own account"));
r_83 = { let mut __t = x_47; let __v = t_82; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
} else {
r_83 = x_47;
}
x_84 = r_83;
t_85 = (((x_7) == ((0u64 as i64))) as u8);
t_86 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_87 = __nm_bofs(((t_86) as i128));
t_88 = __nm_bofs(((x_7) as i128));
t_89 = __nm_blt(t_87, t_88);
t_90 = __nm_bofs(((x_7) as i128));
t_91 = Big::S(0i64);
t_92 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_93 = __nm_bofs(((t_92) as i128));
t_94 = __nm_bsub(t_91, t_93);
t_95 = __nm_blt(t_90, t_94);
t_96 = ((t_89) | (t_95));
t_97 = ((t_85) | (t_96));
if (t_97) != 0 {
t_98 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_99 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_100 = __nm_bofs(((t_99) as i128));
t_101 = __nm_bdec(t_100);
t_102 = __nm_cat(&*(Arc::<str>::from("an amount is a whole number from -")), &*(t_101));
t_103 = __nm_cat(&*(t_102), &*(Arc::<str>::from(" to ")));
t_104 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_105 = __nm_bofs(((t_104) as i128));
t_106 = __nm_bdec(t_105);
t_107 = __nm_cat(&*(t_103), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(" other than 0, not ")));
t_109 = __nm_bofs(((x_7) as i128));
t_110 = __nm_bdec(t_109);
t_111 = __nm_cat(&*(t_108), &*(t_110));
t_112 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_98, Arc::<str>::from("ledger:invalid-amount"), t_111);
r_616 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_112)) };
} else {
t_113 = a2.f_3.clone();
t_114 = __nm_seq(&*(t_113), &*(Arc::<str>::from("")));
t_115 = k_strata_kernel_limits_MAX_LEDGER_KEY_BYTE_4c59122c(0u8);
t_116 = a2.f_3.clone();
t_117 = __nm_bofu(((__nm_sblen(&*(t_116))) as u128));
t_118 = __nm_blt(t_115, t_117);
t_119 = ((t_114) | (t_118));
if (t_119) != 0 {
t_120 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_121 = k_strata_kernel_limits_MAX_LEDGER_KEY_BYTE_4c59122c(0u8);
t_122 = __nm_bdec(t_121);
t_123 = __nm_cat(&*(Arc::<str>::from("an idempotency key is 1 to ")), &*(t_122));
t_124 = __nm_cat(&*(t_123), &*(Arc::<str>::from(" bytes")));
t_125 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_120, Arc::<str>::from("ledger:invalid-key"), t_124);
r_615 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_125)) };
} else {
t_126 = a2.f_3.clone();
t_127 = k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23(0u8);
t_128 = k_std_str_starts_with_27c40306_u(t_126, t_127);
if (t_128) != 0 {
t_129 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_130 = k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23(0u8);
t_131 = __nm_cat(&*(Arc::<str>::from("the key prefix ")), &*(t_130));
t_132 = __nm_cat(&*(t_131), &*(Arc::<str>::from(" belongs to the expiry of credits")));
t_133 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_129, Arc::<str>::from("ledger:invalid-key"), t_132);
r_614 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_133)) };
} else {
t_134 = k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(0u8);
t_135 = a2.f_4.clone();
t_136 = __nm_bofu(((__nm_sblen(&*(t_135))) as u128));
t_137 = __nm_blt(t_134, t_136);
if (t_137) != 0 {
t_138 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_139 = k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(0u8);
t_140 = __nm_bdec(t_139);
t_141 = __nm_cat(&*(Arc::<str>::from("a reason is at most ")), &*(t_140));
t_142 = __nm_cat(&*(t_141), &*(Arc::<str>::from(" bytes")));
t_143 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_138, Arc::<str>::from("ledger:invalid-reason"), t_142);
r_613 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_143)) };
} else {
t_144 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_145 = __nm_bofu(((__nm_sblen(&*(x_5.clone()))) as u128));
t_146 = __nm_blt(t_144, t_145);
if (t_146) != 0 {
t_147 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_148 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_149 = __nm_bdec(t_148);
t_150 = __nm_cat(&*(Arc::<str>::from("a scope is at most ")), &*(t_149));
t_151 = __nm_cat(&*(t_150), &*(Arc::<str>::from(" bytes")));
t_152 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_147, Arc::<str>::from("ledger:invalid-scope"), t_151);
r_612 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_152)) };
} else {
t_153 = v_3.f_0.clone();
t_154 = a2.f_0.clone();
t_155 = a2.f_1.clone();
x_156 = k_strata_kernel_ledger_account_id_baae09fe_u(t_153, t_154, t_155, x_5.clone());
t_157 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
t_158 = t_157;
t_160 = 0u64;
t_161 = (a1.len() as u64);
'l_L_162: loop {
__nm_tick("strata.kernel.ledger.post_in");
if ((((t_160) >= (t_161)) as u8)) != 0 {
break 'l_L_162;
} else {
}
t_159 = a1[__nm_ix(t_160)].clone();
{ let __nm_s = t_159;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_163 = __f0.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_164 = __f0.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_165 = __f0.clone();
v_166 = __f1.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_167 = __f0.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_170 = __f0.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_171 = __f0.clone();
v_172 = __f1.clone();
v_173 = __f2.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_174 = __f0.clone();
v_175 = __f1.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_176 = __f0.clone();
{ let __nm_s = v_176;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDelta::C0(__f0) => {
v_177 = __f0.clone();
t_178 = v_177.f_0.clone();
t_179 = k_strata_types_LedgerAccountId_eq_9271b7db_u(t_178, x_156.clone());
if (t_179) != 0 {
r_180 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(v_177)) };
} else {
r_180 = t_158;
}
r_186 = r_180;
}
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
v_181 = __f0.clone();
r_186 = t_158;
}
__nm_Tstrata_types_LedgerDelta::C2(__f0) => {
v_182 = __f0.clone();
r_186 = t_158;
}
__nm_Tstrata_types_LedgerDelta::C3(__f0, __f1, __f2) => {
v_183 = __f0.clone();
v_184 = __f1.clone();
v_185 = __f2.clone();
r_186 = t_158;
}
_ => {
__nm_trap();
}
}
}
r_188 = r_186;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_187 = __f0.clone();
r_188 = t_158;
}
_ => {
__nm_trap();
}
}
}
t_158 = r_188;
t_160 = (t_160).wrapping_add(1u64);
}
x_189 = t_158;
{ let __nm_s = x_189;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_190 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_156.clone())) };
t_191 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0.clone(), t_190);
{ let __nm_s = t_191;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_192 = __f0.clone();
t_193 = k_strata_kernel_ledger_header_1054e0dd_u(v_3.clone(), x_156.clone());
r_195 = Tstrata_types_Result_480696e4 { v: Arc::new(__nm_Tstrata_types_Result_480696e4::C0(t_193)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_194 = __f0.clone();
r_195 = Tstrata_types_Result_480696e4 { v: Arc::new(__nm_Tstrata_types_Result_480696e4::C1(v_194)) };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_195;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_196 = __f0.clone();
t_197 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(v_196)) };
r_198 = Tstrata_types_Result_480696e4 { v: Arc::new(__nm_Tstrata_types_Result_480696e4::C0(t_197)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_198;
match &*__nm_s.v {
__nm_Tstrata_types_Result_480696e4::C0(__f0) => {
v_199 = __f0.clone();
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_200 = Tstd_Option_3b8476c3 { v: Arc::new(__nm_Tstd_Option_3b8476c3::C0) };
r_323 = Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C0(t_200)) };
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_201 = __f0.clone();
t_202 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
t_203 = t_202;
t_205 = 0u64;
t_206 = (a1.len() as u64);
'l_L_207: loop {
__nm_tick("strata.kernel.ledger.post_in");
if ((((t_205) >= (t_206)) as u8)) != 0 {
break 'l_L_207;
} else {
}
t_204 = a1[__nm_ix(t_205)].clone();
{ let __nm_s = t_203.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
{ let __nm_s = t_204;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_208 = __f0.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_209 = __f0.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_210 = __f0.clone();
v_211 = __f1.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_212 = __f0.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_213 = __f0.clone();
v_214 = __f1.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_215 = __f0.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_216 = __f0.clone();
v_217 = __f1.clone();
v_218 = __f2.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_219 = __f0.clone();
v_220 = __f1.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_221 = __f0.clone();
{ let __nm_s = v_221;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDelta::C0(__f0) => {
v_222 = __f0.clone();
r_235 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
v_223 = __f0.clone();
t_224 = v_223.f_0.clone();
t_225 = k_strata_types_LedgerAccountId_eq_9271b7db_u(t_224, x_156.clone());
t_226 = v_223.f_3.clone();
t_227 = a2.f_3.clone();
t_228 = __nm_seq(&*(t_226), &*(t_227));
t_229 = ((t_225) & (t_228));
if (t_229) != 0 {
r_230 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(v_223)) };
} else {
r_230 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
r_235 = r_230;
}
__nm_Tstrata_types_LedgerDelta::C2(__f0) => {
v_231 = __f0.clone();
r_235 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_LedgerDelta::C3(__f0, __f1, __f2) => {
v_232 = __f0.clone();
v_233 = __f1.clone();
v_234 = __f2.clone();
r_235 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
_ => {
__nm_trap();
}
}
}
r_237 = r_235;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_236 = __f0.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
_ => {
__nm_trap();
}
}
}
r_239 = r_237;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_238 = __f0.clone();
r_239 = t_203;
}
_ => {
__nm_trap();
}
}
}
t_203 = r_239;
t_205 = (t_205).wrapping_add(1u64);
}
{ let __nm_s = t_203;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_240 = v_201.f_5.clone();
t_241 = (((0u64) < (t_240)) as u8);
if (t_241) != 0 {
t_242 = a2.f_3.clone();
t_243 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C1(x_156.clone(), t_242)) };
t_244 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0.clone(), t_243);
{ let __nm_s = t_244;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_245 = __f0.clone();
t_246 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_3.clone(), x_156.clone());
t_247 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
t_248 = t_247;
t_250 = 0u64;
t_251 = (t_246.len() as u64);
'l_L_252: loop {
__nm_tick("strata.kernel.ledger.post_in");
if ((((t_250) >= (t_251)) as u8)) != 0 {
break 'l_L_252;
} else {
}
t_249 = t_246[__nm_ix(t_250)].clone();
{ let __nm_s = t_248.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_253 = t_249.f_3.clone();
t_254 = a2.f_3.clone();
t_255 = __nm_seq(&*(t_253), &*(t_254));
if (t_255) != 0 {
r_256 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(t_249)) };
} else {
r_256 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
r_258 = r_256;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_257 = __f0.clone();
r_258 = t_248;
}
_ => {
__nm_trap();
}
}
}
t_248 = r_258;
t_250 = (t_250).wrapping_add(1u64);
}
r_260 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C0(t_248)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_259 = __f0.clone();
r_260 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C1(v_259)) };
}
_ => {
__nm_trap();
}
}
}
r_262 = r_260;
} else {
t_261 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
r_262 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C0(t_261)) };
}
r_265 = r_262;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_263 = __f0.clone();
t_264 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(v_263)) };
r_265 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C0(t_264)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_265;
match &*__nm_s.v {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
v_266 = __f0.clone();
{ let __nm_s = v_266;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_267 = Tstd_Option_3b8476c3 { v: Arc::new(__nm_Tstd_Option_3b8476c3::C0) };
r_320 = Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C0(t_267)) };
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_268 = __f0.clone();
t_269 = v_268.f_2.clone();
t_270 = a2.f_2.clone();
t_271 = k_strata_types_LedgerAmount_eq_b318c94e_u(t_269, t_270);
t_272 = v_268.f_4.clone();
t_273 = a2.f_4.clone();
t_274 = __nm_seq(&*(t_272), &*(t_273));
t_275 = v_268.f_7.clone();
{ let __nm_s = t_275;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
t_276 = a2.f_5.clone();
{ let __nm_s = t_276;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_278 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_277 = __f0.clone();
r_278 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_283 = r_278;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_279 = __f0.clone();
t_280 = a2.f_5.clone();
{ let __nm_s = t_280;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_282 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_281 = __f0.clone();
r_282 = (((v_279) == (v_281)) as u8);
}
_ => {
__nm_trap();
}
}
}
r_283 = r_282;
}
_ => {
__nm_trap();
}
}
}
t_284 = v_268.f_8.clone();
{ let __nm_s = t_284;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_286 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_285 = __f0.clone();
r_286 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_290 = r_286;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_287 = __f0.clone();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_289 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_288 = __f0.clone();
r_289 = __nm_seq(&*(v_287), &*(v_288));
}
_ => {
__nm_trap();
}
}
}
r_290 = r_289;
}
_ => {
__nm_trap();
}
}
}
t_291 = ((r_283) & (r_290));
t_292 = ((t_274) & (t_291));
t_293 = ((t_271) & (t_292));
if (t_293) != 0 {
t_294 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_295 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_296 = k_strata_kernel_ledger_balance_of_39f03729(v_201);
t_297 = Tstrata_types_LedgerPostingResult { f_0: v_268.clone(), f_1: t_296, f_2: 1u8 };
t_298 = a2.f_3.clone();
t_299 = __nm_cat(&*(Arc::<str>::from("key ")), &*(t_298));
t_300 = __nm_cat(&*(t_299), &*(Arc::<str>::from(" was recorded as entry ")));
t_301 = v_268.f_1.clone();
t_302 = __nm_bofu(((t_301) as u128));
t_303 = __nm_bdec(t_302);
t_304 = __nm_cat(&*(t_300), &*(t_303));
t_305 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:idempotency"), t_304);
t_306 = { let mut __t = x_84.clone(); let __v = t_305; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_307 = Tstrata_kernel_ledger_Posted { f_0: t_294, f_1: t_295, f_2: t_297, f_3: t_306 };
t_308 = Tstd_Option_3b8476c3 { v: Arc::new(__nm_Tstd_Option_3b8476c3::C1(t_307)) };
r_319 = Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C0(t_308)) };
} else {
t_309 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
t_310 = a2.f_3.clone();
t_311 = __nm_cat(&*(Arc::<str>::from("key ")), &*(t_310));
t_312 = __nm_cat(&*(t_311), &*(Arc::<str>::from(" was recorded as entry ")));
t_313 = v_268.f_1.clone();
t_314 = __nm_bofu(((t_313) as u128));
t_315 = __nm_bdec(t_314);
t_316 = __nm_cat(&*(t_312), &*(t_315));
t_317 = __nm_cat(&*(t_316), &*(Arc::<str>::from(" with another amount, reason or correction")));
t_318 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84.clone(), t_309, Arc::<str>::from("ledger:idempotency-mismatch"), t_317);
r_319 = Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C1(t_318)) };
}
r_320 = r_319;
}
_ => {
__nm_trap();
}
}
}
r_322 = r_320;
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
v_321 = __f0.clone();
r_322 = Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C1(v_321)) };
}
_ => {
__nm_trap();
}
}
}
r_323 = r_322;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_323;
match &*__nm_s.v {
__nm_Tstrata_types_Result_edcafb61::C0(__f0) => {
v_324 = __f0.clone();
{ let __nm_s = v_324;
match &*__nm_s.v {
__nm_Tstd_Option_3b8476c3::C0 => {
t_325 = a2.f_3.clone();
t_326 = __nm_cat(&*(Arc::<str>::from("key ")), &*(t_325));
t_327 = __nm_cat(&*(t_326), &*(Arc::<str>::from(" is new")));
t_328 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:idempotency"), t_327);
x_329 = { let mut __t = x_84; let __v = t_328; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_332 = (0u64 as i64);
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_330 = __f0.clone();
t_331 = v_330.f_4.clone();
r_332 = t_331.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
x_333 = r_332;
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_335 = 0u64;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_334 = __f0.clone();
r_335 = v_334.f_5.clone();
}
_ => {
__nm_trap();
}
}
}
x_336 = r_335;
t_337 = a2.f_5.clone();
{ let __nm_s = t_337;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_348 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_338 = __f0.clone();
t_339 = (((v_338) == (0u64)) as u8);
t_340 = (((x_336) < (v_338)) as u8);
t_341 = ((t_339) | (t_340));
if (t_341) != 0 {
t_342 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_343 = __nm_bofu(((v_338) as u128));
t_344 = __nm_bdec(t_343);
t_345 = __nm_cat(&*(Arc::<str>::from("the account holds no entry ")), &*(t_344));
t_346 = k_strata_kernel_ledger_refused_831dfb7b_u(x_329.clone(), t_342, Arc::<str>::from("ledger:bad-correction"), t_345);
r_347 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_346)) };
} else {
r_347 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_348 = r_347;
}
_ => {
__nm_trap();
}
}
}
x_349 = r_348;
{ let __nm_s = x_349;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_350 = __nm_bofs(((x_333) as i128));
t_351 = __nm_bofs(((x_7) as i128));
x_352 = __nm_badd(t_350, t_351);
t_353 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_354 = __nm_bofs(((t_353) as i128));
t_355 = __nm_blt(t_354, x_352.clone());
t_356 = Big::S(0i64);
t_357 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_358 = __nm_bofs(((t_357) as i128));
t_359 = __nm_bsub(t_356, t_358);
t_360 = __nm_blt(x_352.clone(), t_359);
t_361 = ((t_355) | (t_360));
if (t_361) != 0 {
t_362 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_363 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_364 = __nm_bofs(((t_363) as i128));
t_365 = __nm_bdec(t_364);
t_366 = __nm_cat(&*(Arc::<str>::from("the balance after the posting would be outside -")), &*(t_365));
t_367 = __nm_cat(&*(t_366), &*(Arc::<str>::from(" to ")));
t_368 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_369 = __nm_bofs(((t_368) as i128));
t_370 = __nm_bdec(t_369);
t_371 = __nm_cat(&*(t_367), &*(t_370));
t_372 = k_strata_kernel_ledger_refused_831dfb7b_u(x_329, t_362, Arc::<str>::from("ledger:invalid-amount"), t_371);
r_603 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_372)) };
} else {
if (((__nm_blt(x_352.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_352.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.post_in", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_373 = ((__nm_btos(x_352)) as i64);
t_374 = a2.f_0.clone();
t_375 = a2.f_1.clone();
t_376 = k_strata_kernel_ledger_scope_value_6b18bec3(x_5.clone());
t_377 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(t_374, t_375, t_376)) };
t_378 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_377);
{ let __nm_s = t_378;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_379 = __f0.clone();
t_380 = v_3.f_5.clone();
t_381 = a2.f_0.clone();
t_382 = a2.f_1.clone();
t_383 = k_strata_kernel_ledger_account_limit_3c970318_u(v_3.clone(), t_381, t_382, x_5.clone());
t_384 = a2.f_1.clone();
x_385 = k_strata_kernel_ledger_limits_of_63a1b83b_u(t_380, t_383, t_384);
t_386 = x_385.f_0.clone();
{ let __nm_s = t_386;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_412 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(x_329)) };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_387 = __f0.clone();
t_388 = (((x_373) < (v_387)) as u8);
t_389 = (((x_333) < (v_387)) as u8);
t_390 = (((x_7) > ((0u64 as i64))) as u8);
t_391 = ((t_389) & (t_390));
t_392 = ((t_391) ^ (1u8));
t_393 = ((t_388) & (t_392));
if (t_393) != 0 {
t_394 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_395 = __nm_bofs(((x_373) as i128));
t_396 = __nm_bdec(t_395);
t_397 = __nm_cat(&*(Arc::<str>::from("the balance ")), &*(t_396));
t_398 = __nm_cat(&*(t_397), &*(Arc::<str>::from(" would be below the floor ")));
t_399 = __nm_bofs(((v_387) as i128));
t_400 = __nm_bdec(t_399);
t_401 = __nm_cat(&*(t_398), &*(t_400));
t_402 = k_strata_kernel_ledger_refused_831dfb7b_u(x_329, t_394, Arc::<str>::from("ledger:below-floor"), t_401);
r_411 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_402)) };
} else {
t_403 = __nm_bofs(((x_373) as i128));
t_404 = __nm_bdec(t_403);
t_405 = __nm_cat(&*(t_404), &*(Arc::<str>::from(" against floor ")));
t_406 = __nm_bofs(((v_387) as i128));
t_407 = __nm_bdec(t_406);
t_408 = __nm_cat(&*(t_405), &*(t_407));
t_409 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:floor"), t_408);
t_410 = { let mut __t = x_329; let __v = t_409; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
r_411 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_410)) };
}
r_412 = r_411;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_412;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_413 = __f0.clone();
t_414 = x_385.f_1.clone();
{ let __nm_s = t_414;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_440 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(v_413)) };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_415 = __f0.clone();
t_416 = (((x_373) > (v_415)) as u8);
t_417 = (((x_333) > (v_415)) as u8);
t_418 = (((x_7) < ((0u64 as i64))) as u8);
t_419 = ((t_417) & (t_418));
t_420 = ((t_419) ^ (1u8));
t_421 = ((t_416) & (t_420));
if (t_421) != 0 {
t_422 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_423 = __nm_bofs(((x_373) as i128));
t_424 = __nm_bdec(t_423);
t_425 = __nm_cat(&*(Arc::<str>::from("the balance ")), &*(t_424));
t_426 = __nm_cat(&*(t_425), &*(Arc::<str>::from(" would be above the cap ")));
t_427 = __nm_bofs(((v_415) as i128));
t_428 = __nm_bdec(t_427);
t_429 = __nm_cat(&*(t_426), &*(t_428));
t_430 = k_strata_kernel_ledger_refused_831dfb7b_u(v_413, t_422, Arc::<str>::from("ledger:above-cap"), t_429);
r_439 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_430)) };
} else {
t_431 = __nm_bofs(((x_373) as i128));
t_432 = __nm_bdec(t_431);
t_433 = __nm_cat(&*(t_432), &*(Arc::<str>::from(" against cap ")));
t_434 = __nm_bofs(((v_415) as i128));
t_435 = __nm_bdec(t_434);
t_436 = __nm_cat(&*(t_433), &*(t_435));
t_437 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:cap"), t_436);
t_438 = { let mut __t = v_413; let __v = t_437; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
r_439 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_438)) };
}
r_440 = r_439;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_440;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_441 = __f0.clone();
t_442 = (((x_7) > ((0u64 as i64))) as u8);
t_443 = x_385.f_3.clone();
t_444 = a2.f_5.clone();
{ let __nm_s = t_444;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_446 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_445 = __f0.clone();
r_446 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_447 = ((t_443) & (r_446));
t_448 = ((t_447) ^ (1u8));
x_449 = ((t_442) & (t_448));
t_450 = x_385.f_2.clone();
{ let __nm_s = t_450;
match &*__nm_s.v {
__nm_Tstd_Option_f4e579db::C0 => {
r_495 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(v_441)) };
}
__nm_Tstd_Option_f4e579db::C1(__f0) => {
v_451 = __f0.clone();
if (x_449) != 0 {
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_455 = 0u64;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_452 = __f0.clone();
t_453 = v_451.f_1.clone();
t_454 = a4.f_3.clone();
r_455 = k_strata_kernel_ledger_credits_in_7f81ee2b_u(v_452, t_453, t_454);
}
_ => {
__nm_trap();
}
}
}
x_456 = r_455;
t_457 = __nm_bofu(((x_456) as u128));
t_458 = __nm_bofs(((x_7) as i128));
x_459 = __nm_badd(t_457, t_458);
t_460 = __nm_blit("18446744073709551615");
t_461 = __nm_blt(t_460, x_459.clone());
if (t_461) != 0 {
r_462 = __nm_blit("18446744073709551615");
} else {
r_462 = x_459;
}
if (((__nm_blt(r_462.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), r_462.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.post_in", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_463 = ((__nm_btos(r_462)) as u64);
t_464 = v_451.f_0.clone();
t_465 = (((t_464) < (x_463)) as u8);
if (t_465) != 0 {
t_466 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_467 = v_451.f_1.clone();
{ let __nm_s = t_467;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_468 = Arc::<str>::from("hour");
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_468 = Arc::<str>::from("day");
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_468 = Arc::<str>::from("week");
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_468 = Arc::<str>::from("month");
}
_ => {
__nm_trap();
}
}
}
t_469 = __nm_cat(&*(Arc::<str>::from("the credits of this ")), &*(r_468));
t_470 = __nm_cat(&*(t_469), &*(Arc::<str>::from(" would be ")));
t_471 = __nm_bofu(((x_463) as u128));
t_472 = __nm_bdec(t_471);
t_473 = __nm_cat(&*(t_470), &*(t_472));
t_474 = __nm_cat(&*(t_473), &*(Arc::<str>::from(", above the cap per period ")));
t_475 = v_451.f_0.clone();
t_476 = __nm_bofu(((t_475) as u128));
t_477 = __nm_bdec(t_476);
t_478 = __nm_cat(&*(t_474), &*(t_477));
t_479 = k_strata_kernel_ledger_refused_831dfb7b_u(v_441, t_466, Arc::<str>::from("ledger:above-period-cap"), t_478);
r_493 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_479)) };
} else {
t_480 = __nm_bofu(((x_463) as u128));
t_481 = __nm_bdec(t_480);
t_482 = __nm_cat(&*(t_481), &*(Arc::<str>::from(" credits this ")));
t_483 = v_451.f_1.clone();
{ let __nm_s = t_483;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_484 = Arc::<str>::from("hour");
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_484 = Arc::<str>::from("day");
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_484 = Arc::<str>::from("week");
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_484 = Arc::<str>::from("month");
}
_ => {
__nm_trap();
}
}
}
t_485 = __nm_cat(&*(t_482), &*(r_484));
t_486 = __nm_cat(&*(t_485), &*(Arc::<str>::from(" against ")));
t_487 = v_451.f_0.clone();
t_488 = __nm_bofu(((t_487) as u128));
t_489 = __nm_bdec(t_488);
t_490 = __nm_cat(&*(t_486), &*(t_489));
t_491 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:period-cap"), t_490);
t_492 = { let mut __t = v_441; let __v = t_491; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
r_493 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_492)) };
}
r_494 = r_493;
} else {
r_494 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(v_441)) };
}
r_495 = r_494;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_495;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_496 = __f0.clone();
t_497 = k_strata_kernel_ledger_PERIODS_00c6ec1a(0u8);
t_514 = { let __c0 = v_199.clone(); let __c1 = a4.f_3.clone(); let __c2 = x_449; let __c3 = x_7; (Arc::new(move |_a0: Tstrata_types_LedgerPeriod| -> Tstrata_types_LedgerPeriodTotal { k_strata_kernel_ledger_post_in_4e9ada9d_u_l_498(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstrata_types_LedgerPeriodTotal>) };
t_515 = Arc::new(Vec::<Tstrata_types_LedgerPeriodTotal>::new());
t_516 = 0u64;
t_517 = (t_497.len() as u64);
'l_L_518: loop {
__nm_tick("strata.kernel.ledger.post_in");
if ((((t_516) >= (t_517)) as u8)) != 0 {
break 'l_L_518;
} else {
}
{ let __v = (&*(t_514.clone()))(t_497[__nm_ix(t_516)].clone()); __nm_push("strata.kernel.ledger.post_in", &mut t_515, __v); }
t_516 = (t_516).wrapping_add(1u64);
}
x_519 = t_515;
t_520 = v_3.f_5.clone();
t_521 = a2.f_1.clone();
t_522 = k_strata_kernel_ledger_expiry_expiry_of_37085838_u(t_520, t_521);
{ let __nm_s = t_522;
match &*__nm_s.v {
__nm_Tstd_Option_28ed1865::C0 => {
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_524 = Tstd_Option_3b775134 { v: Arc::new(__nm_Tstd_Option_3b775134::C0) };
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_523 = __f0.clone();
r_524 = v_523.f_8.clone();
}
_ => {
__nm_trap();
}
}
}
r_533 = r_524;
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
v_525 = __f0.clone();
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_530 = Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_526 = __f0.clone();
t_527 = v_526.f_8.clone();
{ let __nm_s = t_527;
match &*__nm_s.v {
__nm_Tstd_Option_3b775134::C0 => {
r_529 = Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
v_528 = __f0.clone();
r_529 = v_528;
}
_ => {
__nm_trap();
}
}
}
r_530 = r_529;
}
_ => {
__nm_trap();
}
}
}
t_531 = a4.f_3.clone();
t_532 = k_strata_kernel_ledger_expiry_apply_entry_6c429075_u(r_530, x_333, x_7, t_531, v_525);
r_533 = k_strata_kernel_ledger_expiry_header_bucke_48b95898(t_532);
}
_ => {
__nm_trap();
}
}
}
x_534 = r_533;
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_535 = a2.f_0.clone();
r_537 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(t_535)) };
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_536 = __f0.clone();
r_537 = v_536.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
x_538 = r_537;
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_540 = a4.f_3.clone();
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_539 = __f0.clone();
r_540 = v_539.f_6.clone();
}
_ => {
__nm_trap();
}
}
}
x_541 = r_540;
x_542 = (x_336).wrapping_add(1u64);
x_543 = k_strata_kernel_ledger_chain_previous_of_a6667eca_u(v_199, x_156.clone());
t_544 = a2.f_2.clone();
t_545 = a2.f_3.clone();
t_546 = a2.f_4.clone();
t_547 = a4.f_1.clone();
{ let __nm_s = t_547;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_549 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_549 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_548 = __f0.clone();
r_549 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_548)) };
}
_ => {
__nm_trap();
}
}
}
t_550 = a4.f_3.clone();
t_551 = a2.f_5.clone();
t_552 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_553 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_554 = Tstrata_types_LedgerEntry { f_0: x_156.clone(), f_1: x_542, f_2: t_544, f_3: t_545, f_4: t_546, f_5: r_549, f_6: t_550, f_7: t_551, f_8: a3, f_9: t_552, f_10: t_553 };
x_555 = k_strata_kernel_ledger_chain_seal_d53f28e4_u(t_554, x_543);
x_556 = x_555.f_10.clone();
x_557 = x_555.f_1.clone();
t_558 = a2.f_1.clone();
t_559 = k_strata_kernel_ledger_scope_value_6b18bec3(x_5.clone());
t_560 = Tstrata_types_LedgerAmount { f_0: x_373 };
x_561 = Tstrata_types_LedgerAccount { f_0: x_156.clone(), f_1: x_538, f_2: t_558, f_3: t_559, f_4: t_560, f_5: x_542, f_6: x_541, f_7: x_519, f_8: x_534, f_9: x_556 };
t_562 = a2.f_0.clone();
t_563 = a2.f_1.clone();
t_564 = k_strata_kernel_ledger_scope_value_6b18bec3(x_5);
t_565 = a2.f_2.clone();
t_566 = Tstrata_types_LedgerAmount { f_0: x_373 };
t_567 = Tstrata_types_LedgerAmount { f_0: x_333 };
t_568 = a2.f_4.clone();
x_569 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C8(x_156, t_562, t_563, t_564, t_565, t_566, t_567, x_557, t_568)) };
t_570 = __nm_bofu(((x_557) as u128));
t_571 = __nm_bdec(t_570);
t_572 = __nm_cat(&*(Arc::<str>::from("entry ")), &*(t_571));
t_573 = __nm_cat(&*(t_572), &*(Arc::<str>::from(" of the account, balance ")));
t_574 = __nm_bofs(((x_333) as i128));
t_575 = __nm_bdec(t_574);
t_576 = __nm_cat(&*(t_573), &*(t_575));
t_577 = __nm_cat(&*(t_576), &*(Arc::<str>::from(" to ")));
t_578 = __nm_bofs(((x_373) as i128));
t_579 = __nm_bdec(t_578);
t_580 = __nm_cat(&*(t_577), &*(t_579));
t_581 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:posted"), t_580);
x_582 = { let mut __t = v_496; let __v = t_581; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_583 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_584 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C0(x_561.clone())) };
t_585 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_584)) };
t_586 = { let mut __t = t_583; let __v = t_585; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_587 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C1(x_555.clone())) };
t_588 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_587)) };
t_589 = { let mut __t = t_586; let __v = t_588; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_590 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_591 = { let mut __t = t_590; let __v = x_569; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_592 = k_strata_kernel_ledger_balance_of_39f03729(x_561);
t_593 = Tstrata_types_LedgerPostingResult { f_0: x_555, f_1: t_592, f_2: 0u8 };
t_594 = Tstrata_kernel_ledger_Posted { f_0: t_589, f_1: t_591, f_2: t_593, f_3: x_582 };
r_596 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C0(t_594)) };
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_595 = __f0.clone();
r_596 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_595)) };
}
_ => {
__nm_trap();
}
}
}
r_598 = r_596;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_597 = __f0.clone();
r_598 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_597)) };
}
_ => {
__nm_trap();
}
}
}
r_600 = r_598;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_599 = __f0.clone();
r_600 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_599)) };
}
_ => {
__nm_trap();
}
}
}
r_602 = r_600;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_601 = __f0.clone();
r_602 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_601)) };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_602;
}
r_605 = r_603;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_604 = __f0.clone();
r_605 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_604)) };
}
_ => {
__nm_trap();
}
}
}
r_607 = r_605;
}
__nm_Tstd_Option_3b8476c3::C1(__f0) => {
v_606 = __f0.clone();
r_607 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C0(v_606)) };
}
_ => {
__nm_trap();
}
}
}
r_609 = r_607;
}
__nm_Tstrata_types_Result_edcafb61::C1(__f0) => {
v_608 = __f0.clone();
r_609 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_608)) };
}
_ => {
__nm_trap();
}
}
}
r_611 = r_609;
}
__nm_Tstrata_types_Result_480696e4::C1(__f0) => {
v_610 = __f0.clone();
r_611 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_610)) };
}
_ => {
__nm_trap();
}
}
}
r_612 = r_611;
}
r_613 = r_612;
}
r_614 = r_613;
}
r_615 = r_614;
}
r_616 = r_615;
}
r_618 = r_616;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_617 = __f0.clone();
r_618 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_617)) };
}
_ => {
__nm_trap();
}
}
}
r_620 = r_618;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_619 = __f0.clone();
r_620 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_619)) };
}
_ => {
__nm_trap();
}
}
}
r_621 = r_620;
}
r_622 = r_621;
}
_ => {
__nm_trap();
}
}
}
return r_622;
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerPostingRequest, mut a3: Arc<str>, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_5: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_6: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_7: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut x_9: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_10: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
let mut v_11: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_16: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut x_17: u64 = 0u64;
let mut x_18: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
let mut v_21: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_22: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut r_23: u8 = 0u8;
let mut t_24: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Big = Big::default();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_34: Big = Big::default();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_41: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_42: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_43: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_44: i64 = 0i64;
let mut t_45: i64 = 0i64;
let mut t_46: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_50: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_51: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_52: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_53: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut t_54: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_56: Tstrata_types_LedgerPostingResult = Tstrata_types_LedgerPostingResult::__nm_zero();
let mut t_57: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_59: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut v_60: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_61: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_62: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_63: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_64: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_65: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_66: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_67: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_68: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_1, Arc::<str>::from("tenant:exists"), Arc::<str>::from("no such tenant"));
r_68 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_0.clone();
t_5 = a2.f_0.clone();
t_6 = a2.f_1.clone();
t_7 = a2.f_6.clone();
t_8 = k_strata_kernel_ledger_scope_text_dc8db58d(t_7);
x_9 = k_strata_kernel_ledger_account_id_baae09fe_u(t_4, t_5, t_6, t_8);
t_10 = k_strata_kernel_ledger_entry_by_key_023798ef_u(a0.clone(), a1.clone(), x_9.clone(), a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
v_11 = __f0.clone();
{ let __nm_s = v_11;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_12 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_13 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_14 = __nm_cat(&*(Arc::<str>::from("the account holds no posting under the key ")), &*(a3));
t_15 = k_strata_kernel_ledger_refused_831dfb7b_u(t_12, t_13, Arc::<str>::from("ledger:no-such-posting"), t_14);
r_65 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_15)) };
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_16 = __f0.clone();
x_17 = v_16.f_1.clone();
x_18 = v_16.f_2.clone();
t_19 = a2.f_3.clone();
t_20 = k_strata_kernel_ledger_entry_by_key_023798ef_u(a0.clone(), a1.clone(), x_9, t_19);
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
v_21 = __f0.clone();
{ let __nm_s = v_21;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
r_23 = 0u8;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_22 = __f0.clone();
r_23 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_23) != 0 {
t_24 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_25 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_26 = __nm_cat(&*(Arc::<str>::from("the posting under the key ")), &*(a3));
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(" was reversed already (entry ")));
t_28 = __nm_bofu(((x_17) as u128));
t_29 = __nm_bdec(t_28);
t_30 = __nm_cat(&*(t_27), &*(t_29));
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(")")));
t_32 = k_strata_kernel_ledger_refused_831dfb7b_u(t_24, t_25, Arc::<str>::from("ledger:already-reversed"), t_31);
r_62 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_32)) };
} else {
t_33 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_34 = __nm_bofu(((x_17) as u128));
t_35 = __nm_bdec(t_34);
t_36 = __nm_cat(&*(Arc::<str>::from("entry ")), &*(t_35));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(" under the key ")));
t_38 = __nm_cat(&*(t_37), &*(a3));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(" is reversed once")));
t_40 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:reversal"), t_39);
x_41 = { let mut __t = t_33; let __v = t_40; __nm_push("strata.kernel.ledger.reverse_after", &mut __t, __v); __t };
t_42 = a2.f_0.clone();
t_43 = a2.f_1.clone();
t_44 = x_18.f_0.clone();
t_45 = ((0u64 as i64)).wrapping_sub(t_44);
t_46 = Tstrata_types_LedgerAmount { f_0: t_45 };
t_47 = a2.f_3.clone();
t_48 = a2.f_4.clone();
t_49 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_17)) };
t_50 = a2.f_6.clone();
t_51 = Tstrata_types_LedgerPostingRequest { f_0: t_42, f_1: t_43, f_2: t_46, f_3: t_47, f_4: t_48, f_5: t_49, f_6: t_50 };
t_52 = k_strata_kernel_ledger_post_after_999b81e7_u(a0, a1, t_51, a4);
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e2eba7b7::C0(__f0) => {
v_53 = __f0.clone();
t_54 = v_53.f_0.clone();
t_55 = v_53.f_1.clone();
t_56 = v_53.f_2.clone();
t_57 = v_53.f_3.clone();
t_58 = k_std_array_concat_a022c4f7_u(x_41, t_57);
t_59 = Tstrata_kernel_ledger_Posted { f_0: t_54, f_1: t_55, f_2: t_56, f_3: t_58 };
r_61 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C0(t_59)) };
}
__nm_Tstrata_types_Result_e2eba7b7::C1(__f0) => {
v_60 = __f0.clone();
r_61 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
r_64 = r_62;
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
v_63 = __f0.clone();
r_64 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_63)) };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
r_67 = r_65;
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
v_66 = __f0.clone();
r_67 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_66)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
return r_68;
}

pub fn k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger_max_transaction_legs");
}

pub fn k_strata_kernel_ledger_transaction_MAX_OPE_3c224c4a(mut a0: u8) -> Big {
return Big::S(128i64);
}

pub fn k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("transfer");
}

pub fn k_strata_kernel_ledger_transaction_approva_8343325b_u(mut a0: Tstrata_types_Principal, mut a1: Tstrata_types_PrincipalId, mut a2: Tstd_Option_1e1b3699) -> Tstd_Option_6699705b {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: u8 = 0u8;
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_3: u8 = 0u8;
let mut x_4: u8 = 0u8;
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_7: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_8: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_8 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_8 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_types_PrincipalId_eq_f32e258b_u(v_0.clone(), a1);
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_2 = __f0.clone();
r_3 = k_strata_types_PrincipalId_eq_f32e258b_u(v_2, v_0);
}
_ => {
__nm_trap();
}
}
}
x_4 = ((t_1) | (r_3));
if (x_4) != 0 {
t_5 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_6 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_5, Arc::<str>::from("ledger:self-approval"), Arc::<str>::from("a held transaction is not approved by its actor or by the person it was made for"));
r_7 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_6)) };
} else {
r_7 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerTransaction, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut x_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_21: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_22: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_30: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut v_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_33: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_34: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_1, Arc::<str>::from("tenant:exists"), Arc::<str>::from("no such tenant"));
r_34 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
x_5 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(t_4));
t_6 = a2.f_1.clone();
t_7 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_8 = k_strata_kernel_ledger_holds_d112e576_u(v_3, t_6, t_7);
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
t_10 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_11 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_12 = __nm_cat(&*(Arc::<str>::from("a posting needs the capability ")), &*(t_11));
t_13 = k_strata_kernel_intent_DomainError_new_996df661_u(t_10, t_12);
t_14 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_15 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_16 = __nm_cat(&*(Arc::<str>::from("does not hold ")), &*(t_15));
t_17 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_5, t_16);
t_18 = { let mut __t = t_14; let __v = t_17; __nm_push("strata.kernel.ledger_transaction.decide", &mut __t, __v); __t };
t_19 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_13, t_18);
r_33 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_19)) };
} else {
t_20 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
x_21 = k_strata_kernel_ledger_transaction_post_9fd77b34_u(a0, t_20, a1, a2);
{ let __nm_s = x_21;
match &*__nm_s.v {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
v_22 = __f0.clone();
t_23 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_24 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_25 = __nm_cat(&*(Arc::<str>::from("holds ")), &*(t_24));
t_26 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_5, t_25);
t_27 = { let mut __t = t_23; let __v = t_26; __nm_push("strata.kernel.ledger_transaction.decide", &mut __t, __v); __t };
t_28 = v_22.f_2.clone();
t_29 = k_std_array_concat_a022c4f7_u(t_27, t_28);
t_30 = Tstrata_kernel_ledger_Decided { f_2: t_29, ..v_22 };
r_32 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(t_30)) };
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
v_31 = __f0.clone();
r_32 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
}
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

pub fn k_strata_kernel_ledger_transaction_leg_key_a8ff8339_u(mut a0: Arc<str>, mut a1: Big) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = __nm_bdec(a1);
t_1 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_0));
return __nm_cat(&*(a0), &*(t_1));
}

pub fn k_strata_kernel_ledger_transaction_leg_req_5228a446_u(mut a0: Tstrata_types_LedgerTransaction, mut a1: Big) -> Tstrata_types_LedgerPostingRequest {
let mut t_0: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut r_3: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut x_6: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_7: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_9: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_14: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut r_15: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
t_0 = a0.f_4.clone();
x_1 = __nm_bofu((((t_0.len() as u64)) as u128));
t_2 = __nm_ble(x_1, a1.clone());
if (t_2) != 0 {
__nm_fail("strata.kernel.ledger_transaction.leg_request", &*(Arc::<str>::from("index out of bounds")));
r_15 = r_3;
} else {
t_4 = a0.f_4.clone();
t_5 = __nm_bofu((((t_4.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_5, a1.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.leg_request", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_6 = t_4[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_7 = x_6.f_0.clone();
t_8 = x_6.f_1.clone();
t_9 = x_6.f_2.clone();
t_10 = a0.f_1.clone();
t_11 = k_strata_kernel_ledger_transaction_leg_key_a8ff8339_u(t_10, a1);
t_12 = a0.f_2.clone();
t_13 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_14 = x_6.f_3.clone();
r_15 = Tstrata_types_LedgerPostingRequest { f_0: t_7, f_1: t_8, f_2: t_9, f_3: t_11, f_4: t_12, f_5: t_13, f_6: t_14 };
}
return r_15;
}

pub fn k_strata_kernel_ledger_transaction_max_leg_0f091deb(mut a0: Tstrata_types_TenantState) -> Big {
let mut x_0: Big = Big::default();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_3: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_4: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
let mut v_5: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_7: u8 = 0u8;
let mut v_8: i64 = 0i64;
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut r_11: Big = Big::default();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: i64 = 0i64;
let mut v_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_15: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_16: Big = Big::default();
let mut v_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_18: Big = Big::default();
x_0 = k_strata_kernel_limits_MAX_LEDGER_TRANSACT_14652963(0u8);
t_1 = k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4(0u8);
x_2 = Tstrata_types_SettingId { f_0: t_1 };
t_3 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
x_4 = k_strata_kernel_settings_resolve_93b8e592_u(a0, t_3, x_2);
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f4719800::C0(__f0) => {
v_5 = __f0.clone();
t_6 = v_5.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_16 = x_0;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_7 = __f0.clone();
r_16 = x_0;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_8 = __f0.clone();
t_9 = ((((2u64 as i64)) <= (v_8)) as u8);
if (t_9) != 0 {
t_10 = __nm_bofs(((v_8) as i128));
r_11 = k_std_int_min_dc475d91_u(t_10, x_0);
} else {
r_11 = x_0;
}
r_16 = r_11;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_12 = __f0.clone();
r_16 = x_0;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_13 = __f0.clone();
r_16 = x_0;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_14 = __f0.clone();
r_16 = x_0;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_15 = __f0.clone();
r_16 = x_0;
}
_ => {
__nm_trap();
}
}
}
r_18 = r_16;
}
__nm_Tstrata_types_Result_f4719800::C1(__f0) => {
v_17 = __f0.clone();
r_18 = x_0;
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_ledger_transaction_post_9fd77b34_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerTransaction, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: Arc<Vec<Tstd_Option_dc91a3d8>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Option_dc91a3d8>::new());
return k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u(a0, a1, a2, t_0, a3);
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerTransaction, mut a3: Arc<Vec<Tstd_Option_dc91a3d8>>, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_6: u8 = 0u8;
let mut x_7: u8 = 0u8;
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut x_14: u8 = 0u8;
let mut x_15: Arc<str> = Arc::<str>::from("");
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut x_23: u8 = 0u8;
let mut x_24: Arc<str> = Arc::<str>::from("");
let mut t_25: u8 = 0u8;
let mut x_26: u8 = 0u8;
let mut t_27: Arc<Vec<Tstd_Tuple2_df812b3d>> = Arc::new(Vec::new());
let mut t_28: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_29: Arc<Vec<Tstd_Tuple2_df812b3d>> = Arc::new(Vec::new());
let mut t_30: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_31: Arc<Vec<Tstd_Tuple2_df812b3d>> = Arc::new(Vec::new());
let mut t_32: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_33: Arc<Vec<Tstd_Tuple2_df812b3d>> = Arc::new(Vec::new());
let mut t_34: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut x_35: Arc<Vec<Tstd_Tuple2_df812b3d>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_38: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_42: u8 = 0u8;
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut r_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_47: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: u64 = 0u64;
let mut t_50: u64 = 0u64;
let mut v_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut r_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_56: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_57: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: u8 = 0u8;
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_65: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_66: Big = Big::default();
let mut x_67: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut x_68: Big = Big::default();
let mut t_69: u8 = 0u8;
let mut t_70: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_77: Big = Big::default();
let mut t_78: u8 = 0u8;
let mut t_79: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_83: Tstd_Map_3b03a0d5 = Tstd_Map_3b03a0d5::__nm_zero();
let mut t_84: Tstd_Map_3b03a0d5 = Tstd_Map_3b03a0d5::__nm_zero();
let mut t_85: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_86: u64 = 0u64;
let mut t_87: u64 = 0u64;
let mut t_89: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_90: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_91: Tstd_Option_187c1f22 = Tstd_Option_187c1f22::__nm_zero();
let mut t_92: Big = Big::default();
let mut v_93: i128 = 0i128;
let mut r_94: i128 = 0i128;
let mut x_95: i128 = 0i128;
let mut t_96: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_97: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_98: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_99: i64 = 0i64;
let mut t_100: i128 = 0i128;
let mut t_101: i128 = 0i128;
let mut x_102: Tstd_Map_3b03a0d5 = Tstd_Map_3b03a0d5::__nm_zero();
let mut t_103: Arc<Vec<Tstd_Tuple2_ac3356df>> = Arc::new(Vec::new());
let mut t_104: Tstd_Option_1f3dced6 = Tstd_Option_1f3dced6::__nm_zero();
let mut t_105: Tstd_Option_1f3dced6 = Tstd_Option_1f3dced6::__nm_zero();
let mut t_106: Tstd_Tuple2_ac3356df = Tstd_Tuple2_ac3356df::__nm_zero();
let mut t_107: u64 = 0u64;
let mut t_108: u64 = 0u64;
let mut t_110: i128 = 0i128;
let mut t_111: Big = Big::default();
let mut t_112: i128 = 0i128;
let mut t_113: u8 = 0u8;
let mut t_114: u8 = 0u8;
let mut r_115: Tstd_Option_1f3dced6 = Tstd_Option_1f3dced6::__nm_zero();
let mut v_116: Tstd_Tuple2_ac3356df = Tstd_Tuple2_ac3356df::__nm_zero();
let mut r_117: Tstd_Option_1f3dced6 = Tstd_Option_1f3dced6::__nm_zero();
let mut x_118: Tstd_Option_1f3dced6 = Tstd_Option_1f3dced6::__nm_zero();
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Big = Big::default();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_126: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: u8 = 0u8;
let mut t_130: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_131: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut x_132: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_133: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_134: u8 = 0u8;
let mut t_135: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Big = Big::default();
let mut t_138: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_139: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_140: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_141: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut v_142: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_143: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_144: Tstd_Tuple2_ac3356df = Tstd_Tuple2_ac3356df::__nm_zero();
let mut t_145: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_146: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: i128 = 0i128;
let mut t_151: Big = Big::default();
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_156: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_157: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_158: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut t_159: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut v_160: Arc<str> = Arc::<str>::from("");
let mut r_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_164: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_165: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_1, Arc::<str>::from("tenant:exists"), Arc::<str>::from("no such tenant"));
r_165 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
x_4 = a4.f_1.clone();
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_5 = __f0.clone();
r_6 = 1u8;
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
x_8 = a2.f_0.clone();
t_9 = __nm_seq(&*(x_8.clone()), &*(Arc::<str>::from("")));
t_10 = ((t_9) ^ (1u8));
t_11 = __nm_bofu(((__nm_sblen(&*(x_8.clone()))) as u128));
t_12 = k_strata_kernel_ledger_transaction_MAX_OPE_3c224c4a(0u8);
t_13 = __nm_ble(t_11, t_12);
x_14 = ((t_10) & (t_13));
x_15 = a2.f_1.clone();
t_16 = __nm_seq(&*(x_15.clone()), &*(Arc::<str>::from("")));
t_17 = ((t_16) ^ (1u8));
t_18 = __nm_bofu(((__nm_sblen(&*(x_15.clone()))) as u128));
t_19 = Big::S(8i64);
t_20 = __nm_badd(t_18, t_19);
t_21 = k_strata_kernel_limits_MAX_LEDGER_KEY_BYTE_4c59122c(0u8);
t_22 = __nm_ble(t_20, t_21);
x_23 = ((t_17) & (t_22));
x_24 = a4.f_4.clone();
t_25 = __nm_seq(&*(x_24), &*(Arc::<str>::from("")));
x_26 = ((t_25) ^ (1u8));
t_27 = Arc::new(Vec::<Tstd_Tuple2_df812b3d>::new());
t_28 = Tstd_Tuple2_df812b3d { f_0: Arc::<str>::from("the actor"), f_1: x_7 };
t_29 = { let mut __t = t_27; let __v = t_28; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
t_30 = Tstd_Tuple2_df812b3d { f_0: Arc::<str>::from("the operation"), f_1: x_14 };
t_31 = { let mut __t = t_29; let __v = t_30; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
t_32 = Tstd_Tuple2_df812b3d { f_0: Arc::<str>::from("the idempotency key"), f_1: x_23 };
t_33 = { let mut __t = t_31; let __v = t_32; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
t_34 = Tstd_Tuple2_df812b3d { f_0: Arc::<str>::from("the correlation identifier"), f_1: x_26 };
x_35 = { let mut __t = t_33; let __v = t_34; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
t_36 = Arc::new(Vec::<Arc<str>>::new());
t_37 = t_36;
t_39 = 0u64;
t_40 = (x_35.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = x_35[__nm_ix(t_39)].clone();
t_42 = t_38.f_1.clone();
if (t_42) != 0 {
r_44 = t_37;
} else {
t_43 = t_38.f_0.clone();
r_44 = { let mut __t = t_37; let __v = t_43; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
}
t_37 = r_44;
t_39 = (t_39).wrapping_add(1u64);
}
x_45 = t_37;
t_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_47 = t_46;
t_49 = 0u64;
t_50 = (x_45.len() as u64);
'l_L_51: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with");
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = x_45[__nm_ix(t_49)].clone();
{ let __nm_s = t_47;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_55 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_48)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_52 = __f0.clone();
t_53 = __nm_cat(&*(v_52), &*(Arc::<str>::from(", ")));
t_54 = __nm_cat(&*(t_53), &*(t_48));
r_55 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_54)) };
}
_ => {
__nm_trap();
}
}
}
t_47 = r_55;
t_49 = (t_49).wrapping_add(1u64);
}
x_56 = t_47;
x_57 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_58 = __nm_bofu((((x_45.len() as u64)) as u128));
t_59 = Big::S(0i64);
t_60 = __nm_beq(t_58, t_59);
if (t_60) != 0 {
t_61 = __nm_cat(&*(Arc::<str>::from("operation ")), &*(x_8));
t_62 = __nm_cat(&*(t_61), &*(Arc::<str>::from(", key ")));
t_63 = __nm_cat(&*(t_62), &*(x_15.clone()));
t_64 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:header"), t_63);
x_65 = { let mut __t = x_57; let __v = t_64; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
x_66 = k_strata_kernel_ledger_transaction_max_leg_0f091deb(v_3.clone());
x_67 = a2.f_4.clone();
x_68 = __nm_bofu((((x_67.len() as u64)) as u128));
t_69 = __nm_blt(x_66.clone(), x_68.clone());
if (t_69) != 0 {
t_70 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_71 = __nm_bdec(x_66);
t_72 = __nm_cat(&*(Arc::<str>::from("a transaction names at most ")), &*(t_71));
t_73 = __nm_cat(&*(t_72), &*(Arc::<str>::from(" entries, not ")));
t_74 = __nm_bdec(x_68);
t_75 = __nm_cat(&*(t_73), &*(t_74));
t_76 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(x_65, t_70, Arc::<str>::from("ledger:too-many-legs"), t_75);
r_158 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_76)) };
} else {
t_77 = Big::S(2i64);
t_78 = __nm_blt(x_68.clone(), t_77);
if (t_78) != 0 {
t_79 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_80 = __nm_bdec(x_68);
t_81 = __nm_cat(&*(Arc::<str>::from("a transaction has at least two entries, not ")), &*(t_80));
t_82 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(x_65, t_79, Arc::<str>::from("ledger:unbalanced-transaction"), t_81);
r_157 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_82)) };
} else {
t_83 = k_std_map_empty_b6f6ac35();
t_84 = t_83;
t_86 = 0u64;
t_87 = (x_67.len() as u64);
'l_L_88: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with");
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = x_67[__nm_ix(t_86)].clone();
t_89 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_90 = t_85.f_1.clone();
t_91 = k_std_map_get_f73568d7_u(t_89, t_84.clone(), t_90);
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_187c1f22::C0 => {
t_92 = Big::S(0i64);
if (((__nm_blt(t_92.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_92.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.post_with", &*(Arc::<str>::from("i128 out of range")));
} else {
}
r_94 = ((__nm_btos(t_92)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
v_93 = __f0.clone();
r_94 = v_93;
}
_ => {
__nm_trap();
}
}
}
x_95 = r_94;
t_96 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_97 = t_85.f_1.clone();
t_98 = t_85.f_2.clone();
t_99 = t_98.f_0.clone();
t_100 = ((t_99) as i128);
t_101 = (x_95).wrapping_add(t_100);
t_84 = k_std_map_insert_4fa21d10_u(t_96, t_84, t_97, t_101);
t_86 = (t_86).wrapping_add(1u64);
}
x_102 = t_84;
t_103 = k_std_map_entries_a5fc55d9(x_102.clone());
t_104 = Tstd_Option_1f3dced6 { v: Arc::new(__nm_Tstd_Option_1f3dced6::C0) };
t_105 = t_104;
t_107 = 0u64;
t_108 = (t_103.len() as u64);
'l_L_109: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with");
if ((((t_107) >= (t_108)) as u8)) != 0 {
break 'l_L_109;
} else {
}
t_106 = t_103[__nm_ix(t_107)].clone();
{ let __nm_s = t_105.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1f3dced6::C0 => {
t_110 = t_106.f_1.clone();
t_111 = Big::S(0i64);
if (((__nm_blt(t_111.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_111.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.post_with", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_112 = ((__nm_btos(t_111)) as i128);
t_113 = (((t_110) == (t_112)) as u8);
t_114 = ((t_113) ^ (1u8));
if (t_114) != 0 {
r_115 = Tstd_Option_1f3dced6 { v: Arc::new(__nm_Tstd_Option_1f3dced6::C1(t_106)) };
} else {
r_115 = Tstd_Option_1f3dced6 { v: Arc::new(__nm_Tstd_Option_1f3dced6::C0) };
}
r_117 = r_115;
}
__nm_Tstd_Option_1f3dced6::C1(__f0) => {
v_116 = __f0.clone();
r_117 = t_105;
}
_ => {
__nm_trap();
}
}
}
t_105 = r_117;
t_107 = (t_107).wrapping_add(1u64);
}
x_118 = t_105;
{ let __nm_s = x_118;
match &*__nm_s.v {
__nm_Tstd_Option_1f3dced6::C0 => {
t_119 = __nm_bdec(x_68.clone());
t_120 = __nm_cat(&*(t_119), &*(Arc::<str>::from(" entries net to zero in ")));
t_121 = k_std_map_size_4517b4c8(x_102);
t_122 = __nm_bdec(t_121);
t_123 = __nm_cat(&*(t_120), &*(t_122));
t_124 = __nm_cat(&*(t_123), &*(Arc::<str>::from(" unit(s)")));
t_125 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:balanced"), t_124);
x_126 = { let mut __t = x_65; let __v = t_125; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
x_127 = a2.f_2.clone();
t_128 = k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0(0u8);
t_129 = __nm_seq(&*(x_127), &*(t_128));
if (t_129) != 0 {
r_131 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u(v_3.clone(), a2.clone(), x_126);
} else {
t_130 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_131 = Tstd_Tuple2_4e3a805f { f_0: t_130, f_1: x_126 };
}
x_132 = r_131;
t_133 = x_132.f_0.clone();
{ let __nm_s = t_133;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_134 = __f0.clone();
t_135 = v_3.f_0.clone();
x_136 = k_strata_kernel_ledger_transaction_transac_cf4ff49c_u(t_135, a2.clone());
t_137 = Big::S(0i64);
t_138 = x_132.f_1.clone();
t_139 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_140 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_141 = Arc::new(Vec::<Tstrata_types_LedgerPostingResult>::new());
r_143 = k_strata_kernel_ledger_transaction_post_wi_722a3995_u(x_136, x_68, x_15, a4, a3, a2, a1, a0, t_137, t_138, t_139, t_140, t_141);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_142 = __f0.clone();
r_143 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_142)) };
}
_ => {
__nm_trap();
}
}
}
r_156 = r_143;
}
__nm_Tstd_Option_1f3dced6::C1(__f0) => {
v_144 = __f0.clone();
t_145 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_146 = v_144.f_0.clone();
t_147 = t_146.f_0.clone();
t_148 = __nm_cat(&*(Arc::<str>::from("the amounts of unit ")), &*(t_147));
t_149 = __nm_cat(&*(t_148), &*(Arc::<str>::from(" sum to ")));
t_150 = v_144.f_1.clone();
t_151 = __nm_bofs(((t_150) as i128));
t_152 = __nm_bdec(t_151);
t_153 = __nm_cat(&*(t_149), &*(t_152));
t_154 = __nm_cat(&*(t_153), &*(Arc::<str>::from(", not to zero")));
t_155 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(x_65, t_145, Arc::<str>::from("ledger:unbalanced-transaction"), t_154);
r_156 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_155)) };
}
_ => {
__nm_trap();
}
}
}
r_157 = r_156;
}
r_158 = r_157;
}
r_164 = r_158;
} else {
t_159 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
{ let __nm_s = x_56;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_161 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_160 = __f0.clone();
r_161 = v_160;
}
_ => {
__nm_trap();
}
}
}
t_162 = __nm_cat(&*(Arc::<str>::from("a transaction header records ")), &*(r_161));
t_163 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(x_57, t_159, Arc::<str>::from("ledger:header-incomplete"), t_162);
r_164 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_163)) };
}
r_165 = r_164;
}
_ => {
__nm_trap();
}
}
}
return r_165;
}

pub fn k_strata_kernel_ledger_transaction_post_wi_722a3995_u(mut a0: Arc<str>, mut a1: Big, mut a2: Arc<str>, mut a3: Tstrata_types_Context, mut a4: Arc<Vec<Tstd_Option_dc91a3d8>>, mut a5: Tstrata_types_LedgerTransaction, mut a6: Arc<Vec<Tstrata_types_DeltaOp>>, mut a7: Tstrata_types_State, mut a8: Big, mut a9: Arc<Vec<Tstrata_types_Check>>, mut a10: Arc<Vec<Tstrata_types_DeltaOp>>, mut a11: Arc<Vec<Tstrata_types_EventBody>>, mut a12: Arc<Vec<Tstrata_types_LedgerPostingResult>>) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: u8 = 0u8;
let mut x_1: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut r_5: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_6: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_7: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut x_8: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_10: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_11: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_LedgerPostingResult = Tstrata_types_LedgerPostingResult::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut v_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_26: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Tstrata_types_LedgerPostingResult = Tstrata_types_LedgerPostingResult::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut r_35: Big = Big::default();
let mut x_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Big = Big::default();
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut x_43: u8 = 0u8;
let mut t_44: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_48: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_49: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut r_50: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_51: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut tcp_a0: Arc<str> = Arc::<str>::from("");
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Arc<str> = Arc::<str>::from("");
let mut tcp_a3: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut tcp_a4: Arc<Vec<Tstd_Option_dc91a3d8>> = Arc::new(Vec::new());
let mut tcp_a5: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut tcp_a6: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut tcp_a7: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut tcp_a8: Big = Big::default();
let mut tcp_a9: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut tcp_a10: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut tcp_a11: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut tcp_a12: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with/loop0");
t_0 = __nm_blt(a8.clone(), a1.clone());
if (t_0) != 0 {
x_1 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(a5.clone(), a8.clone());
t_2 = __nm_bofu((((a4.len() as u64)) as u128));
t_3 = __nm_blt(a8.clone(), t_2);
if (t_3) != 0 {
t_4 = __nm_bofu((((a4.len() as u64)) as u128));
if (((__nm_blt(a8.clone(), Big::S(0i64))) | (__nm_ble(t_4, a8.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.post_with/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_5 = a4[__nm_ix(((__nm_btos(a8.clone())) as u64))].clone();
} else {
r_5 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
x_6 = r_5;
x_7 = Tstrata_types_LedgerPostingRequest { f_5: x_6, ..x_1 };
x_8 = k_std_array_concat_a6e108f0_u(a6.clone(), a10.clone());
t_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(a0.clone())) };
x_10 = k_strata_kernel_ledger_post_in_4e9ada9d_u(a7.clone(), x_8, x_7, t_9, a3.clone());
{ let __nm_s = x_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e2eba7b7::C0(__f0) => {
v_11 = __f0.clone();
t_12 = Big::S(1i64);
t_13 = __nm_badd(a8, t_12);
t_14 = v_11.f_3.clone();
t_15 = k_std_array_concat_a022c4f7_u(a9, t_14);
t_16 = v_11.f_0.clone();
t_17 = k_std_array_concat_a6e108f0_u(a10, t_16);
t_18 = v_11.f_1.clone();
t_19 = k_std_array_concat_9aadabf5_u(a11, t_18);
t_20 = v_11.f_2.clone();
t_21 = { let mut __t = a12; let __v = t_20; __nm_push("strata.kernel.ledger_transaction.post_with/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = t_13;
tcp_a9 = t_15;
tcp_a10 = t_17;
tcp_a11 = t_19;
tcp_a12 = t_21;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
a11 = tcp_a11;
a12 = tcp_a12;
continue 'l_tail;
}
__nm_Tstrata_types_Result_e2eba7b7::C1(__f0) => {
v_22 = __f0.clone();
t_23 = v_22.f_2.clone();
t_24 = k_std_array_concat_a022c4f7_u(a9, t_23);
t_25 = Tstrata_types_DomainError { f_2: t_24, ..v_22 };
r_26 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_25)) };
}
_ => {
__nm_trap();
}
}
}
r_51 = r_26;
} else {
t_27 = Big::S(0i64);
t_28 = t_27;
t_30 = 0u64;
t_31 = (a12.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with/loop0");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = a12[__nm_ix(t_30)].clone();
t_33 = t_29.f_2.clone();
if (t_33) != 0 {
t_34 = Big::S(1i64);
r_35 = __nm_badd(t_28, t_34);
} else {
r_35 = t_28;
}
t_28 = r_35;
t_30 = (t_30).wrapping_add(1u64);
}
x_36 = t_28;
t_37 = Big::S(0i64);
t_38 = __nm_beq(x_36.clone(), t_37);
t_39 = ((t_38) ^ (1u8));
t_40 = __nm_bofu((((a12.len() as u64)) as u128));
t_41 = __nm_beq(x_36, t_40);
t_42 = ((t_41) ^ (1u8));
x_43 = ((t_39) & (t_42));
if (x_43) != 0 {
t_44 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
t_45 = __nm_cat(&*(Arc::<str>::from("the key ")), &*(a2));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(" was recorded for some entries of another transaction")));
t_47 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a9, t_44, Arc::<str>::from("ledger:idempotency-mismatch"), t_46);
r_50 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_47)) };
} else {
t_48 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C9(a12)) };
t_49 = Tstrata_kernel_ledger_Decided { f_0: a10, f_1: a11, f_2: a9, f_3: t_48 };
r_50 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(t_49)) };
}
r_51 = r_50;
}
return r_51;
}
}

pub fn k_strata_kernel_ledger_transaction_refuse__b25948e7_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstrata_types_DomainError {
return k_strata_kernel_ledger_refused_831dfb7b_u(a0, a1, a2, a3);
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Big, mut a2: Arc<Vec<Tstrata_types_LedgerLeg>>, mut a3: Arc<str>, mut a4: Tstrata_types_TenantId, mut a5: Tstrata_types_Context, mut a6: Arc<str>, mut a7: Arc<str>, mut a8: Tstrata_types_LedgerTransaction, mut a9: Arc<Vec<Tstrata_types_DeltaOp>>, mut a10: Tstrata_types_State, mut a11: Big, mut a12: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_2: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_3: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_4: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut x_6: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
let mut v_9: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_16: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_20: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_22: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut x_23: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_24: Big = Big::default();
let mut t_25: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_26: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_27: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_28: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut x_30: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut v_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_39: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_40: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_43: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_44: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_45: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_46: Arc<str> = Arc::<str>::from("");
let mut v_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_48: u64 = 0u64;
let mut v_49: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_50: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut v_51: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_52: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_53: u8 = 0u8;
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: u8 = 0u8;
let mut v_57: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_58: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_59: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_60: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_61: u8 = 0u8;
let mut v_62: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_63: u8 = 0u8;
let mut r_64: u8 = 0u8;
let mut x_65: u8 = 0u8;
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut x_67: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut x_70: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut x_71: u64 = 0u64;
let mut x_72: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_73: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_74: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_75: u8 = 0u8;
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: u8 = 0u8;
let mut t_78: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_79: u64 = 0u64;
let mut r_80: u8 = 0u8;
let mut t_81: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_82: i64 = 0i64;
let mut t_83: Big = Big::default();
let mut t_84: i64 = 0i64;
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: u8 = 0u8;
let mut t_88: u8 = 0u8;
let mut t_89: u8 = 0u8;
let mut t_90: u8 = 0u8;
let mut r_91: u8 = 0u8;
let mut x_92: u8 = 0u8;
let mut t_93: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_97: Big = Big::default();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_104: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_105: Big = Big::default();
let mut t_119: Arc<dyn Fn(Big) -> Tstrata_types_LedgerLeg> = (Arc::new(|_p0: Big| -> Tstrata_types_LedgerLeg { __nm_trap() }) as Arc<dyn Fn(Big) -> Tstrata_types_LedgerLeg>);
let mut t_120: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut x_121: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_124: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstd_Option_dc91a3d8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> Tstd_Option_dc91a3d8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstd_Option_dc91a3d8>);
let mut t_125: Arc<Vec<Tstd_Option_dc91a3d8>> = Arc::new(Vec::new());
let mut t_126: u64 = 0u64;
let mut t_127: u64 = 0u64;
let mut x_129: Arc<Vec<Tstd_Option_dc91a3d8>> = Arc::new(Vec::new());
let mut t_130: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_131: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_132: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_134: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_135: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_136: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_137: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut v_138: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_139: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_140: u8 = 0u8;
let mut t_141: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_142: u64 = 0u64;
let mut t_143: u64 = 0u64;
let mut t_145: u8 = 0u8;
let mut t_146: u8 = 0u8;
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: u8 = 0u8;
let mut t_149: u8 = 0u8;
let mut x_150: u8 = 0u8;
let mut t_152: Arc<dyn Fn(Tstrata_types_Check) -> u8> = (Arc::new(|_p0: Tstrata_types_Check| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>);
let mut t_153: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_154: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_155: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_156: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_162: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_163: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_164: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_165: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_166: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_167: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<str> = Arc::<str>::from("");
let mut tcp_a4: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut tcp_a5: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut tcp_a6: Arc<str> = Arc::<str>::from("");
let mut tcp_a7: Arc<str> = Arc::<str>::from("");
let mut tcp_a8: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut tcp_a9: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut tcp_a10: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut tcp_a11: Big = Big::default();
let mut tcp_a12: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
t_0 = __nm_blt(a11.clone(), a1.clone());
if (t_0) != 0 {
t_1 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(a8.clone(), a11.clone());
t_2 = t_1.f_0.clone();
t_3 = t_1.f_1.clone();
t_4 = t_1.f_6.clone();
t_5 = k_strata_kernel_ledger_scope_text_dc8db58d(t_4);
x_6 = k_strata_kernel_ledger_account_id_baae09fe_u(a4.clone(), t_2, t_3, t_5);
t_7 = t_1.f_3.clone();
x_8 = k_strata_kernel_ledger_entry_by_key_023798ef_u(a10.clone(), a9.clone(), x_6, t_7);
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = v_9;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_10 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_11 = __nm_cat(&*(Arc::<str>::from("no transaction under the key ")), &*(a3));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(" holds an entry for leg ")));
t_13 = __nm_bdec(a11);
t_14 = __nm_cat(&*(t_12), &*(t_13));
t_15 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a0, t_10, Arc::<str>::from("ledger:transaction-not-found"), t_14);
r_20 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_15)) };
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_16 = __f0.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(a11, t_17);
t_19 = { let mut __t = a12; let __v = v_16; __nm_push("strata.kernel.ledger_transaction.reverse_after/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = a10;
tcp_a11 = t_18;
tcp_a12 = t_19;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
a11 = tcp_a11;
a12 = tcp_a12;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_22 = r_20;
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
v_21 = __f0.clone();
r_22 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_21)) };
}
_ => {
__nm_trap();
}
}
}
r_167 = r_22;
} else {
x_23 = Tstrata_types_LedgerTransaction { f_1: a7.clone(), ..a8.clone() };
t_24 = Big::S(0i64);
t_25 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(x_23, t_24);
t_26 = t_25.f_0.clone();
t_27 = t_25.f_1.clone();
t_28 = t_25.f_6.clone();
t_29 = k_strata_kernel_ledger_scope_text_dc8db58d(t_28);
x_30 = k_strata_kernel_ledger_account_id_baae09fe_u(a4, t_26, t_27, t_29);
t_31 = 0u8;
t_33 = 0u64;
t_34 = (a9.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = a9[__nm_ix(t_33)].clone();
if (t_31) != 0 {
r_64 = 1u8;
} else {
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_36 = __f0.clone();
r_63 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_37 = __f0.clone();
r_63 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
r_63 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_40 = __f0.clone();
r_63 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_63 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_43 = __f0.clone();
r_63 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
r_63 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
r_63 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_49 = __f0.clone();
{ let __nm_s = v_49;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDelta::C0(__f0) => {
v_50 = __f0.clone();
r_61 = 0u8;
}
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
v_51 = __f0.clone();
t_52 = v_51.f_0.clone();
t_53 = k_strata_types_LedgerAccountId_eq_9271b7db_u(t_52, x_30.clone());
t_54 = v_51.f_3.clone();
t_55 = t_25.f_3.clone();
t_56 = __nm_seq(&*(t_54), &*(t_55));
r_61 = ((t_53) & (t_56));
}
__nm_Tstrata_types_LedgerDelta::C2(__f0) => {
v_57 = __f0.clone();
r_61 = 0u8;
}
__nm_Tstrata_types_LedgerDelta::C3(__f0, __f1, __f2) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
v_60 = __f2.clone();
r_61 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_63 = r_61;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_62 = __f0.clone();
r_63 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_64 = r_63;
}
t_31 = r_64;
t_33 = (t_33).wrapping_add(1u64);
}
x_65 = t_31;
t_66 = t_25.f_3.clone();
x_67 = k_strata_kernel_ledger_entry_by_key_023798ef_u(a10.clone(), a9.clone(), x_30, t_66);
t_68 = Big::S(0i64);
t_69 = __nm_bofu((((a12.len() as u64)) as u128));
if (((__nm_blt(t_68.clone(), Big::S(0i64))) | (__nm_ble(t_69, t_68.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.reverse_after/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_70 = a12[__nm_ix(((__nm_btos(t_68)) as u64))].clone();
x_71 = x_70.f_1.clone();
x_72 = x_70.f_2.clone();
{ let __nm_s = x_67;
match &*__nm_s.v {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
v_73 = __f0.clone();
{ let __nm_s = v_73;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
r_91 = 0u8;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_74 = __f0.clone();
t_75 = ((x_65) ^ (1u8));
t_76 = v_74.f_4.clone();
t_77 = __nm_seq(&*(t_76), &*(a6.clone()));
t_78 = v_74.f_7.clone();
{ let __nm_s = t_78;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_80 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_79 = __f0.clone();
r_80 = (((v_79) == (x_71)) as u8);
}
_ => {
__nm_trap();
}
}
}
t_81 = v_74.f_2.clone();
t_82 = t_81.f_0.clone();
t_83 = __nm_bofs(((t_82) as i128));
t_84 = x_72.f_0.clone();
t_85 = __nm_bofs(((t_84) as i128));
t_86 = __nm_bneg(t_85);
t_87 = __nm_beq(t_83, t_86);
t_88 = ((r_80) & (t_87));
t_89 = ((t_77) & (t_88));
t_90 = ((t_75) & (t_89));
r_91 = ((t_90) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
if (x_92) != 0 {
t_93 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_94 = __nm_cat(&*(Arc::<str>::from("the transaction under the key ")), &*(a3));
t_95 = __nm_cat(&*(t_94), &*(Arc::<str>::from(" was reversed already")));
t_96 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a0, t_93, Arc::<str>::from("ledger:already-reversed"), t_95);
r_164 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_96)) };
} else {
t_97 = __nm_bofu((((a12.len() as u64)) as u128));
t_98 = __nm_bdec(t_97);
t_99 = __nm_cat(&*(Arc::<str>::from("the ")), &*(t_98));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(" entries of the transaction under the key ")));
t_101 = __nm_cat(&*(t_100), &*(a3.clone()));
t_102 = __nm_cat(&*(t_101), &*(Arc::<str>::from(" are reversed once")));
t_103 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:reversal"), t_102);
x_104 = { let mut __t = a0; let __v = t_103; __nm_push("strata.kernel.ledger_transaction.reverse_after/loop0", &mut __t, __v); __t };
t_105 = __nm_bofu((((a2.len() as u64)) as u128));
t_119 = { let __c0 = a2; let __c1 = a12.clone(); (Arc::new(move |_a0: Big| -> Tstrata_types_LedgerLeg { k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_106(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstrata_types_LedgerLeg>) };
t_120 = k_std_array_tabulate_27efa9fe_u(t_105, t_119);
x_121 = Tstrata_types_LedgerTransaction { f_1: a7, f_2: a6, f_4: t_120, ..a8 };
t_124 = { (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> Tstd_Option_dc91a3d8 { k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_122(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstd_Option_dc91a3d8>) };
t_125 = Arc::new(Vec::<Tstd_Option_dc91a3d8>::new());
t_126 = 0u64;
t_127 = (a12.len() as u64);
'l_L_128: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
if ((((t_126) >= (t_127)) as u8)) != 0 {
break 'l_L_128;
} else {
}
{ let __v = (&*(t_124.clone()))(a12[__nm_ix(t_126)].clone()); __nm_push("strata.kernel.ledger_transaction.reverse_after/loop0", &mut t_125, __v); }
t_126 = (t_126).wrapping_add(1u64);
}
x_129 = t_125;
t_130 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u(a10, a9, x_121, x_129, a5);
{ let __nm_s = t_130;
match &*__nm_s.v {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
v_131 = __f0.clone();
t_132 = v_131.f_0.clone();
t_133 = v_131.f_1.clone();
t_134 = v_131.f_2.clone();
t_135 = k_std_array_concat_a022c4f7_u(x_104, t_134);
t_136 = v_131.f_3.clone();
t_137 = Tstrata_kernel_ledger_Decided { f_0: t_132, f_1: t_133, f_2: t_135, f_3: t_136 };
r_163 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(t_137)) };
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
v_138 = __f0.clone();
t_139 = v_138.f_2.clone();
t_140 = 0u8;
t_142 = 0u64;
t_143 = (t_139.len() as u64);
'l_L_144: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
if ((((t_142) >= (t_143)) as u8)) != 0 {
break 'l_L_144;
} else {
}
t_141 = t_139[__nm_ix(t_142)].clone();
t_145 = t_141.f_1.clone();
t_146 = ((t_145) ^ (1u8));
t_147 = t_141.f_0.clone();
t_148 = __nm_seq(&*(t_147), &*(Arc::<str>::from("ledger:below-floor")));
t_149 = ((t_146) & (t_148));
t_140 = ((t_140) | (t_149));
t_142 = (t_142).wrapping_add(1u64);
}
x_150 = t_140;
if (x_150) != 0 {
t_152 = { (Arc::new(move |_a0: Tstrata_types_Check| -> u8 { k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_151(_a0) }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>) };
t_153 = v_138.f_2.clone();
t_154 = k_std_array_filter_14da5d95_u(t_152, t_153);
t_155 = k_std_array_concat_a022c4f7_u(x_104, t_154);
t_156 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_157 = __nm_cat(&*(Arc::<str>::from("reversing the transaction under the key ")), &*(a3));
t_158 = __nm_cat(&*(t_157), &*(Arc::<str>::from(" would take a balance below its floor: ")));
t_159 = v_138.f_1.clone();
t_160 = __nm_cat(&*(t_158), &*(t_159));
t_161 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(t_155, t_156, Arc::<str>::from("ledger:overdraft"), t_160);
r_162 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_161)) };
} else {
r_162 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_138)) };
}
r_163 = r_162;
}
_ => {
__nm_trap();
}
}
}
r_164 = r_163;
}
r_166 = r_164;
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
v_165 = __f0.clone();
r_166 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_165)) };
}
_ => {
__nm_trap();
}
}
}
r_167 = r_166;
}
return r_167;
}
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_106(mut cp_107: Arc<Vec<Tstrata_types_LedgerLeg>>, mut cp_110: Arc<Vec<Tstrata_types_LedgerEntry>>, mut a0: Big) -> Tstrata_types_LedgerLeg {
let mut t_108: Big = Big::default();
let mut x_109: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_111: Big = Big::default();
let mut x_112: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_113: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_114: i64 = 0i64;
let mut t_115: Big = Big::default();
let mut t_116: Big = Big::default();
let mut t_117: i64 = 0i64;
let mut t_118: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
t_108 = __nm_bofu((((cp_107.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_108, a0.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.reverse_after/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_109 = cp_107[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_111 = __nm_bofu((((cp_110.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_111, a0.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.reverse_after/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_112 = cp_110[__nm_ix(((__nm_btos(a0)) as u64))].clone();
t_113 = x_112.f_2.clone();
t_114 = t_113.f_0.clone();
t_115 = __nm_bofs(((t_114) as i128));
t_116 = __nm_bneg(t_115);
if (((__nm_blt(t_116.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_116.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.reverse_after/loop0", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_117 = ((__nm_btos(t_116)) as i64);
t_118 = Tstrata_types_LedgerAmount { f_0: t_117 };
return Tstrata_types_LedgerLeg { f_2: t_118, ..x_109 };
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_122(mut a0: Tstrata_types_LedgerEntry) -> Tstd_Option_dc91a3d8 {
let mut t_123: u64 = 0u64;
t_123 = a0.f_1.clone();
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_123)) };
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_151(mut a0: Tstrata_types_Check) -> u8 {
return a0.f_1.clone();
}

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerTransaction, mut a3: Arc<str>, mut a4: Arc<str>, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_4: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_5: Arc<str> = Arc::<str>::from("");
let mut x_6: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut x_7: Big = Big::default();
let mut x_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_11: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_1, Arc::<str>::from("tenant:exists"), Arc::<str>::from("no such tenant"));
r_11 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
x_4 = v_3.f_0.clone();
x_5 = a2.f_1.clone();
x_6 = a2.f_4.clone();
x_7 = __nm_bofu((((x_6.len() as u64)) as u128));
x_8 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_9 = Big::S(0i64);
t_10 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
r_11 = k_strata_kernel_ledger_transaction_reverse_814782e9_u(x_8, x_7, x_6, x_5, x_4, a5, a4, a3, a2, a1, a0, t_9, t_10);
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

pub fn k_strata_kernel_ledger_transaction_transac_cf4ff49c_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerTransaction) -> Arc<str> {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>);
let mut t_2: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_3: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_4: Arc<dyn Fn(Tstrata_types_LedgerLeg) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerLeg| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLeg) -> Tstrata_types_Json>);
let mut t_5: Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerLeg>>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_LedgerLeg>>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerLeg>>) -> Tstrata_types_Json>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_9: Tstd_Tuple5_ded3a8a7 = Tstd_Tuple5_ded3a8a7::__nm_zero();
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantId_1c4d85bb(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>) };
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_4 = { (Arc::new(move |_a0: Tstrata_types_LedgerLeg| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerLeg_ef2c6e83(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLeg) -> Tstrata_types_Json>) };
t_5 = k_strata_kernel_json_array_47fd6ce6(t_4);
t_6 = a1.f_1.clone();
t_7 = a1.f_2.clone();
t_8 = a1.f_4.clone();
t_9 = Tstd_Tuple5_ded3a8a7 { f_0: Arc::<str>::from("strata-ledger-transaction"), f_1: a0, f_2: t_6, f_3: t_7, f_4: t_8 };
t_10 = k_strata_kernel_json_tuple5_67a168d8_u(t_0, t_1, t_2, t_3, t_5, t_9);
return k_strata_kernel_canon_hash_of_d98d0076(t_10);
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerTransaction, mut a2: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut x_8: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut x_12: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_13: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_14: i64 = 0i64;
let mut x_15: u8 = 0u8;
let mut r_16: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut x_17: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut r_18: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut x_19: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_20: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_21: i64 = 0i64;
let mut t_22: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_23: i64 = 0i64;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_29: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_30: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_31: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> u8>> = (Arc::new(|_p0: Tstrata_types_LedgerScope| -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> u8>>);
let mut t_34: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_35: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_40: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_41: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_42: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_43: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_44: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut v_45: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_46: u8 = 0u8;
let mut t_47: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_48: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_49: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_50: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_51: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_52: Tstd_Option_b2aeaf5b = Tstd_Option_b2aeaf5b::__nm_zero();
let mut v_53: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_54: Tstd_Option_eb0c804e = Tstd_Option_eb0c804e::__nm_zero();
let mut r_55: Tstd_Option_eb0c804e = Tstd_Option_eb0c804e::__nm_zero();
let mut x_56: Tstd_Option_eb0c804e = Tstd_Option_eb0c804e::__nm_zero();
let mut v_57: Tstrata_types_LedgerTransferLimits = Tstrata_types_LedgerTransferLimits::__nm_zero();
let mut t_58: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_59: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_60: i64 = 0i64;
let mut r_61: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_62: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_63: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_64: Tstrata_types_LedgerTransferLimits = Tstrata_types_LedgerTransferLimits::__nm_zero();
let mut t_65: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_66: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_67: i64 = 0i64;
let mut r_68: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_69: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_70: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_71: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_72: Big = Big::default();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_77: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_78: i64 = 0i64;
let mut t_79: u8 = 0u8;
let mut t_80: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_81: Big = Big::default();
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Big = Big::default();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_89: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_90: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_91: Big = Big::default();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_96: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_97: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_98: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_99: i64 = 0i64;
let mut t_100: u8 = 0u8;
let mut t_101: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_102: Big = Big::default();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Big = Big::default();
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_110: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_111: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_112: Big = Big::default();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_117: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_118: i64 = 0i64;
let mut t_119: u8 = 0u8;
let mut t_120: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_121: Big = Big::default();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Big = Big::default();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_129: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_130: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_131: Big = Big::default();
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_136: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_137: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_138: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_139: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_140: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_141: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_142: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_143: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_144: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_145: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_146: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_147: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_148: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_149: Big = Big::default();
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_153: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_154: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
t_0 = a0.f_5.clone();
t_1 = a1.f_4.clone();
t_2 = __nm_bofu((((t_1.len() as u64)) as u128));
t_3 = Big::S(2i64);
t_4 = __nm_beq(t_2, t_3);
if (t_4) != 0 {
t_5 = a1.f_4.clone();
t_6 = Big::S(0i64);
t_7 = __nm_bofu((((t_5.len() as u64)) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_ble(t_7, t_6.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.transfer_check", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_8 = t_5[__nm_ix(((__nm_btos(t_6)) as u64))].clone();
t_9 = a1.f_4.clone();
t_10 = Big::S(1i64);
t_11 = __nm_bofu((((t_9.len() as u64)) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_10.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.transfer_check", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_12 = t_9[__nm_ix(((__nm_btos(t_10)) as u64))].clone();
t_13 = x_8.f_2.clone();
x_14 = t_13.f_0.clone();
x_15 = (((x_14) < ((0u64 as i64))) as u8);
if (x_15) != 0 {
r_16 = x_8.clone();
} else {
r_16 = x_12.clone();
}
x_17 = r_16;
if (x_15) != 0 {
r_18 = x_12;
} else {
r_18 = x_8;
}
x_19 = r_18;
t_20 = x_17.f_2.clone();
x_21 = t_20.f_0.clone();
t_22 = x_19.f_2.clone();
x_23 = t_22.f_0.clone();
t_24 = ((((0u64 as i64)) <= (x_21)) as u8);
t_25 = (((x_23) <= ((0u64 as i64))) as u8);
t_26 = ((t_24) | (t_25));
if (t_26) != 0 {
t_27 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_28 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_27, Arc::<str>::from("ledger:transfer-not-permitted"), Arc::<str>::from("a transfer debits its sender and credits its recipient"));
t_29 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_28)) };
r_146 = Tstd_Tuple2_4e3a805f { f_0: t_29, f_1: a2 };
} else {
t_30 = x_17.f_0.clone();
t_31 = x_19.f_0.clone();
t_32 = k_strata_types_LedgerOwner_eq_b29c5b6e_u(t_30, t_31);
t_33 = { (Arc::new(move |_a0: Tstrata_types_LedgerScope| -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> u8> { k_strata_types_LedgerScope_eq_0e7e183a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> u8>>) };
t_34 = x_17.f_3.clone();
t_35 = x_19.f_3.clone();
t_36 = k_std_Option_eq_bca0de28_u(t_33, t_34, t_35);
t_37 = ((t_32) & (t_36));
if (t_37) != 0 {
t_38 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_39 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_38, Arc::<str>::from("ledger:transfer-not-permitted"), Arc::<str>::from("the recipient of a transfer is not its sender"));
t_40 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_39)) };
r_145 = Tstd_Tuple2_4e3a805f { f_0: t_40, f_1: a2 };
} else {
t_41 = x_19.f_0.clone();
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_44 = a0.f_6.clone();
r_46 = k_std_map_has_364f4ccb_u(t_43, t_44, v_42);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_45 = __f0.clone();
r_46 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_46) != 0 {
t_47 = t_0.f_15.clone();
{ let __nm_s = t_47;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_55 = Tstd_Option_eb0c804e { v: Arc::new(__nm_Tstd_Option_eb0c804e::C0) };
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_50 = v_48.f_0.clone();
t_51 = x_19.f_1.clone();
t_52 = k_std_map_get_45faa19e_u(t_49, t_50, t_51);
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstd_Option_b2aeaf5b::C0 => {
r_54 = Tstd_Option_eb0c804e { v: Arc::new(__nm_Tstd_Option_eb0c804e::C0) };
}
__nm_Tstd_Option_b2aeaf5b::C1(__f0) => {
v_53 = __f0.clone();
r_54 = v_53.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
r_55 = r_54;
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
{ let __nm_s = x_56.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb0c804e::C0 => {
r_62 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_eb0c804e::C1(__f0) => {
v_57 = __f0.clone();
t_58 = v_57.f_0.clone();
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_61 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_59 = __f0.clone();
t_60 = v_59.f_0.clone();
r_61 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_60)) };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
_ => {
__nm_trap();
}
}
}
x_63 = r_62;
{ let __nm_s = x_56;
match &*__nm_s.v {
__nm_Tstd_Option_eb0c804e::C0 => {
r_69 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_eb0c804e::C1(__f0) => {
v_64 = __f0.clone();
t_65 = v_64.f_1.clone();
{ let __nm_s = t_65;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_68 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_66 = __f0.clone();
t_67 = v_66.f_0.clone();
r_68 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_67)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
x_70 = r_69;
{ let __nm_s = x_63;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
{ let __nm_s = x_70;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
t_71 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_72 = __nm_bofs(((x_23) as i128));
t_73 = __nm_bdec(t_72);
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(" between two principals within the declared limits")));
t_75 = __nm_cat(&*(Arc::<str>::from("a transfer of ")), &*(t_74));
t_76 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:transfer"), t_75);
t_77 = { let mut __t = a2; let __v = t_76; __nm_push("strata.kernel.ledger_transaction.transfer_check", &mut __t, __v); __t };
r_98 = Tstd_Tuple2_4e3a805f { f_0: t_71, f_1: t_77 };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_78 = __f0.clone();
t_79 = (((v_78) < (x_23)) as u8);
if (t_79) != 0 {
t_80 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_81 = __nm_bofs(((x_23) as i128));
t_82 = __nm_bdec(t_81);
t_83 = __nm_bofs(((v_78) as i128));
t_84 = __nm_bdec(t_83);
t_85 = __nm_cat(&*(Arc::<str>::from(" is above the maximum of ")), &*(t_84));
t_86 = __nm_cat(&*(t_82), &*(t_85));
t_87 = __nm_cat(&*(Arc::<str>::from("a transfer of ")), &*(t_86));
t_88 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_80, Arc::<str>::from("ledger:transfer-not-permitted"), t_87);
t_89 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_88)) };
r_97 = Tstd_Tuple2_4e3a805f { f_0: t_89, f_1: a2 };
} else {
t_90 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_91 = __nm_bofs(((x_23) as i128));
t_92 = __nm_bdec(t_91);
t_93 = __nm_cat(&*(t_92), &*(Arc::<str>::from(" between two principals within the declared limits")));
t_94 = __nm_cat(&*(Arc::<str>::from("a transfer of ")), &*(t_93));
t_95 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:transfer"), t_94);
t_96 = { let mut __t = a2; let __v = t_95; __nm_push("strata.kernel.ledger_transaction.transfer_check", &mut __t, __v); __t };
r_97 = Tstd_Tuple2_4e3a805f { f_0: t_90, f_1: t_96 };
}
r_98 = r_97;
}
_ => {
__nm_trap();
}
}
}
r_140 = r_98;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_99 = __f0.clone();
t_100 = (((x_23) < (v_99)) as u8);
if (t_100) != 0 {
t_101 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_102 = __nm_bofs(((x_23) as i128));
t_103 = __nm_bdec(t_102);
t_104 = __nm_bofs(((v_99) as i128));
t_105 = __nm_bdec(t_104);
t_106 = __nm_cat(&*(Arc::<str>::from(" is below the minimum of ")), &*(t_105));
t_107 = __nm_cat(&*(t_103), &*(t_106));
t_108 = __nm_cat(&*(Arc::<str>::from("a transfer of ")), &*(t_107));
t_109 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_101, Arc::<str>::from("ledger:transfer-not-permitted"), t_108);
t_110 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_109)) };
r_139 = Tstd_Tuple2_4e3a805f { f_0: t_110, f_1: a2 };
} else {
{ let __nm_s = x_70;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
t_111 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_112 = __nm_bofs(((x_23) as i128));
t_113 = __nm_bdec(t_112);
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" between two principals within the declared limits")));
t_115 = __nm_cat(&*(Arc::<str>::from("a transfer of ")), &*(t_114));
t_116 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:transfer"), t_115);
t_117 = { let mut __t = a2; let __v = t_116; __nm_push("strata.kernel.ledger_transaction.transfer_check", &mut __t, __v); __t };
r_138 = Tstd_Tuple2_4e3a805f { f_0: t_111, f_1: t_117 };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_118 = __f0.clone();
t_119 = (((v_118) < (x_23)) as u8);
if (t_119) != 0 {
t_120 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_121 = __nm_bofs(((x_23) as i128));
t_122 = __nm_bdec(t_121);
t_123 = __nm_bofs(((v_118) as i128));
t_124 = __nm_bdec(t_123);
t_125 = __nm_cat(&*(Arc::<str>::from(" is above the maximum of ")), &*(t_124));
t_126 = __nm_cat(&*(t_122), &*(t_125));
t_127 = __nm_cat(&*(Arc::<str>::from("a transfer of ")), &*(t_126));
t_128 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_120, Arc::<str>::from("ledger:transfer-not-permitted"), t_127);
t_129 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_128)) };
r_137 = Tstd_Tuple2_4e3a805f { f_0: t_129, f_1: a2 };
} else {
t_130 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_131 = __nm_bofs(((x_23) as i128));
t_132 = __nm_bdec(t_131);
t_133 = __nm_cat(&*(t_132), &*(Arc::<str>::from(" between two principals within the declared limits")));
t_134 = __nm_cat(&*(Arc::<str>::from("a transfer of ")), &*(t_133));
t_135 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:transfer"), t_134);
t_136 = { let mut __t = a2; let __v = t_135; __nm_push("strata.kernel.ledger_transaction.transfer_check", &mut __t, __v); __t };
r_137 = Tstd_Tuple2_4e3a805f { f_0: t_130, f_1: t_136 };
}
r_138 = r_137;
}
_ => {
__nm_trap();
}
}
}
r_139 = r_138;
}
r_140 = r_139;
}
_ => {
__nm_trap();
}
}
}
r_144 = r_140;
} else {
t_141 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_142 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_141, Arc::<str>::from("ledger:transfer-not-permitted"), Arc::<str>::from("the recipient of a transfer is an active principal of the tenant"));
t_143 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_142)) };
r_144 = Tstd_Tuple2_4e3a805f { f_0: t_143, f_1: a2 };
}
r_145 = r_144;
}
r_146 = r_145;
}
r_154 = r_146;
} else {
t_147 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_148 = a1.f_4.clone();
t_149 = __nm_bofu((((t_148.len() as u64)) as u128));
t_150 = __nm_bdec(t_149);
t_151 = __nm_cat(&*(Arc::<str>::from("a transfer is two entries, a debit and a credit, not ")), &*(t_150));
t_152 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_147, Arc::<str>::from("ledger:transfer-not-permitted"), t_151);
t_153 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_152)) };
r_154 = Tstd_Tuple2_4e3a805f { f_0: t_153, f_1: a2 };
}
return r_154;
}

pub fn k_strata_kernel_operations_Run_absorb_e6ffd4ab_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_kernel_ledger_Posted) -> Tstrata_kernel_operations_Run {
let mut t_0: Tstrata_types_LedgerPostingResult = Tstrata_types_LedgerPostingResult::__nm_zero();
let mut t_1: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_2: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_3: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_7: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_8: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_10: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_25: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
t_0 = a1.f_2.clone();
t_1 = a0.f_0.clone();
t_2 = a0.f_1.clone();
t_3 = a0.f_2.clone();
t_4 = a0.f_3.clone();
t_5 = a0.f_4.clone();
t_6 = a0.f_5.clone();
t_7 = a0.f_6.clone();
t_8 = a0.f_7.clone();
t_9 = a0.f_8.clone();
t_10 = a0.f_9.clone();
t_11 = a0.f_10.clone();
t_12 = a1.f_0.clone();
t_13 = k_std_array_concat_a6e108f0_u(t_11, t_12);
t_14 = a0.f_11.clone();
t_15 = a1.f_1.clone();
t_16 = k_std_array_concat_9aadabf5_u(t_14, t_15);
t_17 = a0.f_12.clone();
t_18 = a1.f_3.clone();
t_19 = k_std_array_concat_a022c4f7_u(t_17, t_18);
t_20 = a0.f_13.clone();
t_21 = a0.f_14.clone();
t_22 = a0.f_15.clone();
t_23 = a0.f_16.clone();
t_24 = t_0.f_0.clone();
t_25 = { let mut __t = t_23; let __v = t_24; __nm_push("strata.kernel.operations.Run.absorb", &mut __t, __v); __t };
return Tstrata_kernel_operations_Run { f_0: t_1, f_1: t_2, f_2: t_3, f_3: t_4, f_4: t_5, f_5: t_6, f_6: t_7, f_7: t_8, f_8: t_9, f_9: t_10, f_10: t_13, f_11: t_16, f_12: t_19, f_13: t_20, f_14: t_21, f_15: t_22, f_16: t_25 };
}

pub fn k_strata_kernel_operations_Run_absorb_tran_a918e34a_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_kernel_ledger_Decided) -> Tstrata_kernel_operations_Run {
let mut t_0: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut v_1: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_4: u64 = 0u64;
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_7: Arc<Vec<Tstrata_types_ErasedRecord>> = Arc::new(Vec::new());
let mut v_8: u8 = 0u8;
let mut v_9: Arc<Vec<Tstrata_types_TeamId>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_12: u8 = 0u8;
let mut v_13: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_14: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_15: u64 = 0u64;
let mut v_16: u8 = 0u8;
let mut v_17: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_18: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_19: u64 = 0u64;
let mut v_20: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_22: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_23: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_24: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut v_25: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_28: Arc<dyn Fn(Tstrata_types_LedgerPostingResult) -> Tstrata_types_LedgerEntry> = (Arc::new(|_p0: Tstrata_types_LedgerPostingResult| -> Tstrata_types_LedgerEntry { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPostingResult) -> Tstrata_types_LedgerEntry>);
let mut t_29: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_36: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_37: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_38: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_39: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_40: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut v_41: u64 = 0u64;
let mut r_42: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_43: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_44: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_45: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_46: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_47: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_50: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_51: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_52: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_53: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_54: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
t_0 = a1.f_3.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Output::C0 => {
r_42 = a0.f_16.clone();
}
__nm_Tstrata_types_Output::C1(__f0) => {
v_1 = __f0.clone();
r_42 = a0.f_16.clone();
}
__nm_Tstrata_types_Output::C2 => {
r_42 = a0.f_16.clone();
}
__nm_Tstrata_types_Output::C3(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_42 = a0.f_16.clone();
}
__nm_Tstrata_types_Output::C4(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_42 = a0.f_16.clone();
}
__nm_Tstrata_types_Output::C5(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
v_11 = __f4.clone();
v_12 = __f5.clone();
v_13 = __f6.clone();
v_14 = __f7.clone();
r_42 = a0.f_16.clone();
}
__nm_Tstrata_types_Output::C6(__f0, __f1, __f2) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
v_17 = __f2.clone();
r_42 = a0.f_16.clone();
}
__nm_Tstrata_types_Output::C7(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_42 = a0.f_16.clone();
}
__nm_Tstrata_types_Output::C8(__f0, __f1, __f2, __f3, __f4) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
v_22 = __f2.clone();
v_23 = __f3.clone();
v_24 = __f4.clone();
r_42 = a0.f_16.clone();
}
__nm_Tstrata_types_Output::C9(__f0) => {
v_25 = __f0.clone();
t_26 = a0.f_16.clone();
t_28 = { (Arc::new(move |_a0: Tstrata_types_LedgerPostingResult| -> Tstrata_types_LedgerEntry { k_strata_kernel_operations_Run_absorb_tran_a918e34a_u_l_27(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPostingResult) -> Tstrata_types_LedgerEntry>) };
t_29 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_30 = 0u64;
t_31 = (v_25.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.operations.Run.absorb_transaction");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
{ let __v = (&*(t_28.clone()))(v_25[__nm_ix(t_30)].clone()); __nm_push("strata.kernel.operations.Run.absorb_transaction", &mut t_29, __v); }
t_30 = (t_30).wrapping_add(1u64);
}
r_42 = k_std_array_concat_da9859ec_u(t_26, t_29);
}
__nm_Tstrata_types_Output::C10(__f0, __f1, __f2) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
r_42 = a0.f_16.clone();
}
__nm_Tstrata_types_Output::C11(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_42 = a0.f_16.clone();
}
__nm_Tstrata_types_Output::C12(__f0, __f1, __f2) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
v_41 = __f2.clone();
r_42 = a0.f_16.clone();
}
_ => {
__nm_trap();
}
}
}
x_43 = r_42;
t_44 = a0.f_0.clone();
t_45 = a0.f_1.clone();
t_46 = a0.f_2.clone();
t_47 = a0.f_3.clone();
t_48 = a0.f_4.clone();
t_49 = a0.f_5.clone();
t_50 = a0.f_6.clone();
t_51 = a0.f_7.clone();
t_52 = a0.f_8.clone();
t_53 = a0.f_9.clone();
t_54 = a0.f_10.clone();
t_55 = a1.f_0.clone();
t_56 = k_std_array_concat_a6e108f0_u(t_54, t_55);
t_57 = a0.f_11.clone();
t_58 = a1.f_1.clone();
t_59 = k_std_array_concat_9aadabf5_u(t_57, t_58);
t_60 = a0.f_12.clone();
t_61 = a1.f_2.clone();
t_62 = k_std_array_concat_a022c4f7_u(t_60, t_61);
t_63 = a0.f_13.clone();
t_64 = a0.f_14.clone();
t_65 = a0.f_15.clone();
return Tstrata_kernel_operations_Run { f_0: t_44, f_1: t_45, f_2: t_46, f_3: t_47, f_4: t_48, f_5: t_49, f_6: t_50, f_7: t_51, f_8: t_52, f_9: t_53, f_10: t_56, f_11: t_59, f_12: t_62, f_13: t_63, f_14: t_64, f_15: t_65, f_16: x_43 };
}

pub fn k_strata_kernel_operations_Run_absorb_tran_a918e34a_u_l_27(mut a0: Tstrata_types_LedgerPostingResult) -> Tstrata_types_LedgerEntry {
return a0.f_0.clone();
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstrata_types_BranchTest, mut a3: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut a4: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Tstd_Tuple2_5c75fa23 {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_3: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_5: u8 = 0u8;
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_21: i64 = 0i64;
let mut t_22: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_23: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_39: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_53: i64 = 0i64;
let mut t_54: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_55: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_69: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_70: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_71: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_72: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_86: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_87: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_88: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut r_90: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut x_91: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_92: u8 = 0u8;
let mut t_93: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_94: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_95: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_96: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_99: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_100: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_101: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_102: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_103: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_104: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_105: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_106: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut r_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_116: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_117: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_118: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_119: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_120: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_121: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_122: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_123: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_124: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_125: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_126: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_127: u64 = 0u64;
let mut t_128: u64 = 0u64;
let mut t_130: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_131: u8 = 0u8;
let mut t_132: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_133: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_134: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_135: u8 = 0u8;
let mut t_136: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_137: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_138: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_139: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_142: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_143: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_144: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_145: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_146: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut x_147: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_148: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_149: u8 = 0u8;
let mut t_150: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_151: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_152: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_153: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_154: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_155: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_158: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_159: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_167: Arc<dyn Fn(Tstd_Tuple2_21f6e423) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_21f6e423| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_21f6e423) -> u8>);
let mut t_168: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_169: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_170: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_171: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_172: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_173: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_174: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_175: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_176: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_177: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_178: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_179: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_180: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_181: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_182: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_183: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_184: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_185: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_186: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_187: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_188: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_7.clone();
t_3 = k_std_map_get_ede6dc89_u(t_1, t_2, v_0.clone());
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_87 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_4 = __f0.clone();
{ let __nm_s = v_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_5 = __f0.clone();
t_6 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_7 = a0.f_2.clone();
t_8 = t_7.f_0.clone();
t_9 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".test")));
t_10 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_9));
t_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_11));
t_13 = k_strata_kernel_types_Value_kind_9a8444fc(v_4);
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(", not a found record")));
t_15 = __nm_cat(&*(Arc::<str>::from(", which is ")), &*(t_14));
t_16 = __nm_cat(&*(v_0), &*(t_15));
t_17 = __nm_cat(&*(Arc::<str>::from(" tests ")), &*(t_16));
t_18 = __nm_cat(&*(a1.clone()), &*(t_17));
t_19 = __nm_cat(&*(Arc::<str>::from("step ")), &*(t_18));
t_20 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_6, t_12, t_19);
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_20)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_21 = __f0.clone();
t_22 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_23 = a0.f_2.clone();
t_24 = t_23.f_0.clone();
t_25 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".test")));
t_26 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_25));
t_27 = __nm_cat(&*(t_24), &*(t_26));
t_28 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_27));
t_29 = k_strata_kernel_types_Value_kind_9a8444fc(v_4);
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(", not a found record")));
t_31 = __nm_cat(&*(Arc::<str>::from(", which is ")), &*(t_30));
t_32 = __nm_cat(&*(v_0), &*(t_31));
t_33 = __nm_cat(&*(Arc::<str>::from(" tests ")), &*(t_32));
t_34 = __nm_cat(&*(a1.clone()), &*(t_33));
t_35 = __nm_cat(&*(Arc::<str>::from("step ")), &*(t_34));
t_36 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_22, t_28, t_35);
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_36)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_37 = __f0.clone();
t_38 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_39 = a0.f_2.clone();
t_40 = t_39.f_0.clone();
t_41 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".test")));
t_42 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_41));
t_43 = __nm_cat(&*(t_40), &*(t_42));
t_44 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_43));
t_45 = k_strata_kernel_types_Value_kind_9a8444fc(v_4);
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(", not a found record")));
t_47 = __nm_cat(&*(Arc::<str>::from(", which is ")), &*(t_46));
t_48 = __nm_cat(&*(v_0), &*(t_47));
t_49 = __nm_cat(&*(Arc::<str>::from(" tests ")), &*(t_48));
t_50 = __nm_cat(&*(a1.clone()), &*(t_49));
t_51 = __nm_cat(&*(Arc::<str>::from("step ")), &*(t_50));
t_52 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_38, t_44, t_51);
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_52)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_53 = __f0.clone();
t_54 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_55 = a0.f_2.clone();
t_56 = t_55.f_0.clone();
t_57 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".test")));
t_58 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_57));
t_59 = __nm_cat(&*(t_56), &*(t_58));
t_60 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_59));
t_61 = k_strata_kernel_types_Value_kind_9a8444fc(v_4);
t_62 = __nm_cat(&*(t_61), &*(Arc::<str>::from(", not a found record")));
t_63 = __nm_cat(&*(Arc::<str>::from(", which is ")), &*(t_62));
t_64 = __nm_cat(&*(v_0), &*(t_63));
t_65 = __nm_cat(&*(Arc::<str>::from(" tests ")), &*(t_64));
t_66 = __nm_cat(&*(a1.clone()), &*(t_65));
t_67 = __nm_cat(&*(Arc::<str>::from("step ")), &*(t_66));
t_68 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_54, t_60, t_67);
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_68)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_69 = __f0.clone();
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_70 = __f0.clone();
t_71 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_72 = a0.f_2.clone();
t_73 = t_72.f_0.clone();
t_74 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".test")));
t_75 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_74));
t_76 = __nm_cat(&*(t_73), &*(t_75));
t_77 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_76));
t_78 = k_strata_kernel_types_Value_kind_9a8444fc(v_4);
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(", not a found record")));
t_80 = __nm_cat(&*(Arc::<str>::from(", which is ")), &*(t_79));
t_81 = __nm_cat(&*(v_0), &*(t_80));
t_82 = __nm_cat(&*(Arc::<str>::from(" tests ")), &*(t_81));
t_83 = __nm_cat(&*(a1.clone()), &*(t_82));
t_84 = __nm_cat(&*(Arc::<str>::from("step ")), &*(t_83));
t_85 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_71, t_77, t_84);
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_85)) };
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
r_90 = r_87;
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
v_88 = __f0.clone();
t_89 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".test")));
r_90 = k_strata_kernel_operations_Run_holds_68773a95_u(a0.clone(), t_89, v_88);
}
_ => {
__nm_trap();
}
}
}
x_91 = r_90;
{ let __nm_s = x_91;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_92 = __f0.clone();
t_93 = a0.f_0.clone();
t_94 = a0.f_1.clone();
t_95 = a0.f_2.clone();
t_96 = a0.f_3.clone();
t_97 = a0.f_4.clone();
t_98 = a0.f_5.clone();
t_99 = a0.f_6.clone();
t_100 = a0.f_7.clone();
t_101 = a0.f_8.clone();
t_102 = a0.f_9.clone();
t_103 = a0.f_10.clone();
t_104 = a0.f_11.clone();
t_105 = a0.f_12.clone();
t_106 = a0.f_2.clone();
t_107 = t_106.f_0.clone();
t_108 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".test")));
t_109 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_108));
t_110 = __nm_cat(&*(t_107), &*(t_109));
t_111 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_110));
if (v_92) != 0 {
r_112 = Arc::<str>::from("matched");
} else {
r_112 = Arc::<str>::from("unmatched");
}
t_113 = __nm_cat(&*(Arc::<str>::from(": ")), &*(r_112));
t_114 = __nm_cat(&*(a1), &*(t_113));
t_115 = Tstrata_types_Check { f_0: t_111, f_1: 1u8, f_2: t_114 };
t_116 = { let mut __t = t_105; let __v = t_115; __nm_push("strata.kernel.operations.Run.branch", &mut __t, __v); __t };
t_117 = a0.f_13.clone();
t_118 = a0.f_14.clone();
t_119 = a0.f_15.clone();
t_120 = a0.f_16.clone();
x_121 = Tstrata_kernel_operations_Run { f_0: t_93, f_1: t_94, f_2: t_95, f_3: t_96, f_4: t_97, f_5: t_98, f_6: t_99, f_7: t_100, f_8: t_101, f_9: t_102, f_10: t_103, f_11: t_104, f_12: t_116, f_13: t_117, f_14: t_118, f_15: t_119, f_16: t_120 };
if (v_92) != 0 {
r_122 = a3;
} else {
r_122 = a4;
}
t_123 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_124 = Tstd_Tuple2_5c75fa23 { f_0: t_123, f_1: x_121 };
t_125 = t_124;
t_127 = 0u64;
t_128 = (r_122.len() as u64);
'l_L_129: loop {
__nm_tick("strata.kernel.operations.Run.branch");
if ((((t_127) >= (t_128)) as u8)) != 0 {
break 'l_L_129;
} else {
}
t_126 = r_122[__nm_ix(t_127)].clone();
t_130 = t_125.f_0.clone();
{ let __nm_s = t_130;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_131 = __f0.clone();
t_132 = t_125.f_1.clone();
t_133 = k_strata_kernel_operations_Run_step_4a55c8be_u(t_132, t_126.clone());
t_134 = t_133.f_0.clone();
{ let __nm_s = t_134;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_135 = __f0.clone();
t_136 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_137 = t_133.f_1.clone();
r_144 = Tstd_Tuple2_5c75fa23 { f_0: t_136, f_1: t_137 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_138 = __f0.clone();
t_139 = t_133.f_1.clone();
t_140 = k_strata_kernel_operations_step_id_655837f6(t_126);
t_141 = k_strata_kernel_operations_Run_refused_79d8c18d_u(t_139, t_140, v_138);
t_142 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_141)) };
t_143 = t_133.f_1.clone();
r_144 = Tstd_Tuple2_5c75fa23 { f_0: t_142, f_1: t_143 };
}
_ => {
__nm_trap();
}
}
}
r_146 = r_144;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_145 = __f0.clone();
r_146 = t_125;
}
_ => {
__nm_trap();
}
}
}
t_125 = r_146;
t_127 = (t_127).wrapping_add(1u64);
}
x_147 = t_125;
t_148 = x_147.f_0.clone();
{ let __nm_s = t_148;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_149 = __f0.clone();
t_150 = x_147.f_1.clone();
t_151 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_152 = t_150.f_0.clone();
t_153 = t_150.f_1.clone();
t_154 = t_150.f_2.clone();
t_155 = t_150.f_3.clone();
t_156 = t_150.f_4.clone();
t_157 = t_150.f_5.clone();
t_158 = t_150.f_6.clone();
t_159 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_167 = { let __c0 = a0.f_7.clone(); (Arc::new(move |_a0: Tstd_Tuple2_21f6e423| -> u8 { k_strata_kernel_operations_Run_branch_92dcbb42_u_l_160(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_21f6e423) -> u8>) };
t_168 = t_150.f_7.clone();
t_169 = k_std_map_entries_a322c2ae(t_168);
t_170 = k_std_array_filter_46c624f8_u(t_167, t_169);
t_171 = k_std_map_of_entries_2a251d8e_u(t_159, t_170);
t_172 = t_150.f_8.clone();
t_173 = t_150.f_9.clone();
t_174 = t_150.f_10.clone();
t_175 = t_150.f_11.clone();
t_176 = t_150.f_12.clone();
t_177 = t_150.f_13.clone();
t_178 = t_150.f_14.clone();
t_179 = t_150.f_15.clone();
t_180 = t_150.f_16.clone();
t_181 = Tstrata_kernel_operations_Run { f_0: t_152, f_1: t_153, f_2: t_154, f_3: t_155, f_4: t_156, f_5: t_157, f_6: t_158, f_7: t_171, f_8: t_172, f_9: t_173, f_10: t_174, f_11: t_175, f_12: t_176, f_13: t_177, f_14: t_178, f_15: t_179, f_16: t_180 };
r_185 = Tstd_Tuple2_5c75fa23 { f_0: t_151, f_1: t_181 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_182 = __f0.clone();
t_183 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_182)) };
t_184 = x_147.f_1.clone();
r_185 = Tstd_Tuple2_5c75fa23 { f_0: t_183, f_1: t_184 };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_185;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_186 = __f0.clone();
t_187 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_186)) };
r_188 = Tstd_Tuple2_5c75fa23 { f_0: t_187, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_188;
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_l_160(mut cp_163: Tstd_Map_7ba94ddd, mut a0: Tstd_Tuple2_21f6e423) -> u8 {
let mut t_161: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_162: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_164: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_165: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_166: Arc<str> = Arc::<str>::from("");
t_161 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_162 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_164 = k_std_map_keys_28cb092c(cp_163);
t_165 = k_std_set_of_array_7ceb5b19_u(t_162, t_164);
t_166 = a0.f_0.clone();
return k_std_set_has_d3ea80de_u(t_161, t_165, t_166);
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Expr, mut a4: Arc<str>) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_1: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_2: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_3: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_4: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_5: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_7: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_8: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_10: u8 = 0u8;
let mut v_11: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut t_14: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut t_15: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut v_19: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_21: u8 = 0u8;
let mut t_22: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_23: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_24: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_25: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_26: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_27: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_28: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_29: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_30: u8 = 0u8;
let mut t_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut r_33: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut v_34: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_35: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_36: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_37: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_38: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_39: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_40: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_41: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_42: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_43: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_44: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut v_56: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_58: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut r_59: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut v_60: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_61: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut v_62: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_63: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut v_64: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: u8 = 0u8;
let mut t_68: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_69: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_70: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_71: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_72: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_75: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_76: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_77: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_78: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_79: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_80: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_81: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_82: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_83: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_84: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_85: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_95: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_96: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_97: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_98: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_99: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_100: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_101: Big = Big::default();
let mut t_102: Big = Big::default();
let mut t_103: u8 = 0u8;
let mut t_104: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_105: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_106: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_107: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_108: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_111: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_112: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_113: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_114: Big = Big::default();
let mut t_115: Big = Big::default();
let mut t_116: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_117: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_118: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_119: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_120: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_121: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_122: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_123: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_124: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut t_132: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_133: u64 = 0u64;
let mut t_134: Big = Big::default();
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_141: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_144: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_145: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_146: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_147: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_148: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Big = Big::default();
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_164: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_165: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut r_166: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_167: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_168: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_169: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_170: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_171: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_172: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_173: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_174: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_182: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_183: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = t_0.f_3.clone();
t_2 = a0.f_0.clone();
x_3 = t_2.f_1.clone();
x_4 = k_strata_kernel_operations_Run_lookup_53ff18c6(a0.clone());
t_5 = a0.f_8.clone();
x_6 = t_5.f_5.clone();
x_7 = x_6.f_1.clone();
x_8 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(x_4.clone(), a2.clone());
t_9 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_10 = k_std_map_has_603daa88_u(t_9, x_7, a2.clone());
if (t_10) != 0 {
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_11 = __f0.clone();
t_12 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
t_13 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(t_12)) };
t_14 = t_13;
t_16 = 0u64;
t_17 = (v_11.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.operations.Run.find");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = v_11[__nm_ix(t_16)].clone();
{ let __nm_s = t_14.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ef3e8f43::C0(__f0) => {
v_19 = __f0.clone();
t_20 = k_strata_kernel_read_visible_in_a16c2a52_u(x_4.clone(), x_3.clone(), t_15.clone(), x_1.clone());
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_21 = __f0.clone();
if (v_21) != 0 {
t_22 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_15.clone())) };
t_23 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_15.clone())) };
t_24 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_15.clone())) };
t_25 = a0.f_7.clone();
t_26 = a0.f_5.clone();
t_27 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(x_4.clone())) };
t_28 = Tstrata_kernel_expr_Env { f_0: t_22, f_1: t_23, f_2: t_24, f_3: t_25, f_4: x_1.clone(), f_5: x_3.clone(), f_6: t_26, f_7: t_27 };
t_29 = k_strata_kernel_expr_holds_7b3c8b1f_u(a3.clone(), t_28);
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_30 = __f0.clone();
if (v_30) != 0 {
t_31 = t_15.f_0.clone();
t_32 = { let mut __t = v_19; let __v = t_31; __nm_push("strata.kernel.operations.Run.find", &mut __t, __v); __t };
r_33 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(t_32)) };
} else {
r_33 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(v_19)) };
}
r_58 = r_33;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_34 = __f0.clone();
t_35 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_15.clone())) };
t_36 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_15.clone())) };
t_37 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_15)) };
t_38 = a0.f_7.clone();
t_39 = a0.f_5.clone();
t_40 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(x_4.clone())) };
t_41 = Tstrata_kernel_expr_Env { f_0: t_35, f_1: t_36, f_2: t_37, f_3: t_38, f_4: x_1.clone(), f_5: x_3.clone(), f_6: t_39, f_7: t_40 };
t_42 = k_strata_kernel_rules_missing_error_4c4b271b_u(a3.clone(), t_41);
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_43 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_44 = a0.f_2.clone();
t_45 = t_44.f_0.clone();
t_46 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".predicate")));
t_47 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_46));
t_48 = __nm_cat(&*(t_45), &*(t_47));
t_49 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_48));
t_50 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(a3.clone());
t_51 = v_34.f_0.clone();
t_52 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_51));
t_53 = __nm_cat(&*(t_50), &*(t_52));
t_54 = __nm_cat(&*(Arc::<str>::from(".predicate: ")), &*(t_53));
t_55 = __nm_cat(&*(a1.clone()), &*(t_54));
r_57 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_43, t_49, t_55);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_56 = __f0.clone();
r_57 = v_56;
}
_ => {
__nm_trap();
}
}
}
r_58 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C1(r_57)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_58;
} else {
r_59 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(v_19)) };
}
r_61 = r_59;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_60 = __f0.clone();
r_61 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_63 = r_61;
}
__nm_Tstrata_types_Result_ef3e8f43::C1(__f0) => {
v_62 = __f0.clone();
r_63 = t_14;
}
_ => {
__nm_trap();
}
}
}
t_14 = r_63;
t_16 = (t_16).wrapping_add(1u64);
}
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ef3e8f43::C0(__f0) => {
v_64 = __f0.clone();
t_65 = __nm_bofu((((v_64.len() as u64)) as u128));
t_66 = Big::S(0i64);
t_67 = __nm_beq(t_65, t_66);
if (t_67) != 0 {
t_68 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_69 = a0.f_0.clone();
t_70 = a0.f_1.clone();
t_71 = a0.f_2.clone();
t_72 = a0.f_3.clone();
t_73 = a0.f_4.clone();
t_74 = a0.f_5.clone();
t_75 = a0.f_6.clone();
t_76 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_77 = a0.f_7.clone();
t_78 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
t_79 = k_std_map_insert_6f72ce72_u(t_76, t_77, a1.clone(), t_78);
t_80 = a0.f_8.clone();
t_81 = a0.f_9.clone();
t_82 = a0.f_10.clone();
t_83 = a0.f_11.clone();
t_84 = a0.f_12.clone();
t_85 = a0.f_2.clone();
t_86 = t_85.f_0.clone();
t_87 = __nm_cat(&*(Arc::<str>::from(":")), &*(a1.clone()));
t_88 = __nm_cat(&*(t_86), &*(t_87));
t_89 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_88));
t_90 = a2.f_0.clone();
t_91 = __nm_cat(&*(Arc::<str>::from(" matches ")), &*(a1));
t_92 = __nm_cat(&*(t_90), &*(t_91));
t_93 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_92));
t_94 = Tstrata_types_Check { f_0: t_89, f_1: 1u8, f_2: t_93 };
t_95 = { let mut __t = t_84; let __v = t_94; __nm_push("strata.kernel.operations.Run.find", &mut __t, __v); __t };
t_96 = a0.f_13.clone();
t_97 = a0.f_14.clone();
t_98 = a0.f_15.clone();
t_99 = a0.f_16.clone();
t_100 = Tstrata_kernel_operations_Run { f_0: t_69, f_1: t_70, f_2: t_71, f_3: t_72, f_4: t_73, f_5: t_74, f_6: t_75, f_7: t_79, f_8: t_80, f_9: t_81, f_10: t_82, f_11: t_83, f_12: t_95, f_13: t_96, f_14: t_97, f_15: t_98, f_16: t_99 };
r_166 = Tstd_Tuple2_5c75fa23 { f_0: t_68, f_1: t_100 };
} else {
t_101 = __nm_bofu((((v_64.len() as u64)) as u128));
t_102 = Big::S(1i64);
t_103 = __nm_beq(t_101, t_102);
if (t_103) != 0 {
t_104 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_105 = a0.f_0.clone();
t_106 = a0.f_1.clone();
t_107 = a0.f_2.clone();
t_108 = a0.f_3.clone();
t_109 = a0.f_4.clone();
t_110 = a0.f_5.clone();
t_111 = a0.f_6.clone();
t_112 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_113 = a0.f_7.clone();
t_114 = Big::S(0i64);
t_115 = __nm_bofu((((v_64.len() as u64)) as u128));
if (((__nm_blt(t_114.clone(), Big::S(0i64))) | (__nm_ble(t_115, t_114.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.find", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_116 = v_64[__nm_ix(((__nm_btos(t_114)) as u64))].clone();
t_117 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_116)) };
t_118 = k_std_map_insert_6f72ce72_u(t_112, t_113, a1.clone(), t_117);
t_119 = a0.f_8.clone();
t_120 = a0.f_9.clone();
t_121 = a0.f_10.clone();
t_122 = a0.f_11.clone();
t_123 = a0.f_12.clone();
t_124 = a0.f_2.clone();
t_125 = t_124.f_0.clone();
t_126 = __nm_cat(&*(Arc::<str>::from(":")), &*(a1.clone()));
t_127 = __nm_cat(&*(t_125), &*(t_126));
t_128 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_127));
t_129 = a2.f_0.clone();
t_130 = Big::S(0i64);
t_131 = __nm_bofu((((v_64.len() as u64)) as u128));
if (((__nm_blt(t_130.clone(), Big::S(0i64))) | (__nm_ble(t_131, t_130.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.find", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_132 = v_64[__nm_ix(((__nm_btos(t_130)) as u64))].clone();
t_133 = t_132.f_0.clone();
t_134 = __nm_bofu(((t_133) as u128));
t_135 = __nm_bdec(t_134);
t_136 = __nm_cat(&*(Arc::<str>::from(" matches ")), &*(a1));
t_137 = __nm_cat(&*(t_135), &*(t_136));
t_138 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_137));
t_139 = __nm_cat(&*(t_129), &*(t_138));
t_140 = Tstrata_types_Check { f_0: t_128, f_1: 1u8, f_2: t_139 };
t_141 = { let mut __t = t_123; let __v = t_140; __nm_push("strata.kernel.operations.Run.find", &mut __t, __v); __t };
t_142 = a0.f_13.clone();
t_143 = a0.f_14.clone();
t_144 = a0.f_15.clone();
t_145 = a0.f_16.clone();
t_146 = Tstrata_kernel_operations_Run { f_0: t_105, f_1: t_106, f_2: t_107, f_3: t_108, f_4: t_109, f_5: t_110, f_6: t_111, f_7: t_118, f_8: t_119, f_9: t_120, f_10: t_121, f_11: t_122, f_12: t_141, f_13: t_142, f_14: t_143, f_15: t_144, f_16: t_145 };
r_165 = Tstd_Tuple2_5c75fa23 { f_0: t_104, f_1: t_146 };
} else {
t_147 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_148 = a0.f_2.clone();
t_149 = t_148.f_0.clone();
t_150 = __nm_cat(&*(Arc::<str>::from(":")), &*(a1.clone()));
t_151 = __nm_cat(&*(t_149), &*(t_150));
t_152 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_151));
t_153 = __nm_bofu((((v_64.len() as u64)) as u128));
t_154 = __nm_bdec(t_153);
t_155 = a2.f_0.clone();
t_156 = __nm_cat(&*(a1), &*(Arc::<str>::from(", where at most one may")));
t_157 = __nm_cat(&*(Arc::<str>::from(" records match step ")), &*(t_156));
t_158 = __nm_cat(&*(t_155), &*(t_157));
t_159 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_158));
t_160 = __nm_cat(&*(t_154), &*(t_159));
t_161 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_160));
t_162 = __nm_cat(&*(a4), &*(t_161));
t_163 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_147, t_152, t_162);
t_164 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_163)) };
r_165 = Tstd_Tuple2_5c75fa23 { f_0: t_164, f_1: a0 };
}
r_166 = r_165;
}
r_169 = r_166;
}
__nm_Tstrata_types_Result_ef3e8f43::C1(__f0) => {
v_167 = __f0.clone();
t_168 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_167)) };
r_169 = Tstd_Tuple2_5c75fa23 { f_0: t_168, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_172 = r_169;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_170 = __f0.clone();
t_171 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_170)) };
r_172 = Tstd_Tuple2_5c75fa23 { f_0: t_171, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_183 = r_172;
} else {
t_173 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_174 = a0.f_2.clone();
t_175 = t_174.f_0.clone();
t_176 = __nm_cat(&*(Arc::<str>::from(":")), &*(a1));
t_177 = __nm_cat(&*(t_175), &*(t_176));
t_178 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_177));
t_179 = a2.f_0.clone();
t_180 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_179));
t_181 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_173, t_178, t_180);
t_182 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_181)) };
r_183 = Tstd_Tuple2_5c75fa23 { f_0: t_182, f_1: a0 };
}
return r_183;
}

pub fn k_strata_kernel_operations_Run_finish_8c83633b_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_TenantState) -> Tstrata_types_TransitionResult {
let mut t_0: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_1: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut x_2: u64 = 0u64;
let mut t_3: Big = Big::default();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_6: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: Big = Big::default();
let mut t_9: u64 = 0u64;
let mut x_10: u64 = 0u64;
let mut t_11: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_25: Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent> = (Arc::new(|_p0: Big| -> Tstrata_types_DomainEvent { __nm_trap() }) as Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent>);
let mut x_26: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_29: Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect> = (Arc::new(|_p0: Tstrata_types_DomainEvent| -> Tstrata_types_Effect { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect>);
let mut t_30: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
let mut x_34: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_35: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_36: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_37: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_38: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_41: Big = Big::default();
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut t_44: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_45: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_47: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_52: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_2.clone();
x_2 = t_1.f_0.clone();
t_3 = Big::S(1i64);
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_3.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_4 = ((__nm_btos(t_3)) as u64);
t_5 = (x_2).wrapping_add(t_4);
x_6 = Tstrata_types_StateRevision { f_0: t_5 };
t_7 = a1.f_4.clone();
t_8 = Big::S(1i64);
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_8.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_9 = ((__nm_btos(t_8)) as u64);
x_10 = (t_7).wrapping_add(t_9);
t_11 = a0.f_11.clone();
t_12 = __nm_bofu((((t_11.len() as u64)) as u128));
t_25 = { let __c0 = a1.f_0.clone(); let __c1 = x_10; let __c2 = x_6.clone(); let __c3 = t_0.f_3.clone(); let __c4 = t_0.f_1.clone(); let __c5 = t_0.f_4.clone(); let __c6 = a0.f_11.clone(); (Arc::new(move |_a0: Big| -> Tstrata_types_DomainEvent { k_strata_kernel_operations_Run_finish_8c83633b_u_l_13(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent>) };
x_26 = k_std_array_tabulate_baa081a8_u(t_12, t_25);
t_29 = { (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstrata_types_Effect { k_strata_kernel_operations_Run_finish_8c83633b_u_l_27(_a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect>) };
t_30 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_31 = 0u64;
t_32 = (x_26.len() as u64);
'l_L_33: loop {
__nm_tick("strata.kernel.operations.Run.finish");
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
{ let __v = (&*(t_29.clone()))(x_26[__nm_ix(t_31)].clone()); __nm_push("strata.kernel.operations.Run.finish", &mut t_30, __v); }
t_31 = (t_31).wrapping_add(1u64);
}
x_34 = t_30;
t_35 = a1.f_0.clone();
t_36 = a1.f_2.clone();
t_37 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(t_36)) };
t_38 = a0.f_8.clone();
t_39 = t_38.f_3.clone();
t_40 = a1.f_4.clone();
t_41 = __nm_bofu((((x_26.len() as u64)) as u128));
if (((__nm_blt(t_41.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_41.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_42 = ((__nm_btos(t_41)) as u64);
t_43 = (t_40).wrapping_add(t_42);
t_44 = a0.f_10.clone();
x_45 = Tstrata_types_StateDelta { f_0: t_35, f_1: t_37, f_2: x_6, f_3: t_39, f_4: t_43, f_5: t_44 };
t_46 = a0.f_12.clone();
t_47 = a0.f_2.clone();
t_48 = a0.f_13.clone();
t_49 = a0.f_14.clone();
t_50 = a0.f_15.clone();
t_51 = a0.f_16.clone();
t_52 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C8(t_47, t_48, t_49, t_50, t_51)) };
return Tstrata_types_TransitionResult { f_0: x_45, f_1: x_26, f_2: x_34, f_3: t_46, f_4: t_52 };
}

pub fn k_strata_kernel_operations_Run_finish_8c83633b_u_l_13(mut cp_14: Tstrata_types_TenantId, mut cp_15: u64, mut cp_18: Tstrata_types_StateRevision, mut cp_19: Tstrata_types_Timestamp, mut cp_20: Tstrata_types_Principal, mut cp_21: Arc<str>, mut cp_22: Arc<Vec<Tstrata_types_EventBody>>, mut a0: Big) -> Tstrata_types_DomainEvent {
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_23: Big = Big::default();
let mut t_24: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), a0.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_16 = ((__nm_btos(a0.clone())) as u64);
t_17 = (cp_15).wrapping_add(t_16);
t_23 = __nm_bofu((((cp_22.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_23, a0.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_24 = cp_22[__nm_ix(((__nm_btos(a0)) as u64))].clone();
return Tstrata_types_DomainEvent { f_0: cp_14, f_1: t_17, f_2: cp_18, f_3: cp_19, f_4: cp_20, f_5: cp_21, f_6: t_24 };
}

pub fn k_strata_kernel_operations_Run_finish_8c83633b_u_l_27(mut a0: Tstrata_types_DomainEvent) -> Tstrata_types_Effect {
let mut t_28: u64 = 0u64;
t_28 = a0.f_1.clone();
return Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C0(t_28)) };
}

pub fn k_strata_kernel_operations_Run_holds_68773a95_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_1: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_2: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_3: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_4: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_5: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_6: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_7: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_8: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_10: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_11: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut x_12: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_13: u8 = 0u8;
let mut v_14: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_15: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_16: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_17: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_30: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_31: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = t_0.f_3.clone();
t_2 = a0.f_0.clone();
x_3 = t_2.f_1.clone();
x_4 = k_strata_kernel_operations_Run_lookup_53ff18c6(a0.clone());
t_5 = a0.f_6.clone();
t_6 = a0.f_6.clone();
t_7 = a0.f_6.clone();
t_8 = a0.f_7.clone();
t_9 = a0.f_5.clone();
t_10 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(x_4)) };
x_11 = Tstrata_kernel_expr_Env { f_0: t_5, f_1: t_6, f_2: t_7, f_3: t_8, f_4: x_1, f_5: x_3, f_6: t_9, f_7: t_10 };
x_12 = k_strata_kernel_expr_holds_7b3c8b1f_u(a2.clone(), x_11.clone());
{ let __nm_s = x_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_13 = __f0.clone();
r_31 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(v_13)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_14 = __f0.clone();
t_15 = k_strata_kernel_rules_missing_error_4c4b271b_u(a2.clone(), x_11);
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_16 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_17 = a0.f_2.clone();
t_18 = t_17.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(":")));
t_21 = __nm_cat(&*(t_20), &*(a1.clone()));
t_22 = __nm_cat(&*(a1), &*(Arc::<str>::from(": ")));
t_23 = k_strata_fn_lang_print_cf1bc3af(a2);
t_24 = __nm_cat(&*(t_22), &*(t_23));
t_25 = __nm_cat(&*(t_24), &*(Arc::<str>::from(": ")));
t_26 = v_14.f_0.clone();
t_27 = __nm_cat(&*(t_25), &*(t_26));
t_28 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_16, t_21, t_27);
r_30 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_28)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_29 = __f0.clone();
r_30 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_30;
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

pub fn k_strata_kernel_operations_Run_ledger_stat_30f74622(mut a0: Tstrata_kernel_operations_Run) -> Tstrata_types_State {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_3: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_4: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
t_0 = a0.f_8.clone();
t_1 = t_0.f_0.clone();
t_2 = a0.f_8.clone();
t_3 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_2)) };
t_4 = a0.f_9.clone();
return Tstrata_types_State { f_0: t_1, f_1: t_3, f_2: t_4 };
}

pub fn k_strata_kernel_operations_Run_post_4eba9b3e_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstrata_types_TenantOperationPostingOwner, mut a3: Tstrata_types_LedgerUnit, mut a4: Tstd_Option_28e54c83, mut a5: Tstrata_types_Expr, mut a6: Arc<str>, mut a7: Tstd_Option_28e54c83) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_Result_3847f1f4 = Tstrata_types_Result_3847f1f4::__nm_zero();
let mut v_1: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_2: Tstrata_types_Result_3b9ac4ba = Tstrata_types_Result_3b9ac4ba::__nm_zero();
let mut v_3: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut v_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_20: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_21: u8 = 0u8;
let mut t_22: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_23: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_35: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_36: i64 = 0i64;
let mut t_37: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_42: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut r_48: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_51: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_52: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_54: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_55: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_58: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_70: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_71: i64 = 0i64;
let mut t_72: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_73: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_85: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_86: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_87: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_88: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_100: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_101: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_102: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_103: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_115: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_116: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_117: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_118: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_119: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_120: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_121: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_122: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_123: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_124: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_125: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
t_0 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u(a0.clone(), a1.clone(), a2);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3847f1f4::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_operations_Run_posting_sco_c0767987_u(a0.clone(), a1.clone(), a4);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3b9ac4ba::C0(__f0) => {
v_3 = __f0.clone();
t_4 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".amount")));
t_5 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_4, a5);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
v_6 = __f0.clone();
{ let __nm_s = v_6.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_8 = a0.f_2.clone();
t_9 = t_8.f_0.clone();
t_10 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_9));
t_11 = __nm_cat(&*(t_10), &*(Arc::<str>::from(":")));
t_12 = __nm_cat(&*(t_11), &*(a1.clone()));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(".amount")));
t_14 = __nm_cat(&*(Arc::<str>::from("the amount of step ")), &*(a1));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(" is ")));
t_16 = k_strata_kernel_types_Value_kind_9a8444fc(v_6);
t_17 = __nm_cat(&*(t_15), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", not an int")));
t_19 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_7, t_13, t_18);
t_20 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_19)) };
r_116 = Tstd_Tuple2_5c75fa23 { f_0: t_20, f_1: a0 };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_21 = __f0.clone();
t_22 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_23 = a0.f_2.clone();
t_24 = t_23.f_0.clone();
t_25 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(":")));
t_27 = __nm_cat(&*(t_26), &*(a1.clone()));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(".amount")));
t_29 = __nm_cat(&*(Arc::<str>::from("the amount of step ")), &*(a1));
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(" is ")));
t_31 = k_strata_kernel_types_Value_kind_9a8444fc(v_6);
t_32 = __nm_cat(&*(t_30), &*(t_31));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(", not an int")));
t_34 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_22, t_28, t_33);
t_35 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_34)) };
r_116 = Tstd_Tuple2_5c75fa23 { f_0: t_35, f_1: a0 };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_36 = __f0.clone();
{ let __nm_s = a7;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_37 = a0.f_2.clone();
t_38 = a0.f_3.clone();
t_39 = a0.f_4.clone();
t_40 = k_strata_kernel_operations_posting_key_1acdc483_u(t_37, t_38, t_39, a1);
r_48 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_40)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_41 = __f0.clone();
t_42 = k_strata_kernel_operations_Run_reference_t_44b88126_u(a0.clone(), a1.clone(), v_41);
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_43 = __f0.clone();
t_44 = a0.f_2.clone();
t_45 = k_strata_kernel_operations_reference_key_c7658476_u(t_44, v_43, a1);
r_47 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_45)) };
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_46 = __f0.clone();
r_47 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_47;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_48;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_49 = __f0.clone();
t_50 = Tstrata_types_LedgerAmount { f_0: v_36 };
t_51 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_52 = Tstrata_types_LedgerPostingRequest { f_0: v_1, f_1: a3, f_2: t_50, f_3: v_49, f_4: a6, f_5: t_51, f_6: v_3 };
r_55 = k_strata_kernel_operations_Run_post_to_led_7da781ea_u(a0, t_52);
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_53 = __f0.clone();
t_54 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_53)) };
r_55 = Tstd_Tuple2_5c75fa23 { f_0: t_54, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_55;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_56 = __f0.clone();
t_57 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_58 = a0.f_2.clone();
t_59 = t_58.f_0.clone();
t_60 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_59));
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(":")));
t_62 = __nm_cat(&*(t_61), &*(a1.clone()));
t_63 = __nm_cat(&*(t_62), &*(Arc::<str>::from(".amount")));
t_64 = __nm_cat(&*(Arc::<str>::from("the amount of step ")), &*(a1));
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from(" is ")));
t_66 = k_strata_kernel_types_Value_kind_9a8444fc(v_6);
t_67 = __nm_cat(&*(t_65), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(", not an int")));
t_69 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_57, t_63, t_68);
t_70 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_69)) };
r_116 = Tstd_Tuple2_5c75fa23 { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_71 = __f0.clone();
t_72 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_73 = a0.f_2.clone();
t_74 = t_73.f_0.clone();
t_75 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_74));
t_76 = __nm_cat(&*(t_75), &*(Arc::<str>::from(":")));
t_77 = __nm_cat(&*(t_76), &*(a1.clone()));
t_78 = __nm_cat(&*(t_77), &*(Arc::<str>::from(".amount")));
t_79 = __nm_cat(&*(Arc::<str>::from("the amount of step ")), &*(a1));
t_80 = __nm_cat(&*(t_79), &*(Arc::<str>::from(" is ")));
t_81 = k_strata_kernel_types_Value_kind_9a8444fc(v_6);
t_82 = __nm_cat(&*(t_80), &*(t_81));
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(", not an int")));
t_84 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_72, t_78, t_83);
t_85 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_84)) };
r_116 = Tstd_Tuple2_5c75fa23 { f_0: t_85, f_1: a0 };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_86 = __f0.clone();
t_87 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_88 = a0.f_2.clone();
t_89 = t_88.f_0.clone();
t_90 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_89));
t_91 = __nm_cat(&*(t_90), &*(Arc::<str>::from(":")));
t_92 = __nm_cat(&*(t_91), &*(a1.clone()));
t_93 = __nm_cat(&*(t_92), &*(Arc::<str>::from(".amount")));
t_94 = __nm_cat(&*(Arc::<str>::from("the amount of step ")), &*(a1));
t_95 = __nm_cat(&*(t_94), &*(Arc::<str>::from(" is ")));
t_96 = k_strata_kernel_types_Value_kind_9a8444fc(v_6);
t_97 = __nm_cat(&*(t_95), &*(t_96));
t_98 = __nm_cat(&*(t_97), &*(Arc::<str>::from(", not an int")));
t_99 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_87, t_93, t_98);
t_100 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_99)) };
r_116 = Tstd_Tuple2_5c75fa23 { f_0: t_100, f_1: a0 };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_101 = __f0.clone();
t_102 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_103 = a0.f_2.clone();
t_104 = t_103.f_0.clone();
t_105 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_104));
t_106 = __nm_cat(&*(t_105), &*(Arc::<str>::from(":")));
t_107 = __nm_cat(&*(t_106), &*(a1.clone()));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(".amount")));
t_109 = __nm_cat(&*(Arc::<str>::from("the amount of step ")), &*(a1));
t_110 = __nm_cat(&*(t_109), &*(Arc::<str>::from(" is ")));
t_111 = k_strata_kernel_types_Value_kind_9a8444fc(v_6);
t_112 = __nm_cat(&*(t_110), &*(t_111));
t_113 = __nm_cat(&*(t_112), &*(Arc::<str>::from(", not an int")));
t_114 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_102, t_108, t_113);
t_115 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_114)) };
r_116 = Tstd_Tuple2_5c75fa23 { f_0: t_115, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_116;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
v_117 = __f0.clone();
t_118 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_117)) };
r_119 = Tstd_Tuple2_5c75fa23 { f_0: t_118, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_119;
}
__nm_Tstrata_types_Result_3b9ac4ba::C1(__f0) => {
v_120 = __f0.clone();
t_121 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_120)) };
r_122 = Tstd_Tuple2_5c75fa23 { f_0: t_121, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_122;
}
__nm_Tstrata_types_Result_3847f1f4::C1(__f0) => {
v_123 = __f0.clone();
t_124 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_123)) };
r_125 = Tstd_Tuple2_5c75fa23 { f_0: t_124, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_125;
}

pub fn k_strata_kernel_operations_Run_post_to_led_7da781ea_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_LedgerPostingRequest) -> Tstd_Tuple2_5c75fa23 {
let mut x_0: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_3: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_4: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut t_5: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_6: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_8: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_9: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
x_0 = k_strata_kernel_operations_Run_ledger_stat_30f74622(a0.clone());
t_1 = a0.f_10.clone();
t_2 = a0.f_0.clone();
x_3 = k_strata_kernel_ledger_post_after_999b81e7_u(x_0, t_1, a1, t_2);
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e2eba7b7::C0(__f0) => {
v_4 = __f0.clone();
t_5 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_6 = k_strata_kernel_operations_Run_absorb_e6ffd4ab_u(a0, v_4);
r_9 = Tstd_Tuple2_5c75fa23 { f_0: t_5, f_1: t_6 };
}
__nm_Tstrata_types_Result_e2eba7b7::C1(__f0) => {
v_7 = __f0.clone();
t_8 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_7)) };
r_9 = Tstd_Tuple2_5c75fa23 { f_0: t_8, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Arc<Vec<Tstrata_types_TenantOperationLeg>>, mut a3: Arc<str>, mut a4: Tstd_Option_28e54c83) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple2_73c56a23 = Tstd_Tuple2_73c56a23::__nm_zero();
let mut t_4: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut t_5: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut t_6: Tstrata_types_TenantOperationLeg = Tstrata_types_TenantOperationLeg::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Tstd_Tuple2_73c56a23 = Tstd_Tuple2_73c56a23::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Big = Big::default();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_17: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut v_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Big = Big::default();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_36: u8 = 0u8;
let mut t_37: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_38: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Big = Big::default();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_54: i64 = 0i64;
let mut t_55: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut t_56: Tstrata_types_Result_3847f1f4 = Tstrata_types_Result_3847f1f4::__nm_zero();
let mut v_57: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_58: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_59: Tstrata_types_Result_3b9ac4ba = Tstrata_types_Result_3b9ac4ba::__nm_zero();
let mut v_60: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_65: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_66: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_67: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_68: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_69: Tstd_Tuple2_73c56a23 = Tstd_Tuple2_73c56a23::__nm_zero();
let mut v_70: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_71: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut v_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_73: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut v_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_76: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Big = Big::default();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_92: i64 = 0i64;
let mut t_93: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_94: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Big = Big::default();
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_110: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_111: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_112: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Big = Big::default();
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_128: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_129: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_130: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Big = Big::default();
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_146: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut v_147: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_148: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut v_149: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_150: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut v_151: Tstd_Tuple2_73c56a23 = Tstd_Tuple2_73c56a23::__nm_zero();
let mut t_152: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_153: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut v_156: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_157: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut v_161: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_162: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut r_163: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_168: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut x_169: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_170: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut t_171: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_172: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_173: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_174: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_175: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_176: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_177: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_178: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_179: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_180: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_181: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_182: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_183: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_184: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_185: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = Big::S(0i64);
t_2 = Arc::new(Vec::<Tstrata_types_LedgerLeg>::new());
t_3 = Tstd_Tuple2_73c56a23 { f_0: t_1, f_1: t_2 };
t_4 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C0(t_3)) };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a2.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.operations.Run.post_transaction");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a2[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_facc47af::C0(__f0) => {
v_10 = __f0.clone();
t_11 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".legs.")));
t_12 = v_10.f_0.clone();
t_13 = __nm_bdec(t_12);
t_14 = __nm_cat(&*(t_11), &*(t_13));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(".amount")));
t_16 = t_6.f_3.clone();
t_17 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_15, t_16);
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
v_18 = __f0.clone();
{ let __nm_s = v_18.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_19 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_20 = a0.f_2.clone();
t_21 = t_20.f_0.clone();
t_22 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_21));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(":")));
t_24 = __nm_cat(&*(t_23), &*(a1.clone()));
t_25 = __nm_cat(&*(t_24), &*(Arc::<str>::from(".amount")));
t_26 = v_10.f_0.clone();
t_27 = __nm_bdec(t_26);
t_28 = __nm_cat(&*(Arc::<str>::from("the amount of leg ")), &*(t_27));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(" of step ")));
t_30 = __nm_cat(&*(t_29), &*(a1.clone()));
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(" is ")));
t_32 = k_strata_kernel_types_Value_kind_9a8444fc(v_18);
t_33 = __nm_cat(&*(t_31), &*(t_32));
t_34 = __nm_cat(&*(t_33), &*(Arc::<str>::from(", not an int")));
t_35 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_19, t_25, t_34);
r_146 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(t_35)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_36 = __f0.clone();
t_37 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_38 = a0.f_2.clone();
t_39 = t_38.f_0.clone();
t_40 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_39));
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(":")));
t_42 = __nm_cat(&*(t_41), &*(a1.clone()));
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(".amount")));
t_44 = v_10.f_0.clone();
t_45 = __nm_bdec(t_44);
t_46 = __nm_cat(&*(Arc::<str>::from("the amount of leg ")), &*(t_45));
t_47 = __nm_cat(&*(t_46), &*(Arc::<str>::from(" of step ")));
t_48 = __nm_cat(&*(t_47), &*(a1.clone()));
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" is ")));
t_50 = k_strata_kernel_types_Value_kind_9a8444fc(v_18);
t_51 = __nm_cat(&*(t_49), &*(t_50));
t_52 = __nm_cat(&*(t_51), &*(Arc::<str>::from(", not an int")));
t_53 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_37, t_43, t_52);
r_146 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(t_53)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_54 = __f0.clone();
t_55 = t_6.f_0.clone();
t_56 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u(a0.clone(), a1.clone(), t_55);
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3847f1f4::C0(__f0) => {
v_57 = __f0.clone();
t_58 = t_6.f_2.clone();
t_59 = k_strata_kernel_operations_Run_posting_sco_c0767987_u(a0.clone(), a1.clone(), t_58);
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3b9ac4ba::C0(__f0) => {
v_60 = __f0.clone();
t_61 = v_10.f_0.clone();
t_62 = Big::S(1i64);
t_63 = __nm_badd(t_61, t_62);
t_64 = v_10.f_1.clone();
t_65 = t_6.f_1.clone();
t_66 = Tstrata_types_LedgerAmount { f_0: v_54 };
t_67 = Tstrata_types_LedgerLeg { f_0: v_57, f_1: t_65, f_2: t_66, f_3: v_60 };
t_68 = { let mut __t = t_64; let __v = t_67; __nm_push("strata.kernel.operations.Run.post_transaction", &mut __t, __v); __t };
t_69 = Tstd_Tuple2_73c56a23 { f_0: t_63, f_1: t_68 };
r_71 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C0(t_69)) };
}
__nm_Tstrata_types_Result_3b9ac4ba::C1(__f0) => {
v_70 = __f0.clone();
r_71 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(v_70)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstrata_types_Result_3847f1f4::C1(__f0) => {
v_72 = __f0.clone();
r_73 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(v_72)) };
}
_ => {
__nm_trap();
}
}
}
r_146 = r_73;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_74 = __f0.clone();
t_75 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_76 = a0.f_2.clone();
t_77 = t_76.f_0.clone();
t_78 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_77));
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(":")));
t_80 = __nm_cat(&*(t_79), &*(a1.clone()));
t_81 = __nm_cat(&*(t_80), &*(Arc::<str>::from(".amount")));
t_82 = v_10.f_0.clone();
t_83 = __nm_bdec(t_82);
t_84 = __nm_cat(&*(Arc::<str>::from("the amount of leg ")), &*(t_83));
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(" of step ")));
t_86 = __nm_cat(&*(t_85), &*(a1.clone()));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(" is ")));
t_88 = k_strata_kernel_types_Value_kind_9a8444fc(v_18);
t_89 = __nm_cat(&*(t_87), &*(t_88));
t_90 = __nm_cat(&*(t_89), &*(Arc::<str>::from(", not an int")));
t_91 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_75, t_81, t_90);
r_146 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(t_91)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_92 = __f0.clone();
t_93 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_94 = a0.f_2.clone();
t_95 = t_94.f_0.clone();
t_96 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_95));
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(":")));
t_98 = __nm_cat(&*(t_97), &*(a1.clone()));
t_99 = __nm_cat(&*(t_98), &*(Arc::<str>::from(".amount")));
t_100 = v_10.f_0.clone();
t_101 = __nm_bdec(t_100);
t_102 = __nm_cat(&*(Arc::<str>::from("the amount of leg ")), &*(t_101));
t_103 = __nm_cat(&*(t_102), &*(Arc::<str>::from(" of step ")));
t_104 = __nm_cat(&*(t_103), &*(a1.clone()));
t_105 = __nm_cat(&*(t_104), &*(Arc::<str>::from(" is ")));
t_106 = k_strata_kernel_types_Value_kind_9a8444fc(v_18);
t_107 = __nm_cat(&*(t_105), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(", not an int")));
t_109 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_93, t_99, t_108);
r_146 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(t_109)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_110 = __f0.clone();
t_111 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_112 = a0.f_2.clone();
t_113 = t_112.f_0.clone();
t_114 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_113));
t_115 = __nm_cat(&*(t_114), &*(Arc::<str>::from(":")));
t_116 = __nm_cat(&*(t_115), &*(a1.clone()));
t_117 = __nm_cat(&*(t_116), &*(Arc::<str>::from(".amount")));
t_118 = v_10.f_0.clone();
t_119 = __nm_bdec(t_118);
t_120 = __nm_cat(&*(Arc::<str>::from("the amount of leg ")), &*(t_119));
t_121 = __nm_cat(&*(t_120), &*(Arc::<str>::from(" of step ")));
t_122 = __nm_cat(&*(t_121), &*(a1.clone()));
t_123 = __nm_cat(&*(t_122), &*(Arc::<str>::from(" is ")));
t_124 = k_strata_kernel_types_Value_kind_9a8444fc(v_18);
t_125 = __nm_cat(&*(t_123), &*(t_124));
t_126 = __nm_cat(&*(t_125), &*(Arc::<str>::from(", not an int")));
t_127 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_111, t_117, t_126);
r_146 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(t_127)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_128 = __f0.clone();
t_129 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_130 = a0.f_2.clone();
t_131 = t_130.f_0.clone();
t_132 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_131));
t_133 = __nm_cat(&*(t_132), &*(Arc::<str>::from(":")));
t_134 = __nm_cat(&*(t_133), &*(a1.clone()));
t_135 = __nm_cat(&*(t_134), &*(Arc::<str>::from(".amount")));
t_136 = v_10.f_0.clone();
t_137 = __nm_bdec(t_136);
t_138 = __nm_cat(&*(Arc::<str>::from("the amount of leg ")), &*(t_137));
t_139 = __nm_cat(&*(t_138), &*(Arc::<str>::from(" of step ")));
t_140 = __nm_cat(&*(t_139), &*(a1.clone()));
t_141 = __nm_cat(&*(t_140), &*(Arc::<str>::from(" is ")));
t_142 = k_strata_kernel_types_Value_kind_9a8444fc(v_18);
t_143 = __nm_cat(&*(t_141), &*(t_142));
t_144 = __nm_cat(&*(t_143), &*(Arc::<str>::from(", not an int")));
t_145 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_129, t_135, t_144);
r_146 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(t_145)) };
}
_ => {
__nm_trap();
}
}
}
r_148 = r_146;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
v_147 = __f0.clone();
r_148 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(v_147)) };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_148;
}
__nm_Tstrata_types_Result_facc47af::C1(__f0) => {
v_149 = __f0.clone();
r_150 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(v_149)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_150;
t_7 = (t_7).wrapping_add(1u64);
}
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_facc47af::C0(__f0) => {
v_151 = __f0.clone();
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_152 = a0.f_2.clone();
t_153 = a0.f_3.clone();
t_154 = a0.f_4.clone();
t_155 = k_strata_kernel_operations_posting_key_1acdc483_u(t_152, t_153, t_154, a1);
r_163 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_155)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_156 = __f0.clone();
t_157 = k_strata_kernel_operations_Run_reference_t_44b88126_u(a0.clone(), a1.clone(), v_156);
{ let __nm_s = t_157;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_158 = __f0.clone();
t_159 = a0.f_2.clone();
t_160 = k_strata_kernel_operations_reference_key_c7658476_u(t_159, v_158, a1);
r_162 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_160)) };
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_161 = __f0.clone();
r_162 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(v_161)) };
}
_ => {
__nm_trap();
}
}
}
r_163 = r_162;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_163;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_164 = __f0.clone();
t_165 = a0.f_2.clone();
t_166 = t_165.f_0.clone();
t_167 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
t_168 = v_151.f_1.clone();
x_169 = Tstrata_types_LedgerTransaction { f_0: t_166, f_1: v_164, f_2: a3, f_3: t_167, f_4: t_168 };
t_170 = k_strata_kernel_operations_Run_ledger_stat_30f74622(a0.clone());
t_171 = a0.f_10.clone();
t_172 = a0.f_0.clone();
t_173 = k_strata_kernel_ledger_transaction_post_9fd77b34_u(t_170, t_171, x_169, t_172);
{ let __nm_s = t_173;
match &*__nm_s.v {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
v_174 = __f0.clone();
t_175 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_176 = k_strata_kernel_operations_Run_absorb_tran_a918e34a_u(a0, v_174);
r_179 = Tstd_Tuple2_5c75fa23 { f_0: t_175, f_1: t_176 };
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
v_177 = __f0.clone();
t_178 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_177)) };
r_179 = Tstd_Tuple2_5c75fa23 { f_0: t_178, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_182 = r_179;
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_180 = __f0.clone();
t_181 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_180)) };
r_182 = Tstd_Tuple2_5c75fa23 { f_0: t_181, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_185 = r_182;
}
__nm_Tstrata_types_Result_facc47af::C1(__f0) => {
v_183 = __f0.clone();
t_184 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_183)) };
r_185 = Tstd_Tuple2_5c75fa23 { f_0: t_184, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_185;
}

pub fn k_strata_kernel_operations_Run_refused_79d8c18d_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstrata_types_DomainError) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
t_0 = a2.f_0.clone();
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_2 = k_strata_types_ErrorKind_eq_2f326402_u(t_0, t_1);
if (t_2) != 0 {
r_23 = a2;
} else {
t_3 = a2.f_2.clone();
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_beq(t_4, t_5);
if (t_6) != 0 {
r_7 = a0.f_12.clone();
} else {
r_7 = a2.f_2.clone();
}
x_8 = r_7;
t_9 = a2.f_0.clone();
t_10 = __nm_cat(&*(Arc::<str>::from("step ")), &*(a1.clone()));
t_11 = a2.f_1.clone();
t_12 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_11));
t_13 = __nm_cat(&*(t_10), &*(t_12));
t_14 = a0.f_2.clone();
t_15 = t_14.f_0.clone();
t_16 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(":step:")));
t_18 = __nm_cat(&*(t_17), &*(a1));
t_19 = a2.f_1.clone();
t_20 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_18, t_19);
t_21 = { let mut __t = x_8; let __v = t_20; __nm_push("strata.kernel.operations.Run.refused", &mut __t, __v); __t };
t_22 = a2.f_3.clone();
r_23 = Tstrata_types_DomainError { f_0: t_9, f_1: t_13, f_2: t_21, f_3: t_22 };
}
return r_23;
}

pub fn k_strata_kernel_operations_Run_reverse_2c634c88_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Arc<str>, mut a3: Tstrata_types_Expr, mut a4: Arc<str>) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut t_4: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut t_5: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_21: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_22: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: Tstd_Tuple3_16466d56 = Tstd_Tuple3_16466d56::__nm_zero();
let mut r_28: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut v_34: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut v_36: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut v_41: Arc<str> = Arc::<str>::from("");
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Arc<str> = Arc::<str>::from("");
let mut v_46: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_47: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_48: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut v_50: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_51: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_53: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut v_54: Tstd_Tuple3_16466d56 = Tstd_Tuple3_16466d56::__nm_zero();
let mut r_55: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut t_56: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_57: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_68: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_69: Tstd_Tuple3_16466d56 = Tstd_Tuple3_16466d56::__nm_zero();
let mut t_70: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut t_71: Tstrata_types_Result_3847f1f4 = Tstrata_types_Result_3847f1f4::__nm_zero();
let mut v_72: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_73: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_74: Tstrata_types_Result_3b9ac4ba = Tstrata_types_Result_3b9ac4ba::__nm_zero();
let mut v_75: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_76: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut t_79: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_80: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_81: Big = Big::default();
let mut t_82: i64 = 0i64;
let mut t_83: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_84: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_87: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_88: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_91: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_92: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut t_93: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_94: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_95: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_96: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_97: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_98: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_99: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_100: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_101: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_102: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_103: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_104: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_105: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_106: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut r_107: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = t_0.f_6.clone();
t_2 = k_strata_kernel_definitions_all_steps_a0492d2e(t_1);
t_3 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.operations.Run.reverse");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_44cd6790::C0 => {
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
r_53 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
v_15 = __f3.clone();
r_53 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
r_53 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
v_22 = __f3.clone();
v_23 = __f4.clone();
v_24 = __f5.clone();
v_25 = __f6.clone();
t_26 = k_std_eq_str_3d2bf7a2_u(v_19, a2.clone());
if (t_26) != 0 {
t_27 = Tstd_Tuple3_16466d56 { f_0: v_20, f_1: v_21, f_2: v_22 };
r_28 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C1(t_27)) };
} else {
r_28 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
r_53 = r_28;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
v_32 = __f3.clone();
r_53 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
v_36 = __f3.clone();
r_53 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
r_53 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
v_43 = __f2.clone();
v_44 = __f3.clone();
r_53 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
v_47 = __f2.clone();
v_48 = __f3.clone();
r_53 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
v_52 = __f3.clone();
r_53 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
}
__nm_Tstd_Option_44cd6790::C1(__f0) => {
v_54 = __f0.clone();
r_55 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_55;
t_6 = (t_6).wrapping_add(1u64);
}
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_44cd6790::C0 => {
t_56 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_57 = a0.f_2.clone();
t_58 = t_57.f_0.clone();
t_59 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_58));
t_60 = __nm_cat(&*(t_59), &*(Arc::<str>::from(":")));
t_61 = __nm_cat(&*(t_60), &*(a1.clone()));
t_62 = __nm_cat(&*(t_61), &*(Arc::<str>::from(".posting")));
t_63 = __nm_cat(&*(Arc::<str>::from("step ")), &*(a1));
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" reverses ")));
t_65 = __nm_cat(&*(t_64), &*(a2));
t_66 = __nm_cat(&*(t_65), &*(Arc::<str>::from(", which is no posting step of the operation")));
t_67 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_56, t_62, t_66);
t_68 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_67)) };
r_107 = Tstd_Tuple2_5c75fa23 { f_0: t_68, f_1: a0 };
}
__nm_Tstd_Option_44cd6790::C1(__f0) => {
v_69 = __f0.clone();
t_70 = v_69.f_0.clone();
t_71 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u(a0.clone(), a1.clone(), t_70);
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3847f1f4::C0(__f0) => {
v_72 = __f0.clone();
t_73 = v_69.f_2.clone();
t_74 = k_strata_kernel_operations_Run_posting_sco_c0767987_u(a0.clone(), a1.clone(), t_73);
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3b9ac4ba::C0(__f0) => {
v_75 = __f0.clone();
t_76 = k_strata_kernel_operations_Run_reference_t_44b88126_u(a0.clone(), a1, a3);
{ let __nm_s = t_76;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_77 = __f0.clone();
t_78 = k_strata_kernel_operations_Run_ledger_stat_30f74622(a0.clone());
t_79 = a0.f_10.clone();
t_80 = v_69.f_1.clone();
t_81 = Big::S(0i64);
if (((__nm_blt(t_81.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_81.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.reverse", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_82 = ((__nm_btos(t_81)) as i64);
t_83 = Tstrata_types_LedgerAmount { f_0: t_82 };
t_84 = a0.f_2.clone();
t_85 = k_strata_kernel_operations_reversal_key_f4f91027_u(t_84, v_77.clone(), a2.clone());
t_86 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_87 = Tstrata_types_LedgerPostingRequest { f_0: v_72, f_1: t_80, f_2: t_83, f_3: t_85, f_4: a4, f_5: t_86, f_6: v_75 };
t_88 = a0.f_2.clone();
t_89 = k_strata_kernel_operations_reference_key_c7658476_u(t_88, v_77, a2);
t_90 = a0.f_0.clone();
t_91 = k_strata_kernel_ledger_reverse_after_464f7c88_u(t_78, t_79, t_87, t_89, t_90);
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e2eba7b7::C0(__f0) => {
v_92 = __f0.clone();
t_93 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_94 = k_strata_kernel_operations_Run_absorb_e6ffd4ab_u(a0, v_92);
r_97 = Tstd_Tuple2_5c75fa23 { f_0: t_93, f_1: t_94 };
}
__nm_Tstrata_types_Result_e2eba7b7::C1(__f0) => {
v_95 = __f0.clone();
t_96 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_95)) };
r_97 = Tstd_Tuple2_5c75fa23 { f_0: t_96, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_97;
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_98 = __f0.clone();
t_99 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_98)) };
r_100 = Tstd_Tuple2_5c75fa23 { f_0: t_99, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_103 = r_100;
}
__nm_Tstrata_types_Result_3b9ac4ba::C1(__f0) => {
v_101 = __f0.clone();
t_102 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_101)) };
r_103 = Tstd_Tuple2_5c75fa23 { f_0: t_102, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_103;
}
__nm_Tstrata_types_Result_3847f1f4::C1(__f0) => {
v_104 = __f0.clone();
t_105 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_104)) };
r_106 = Tstd_Tuple2_5c75fa23 { f_0: t_105, f_1: a0 };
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
return r_107;
}

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Arc<str>, mut a3: Tstrata_types_Expr, mut a4: Arc<str>) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut t_4: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut t_5: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_21: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_22: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut v_31: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_34: u8 = 0u8;
let mut r_35: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut v_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Arc<str> = Arc::<str>::from("");
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_47: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_48: Arc<str> = Arc::<str>::from("");
let mut v_49: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_50: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_52: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut v_53: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut r_54: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut t_55: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_56: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_67: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_68: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut t_69: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_72: Tstrata_types_Result_32aef005 = Tstrata_types_Result_32aef005::__nm_zero();
let mut t_73: Tstrata_types_Result_32aef005 = Tstrata_types_Result_32aef005::__nm_zero();
let mut t_74: Tstrata_types_TenantOperationLeg = Tstrata_types_TenantOperationLeg::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut v_78: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut t_80: Tstrata_types_Result_3847f1f4 = Tstrata_types_Result_3847f1f4::__nm_zero();
let mut v_81: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_82: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_83: Tstrata_types_Result_3b9ac4ba = Tstrata_types_Result_3b9ac4ba::__nm_zero();
let mut v_84: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_85: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_86: Big = Big::default();
let mut t_87: i64 = 0i64;
let mut t_88: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_89: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_90: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut v_91: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_92: Tstrata_types_Result_32aef005 = Tstrata_types_Result_32aef005::__nm_zero();
let mut v_93: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_94: Tstrata_types_Result_32aef005 = Tstrata_types_Result_32aef005::__nm_zero();
let mut v_95: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_96: Tstrata_types_Result_32aef005 = Tstrata_types_Result_32aef005::__nm_zero();
let mut v_97: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_98: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_103: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_104: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut t_105: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_106: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_109: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_110: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_111: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_112: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_113: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_114: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_115: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_116: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_117: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_118: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_119: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_120: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_121: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut r_122: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = t_0.f_6.clone();
t_2 = k_strata_kernel_definitions_all_steps_a0492d2e(t_1);
t_3 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.operations.Run.reverse_transaction");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3580dc77::C0 => {
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
r_52 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
v_15 = __f3.clone();
r_52 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
r_52 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
v_22 = __f3.clone();
v_23 = __f4.clone();
v_24 = __f5.clone();
v_25 = __f6.clone();
r_52 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
v_29 = __f3.clone();
r_52 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
v_33 = __f3.clone();
t_34 = k_std_eq_str_3d2bf7a2_u(v_30, a2.clone());
if (t_34) != 0 {
r_35 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C1(v_31)) };
} else {
r_35 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
r_52 = r_35;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
v_39 = __f3.clone();
r_52 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
v_42 = __f2.clone();
v_43 = __f3.clone();
r_52 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
v_47 = __f3.clone();
r_52 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
v_50 = __f2.clone();
v_51 = __f3.clone();
r_52 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_52;
}
__nm_Tstd_Option_3580dc77::C1(__f0) => {
v_53 = __f0.clone();
r_54 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_54;
t_6 = (t_6).wrapping_add(1u64);
}
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_3580dc77::C0 => {
t_55 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_56 = a0.f_2.clone();
t_57 = t_56.f_0.clone();
t_58 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_57));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(":")));
t_60 = __nm_cat(&*(t_59), &*(a1.clone()));
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(".transaction")));
t_62 = __nm_cat(&*(Arc::<str>::from("step ")), &*(a1));
t_63 = __nm_cat(&*(t_62), &*(Arc::<str>::from(" reverses ")));
t_64 = __nm_cat(&*(t_63), &*(a2));
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from(", which is no post-ledger-transaction step of the operation")));
t_66 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_55, t_61, t_65);
t_67 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_66)) };
r_122 = Tstd_Tuple2_5c75fa23 { f_0: t_67, f_1: a0 };
}
__nm_Tstd_Option_3580dc77::C1(__f0) => {
v_68 = __f0.clone();
t_69 = k_strata_kernel_operations_Run_reference_t_44b88126_u(a0.clone(), a1.clone(), a3);
{ let __nm_s = t_69;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_70 = __f0.clone();
t_71 = Arc::new(Vec::<Tstrata_types_LedgerLeg>::new());
t_72 = Tstrata_types_Result_32aef005 { v: Arc::new(__nm_Tstrata_types_Result_32aef005::C0(t_71)) };
t_73 = t_72;
t_75 = 0u64;
t_76 = (v_68.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.operations.Run.reverse_transaction");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = v_68[__nm_ix(t_75)].clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstrata_types_Result_32aef005::C0(__f0) => {
v_78 = __f0.clone();
t_79 = t_74.f_0.clone();
t_80 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u(a0.clone(), a1.clone(), t_79);
{ let __nm_s = t_80;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3847f1f4::C0(__f0) => {
v_81 = __f0.clone();
t_82 = t_74.f_2.clone();
t_83 = k_strata_kernel_operations_Run_posting_sco_c0767987_u(a0.clone(), a1.clone(), t_82);
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3b9ac4ba::C0(__f0) => {
v_84 = __f0.clone();
t_85 = t_74.f_1.clone();
t_86 = Big::S(0i64);
if (((__nm_blt(t_86.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_86.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.reverse_transaction", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_87 = ((__nm_btos(t_86)) as i64);
t_88 = Tstrata_types_LedgerAmount { f_0: t_87 };
t_89 = Tstrata_types_LedgerLeg { f_0: v_81, f_1: t_85, f_2: t_88, f_3: v_84 };
t_90 = { let mut __t = v_78; let __v = t_89; __nm_push("strata.kernel.operations.Run.reverse_transaction", &mut __t, __v); __t };
r_92 = Tstrata_types_Result_32aef005 { v: Arc::new(__nm_Tstrata_types_Result_32aef005::C0(t_90)) };
}
__nm_Tstrata_types_Result_3b9ac4ba::C1(__f0) => {
v_91 = __f0.clone();
r_92 = Tstrata_types_Result_32aef005 { v: Arc::new(__nm_Tstrata_types_Result_32aef005::C1(v_91)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_92;
}
__nm_Tstrata_types_Result_3847f1f4::C1(__f0) => {
v_93 = __f0.clone();
r_94 = Tstrata_types_Result_32aef005 { v: Arc::new(__nm_Tstrata_types_Result_32aef005::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_94;
}
__nm_Tstrata_types_Result_32aef005::C1(__f0) => {
v_95 = __f0.clone();
r_96 = Tstrata_types_Result_32aef005 { v: Arc::new(__nm_Tstrata_types_Result_32aef005::C1(v_95)) };
}
_ => {
__nm_trap();
}
}
}
t_73 = r_96;
t_75 = (t_75).wrapping_add(1u64);
}
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstrata_types_Result_32aef005::C0(__f0) => {
v_97 = __f0.clone();
t_98 = a0.f_2.clone();
t_99 = t_98.f_0.clone();
t_100 = a0.f_2.clone();
t_101 = k_strata_kernel_operations_reference_key_c7658476_u(t_100, v_70.clone(), a2.clone());
t_102 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
x_103 = Tstrata_types_LedgerTransaction { f_0: t_99, f_1: t_101, f_2: a4.clone(), f_3: t_102, f_4: v_97 };
t_104 = k_strata_kernel_operations_Run_ledger_stat_30f74622(a0.clone());
t_105 = a0.f_10.clone();
t_106 = a0.f_2.clone();
t_107 = k_strata_kernel_operations_reversal_key_f4f91027_u(t_106, v_70, a2);
t_108 = a0.f_0.clone();
t_109 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u(t_104, t_105, x_103, t_107, a4, t_108);
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
v_110 = __f0.clone();
t_111 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_112 = k_strata_kernel_operations_Run_absorb_tran_a918e34a_u(a0, v_110);
r_115 = Tstd_Tuple2_5c75fa23 { f_0: t_111, f_1: t_112 };
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
v_113 = __f0.clone();
t_114 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_113)) };
r_115 = Tstd_Tuple2_5c75fa23 { f_0: t_114, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_115;
}
__nm_Tstrata_types_Result_32aef005::C1(__f0) => {
v_116 = __f0.clone();
t_117 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_116)) };
r_118 = Tstd_Tuple2_5c75fa23 { f_0: t_117, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_121 = r_118;
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_119 = __f0.clone();
t_120 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_119)) };
r_121 = Tstd_Tuple2_5c75fa23 { f_0: t_120, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
}
_ => {
__nm_trap();
}
}
}
return r_122;
}

pub fn k_strata_kernel_operations_Run_step_4a55c8be_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_TenantOperationStep) -> Tstd_Tuple2_5c75fa23 {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_6: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_12: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut v_22: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut v_34: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_35: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_36: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_39: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_41: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
r_41 = k_strata_kernel_operations_Run_create_f82b0a67_u(a0, v_0, v_1, v_2);
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
v_6 = __f3.clone();
r_41 = k_strata_kernel_operations_Run_update_52cb69fd_u(a0, v_3, v_4, v_5, v_6);
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
r_41 = k_strata_kernel_operations_Run_delete_3da58a39_u(a0, v_7, v_8, v_9);
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
v_14 = __f4.clone();
v_15 = __f5.clone();
v_16 = __f6.clone();
r_41 = k_strata_kernel_operations_Run_post_4eba9b3e_u(a0, v_10, v_11, v_12, v_13, v_14, v_15, v_16);
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
v_20 = __f3.clone();
r_41 = k_strata_kernel_operations_Run_reverse_2c634c88_u(a0, v_17, v_18, v_19, v_20);
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
v_23 = __f2.clone();
v_24 = __f3.clone();
r_41 = k_strata_kernel_operations_Run_post_transa_471e04c4_u(a0, v_21, v_22, v_23, v_24);
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
v_28 = __f3.clone();
r_41 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u(a0, v_25, v_26, v_27, v_28);
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
v_32 = __f3.clone();
r_41 = k_strata_kernel_operations_Run_find_493ed76d_u(a0, v_29, v_30, v_31, v_32);
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
v_36 = __f3.clone();
r_41 = k_strata_kernel_operations_Run_branch_92dcbb42_u(a0, v_33, v_34, v_35, v_36);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
r_41 = k_strata_kernel_operations_Run_write_setti_8792b78b_u(a0, v_37, v_38, v_39, v_40);
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

pub fn k_strata_kernel_operations_Run_write_setti_8792b78b_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_OperationSettingLevel, mut a4: Tstrata_types_Expr) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut v_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_3: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut x_4: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_5: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_7: u64 = 0u64;
let mut t_8: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_9: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_10: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_11: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_12: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut v_13: Tstrata_kernel_settings_SettingDecision = Tstrata_kernel_settings_SettingDecision::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_16: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_17: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut x_21: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_22: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_32: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_34: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_35: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_37: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_38: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
t_0 = __nm_cat(&*(a1), &*(Arc::<str>::from(".value")));
t_1 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_0, a4);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_3 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_3 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
t_5 = a0.f_8.clone();
t_6 = a0.f_3.clone();
x_7 = k_strata_kernel_settings_held_revision_7c92cec4_u(t_5, a2.clone(), x_4.clone(), t_6);
t_8 = a0.f_8.clone();
t_9 = a0.f_0.clone();
t_10 = Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) };
t_11 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_2)) };
t_12 = k_strata_kernel_settings_write_setting_0e5ebbcf_u(t_8, t_9, a2, x_4, t_10, t_11, x_7);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f661cfd8::C0(__f0) => {
v_13 = __f0.clone();
t_14 = v_13.f_0.clone();
t_15 = a0.f_8.clone();
t_16 = t_15;
t_18 = 0u64;
t_19 = (t_14.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.operations.Run.write_setting");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_14[__nm_ix(t_18)].clone();
t_16 = k_strata_kernel_settings_apply_op_718af6f7_u(t_16, t_17);
t_18 = (t_18).wrapping_add(1u64);
}
x_21 = t_16;
t_22 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_23 = a0.f_10.clone();
t_24 = v_13.f_0.clone();
t_25 = k_std_array_concat_a6e108f0_u(t_23, t_24);
t_26 = a0.f_11.clone();
t_27 = v_13.f_1.clone();
t_28 = k_std_array_concat_9aadabf5_u(t_26, t_27);
t_29 = a0.f_12.clone();
t_30 = v_13.f_2.clone();
t_31 = k_std_array_concat_a022c4f7_u(t_29, t_30);
t_32 = Tstrata_kernel_operations_Run { f_8: x_21, f_10: t_25, f_11: t_28, f_12: t_31, ..a0 };
r_35 = Tstd_Tuple2_5c75fa23 { f_0: t_22, f_1: t_32 };
}
__nm_Tstrata_types_Result_f661cfd8::C1(__f0) => {
v_33 = __f0.clone();
t_34 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_33)) };
r_35 = Tstd_Tuple2_5c75fa23 { f_0: t_34, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_38 = r_35;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
v_36 = __f0.clone();
t_37 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_36)) };
r_38 = Tstd_Tuple2_5c75fa23 { f_0: t_37, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_38;
}

pub fn k_strata_kernel_operations_invoke_e24596bf_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Coverage, mut a2: Tstrata_types_Context, mut a3: Tstrata_types_TenantOperationId, mut a4: Tstd_Map_7ba94ddd, mut a5: Arc<str>) -> Tstrata_types_Result_738e0f60 {
let mut x_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_7: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut x_8: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_9: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut x_10: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_11: Tstd_Tuple2_c0967632 = Tstd_Tuple2_c0967632::__nm_zero();
let mut t_12: Tstrata_types_Result_6e16587e = Tstrata_types_Result_6e16587e::__nm_zero();
let mut v_13: Tstrata_kernel_operations_Invoker = Tstrata_kernel_operations_Invoker::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Tstd_Tuple2_868c1875 = Tstd_Tuple2_868c1875::__nm_zero();
let mut t_16: Tstrata_types_Result_a5566697 = Tstrata_types_Result_a5566697::__nm_zero();
let mut v_17: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_19: Tstd_Tuple2_75b16f8d = Tstd_Tuple2_75b16f8d::__nm_zero();
let mut t_20: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_21: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_22: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_24: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_25: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_26: u8 = 0u8;
let mut t_27: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_28: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_36: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_37: Tstrata_types_Result_8bc0bff1 = Tstrata_types_Result_8bc0bff1::__nm_zero();
let mut t_38: Tstrata_types_Result_8bc0bff1 = Tstrata_types_Result_8bc0bff1::__nm_zero();
let mut t_39: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_40: u64 = 0u64;
let mut t_41: u64 = 0u64;
let mut v_43: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_44: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_45: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_46: u8 = 0u8;
let mut t_47: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_49: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_52: Tstrata_types_Result_8bc0bff1 = Tstrata_types_Result_8bc0bff1::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_54: Tstrata_types_Result_8bc0bff1 = Tstrata_types_Result_8bc0bff1::__nm_zero();
let mut v_55: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_56: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_58: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_59: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_60: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_61: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_62: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_63: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_64: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_66: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_67: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
x_0 = a0.f_5.clone();
t_1 = k_strata_kernel_operations_operation_of_668aa93b_u(x_0, a3.clone());
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
t_2 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_4 = a3.f_0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("no operation ")), &*(t_4));
t_6 = k_strata_kernel_operations_refusal_7ee76be5_u(t_2, t_3, Arc::<str>::from("operation:exists"), t_5);
r_67 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_6)) };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_7 = __f0.clone();
x_8 = Tstrata_kernel_rules_Lookup { f_0: a0.clone(), f_1: a1.clone() };
x_9 = v_7.f_6.clone();
x_10 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_11 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u(a0.clone(), a2.clone(), a3.clone(), v_7.clone(), a5.clone(), x_10);
t_12 = t_11.f_0.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6e16587e::C0(__f0) => {
v_13 = __f0.clone();
t_14 = t_11.f_1.clone();
t_15 = k_strata_kernel_operations_stage_inputs_bb45d167_u(a3.clone(), v_7.clone(), a4, t_14);
t_16 = t_15.f_0.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a5566697::C0(__f0) => {
v_17 = __f0.clone();
t_18 = t_15.f_1.clone();
t_19 = k_strata_kernel_operations_stage_subject_4dc94d13_u(x_8.clone(), a2.clone(), a3.clone(), v_7.clone(), v_17.clone(), t_18);
t_20 = t_19.f_0.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_21 = __f0.clone();
t_22 = v_13.f_1.clone();
t_23 = t_19.f_1.clone();
t_24 = k_strata_kernel_operations_stage_condition_fa9352fa_u(x_8, a2.clone(), a3.clone(), v_7.clone(), t_22, v_17.clone(), v_21.clone(), t_23);
t_25 = t_24.f_0.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_26 = __f0.clone();
t_27 = v_13.f_0.clone();
t_28 = v_13.f_1.clone();
t_29 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_30 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_31 = t_24.f_1.clone();
t_32 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
t_33 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
t_34 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
t_35 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_36 = Tstrata_kernel_operations_Run { f_0: a2, f_1: v_7, f_2: a3, f_3: t_27, f_4: a5, f_5: t_28, f_6: v_21, f_7: v_17, f_8: a0.clone(), f_9: a1, f_10: t_29, f_11: t_30, f_12: t_31, f_13: t_32, f_14: t_33, f_15: t_34, f_16: t_35 };
t_37 = Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C0(t_36)) };
t_38 = t_37;
t_40 = 0u64;
t_41 = (x_9.len() as u64);
'l_L_42: loop {
__nm_tick("strata.kernel.operations.invoke");
if ((((t_40) >= (t_41)) as u8)) != 0 {
break 'l_L_42;
} else {
}
t_39 = x_9[__nm_ix(t_40)].clone();
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8bc0bff1::C0(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_operations_Run_step_4a55c8be_u(v_43, t_39.clone());
t_45 = t_44.f_0.clone();
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_46 = __f0.clone();
t_47 = t_44.f_1.clone();
r_52 = Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C0(t_47)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_48 = __f0.clone();
t_49 = t_44.f_1.clone();
t_50 = k_strata_kernel_operations_step_id_655837f6(t_39);
t_51 = k_strata_kernel_operations_Run_refused_79d8c18d_u(t_49, t_50, v_48);
r_52 = Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C1(t_51)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_8bc0bff1::C1(__f0) => {
v_53 = __f0.clone();
r_54 = Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C1(v_53)) };
}
_ => {
__nm_trap();
}
}
}
t_38 = r_54;
t_40 = (t_40).wrapping_add(1u64);
}
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8bc0bff1::C0(__f0) => {
v_55 = __f0.clone();
t_56 = k_strata_kernel_operations_Run_finish_8c83633b_u(v_55, a0);
r_58 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_56)) };
}
__nm_Tstrata_types_Result_8bc0bff1::C1(__f0) => {
v_57 = __f0.clone();
r_58 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_57)) };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_59 = __f0.clone();
r_60 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_59)) };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_60;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_61 = __f0.clone();
r_62 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_61)) };
}
_ => {
__nm_trap();
}
}
}
r_64 = r_62;
}
__nm_Tstrata_types_Result_a5566697::C1(__f0) => {
v_63 = __f0.clone();
r_64 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_63)) };
}
_ => {
__nm_trap();
}
}
}
r_66 = r_64;
}
__nm_Tstrata_types_Result_6e16587e::C1(__f0) => {
v_65 = __f0.clone();
r_66 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_65)) };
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
return r_67;
}

pub fn k_strata_kernel_operations_reversal_key_f4f91027_u(mut a0: Tstrata_types_TenantOperationId, mut a1: Arc<str>, mut a2: Arc<str>) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from(":")), &*(a2));
t_2 = __nm_cat(&*(a1), &*(t_1));
t_3 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_2));
t_4 = __nm_cat(&*(t_0), &*(t_3));
return __nm_cat(&*(Arc::<str>::from("rev:")), &*(t_4));
}

pub fn k_strata_kernel_retention_DAY_MS_182bea12(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_retention_cutoff_c18b6553_u(mut a0: Tstrata_types_RetentionRule, mut a1: Tstrata_types_Timestamp) -> i64 {
let mut t_0: u32 = 0u32;
let mut t_1: Big = Big::default();
let mut t_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut t_5: i64 = 0i64;
let mut t_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut r_12: Big = Big::default();
t_0 = a0.f_0.clone();
t_1 = __nm_bofu(((t_0) as u128));
t_2 = k_strata_kernel_retention_DAY_MS_182bea12(0u8);
t_3 = __nm_bofs(((t_2) as i128));
x_4 = __nm_bmul(t_1, t_3);
t_5 = a1.f_0.clone();
t_6 = __nm_bofs(((t_5) as i128));
x_7 = __nm_bsub(t_6, x_4);
t_8 = __nm_blit("9223372036854775808");
t_9 = __nm_bneg(t_8);
t_10 = __nm_blt(x_7.clone(), t_9);
if (t_10) != 0 {
t_11 = __nm_blit("9223372036854775808");
r_12 = __nm_bneg(t_11);
} else {
r_12 = x_7;
}
if (((__nm_blt(r_12.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), r_12.clone())))) != 0 {
__nm_fail("strata.kernel.retention.cutoff", &*(Arc::<str>::from("i64 out of range")));
} else {
}
return ((__nm_btos(r_12)) as i64);
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_ObjectTypeId, mut a3: Arc<Vec<Tstrata_types_RecordId>>) -> Tstrata_types_Result_8e5aa5ab {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_2: u8 = 0u8;
let mut x_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_5: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_6: Big = Big::default();
let mut t_7: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_8: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_14: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_15: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_19: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_23: Big = Big::default();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_29: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_35: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
let mut t_36: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut t_37: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut t_38: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut v_42: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
let mut t_43: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_44: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_45: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_46: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_47: u8 = 0u8;
let mut r_48: u8 = 0u8;
let mut t_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: u64 = 0u64;
let mut t_53: Big = Big::default();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_58: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
let mut t_59: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_60: u8 = 0u8;
let mut t_61: u8 = 0u8;
let mut t_62: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: u64 = 0u64;
let mut t_66: Big = Big::default();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
let mut t_72: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_74: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut t_75: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut t_76: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_77: u64 = 0u64;
let mut t_78: u64 = 0u64;
let mut v_80: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_81: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_83: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_85: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_86: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_87: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_88: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_89: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_90: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_91: u64 = 0u64;
let mut t_92: u64 = 0u64;
let mut t_94: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_95: u8 = 0u8;
let mut t_96: u8 = 0u8;
let mut t_97: u8 = 0u8;
let mut t_98: u8 = 0u8;
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_102: u64 = 0u64;
let mut t_103: Big = Big::default();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut r_106: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_107: Arc<str> = Arc::<str>::from("");
let mut r_108: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_109: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_110: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_111: Arc<str> = Arc::<str>::from("");
let mut r_112: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_113: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_114: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_115: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_116: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_117: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_118: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_119: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_120: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_121: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_122: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_123: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_124: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_125: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
let mut v_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: u64 = 0u64;
let mut t_131: Big = Big::default();
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_137: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
let mut r_138: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut v_139: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_140: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut r_141: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut r_142: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut r_143: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut v_144: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_145: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut v_146: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_147: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut x_148: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut v_149: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
let mut t_150: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_151: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_153: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_154: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_155: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_156: Big = Big::default();
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_163: Big = Big::default();
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_168: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_169: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_170: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_171: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_172: Tstrata_kernel_retention_Expiry = Tstrata_kernel_retention_Expiry::__nm_zero();
let mut v_173: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_174: Tstrata_types_Result_8e5aa5ab = Tstrata_types_Result_8e5aa5ab::__nm_zero();
let mut r_175: Tstrata_types_Result_8e5aa5ab = Tstrata_types_Result_8e5aa5ab::__nm_zero();
let mut r_176: Tstrata_types_Result_8e5aa5ab = Tstrata_types_Result_8e5aa5ab::__nm_zero();
let mut r_177: Tstrata_types_Result_8e5aa5ab = Tstrata_types_Result_8e5aa5ab::__nm_zero();
let mut t_178: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_179: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_180: Tstrata_types_Result_8e5aa5ab = Tstrata_types_Result_8e5aa5ab::__nm_zero();
t_0 = a1.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_2 = 1u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_2 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_1 = __f0.clone();
r_2 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_2) != 0 {
x_3 = a0.f_0.clone();
x_4 = x_3.f_5.clone();
x_5 = x_4.f_1.clone();
x_6 = __nm_bofu((((a3.len() as u64)) as u128));
t_7 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_8 = k_std_map_get_72d7be2b_u(t_7, x_5, a2.clone());
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_9 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_10 = a2.f_0.clone();
t_11 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_10));
t_12 = k_strata_kernel_retention_refuse_9bfe1053_u(t_9, Arc::<str>::from("retention:object_exists"), t_11);
r_177 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C1(t_12)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_13 = __f0.clone();
t_14 = v_13.f_4.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
t_15 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_16 = a2.f_0.clone();
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" declares no retention")));
t_18 = k_strata_kernel_retention_refuse_9bfe1053_u(t_15, Arc::<str>::from("retention:type_has_a_rule"), t_17);
r_176 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C1(t_18)) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_19 = __f0.clone();
t_20 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_21 = __nm_blt(t_20, x_6);
if (t_21) != 0 {
t_22 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_23 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_24 = __nm_bdec(t_23);
t_25 = __nm_cat(&*(Arc::<str>::from("at most ")), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" records are deleted in one decision")));
t_27 = k_strata_kernel_retention_refuse_9bfe1053_u(t_22, Arc::<str>::from("retention:batch"), t_26);
r_175 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C1(t_27)) };
} else {
t_28 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_29 = k_std_set_of_array_fe1d3d68_u(t_28, a3);
t_30 = k_std_set_elements_2ae49379(t_29);
t_31 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_32 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_33 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
t_34 = Arc::new(Vec::<Arc<str>>::new());
t_35 = Tstd_Tuple4_0b32b26f { f_0: t_31, f_1: t_32, f_2: t_33, f_3: t_34 };
t_36 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(t_35)) };
t_37 = t_36;
t_39 = 0u64;
t_40 = (t_30.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.retention.decide");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = t_30[__nm_ix(t_39)].clone();
{ let __nm_s = t_37.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_20cd49ee::C0(__f0) => {
v_42 = __f0.clone();
t_43 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), a2.clone(), t_38.clone());
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_44 = __f0.clone();
{ let __nm_s = v_44;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_143 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(v_42)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_45 = __f0.clone();
t_46 = v_13.f_10.clone();
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_48 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_47 = __f0.clone();
r_48 = v_47;
}
_ => {
__nm_trap();
}
}
}
if (r_48) != 0 {
t_49 = v_42.f_3.clone();
t_50 = a2.f_0.clone();
t_51 = __nm_cat(&*(t_50), &*(Arc::<str>::from(" ")));
t_52 = t_38.f_0.clone();
t_53 = __nm_bofu(((t_52) as u128));
t_54 = __nm_bdec(t_53);
t_55 = __nm_cat(&*(t_51), &*(t_54));
t_56 = __nm_cat(&*(t_55), &*(Arc::<str>::from(": the type is append-only")));
t_57 = { let mut __t = t_49; let __v = t_56; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_58 = Tstd_Tuple4_0b32b26f { f_3: t_57, ..v_42 };
r_142 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(t_58)) };
} else {
t_59 = a1.f_3.clone();
t_60 = k_strata_kernel_retention_ended_a1e8debd_u(v_13.clone(), v_45.clone(), t_59);
t_61 = ((t_60) ^ (1u8));
if (t_61) != 0 {
t_62 = v_42.f_3.clone();
t_63 = a2.f_0.clone();
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" ")));
t_65 = t_38.f_0.clone();
t_66 = __nm_bofu(((t_65) as u128));
t_67 = __nm_bdec(t_66);
t_68 = __nm_cat(&*(t_64), &*(t_67));
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(": its retention has not ended")));
t_70 = { let mut __t = t_62; let __v = t_69; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_71 = Tstd_Tuple4_0b32b26f { f_3: t_70, ..v_42 };
r_141 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(t_71)) };
} else {
t_72 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(x_4.clone(), a2.clone());
t_73 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_74 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_73)) };
t_75 = t_74;
t_77 = 0u64;
t_78 = (t_72.len() as u64);
'l_L_79: loop {
__nm_tick("strata.kernel.retention.decide");
if ((((t_77) >= (t_78)) as u8)) != 0 {
break 'l_L_79;
} else {
}
t_76 = t_72[__nm_ix(t_77)].clone();
{ let __nm_s = t_75.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6ca7fa5c::C0(__f0) => {
v_80 = __f0.clone();
{ let __nm_s = v_80;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_81 = t_76.f_0.clone();
x_82 = t_81.f_0.clone();
t_83 = t_76.f_1.clone();
x_84 = t_83.f_0.clone();
t_85 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_38.clone())) };
x_86 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a0.clone(), x_82.clone(), x_84, t_85);
{ let __nm_s = x_86;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_87 = __f0.clone();
t_88 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_89 = t_88;
t_91 = 0u64;
t_92 = (v_87.len() as u64);
'l_L_93: loop {
__nm_tick("strata.kernel.retention.decide");
if ((((t_91) >= (t_92)) as u8)) != 0 {
break 'l_L_93;
} else {
}
t_90 = v_87[__nm_ix(t_91)].clone();
{ let __nm_s = t_89.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_94 = t_90.f_0.clone();
t_95 = k_strata_types_RecordId_eq_5262f089_u(t_94, t_38.clone());
t_96 = k_strata_types_ObjectTypeId_eq_ee014195_u(x_82.clone(), a2.clone());
t_97 = ((t_95) & (t_96));
t_98 = ((t_97) ^ (1u8));
if (t_98) != 0 {
t_99 = x_82.f_0.clone();
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(" ")));
t_101 = t_90.f_0.clone();
t_102 = t_101.f_0.clone();
t_103 = __nm_bofu(((t_102) as u128));
t_104 = __nm_bdec(t_103);
t_105 = __nm_cat(&*(t_100), &*(t_104));
r_106 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_105)) };
} else {
r_106 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_108 = r_106;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_107 = __f0.clone();
r_108 = t_89;
}
_ => {
__nm_trap();
}
}
}
t_89 = r_108;
t_91 = (t_91).wrapping_add(1u64);
}
r_110 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_89)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_109 = __f0.clone();
r_110 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C1(v_109)) };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_110;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_111 = __f0.clone();
r_112 = t_75;
}
_ => {
__nm_trap();
}
}
}
r_114 = r_112;
}
__nm_Tstrata_types_Result_6ca7fa5c::C1(__f0) => {
v_113 = __f0.clone();
r_114 = t_75;
}
_ => {
__nm_trap();
}
}
}
t_75 = r_114;
t_77 = (t_77).wrapping_add(1u64);
}
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6ca7fa5c::C0(__f0) => {
v_115 = __f0.clone();
{ let __nm_s = v_115;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_116 = v_42.f_0.clone();
t_117 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C4(a2.clone(), t_38.clone())) };
t_118 = { let mut __t = t_116; let __v = t_117; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_119 = v_42.f_1.clone();
t_120 = k_strata_kernel_retention_without_personal_2fd24d6e_u(v_13.clone(), v_45);
t_121 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C5(t_120)) };
t_122 = { let mut __t = t_119; let __v = t_121; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_123 = v_42.f_2.clone();
t_124 = { let mut __t = t_123; let __v = t_38; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_125 = Tstd_Tuple4_0b32b26f { f_0: t_118, f_1: t_122, f_2: t_124, ..v_42 };
r_138 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(t_125)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_126 = __f0.clone();
t_127 = v_42.f_3.clone();
t_128 = a2.f_0.clone();
t_129 = __nm_cat(&*(t_128), &*(Arc::<str>::from(" ")));
t_130 = t_38.f_0.clone();
t_131 = __nm_bofu(((t_130) as u128));
t_132 = __nm_bdec(t_131);
t_133 = __nm_cat(&*(t_129), &*(t_132));
t_134 = __nm_cat(&*(t_133), &*(Arc::<str>::from(": still referred to by ")));
t_135 = __nm_cat(&*(t_134), &*(v_126));
t_136 = { let mut __t = t_127; let __v = t_135; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_137 = Tstd_Tuple4_0b32b26f { f_3: t_136, ..v_42 };
r_138 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(t_137)) };
}
_ => {
__nm_trap();
}
}
}
r_140 = r_138;
}
__nm_Tstrata_types_Result_6ca7fa5c::C1(__f0) => {
v_139 = __f0.clone();
r_140 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C1(v_139)) };
}
_ => {
__nm_trap();
}
}
}
r_141 = r_140;
}
r_142 = r_141;
}
r_143 = r_142;
}
_ => {
__nm_trap();
}
}
}
r_145 = r_143;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_144 = __f0.clone();
r_145 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C1(v_144)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_145;
}
__nm_Tstrata_types_Result_20cd49ee::C1(__f0) => {
v_146 = __f0.clone();
r_147 = t_37;
}
_ => {
__nm_trap();
}
}
}
t_37 = r_147;
t_39 = (t_39).wrapping_add(1u64);
}
x_148 = t_37;
{ let __nm_s = x_148;
match &*__nm_s.v {
__nm_Tstrata_types_Result_20cd49ee::C0(__f0) => {
v_149 = __f0.clone();
t_150 = v_149.f_0.clone();
t_151 = v_149.f_1.clone();
t_152 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_153 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("retention:system_only"), Arc::<str>::from("the system retention principal decides"));
t_154 = { let mut __t = t_152; let __v = t_153; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_155 = v_149.f_2.clone();
t_156 = __nm_bofu((((t_155.len() as u64)) as u128));
t_157 = __nm_bdec(t_156);
t_158 = __nm_cat(&*(t_157), &*(Arc::<str>::from(" of ")));
t_159 = a2.f_0.clone();
t_160 = __nm_cat(&*(t_158), &*(t_159));
t_161 = __nm_cat(&*(t_160), &*(Arc::<str>::from(" deleted, ")));
t_162 = v_149.f_3.clone();
t_163 = __nm_bofu((((t_162.len() as u64)) as u128));
t_164 = __nm_bdec(t_163);
t_165 = __nm_cat(&*(t_161), &*(t_164));
t_166 = __nm_cat(&*(t_165), &*(Arc::<str>::from(" kept")));
t_167 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("retention:period_ended"), t_166);
t_168 = { let mut __t = t_154; let __v = t_167; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_169 = v_149.f_2.clone();
t_170 = v_149.f_3.clone();
t_171 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C10(a2, t_169, t_170)) };
t_172 = Tstrata_kernel_retention_Expiry { f_0: t_150, f_1: t_151, f_2: t_168, f_3: t_171 };
r_174 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C0(t_172)) };
}
__nm_Tstrata_types_Result_20cd49ee::C1(__f0) => {
v_173 = __f0.clone();
r_174 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C1(v_173)) };
}
_ => {
__nm_trap();
}
}
}
r_175 = r_174;
}
r_176 = r_175;
}
_ => {
__nm_trap();
}
}
}
r_177 = r_176;
}
_ => {
__nm_trap();
}
}
}
r_180 = r_177;
} else {
t_178 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_179 = k_strata_kernel_retention_refuse_9bfe1053_u(t_178, Arc::<str>::from("retention:system_only"), Arc::<str>::from("only the system retention principal deletes records whose retention has ended"));
r_180 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C1(t_179)) };
}
return r_180;
}

pub fn k_strata_kernel_retention_ended_a1e8debd_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_Timestamp) -> u8 {
let mut t_0: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_1: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_2: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_3: i64 = 0i64;
let mut t_4: i64 = 0i64;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
t_0 = a0.f_4.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_6 = 0u8;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_retention_start_of_e3f43516_u(v_1.clone(), a1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_retention_cutoff_c18b6553_u(v_1, a2);
r_5 = (((v_3) <= (t_4)) as u8);
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_retention_refuse_9bfe1053_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<str>, mut a2: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, a2.clone());
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.retention.refuse", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_3);
}

pub fn k_strata_kernel_retention_start_of_e3f43516_u(mut a0: Tstrata_types_RetentionRule, mut a1: Tstrata_types_Record) -> Tstd_Option_960e8fd3 {
let mut t_0: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_1: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_2: i64 = 0i64;
let mut t_3: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_4: i64 = 0i64;
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_7: u8 = 0u8;
let mut v_8: i64 = 0i64;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: i64 = 0i64;
let mut v_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_13: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_14: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
t_1 = a1.f_4.clone();
t_2 = t_1.f_0.clone();
r_14 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_2)) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
t_3 = a1.f_5.clone();
t_4 = t_3.f_0.clone();
r_14 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_4)) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_5 = __f0.clone();
t_6 = k_strata_kernel_state_Record_get_4ef205d7_u(a1, v_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_7 = __f0.clone();
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_8 = __f0.clone();
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_9 = __f0.clone();
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_10 = __f0.clone();
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_10)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_11 = __f0.clone();
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_12 = __f0.clone();
r_13 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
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

pub fn k_strata_kernel_retention_without_personal_2fd24d6e_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record) -> Tstrata_types_Record {
let mut t_0: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_2: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_3: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut t_4: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut t_5: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_11: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_12: u8 = 0u8;
let mut v_13: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_17: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut r_23: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut x_24: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut x_25: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_26: u8 = 0u8;
let mut t_27: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_31: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_32: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_33: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_35: u64 = 0u64;
let mut t_36: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_37: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_38: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
t_0 = a0.f_2.clone();
t_1 = k_std_map_entries_c5154c12(t_0);
t_2 = a1.f_6.clone();
t_3 = Tstd_Tuple2_d5b17545 { f_0: t_2, f_1: 0u8 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.retention.without_personal");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_1[__nm_ix(t_6)].clone();
t_9 = t_5.f_1.clone();
t_10 = t_9.f_7.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
t_11 = t_4.f_0.clone();
t_12 = t_4.f_1.clone();
r_23 = Tstd_Tuple2_d5b17545 { f_0: t_11, f_1: t_12 };
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_13 = __f0.clone();
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = t_4.f_0.clone();
t_16 = t_5.f_0.clone();
t_17 = k_std_map_remove_2e3a8cee_u(t_14, t_15, t_16);
t_18 = t_4.f_1.clone();
t_19 = v_13.f_1.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_21 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_20 = __f0.clone();
r_21 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_22 = ((t_18) | (r_21));
r_23 = Tstd_Tuple2_d5b17545 { f_0: t_17, f_1: t_22 };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_23;
t_6 = (t_6).wrapping_add(1u64);
}
x_24 = t_4;
x_25 = x_24.f_0.clone();
x_26 = x_24.f_1.clone();
if (x_26) != 0 {
t_27 = a1.f_0.clone();
t_28 = a1.f_1.clone();
t_29 = a1.f_2.clone();
t_30 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
t_31 = a1.f_4.clone();
t_32 = a1.f_5.clone();
r_39 = Tstrata_types_Record { f_0: t_27, f_1: t_28, f_2: t_29, f_3: t_30, f_4: t_31, f_5: t_32, f_6: x_25 };
} else {
t_33 = a1.f_0.clone();
t_34 = a1.f_1.clone();
t_35 = a1.f_2.clone();
t_36 = a1.f_3.clone();
t_37 = a1.f_4.clone();
t_38 = a1.f_5.clone();
r_39 = Tstrata_types_Record { f_0: t_33, f_1: t_34, f_2: t_35, f_3: t_36, f_4: t_37, f_5: t_38, f_6: x_25 };
}
return r_39;
}

pub fn k_strata_kernel_settings_held_revision_7c92cec4_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingId, mut a2: Tstrata_types_SettingLevel, mut a3: Tstrata_types_PrincipalId) -> u64 {
let mut t_0: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_1: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_4: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_5: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_9: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_10: u64 = 0u64;
let mut t_11: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_12: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_15: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_19: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_20: u64 = 0u64;
let mut r_21: u64 = 0u64;
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_21 = 0u64;
}
__nm_Tstrata_types_SettingLevel::C1 => {
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_8 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = v_1.f_0.clone();
t_4 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_5 = a0.f_0.clone();
t_6 = t_5.f_0.clone();
t_7 = k_strata_kernel_settings_override_key_33b5d0f9_u(a1, t_4, t_6);
r_8 = k_std_map_get_13336c4e_u(t_2, t_3, t_7);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_8;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_10 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_9 = __f0.clone();
r_10 = v_9.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
r_21 = r_10;
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_21 = 0u64;
}
__nm_Tstrata_types_SettingLevel::C3 => {
t_11 = a0.f_8.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_18 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = v_12.f_0.clone();
t_15 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
t_16 = a3.f_0.clone();
t_17 = k_strata_kernel_settings_override_key_33b5d0f9_u(a1, t_15, t_16);
r_18 = k_std_map_get_13336c4e_u(t_13, t_14, t_17);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_18;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_20 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_19 = __f0.clone();
r_20 = v_19.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
r_21 = r_20;
}
_ => {
__nm_trap();
}
}
}
return r_21;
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

pub fn k_strata_kernel_summary_Declared_key_486709be(mut a0: Tstrata_kernel_summary_Declared) -> Arc<str> {
let mut t_0: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_1: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_3: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a0.f_1.clone();
t_2 = t_0.f_0.clone();
t_3 = t_1.f_0.clone();
t_4 = t_2.f_0.clone();
t_5 = t_3.f_0.clone();
return k_strata_kernel_summary_key_fbce29db_u(t_4, t_5);
}

pub fn k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("summary-fan-out-exceeded");
}

pub fn k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("summary-not-eligible");
}

pub fn k_strata_kernel_summary_Recount_add_60caf3e1_u(mut a0: Tstrata_kernel_summary_Recount, mut a1: Arc<Vec<Tstrata_types_Record>>) -> Tstrata_kernel_summary_Recount {
let mut t_0: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
let mut t_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_6: u64 = 0u64;
let mut x_7: u64 = 0u64;
let mut t_8: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_11: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut x_12: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut x_15: Big = Big::default();
let mut t_16: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_17: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_18: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_19: Big = Big::default();
let mut t_20: i128 = 0i128;
let mut x_21: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_22: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_23: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_24: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_25: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_26: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_27: Big = Big::default();
let mut r_28: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.summary.Recount.add");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
t_5 = t_0.f_0.clone();
t_6 = t_0.f_3.clone();
x_7 = (t_6).wrapping_add(1u64);
t_8 = t_5.f_0.clone();
t_9 = k_strata_kernel_summary_selected_935e2e75_u(t_8, t_1.clone());
if (t_9) != 0 {
t_10 = t_5.f_1.clone();
t_11 = t_0.f_1.clone();
x_12 = k_strata_kernel_summary_group_keys_9c9ebc17_u(t_1.clone(), t_10, t_11);
t_13 = t_0.f_4.clone();
t_14 = __nm_bofu((((x_12.len() as u64)) as u128));
x_15 = k_std_int_max_e3d80f03_u(t_13, t_14);
t_16 = t_0.f_2.clone();
t_17 = t_5.f_1.clone();
t_18 = t_0.f_1.clone();
t_19 = Big::S(1i64);
if (((__nm_blt(t_19.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_19.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Recount.add", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_20 = ((__nm_btos(t_19)) as i128);
x_21 = k_strata_kernel_summary_count_in_f7b5c95d_u(t_16, t_17, t_18, t_1, x_12, t_20);
t_22 = t_0.f_0.clone();
t_23 = t_0.f_1.clone();
r_28 = Tstrata_kernel_summary_Recount { f_0: t_22, f_1: t_23, f_2: x_21, f_3: x_7, f_4: x_15 };
} else {
t_24 = t_0.f_0.clone();
t_25 = t_0.f_1.clone();
t_26 = t_0.f_2.clone();
t_27 = t_0.f_4.clone();
r_28 = Tstrata_kernel_summary_Recount { f_0: t_24, f_1: t_25, f_2: t_26, f_3: x_7, f_4: t_27 };
}
t_0 = r_28;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_strata_kernel_summary_Recount_finish_1792b553_u(mut a0: Tstrata_kernel_summary_Recount, mut a1: Tstrata_types_SchemaVersion) -> Tstrata_types_SummaryState {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut t_6: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Tstd_Tuple2_2dbfe524 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524>);
let mut t_7: Arc<Vec<Tstd_Tuple2_2dbfe524>> = Arc::new(Vec::new());
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = a0.f_2.clone();
t_2 = k_strata_kernel_summary_to_groups_9e5814fd(t_1);
t_6 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstd_Tuple2_2dbfe524 { k_strata_kernel_summary_Recount_finish_1792b553_u_l_3(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524>) };
t_7 = Arc::new(Vec::<Tstd_Tuple2_2dbfe524>::new());
t_8 = 0u64;
t_9 = (t_2.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.summary.Recount.finish");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
{ let __v = (&*(t_6.clone()))(t_2[__nm_ix(t_8)].clone()); __nm_push("strata.kernel.summary.Recount.finish", &mut t_7, __v); }
t_8 = (t_8).wrapping_add(1u64);
}
t_11 = k_std_map_of_entries_850b5aae_u(t_0, t_7);
return Tstrata_types_SummaryState { f_0: a1, f_1: 1u8, f_2: t_11 };
}

pub fn k_strata_kernel_summary_Recount_finish_1792b553_u_l_3(mut a0: Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524 {
let mut t_4: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_5: Arc<str> = Arc::<str>::from("");
t_4 = a0.f_0.clone();
t_5 = k_strata_kernel_summary_group_id_cddc7b72(t_4);
return Tstd_Tuple2_2dbfe524 { f_0: t_5, f_1: a0 };
}

pub fn k_strata_kernel_summary_Recount_new_607fe1ea_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>) -> Tstd_Option_35bbee93 {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_2: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_3: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_4: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_5: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_6: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_7: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
let mut r_10: Tstd_Option_35bbee93 = Tstd_Option_35bbee93::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_summary_declared_36903441(a0.clone());
t_2 = k_std_map_get_fde456ee_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_10 = Tstd_Option_35bbee93 { v: Arc::new(__nm_Tstd_Option_35bbee93::C0) };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_0.clone();
t_5 = v_3.f_1.clone();
t_6 = k_strata_kernel_summary_types_of_0fb3112a_u(a0, t_4, t_5);
t_7 = k_std_map_empty_dce0a4cc();
t_8 = Big::S(0i64);
t_9 = Tstrata_kernel_summary_Recount { f_0: v_3, f_1: t_6, f_2: t_7, f_3: 0u64, f_4: t_8 };
r_10 = Tstd_Option_35bbee93 { v: Arc::new(__nm_Tstd_Option_35bbee93::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_kernel_summary_Recount_object_9e8c453a(mut a0: Tstrata_kernel_summary_Recount) -> Tstrata_types_ObjectTypeId {
let mut t_0: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_1: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_0.clone();
return t_1.f_1.clone();
}

pub fn k_strata_kernel_summary_build_in_commit_be172949_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<str>, mut a3: Tstd_Map_3aa39e81) -> Tstd_Option_00c91c4d {
let mut t_0: Tstd_Option_35bbee93 = Tstd_Option_35bbee93::__nm_zero();
let mut v_1: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
let mut x_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_4: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_16: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstd_Tuple2_ad008f3c>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_20: Tstd_Tuple2_ad008f3c = Tstd_Tuple2_ad008f3c::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_28: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_29: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut r_30: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_31: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_33: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
let mut t_34: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_35: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_36: Big = Big::default();
let mut t_37: Tstd_Tuple2_0451acd2 = Tstd_Tuple2_0451acd2::__nm_zero();
let mut v_38: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_39: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
let mut r_40: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
t_0 = k_strata_kernel_summary_Recount_new_607fe1ea_u(a1.clone(), a2);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_35bbee93::C0 => {
r_40 = Tstd_Option_00c91c4d { v: Arc::new(__nm_Tstd_Option_00c91c4d::C0) };
}
__nm_Tstd_Option_35bbee93::C1(__f0) => {
v_1 = __f0.clone();
x_2 = k_strata_kernel_summary_Recount_object_9e8c453a(v_1.clone());
t_3 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0, x_2.clone());
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_4 = __f0.clone();
t_15 = { let __c0 = a3.clone(); let __c1 = x_2.clone(); (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_summary_build_in_commit_be172949_u_l_5(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_16 = k_std_array_filter_7cea53a3_u(t_15, v_4);
t_17 = k_std_map_entries_cec10773(a3);
t_18 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_19 = t_18;
t_21 = 0u64;
t_22 = (t_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.summary.build_in_commit");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_17[__nm_ix(t_21)].clone();
t_24 = t_20.f_0.clone();
t_25 = t_24.f_0.clone();
t_26 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_25, x_2.clone());
if (t_26) != 0 {
t_27 = t_20.f_1.clone();
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_29 = t_19;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_28 = __f0.clone();
r_29 = { let mut __t = t_19; let __v = v_28; __nm_push("strata.kernel.summary.build_in_commit", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_29;
} else {
r_30 = t_19;
}
t_19 = r_30;
t_21 = (t_21).wrapping_add(1u64);
}
x_31 = t_19;
t_32 = k_std_array_concat_4edfa6b5_u(x_16, x_31);
x_33 = k_strata_kernel_summary_Recount_add_60caf3e1_u(v_1, t_32);
t_34 = a1.f_0.clone();
t_35 = k_strata_kernel_summary_Recount_finish_1792b553_u(x_33.clone(), t_34);
t_36 = x_33.f_4.clone();
t_37 = Tstd_Tuple2_0451acd2 { f_0: t_35, f_1: t_36 };
r_39 = Tstd_Option_00c91c4d { v: Arc::new(__nm_Tstd_Option_00c91c4d::C1(t_37)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_38 = __f0.clone();
r_39 = Tstd_Option_00c91c4d { v: Arc::new(__nm_Tstd_Option_00c91c4d::C0) };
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

pub fn k_strata_kernel_summary_build_in_commit_be172949_u_l_5(mut cp_10: Tstd_Map_3aa39e81, mut cp_11: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_Record) -> u8 {
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_8: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_13: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_14: u8 = 0u8;
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_Tuple2_cmp_5f72b2af(t_6);
t_8 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_9 = (&*(t_7))(t_8);
t_12 = a0.f_0.clone();
t_13 = Tstd_Tuple2_da862ef4 { f_0: cp_11, f_1: t_12 };
t_14 = k_std_map_has_f1ddf89c_u(t_9, cp_10, t_13);
return ((t_14) ^ (1u8));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u(mut a0: Tstd_Map_70813393, mut a1: Tstrata_kernel_summary_Declared, mut a2: Tstd_Map_a09e0c29, mut a3: Tstrata_types_Record, mut a4: i128, mut a5: Big) -> Tstd_Tuple2_5c771781 {
let mut t_0: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_4: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut x_5: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_7: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_8: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_9: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_10: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut v_11: u32 = 0u32;
let mut t_12: Big = Big::default();
let mut t_13: i128 = 0i128;
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: Big = Big::default();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Big = Big::default();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Big = Big::default();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_41: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_42: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_43: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_44: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut r_45: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut r_46: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut r_47: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = k_strata_kernel_summary_selected_935e2e75_u(t_0, a3.clone());
t_2 = ((t_1) ^ (1u8));
if (t_2) != 0 {
t_3 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_47 = Tstd_Tuple2_5c771781 { f_0: t_3, f_1: a0 };
} else {
t_4 = a1.f_1.clone();
x_5 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a3.clone(), t_4, a2.clone());
t_6 = a1.f_2.clone();
t_7 = t_6.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
t_8 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_9 = a1.f_1.clone();
t_10 = k_strata_kernel_summary_count_in_f7b5c95d_u(a0, t_9, a2, a3, x_5, a4);
r_46 = Tstd_Tuple2_5c771781 { f_0: t_8, f_1: t_10 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_11 = __f0.clone();
t_12 = Big::S(0i64);
if (((__nm_blt(t_12.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_12.clone())))) != 0 {
__nm_fail("strata.kernel.summary.contribute", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_13 = ((__nm_btos(t_12)) as i128);
t_14 = (((t_13) < (a4)) as u8);
t_15 = __nm_bofu(((v_11) as u128));
t_16 = __nm_bofu((((x_5.len() as u64)) as u128));
t_17 = __nm_blt(t_15, t_16);
t_18 = __nm_bofu((((x_5.len() as u64)) as u128));
t_19 = __nm_blt(a5, t_18);
t_20 = ((t_17) & (t_19));
t_21 = ((t_14) & (t_20));
if (t_21) != 0 {
t_22 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_23 = k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(0u8);
t_24 = a3.f_0.clone();
t_25 = t_24.f_0.clone();
t_26 = __nm_bofu(((t_25) as u128));
t_27 = __nm_bdec(t_26);
t_28 = __nm_cat(&*(Arc::<str>::from("record ")), &*(t_27));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(" counts toward ")));
t_30 = __nm_bofu((((x_5.len() as u64)) as u128));
t_31 = __nm_bdec(t_30);
t_32 = __nm_cat(&*(t_29), &*(t_31));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(" groups of summary ")));
t_34 = k_strata_kernel_summary_Declared_key_486709be(a1);
t_35 = __nm_cat(&*(t_33), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(", more than its fan-out cap of ")));
t_37 = __nm_bofu(((v_11) as u128));
t_38 = __nm_bdec(t_37);
t_39 = __nm_cat(&*(t_36), &*(t_38));
t_40 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_22, t_23, t_39);
t_41 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_40)) };
r_45 = Tstd_Tuple2_5c771781 { f_0: t_41, f_1: a0 };
} else {
t_42 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_43 = a1.f_1.clone();
t_44 = k_strata_kernel_summary_count_in_f7b5c95d_u(a0, t_43, a2, a3, x_5, a4);
r_45 = Tstd_Tuple2_5c771781 { f_0: t_42, f_1: t_44 };
}
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
}
return r_47;
}

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u(mut a0: Tstd_Map_70813393, mut a1: Tstrata_types_AggregateDef, mut a2: Tstd_Map_a09e0c29, mut a3: Tstrata_types_Record, mut a4: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>, mut a5: i128) -> Tstd_Map_70813393 {
let mut x_0: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_2: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut x_3: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut x_4: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_5: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut t_12: Tstd_Option_f4e30456 = Tstd_Option_f4e30456::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: i128 = 0i128;
let mut t_15: Big = Big::default();
let mut t_16: i128 = 0i128;
let mut t_17: Big = Big::default();
let mut t_18: i128 = 0i128;
let mut t_19: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut v_20: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut r_21: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_22: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_23: i128 = 0i128;
let mut t_24: i128 = 0i128;
let mut x_25: i128 = 0i128;
let mut v_26: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_27: i128 = 0i128;
let mut t_28: i128 = 0i128;
let mut r_29: i128 = 0i128;
let mut x_30: i128 = 0i128;
let mut v_31: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_32: u8 = 0u8;
let mut v_33: i64 = 0i64;
let mut t_34: i128 = 0i128;
let mut t_35: i128 = 0i128;
let mut t_36: i128 = 0i128;
let mut t_37: i128 = 0i128;
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut v_39: i64 = 0i64;
let mut v_40: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_41: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_42: i128 = 0i128;
let mut v_43: u8 = 0u8;
let mut v_44: i64 = 0i64;
let mut t_45: i128 = 0i128;
let mut t_46: i128 = 0i128;
let mut t_47: i128 = 0i128;
let mut t_48: i128 = 0i128;
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut v_50: i64 = 0i64;
let mut v_51: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_52: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_53: i128 = 0i128;
let mut r_54: i128 = 0i128;
let mut r_55: i128 = 0i128;
let mut x_56: i128 = 0i128;
let mut v_57: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_59: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_60: Tstd_Option_187c1f22 = Tstd_Option_187c1f22::__nm_zero();
let mut t_61: Big = Big::default();
let mut v_62: i128 = 0i128;
let mut r_63: i128 = 0i128;
let mut x_64: i128 = 0i128;
let mut t_65: i128 = 0i128;
let mut x_66: i128 = 0i128;
let mut t_67: Big = Big::default();
let mut t_68: i128 = 0i128;
let mut t_69: u8 = 0u8;
let mut t_70: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_71: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_72: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_73: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut r_74: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_76: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_77: Tstd_Option_187c1f22 = Tstd_Option_187c1f22::__nm_zero();
let mut t_78: Big = Big::default();
let mut v_79: i128 = 0i128;
let mut r_80: i128 = 0i128;
let mut x_81: i128 = 0i128;
let mut t_82: i128 = 0i128;
let mut x_83: i128 = 0i128;
let mut t_84: Big = Big::default();
let mut t_85: i128 = 0i128;
let mut t_86: u8 = 0u8;
let mut t_87: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_88: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_89: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_90: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut r_91: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut r_92: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut r_93: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut x_94: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut x_95: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_96: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_97: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
x_0 = a1.f_2.clone();
{ let __nm_s = x_0;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_2 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_strata_kernel_summary_admitted_626bdf3f_u(a3, v_1, a2);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
x_4 = a1.f_1.clone();
t_5 = a0;
t_7 = 0u64;
t_8 = (a4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.summary.count_in");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a4[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_11 = k_std_cmp_array_d35884dd(t_10);
t_12 = k_std_map_get_22c543c1_u(t_11, t_5.clone(), t_6.clone());
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_f4e30456::C0 => {
t_13 = Big::S(0i64);
if (((__nm_blt(t_13.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_14 = ((__nm_btos(t_13)) as i128);
t_15 = Big::S(0i64);
if (((__nm_blt(t_15.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_15.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_16 = ((__nm_btos(t_15)) as i128);
t_17 = Big::S(0i64);
if (((__nm_blt(t_17.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_18 = ((__nm_btos(t_17)) as i128);
t_19 = k_std_map_empty_7a2b7f79();
r_21 = Tstrata_kernel_summary_Acc { f_0: t_14, f_1: t_16, f_2: t_18, f_3: t_19 };
}
__nm_Tstd_Option_f4e30456::C1(__f0) => {
v_20 = __f0.clone();
r_21 = v_20;
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
t_23 = x_22.f_0.clone();
t_24 = (t_23).wrapping_add(a5);
if ((((((((t_23) ^ (t_24))) & (((a5) ^ (t_24))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 overflow")));
} else {
}
x_25 = t_24;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_29 = x_22.f_1.clone();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_26 = __f0.clone();
t_27 = x_22.f_1.clone();
t_28 = (t_27).wrapping_add(a5);
if ((((((((t_27) ^ (t_28))) & (((a5) ^ (t_28))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 overflow")));
} else {
}
r_29 = t_28;
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_55 = x_22.f_2.clone();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_31 = __f0.clone();
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_54 = x_22.f_2.clone();
}
__nm_Tstrata_types_AggregateKind::C1 => {
{ let __nm_s = v_31;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_42 = x_22.f_2.clone();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_32 = __f0.clone();
r_42 = x_22.f_2.clone();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_33 = __f0.clone();
t_34 = x_22.f_2.clone();
t_35 = ((v_33) as i128);
t_36 = (a5).wrapping_mul(t_35);
if ((((((a5) == ((340282366920938463463374607431768211455u128 as i128))) as u8)) & ((((t_35) == ((170141183460469231731687303715884105728u128 as i128))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 overflow")));
} else {
if ((((a5) != ((0u128 as i128))) as u8)) != 0 {
if ((((((t_36) / (a5))) != (t_35)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 overflow")));
} else {
}
} else {
}
}
t_37 = (t_34).wrapping_add(t_36);
if ((((((((t_34) ^ (t_37))) & (((t_36) ^ (t_37))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 overflow")));
} else {
}
r_42 = t_37;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_38 = __f0.clone();
r_42 = x_22.f_2.clone();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_39 = __f0.clone();
r_42 = x_22.f_2.clone();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_40 = __f0.clone();
r_42 = x_22.f_2.clone();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_41 = __f0.clone();
r_42 = x_22.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
r_54 = r_42;
}
__nm_Tstrata_types_AggregateKind::C2 => {
{ let __nm_s = v_31;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_53 = x_22.f_2.clone();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_43 = __f0.clone();
r_53 = x_22.f_2.clone();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_44 = __f0.clone();
t_45 = x_22.f_2.clone();
t_46 = ((v_44) as i128);
t_47 = (a5).wrapping_mul(t_46);
if ((((((a5) == ((340282366920938463463374607431768211455u128 as i128))) as u8)) & ((((t_46) == ((170141183460469231731687303715884105728u128 as i128))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 overflow")));
} else {
if ((((a5) != ((0u128 as i128))) as u8)) != 0 {
if ((((((t_47) / (a5))) != (t_46)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 overflow")));
} else {
}
} else {
}
}
t_48 = (t_45).wrapping_add(t_47);
if ((((((((t_45) ^ (t_48))) & (((t_47) ^ (t_48))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 overflow")));
} else {
}
r_53 = t_48;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_49 = __f0.clone();
r_53 = x_22.f_2.clone();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_50 = __f0.clone();
r_53 = x_22.f_2.clone();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_51 = __f0.clone();
r_53 = x_22.f_2.clone();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_52 = __f0.clone();
r_53 = x_22.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
r_54 = r_53;
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_54 = x_22.f_2.clone();
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_54 = x_22.f_2.clone();
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_54 = x_22.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
r_55 = r_54;
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_93 = x_22.f_3.clone();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_57 = __f0.clone();
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_92 = x_22.f_3.clone();
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_92 = x_22.f_3.clone();
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_92 = x_22.f_3.clone();
}
__nm_Tstrata_types_AggregateKind::C3 => {
t_58 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_59 = x_22.f_3.clone();
t_60 = k_std_map_get_ad644dec_u(t_58, t_59, v_57.clone());
{ let __nm_s = t_60;
match &*__nm_s.v {
__nm_Tstd_Option_187c1f22::C0 => {
t_61 = Big::S(0i64);
if (((__nm_blt(t_61.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_61.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 out of range")));
} else {
}
r_63 = ((__nm_btos(t_61)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
v_62 = __f0.clone();
r_63 = v_62;
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
t_65 = (x_64).wrapping_add(a5);
if ((((((((x_64) ^ (t_65))) & (((a5) ^ (t_65))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 overflow")));
} else {
}
x_66 = t_65;
t_67 = Big::S(0i64);
if (((__nm_blt(t_67.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_67.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_68 = ((__nm_btos(t_67)) as i128);
t_69 = (((x_66) == (t_68)) as u8);
if (t_69) != 0 {
t_70 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_71 = x_22.f_3.clone();
r_74 = k_std_map_remove_a2a9cecd_u(t_70, t_71, v_57);
} else {
t_72 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_73 = x_22.f_3.clone();
r_74 = k_std_map_insert_a1f5ebd0_u(t_72, t_73, v_57, x_66);
}
r_92 = r_74;
}
__nm_Tstrata_types_AggregateKind::C4 => {
t_75 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_76 = x_22.f_3.clone();
t_77 = k_std_map_get_ad644dec_u(t_75, t_76, v_57.clone());
{ let __nm_s = t_77;
match &*__nm_s.v {
__nm_Tstd_Option_187c1f22::C0 => {
t_78 = Big::S(0i64);
if (((__nm_blt(t_78.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_78.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 out of range")));
} else {
}
r_80 = ((__nm_btos(t_78)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
v_79 = __f0.clone();
r_80 = v_79;
}
_ => {
__nm_trap();
}
}
}
x_81 = r_80;
t_82 = (x_81).wrapping_add(a5);
if ((((((((x_81) ^ (t_82))) & (((a5) ^ (t_82))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 overflow")));
} else {
}
x_83 = t_82;
t_84 = Big::S(0i64);
if (((__nm_blt(t_84.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_84.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_85 = ((__nm_btos(t_84)) as i128);
t_86 = (((x_83) == (t_85)) as u8);
if (t_86) != 0 {
t_87 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_88 = x_22.f_3.clone();
r_91 = k_std_map_remove_a2a9cecd_u(t_87, t_88, v_57);
} else {
t_89 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_90 = x_22.f_3.clone();
r_91 = k_std_map_insert_a1f5ebd0_u(t_89, t_90, v_57, x_83);
}
r_92 = r_91;
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_92 = x_22.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
x_94 = r_93;
x_95 = Tstrata_kernel_summary_Acc { f_0: x_25, f_1: x_30, f_2: x_56, f_3: x_94 };
t_96 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_97 = k_std_cmp_array_d35884dd(t_96);
t_5 = k_std_map_insert_0cc4fda7_u(t_97, t_5, t_6, x_95);
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_summary_drop_op_5e834778_u(mut a0: Arc<str>, mut a1: Tstrata_types_SchemaVersion) -> Tstrata_types_DeltaOp {
let mut t_0: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_1: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
t_0 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C2) };
t_1 = Tstrata_types_SummaryDelta { f_0: a0, f_1: a1, f_2: t_0 };
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_1)) };
}

pub fn k_strata_kernel_summary_fan_out_of_39fb5deb_u(mut a0: Tstrata_kernel_summary_Declared, mut a1: Tstd_Map_a09e0c29, mut a2: Tstrata_types_Record) -> Big {
let mut t_0: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_3: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut r_4: Big = Big::default();
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_summary_selected_935e2e75_u(t_0, a2.clone());
if (t_1) != 0 {
t_2 = a0.f_1.clone();
t_3 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a2, t_2, a1);
r_4 = __nm_bofu((((t_3.len() as u64)) as u128));
} else {
r_4 = Big::S(0i64);
}
return r_4;
}

pub fn k_strata_kernel_summary_fingerprint_b7fb0d1c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared) -> Arc<str> {
let mut t_0: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_1: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_2: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_3: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_4: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_5: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_6: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_7: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u32 = 0u32;
let mut t_10: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_11: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut v_12: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_13: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_14: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut r_15: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut x_16: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_17: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_18: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut x_19: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>);
let mut t_21: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_22: Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Option_28e54c83| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json>);
let mut t_23: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>);
let mut t_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_25: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>| -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>>);
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldType| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>);
let mut t_27: Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Tuple2_51a06575| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>);
let mut t_28: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_51a06575>>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json>);
let mut t_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_30: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_31: Arc<Vec<Tstd_Tuple2_51a06575>> = Arc::new(Vec::new());
let mut t_32: Tstd_Tuple4_c8c9642c = Tstd_Tuple4_c8c9642c::__nm_zero();
let mut t_33: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = a1.f_1.clone();
t_2 = t_1.f_0.clone();
t_3 = t_1.f_1.clone();
t_4 = t_1.f_2.clone();
t_5 = t_1.f_3.clone();
t_6 = t_1.f_4.clone();
t_7 = t_1.f_5.clone();
t_8 = t_1.f_6.clone();
t_9 = t_1.f_7.clone();
t_10 = t_1.f_8.clone();
t_11 = t_1.f_9.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_15 = Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) };
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_12 = __f0.clone();
t_13 = k_std_set_empty_1c7e9b02();
t_14 = Tstrata_types_SummaryDecl { f_0: t_13, ..v_12 };
r_15 = Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C1(t_14)) };
}
_ => {
__nm_trap();
}
}
}
x_16 = Tstrata_types_AggregateDef { f_0: t_2, f_1: t_3, f_2: t_4, f_3: t_5, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9, f_8: t_10, f_9: r_15 };
t_17 = a1.f_0.clone();
t_18 = a1.f_1.clone();
x_19 = k_strata_kernel_summary_types_of_0fb3112a_u(a0, t_17, t_18);
t_20 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>) };
t_21 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_22 = k_strata_kernel_json_option_267e642b(t_21);
t_23 = { (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> Tstrata_types_Json { k_strata_kernel_json_types_AggregateDef_b87d28b2(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>) };
t_24 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_25 = k_strata_kernel_json_tuple2_0a2ec1e0(t_24);
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldType_82f7fbc6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) };
t_27 = (&*(t_25))(t_26);
t_28 = k_strata_kernel_json_array_77b9ccd3(t_27);
t_29 = t_0.f_1.clone();
t_30 = t_0.f_2.clone();
t_31 = k_std_map_entries_1368d713(x_19);
t_32 = Tstd_Tuple4_c8c9642c { f_0: t_29, f_1: t_30, f_2: x_16, f_3: t_31 };
t_33 = k_strata_kernel_json_tuple4_ec23b125_u(t_20, t_22, t_23, t_28, t_32);
return k_strata_kernel_canon_canonical_json_57023ca2(t_33);
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_3: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_4: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_5: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_6: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut x_7: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_8: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_9: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_10: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_16: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_17: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_18: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_21: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_22: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_23: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_26: u64 = 0u64;
let mut v_27: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_28: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_29: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut x_30: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut x_31: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut v_32: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_33: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_34: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_35: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut r_41: u8 = 0u8;
let mut t_42: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_43: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut t_44: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut t_45: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut v_50: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_51: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_52: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_53: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_55: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_56: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_57: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_59: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_60: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_61: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_63: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_64: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_65: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_66: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_67: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_68: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_69: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_70: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_71: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_72: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_73: Arc<str> = Arc::<str>::from("");
let mut v_74: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_75: u64 = 0u64;
let mut v_76: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_77: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_78: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut x_79: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut t_80: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_81: Arc<Vec<Tstd_Tuple2_da862ef4>> = Arc::new(Vec::new());
let mut t_83: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Tstrata_types_ObjectTypeId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId>);
let mut t_84: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_85: u64 = 0u64;
let mut t_86: u64 = 0u64;
let mut x_88: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut x_89: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_90: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_91: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_92: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut t_93: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut t_94: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_95: u64 = 0u64;
let mut t_96: u64 = 0u64;
let mut v_98: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: u8 = 0u8;
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut r_102: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
let mut x_103: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
let mut t_104: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_105: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_106: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_107: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut x_108: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_109: Arc<Vec<Tstd_Tuple2_ad008f3c>> = Arc::new(Vec::new());
let mut t_110: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_111: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut t_112: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut t_113: Tstd_Tuple2_ad008f3c = Tstd_Tuple2_ad008f3c::__nm_zero();
let mut t_114: u64 = 0u64;
let mut t_115: u64 = 0u64;
let mut v_117: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_118: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_120: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_121: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_123: u8 = 0u8;
let mut t_124: u8 = 0u8;
let mut t_125: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_126: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_127: u64 = 0u64;
let mut r_128: u8 = 0u8;
let mut x_129: u8 = 0u8;
let mut t_130: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_131: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_132: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_133: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_134: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_135: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_136: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut r_137: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_138: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_139: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_140: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut r_141: Big = Big::default();
let mut x_142: Big = Big::default();
let mut t_143: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_144: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_145: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_146: Big = Big::default();
let mut t_147: i128 = 0i128;
let mut t_148: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut t_149: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_150: u8 = 0u8;
let mut t_151: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut v_152: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_153: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut r_154: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_155: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_156: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_157: Big = Big::default();
let mut t_158: i128 = 0i128;
let mut t_159: i128 = 0i128;
let mut t_160: Big = Big::default();
let mut t_161: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut t_162: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_163: u8 = 0u8;
let mut t_164: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_165: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut v_166: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_167: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_168: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_169: Big = Big::default();
let mut t_170: i128 = 0i128;
let mut t_171: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut t_172: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_173: u8 = 0u8;
let mut t_174: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut v_175: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_176: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut r_177: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_178: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_179: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut r_180: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_181: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_182: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut r_183: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_184: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_185: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_186: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut x_187: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut t_188: Big = Big::default();
let mut t_189: Big = Big::default();
let mut t_190: u8 = 0u8;
let mut t_191: u8 = 0u8;
let mut t_192: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_195: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_196: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_197: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_198: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_199: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_200: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_201: Tstd_Tuple2_0451acd2 = Tstd_Tuple2_0451acd2::__nm_zero();
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut t_203: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_204: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_205: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_206: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_207: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_208: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_209: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_210: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_211: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_212: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_213: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_214: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_215: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_216: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_217: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut v_218: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_219: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_220: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_221: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_222: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: u64 = 0u64;
let mut t_225: u64 = 0u64;
let mut t_227: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_228: u8 = 0u8;
let mut t_229: u8 = 0u8;
let mut t_230: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_231: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_232: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_233: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_234: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut t_235: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut t_236: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_237: u64 = 0u64;
let mut t_238: u64 = 0u64;
let mut v_240: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_241: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_242: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_243: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_244: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut x_246: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_247: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut r_251: u8 = 0u8;
let mut x_252: u8 = 0u8;
let mut v_253: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_254: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_255: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_256: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_257: u8 = 0u8;
let mut r_258: u8 = 0u8;
let mut r_259: u8 = 0u8;
let mut x_260: u8 = 0u8;
let mut t_261: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_262: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_263: u8 = 0u8;
let mut v_264: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_265: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_266: u8 = 0u8;
let mut v_267: Arc<str> = Arc::<str>::from("");
let mut r_268: u8 = 0u8;
let mut r_269: u8 = 0u8;
let mut x_270: u8 = 0u8;
let mut t_271: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_272: u8 = 0u8;
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut x_274: u8 = 0u8;
let mut t_275: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_276: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_277: u8 = 0u8;
let mut r_278: u8 = 0u8;
let mut t_279: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_280: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_281: u8 = 0u8;
let mut t_282: u8 = 0u8;
let mut t_283: u8 = 0u8;
let mut t_284: u8 = 0u8;
let mut t_285: u8 = 0u8;
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut t_289: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_290: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_291: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_292: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut v_293: Tstd_Tuple2_0451acd2 = Tstd_Tuple2_0451acd2::__nm_zero();
let mut t_294: u8 = 0u8;
let mut t_295: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_296: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_297: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_298: u32 = 0u32;
let mut t_299: Big = Big::default();
let mut t_300: Big = Big::default();
let mut r_301: u8 = 0u8;
let mut r_302: u8 = 0u8;
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut t_306: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_307: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_308: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_309: u32 = 0u32;
let mut r_310: u32 = 0u32;
let mut t_311: Big = Big::default();
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Arc<str> = Arc::<str>::from("");
let mut t_315: Big = Big::default();
let mut t_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut x_318: Arc<str> = Arc::<str>::from("");
let mut t_319: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_320: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_321: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_322: Arc<str> = Arc::<str>::from("");
let mut t_323: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_324: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_325: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_328: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_329: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_330: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_331: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_332: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut r_333: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut r_334: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut r_335: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_336: Arc<str> = Arc::<str>::from("");
let mut t_337: u8 = 0u8;
let mut t_338: Arc<str> = Arc::<str>::from("");
let mut t_339: Arc<str> = Arc::<str>::from("");
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut x_341: Arc<str> = Arc::<str>::from("");
let mut t_342: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_343: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_344: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_345: Arc<str> = Arc::<str>::from("");
let mut t_346: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_347: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_348: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_349: Arc<str> = Arc::<str>::from("");
let mut t_350: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_351: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_352: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut r_353: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_354: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_355: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_356: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_357: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_358: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_359: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_360: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_361: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_362: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_363: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_364: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut r_365: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut r_366: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut r_367: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_367 = Tstd_Tuple2_e69f42ba { f_0: t_1, f_1: a1 };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_2 = __f0.clone();
t_3 = a0.f_2.clone();
x_4 = Tstrata_kernel_rules_Lookup { f_0: v_2.clone(), f_1: t_3 };
x_5 = v_2.f_5.clone();
t_6 = a1.f_0.clone();
x_7 = t_6.f_5.clone();
t_8 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C0) };
t_9 = t_8;
t_11 = 0u64;
t_12 = (x_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = x_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_14 = __f0.clone();
r_29 = t_9;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_15 = __f0.clone();
r_29 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_15)) };
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_29 = t_9;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_18 = __f0.clone();
r_29 = t_9;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_29 = t_9;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_21 = __f0.clone();
r_29 = t_9;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
v_24 = __f2.clone();
r_29 = t_9;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
r_29 = t_9;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_27 = __f0.clone();
r_29 = t_9;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_28 = __f0.clone();
r_29 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_29;
t_11 = (t_11).wrapping_add(1u64);
}
x_30 = t_9;
x_31 = k_strata_kernel_summary_declared_36903441(x_5.clone());
{ let __nm_s = x_30.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
r_33 = x_5.clone();
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_32 = __f0.clone();
r_33 = v_32;
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
x_35 = k_strata_kernel_summary_declared_36903441(x_34.clone());
t_36 = k_std_map_size_69493af4(x_31.clone());
t_37 = Big::S(0i64);
t_38 = __nm_beq(t_36, t_37);
if (t_38) != 0 {
t_39 = k_std_map_size_69493af4(x_35.clone());
t_40 = Big::S(0i64);
r_41 = __nm_beq(t_39, t_40);
} else {
r_41 = 0u8;
}
if (r_41) != 0 {
t_42 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_366 = Tstd_Tuple2_e69f42ba { f_0: t_42, f_1: a1 };
} else {
t_43 = k_std_map_empty_8dff5603();
t_44 = t_43;
t_46 = 0u64;
t_47 = (x_7.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = x_7[__nm_ix(t_46)].clone();
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_49 = __f0.clone();
r_78 = t_44;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_50 = __f0.clone();
r_78 = t_44;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_78 = t_44;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_53 = __f0.clone();
t_54 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_55 = k_std_Tuple2_cmp_5f72b2af(t_54);
t_56 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_57 = (&*(t_55))(t_56);
t_58 = v_53.f_1.clone();
t_59 = v_53.f_0.clone();
t_60 = Tstd_Tuple2_da862ef4 { f_0: t_58, f_1: t_59 };
t_61 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_53)) };
r_78 = k_std_map_insert_29d0893e_u(t_57, t_44, t_60, t_61);
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
t_64 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_65 = k_std_Tuple2_cmp_5f72b2af(t_64);
t_66 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_67 = (&*(t_65))(t_66);
t_68 = Tstd_Tuple2_da862ef4 { f_0: v_62, f_1: v_63 };
t_69 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
r_78 = k_std_map_insert_29d0893e_u(t_67, t_44, t_68, t_69);
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_70 = __f0.clone();
r_78 = t_44;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
v_73 = __f2.clone();
r_78 = t_44;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
r_78 = t_44;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_76 = __f0.clone();
r_78 = t_44;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_77 = __f0.clone();
r_78 = t_44;
}
_ => {
__nm_trap();
}
}
}
t_44 = r_78;
t_46 = (t_46).wrapping_add(1u64);
}
x_79 = t_44;
t_80 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_81 = k_std_map_keys_df7e4cb9(x_79.clone());
t_83 = { (Arc::new(move |_a0: Tstd_Tuple2_da862ef4| -> Tstrata_types_ObjectTypeId { k_strata_kernel_summary_maintain_32b32b98_u_l_82(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId>) };
t_84 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_85 = 0u64;
t_86 = (t_81.len() as u64);
'l_L_87: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_85) >= (t_86)) as u8)) != 0 {
break 'l_L_87;
} else {
}
{ let __v = (&*(t_83.clone()))(t_81[__nm_ix(t_85)].clone()); __nm_push("strata.kernel.summary.maintain", &mut t_84, __v); }
t_85 = (t_85).wrapping_add(1u64);
}
x_88 = k_std_set_of_array_d9fc5f50_u(t_80, t_84);
{ let __nm_s = x_30;
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
x_89 = x_5.f_0.clone();
t_90 = k_std_map_entries_0733fae9(x_35);
t_91 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_92 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_91)) };
t_93 = t_92;
t_95 = 0u64;
t_96 = (t_90.len() as u64);
'l_L_97: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_95) >= (t_96)) as u8)) != 0 {
break 'l_L_97;
} else {
}
t_94 = t_90[__nm_ix(t_95)].clone();
{ let __nm_s = t_93.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
v_98 = __f0.clone();
t_99 = t_94.f_0.clone();
t_100 = k_strata_kernel_summary_unready_e9dcae5c_u(a0.clone(), v_2.clone(), t_99);
if (t_100) != 0 {
t_101 = t_94.f_0.clone();
r_102 = k_strata_kernel_summary_build_in_commit_be172949_u(x_4.clone(), x_34.clone(), t_101, x_79.clone());
} else {
r_102 = Tstd_Option_00c91c4d { v: Arc::new(__nm_Tstd_Option_00c91c4d::C0) };
}
x_103 = r_102;
{ let __nm_s = x_103;
match &*__nm_s.v {
__nm_Tstd_Option_00c91c4d::C0 => {
t_104 = t_94.f_1.clone();
t_105 = t_104.f_0.clone();
t_106 = t_94.f_1.clone();
t_107 = t_106.f_1.clone();
x_108 = k_strata_kernel_summary_types_of_0fb3112a_u(x_34.clone(), t_105, t_107);
t_109 = k_std_map_entries_cec10773(x_79.clone());
t_110 = k_std_map_empty_dce0a4cc();
t_111 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_110)) };
t_112 = t_111;
t_114 = 0u64;
t_115 = (t_109.len() as u64);
'l_L_116: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_114) >= (t_115)) as u8)) != 0 {
break 'l_L_116;
} else {
}
t_113 = t_109[__nm_ix(t_114)].clone();
{ let __nm_s = t_112.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_b549d27f::C0(__f0) => {
v_117 = __f0.clone();
t_118 = t_113.f_0.clone();
t_119 = t_118.f_0.clone();
t_120 = t_94.f_1.clone();
t_121 = t_120.f_0.clone();
t_122 = t_121.f_1.clone();
t_123 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_119, t_122);
t_124 = ((t_123) ^ (1u8));
if (t_124) != 0 {
r_183 = t_112;
} else {
t_125 = t_113.f_1.clone();
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_128 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_126 = __f0.clone();
t_127 = v_126.f_2.clone();
r_128 = (((t_127) == (1u64)) as u8);
}
_ => {
__nm_trap();
}
}
}
x_129 = r_128;
t_130 = t_118.f_0.clone();
t_131 = t_118.f_1.clone();
t_132 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(x_4.clone(), t_130, t_131);
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_133 = __f0.clone();
r_137 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_133)) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_134 = __f0.clone();
if (x_129) != 0 {
t_135 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
r_136 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_135)) };
} else {
r_136 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_134)) };
}
r_137 = r_136;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_137;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_138 = __f0.clone();
{ let __nm_s = v_138.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_141 = Big::S(0i64);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_139 = __f0.clone();
t_140 = t_94.f_1.clone();
r_141 = k_strata_kernel_summary_fan_out_of_39fb5deb_u(t_140, x_108.clone(), v_139);
}
_ => {
__nm_trap();
}
}
}
x_142 = r_141;
{ let __nm_s = v_138;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_143 = t_113.f_1.clone();
{ let __nm_s = t_143;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_154 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(v_117)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_144 = __f0.clone();
t_145 = t_94.f_1.clone();
t_146 = Big::S(1i64);
if (((__nm_blt(t_146.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_146.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_147 = ((__nm_btos(t_146)) as i128);
t_148 = k_strata_kernel_summary_contribute_d04267b6_u(v_117, t_145, x_108.clone(), v_144, t_147, x_142);
t_149 = t_148.f_0.clone();
{ let __nm_s = t_149;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_150 = __f0.clone();
t_151 = t_148.f_1.clone();
r_153 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_151)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_152 = __f0.clone();
r_153 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_152)) };
}
_ => {
__nm_trap();
}
}
}
r_154 = r_153;
}
_ => {
__nm_trap();
}
}
}
r_180 = r_154;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_155 = __f0.clone();
t_156 = t_94.f_1.clone();
t_157 = Big::S(1i64);
if (((__nm_blt(t_157.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_157.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_158 = ((__nm_btos(t_157)) as i128);
t_159 = ((0u128 as i128)).wrapping_sub(t_158);
t_160 = Big::S(0i64);
t_161 = k_strata_kernel_summary_contribute_d04267b6_u(v_117, t_156, x_108.clone(), v_155, t_159, t_160);
t_162 = t_161.f_0.clone();
{ let __nm_s = t_162;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_163 = __f0.clone();
t_164 = t_113.f_1.clone();
{ let __nm_s = t_164;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_165 = t_161.f_1.clone();
r_177 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_165)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_166 = __f0.clone();
t_167 = t_161.f_1.clone();
t_168 = t_94.f_1.clone();
t_169 = Big::S(1i64);
if (((__nm_blt(t_169.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_169.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_170 = ((__nm_btos(t_169)) as i128);
t_171 = k_strata_kernel_summary_contribute_d04267b6_u(t_167, t_168, x_108.clone(), v_166, t_170, x_142);
t_172 = t_171.f_0.clone();
{ let __nm_s = t_172;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_173 = __f0.clone();
t_174 = t_171.f_1.clone();
r_176 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_174)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_175 = __f0.clone();
r_176 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_175)) };
}
_ => {
__nm_trap();
}
}
}
r_177 = r_176;
}
_ => {
__nm_trap();
}
}
}
r_179 = r_177;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_178 = __f0.clone();
r_179 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_178)) };
}
_ => {
__nm_trap();
}
}
}
r_180 = r_179;
}
_ => {
__nm_trap();
}
}
}
r_182 = r_180;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_181 = __f0.clone();
r_182 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_181)) };
}
_ => {
__nm_trap();
}
}
}
r_183 = r_182;
}
r_185 = r_183;
}
__nm_Tstrata_types_Result_b549d27f::C1(__f0) => {
v_184 = __f0.clone();
r_185 = t_112;
}
_ => {
__nm_trap();
}
}
}
t_112 = r_185;
t_114 = (t_114).wrapping_add(1u64);
}
{ let __nm_s = t_112;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b549d27f::C0(__f0) => {
v_186 = __f0.clone();
x_187 = k_strata_kernel_summary_to_groups_9e5814fd(v_186);
t_188 = __nm_bofu((((x_187.len() as u64)) as u128));
t_189 = Big::S(0i64);
t_190 = __nm_beq(t_188, t_189);
t_191 = ((t_190) ^ (1u8));
if (t_191) != 0 {
t_192 = t_94.f_1.clone();
t_193 = k_strata_kernel_summary_Declared_key_486709be(t_192);
t_194 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C0(x_187)) };
t_195 = Tstrata_types_SummaryDelta { f_0: t_193, f_1: x_89.clone(), f_2: t_194 };
t_196 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_195)) };
t_197 = { let mut __t = v_98; let __v = t_196; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_198 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_197)) };
} else {
r_198 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(v_98)) };
}
r_200 = r_198;
}
__nm_Tstrata_types_Result_b549d27f::C1(__f0) => {
v_199 = __f0.clone();
r_200 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(v_199)) };
}
_ => {
__nm_trap();
}
}
}
r_206 = r_200;
}
__nm_Tstd_Option_00c91c4d::C1(__f0) => {
v_201 = __f0.clone();
t_202 = t_94.f_0.clone();
t_203 = v_201.f_0.clone();
t_204 = k_strata_kernel_summary_rebuild_op_bf4eba31_u(t_202, t_203);
t_205 = { let mut __t = v_98; let __v = t_204; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_206 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_205)) };
}
_ => {
__nm_trap();
}
}
}
r_208 = r_206;
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
v_207 = __f0.clone();
r_208 = t_93;
}
_ => {
__nm_trap();
}
}
}
t_93 = r_208;
t_95 = (t_95).wrapping_add(1u64);
}
{ let __nm_s = t_93;
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
v_209 = __f0.clone();
t_210 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_211 = a1.f_0.clone();
t_212 = k_std_array_concat_a6e108f0_u(x_7, v_209);
t_213 = Tstrata_types_StateDelta { f_5: t_212, ..t_211 };
t_214 = Tstrata_types_TransitionResult { f_0: t_213, ..a1 };
r_217 = Tstd_Tuple2_e69f42ba { f_0: t_210, f_1: t_214 };
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
v_215 = __f0.clone();
t_216 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_215)) };
r_217 = Tstd_Tuple2_e69f42ba { f_0: t_216, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_365 = r_217;
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_218 = __f0.clone();
x_219 = v_218.f_0.clone();
t_220 = k_std_map_keys_de534487(x_31.clone());
t_221 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_222 = t_221;
t_224 = 0u64;
t_225 = (t_220.len() as u64);
'l_L_226: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_224) >= (t_225)) as u8)) != 0 {
break 'l_L_226;
} else {
}
t_223 = t_220[__nm_ix(t_224)].clone();
t_227 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_228 = k_std_map_has_0cafb61a_u(t_227, x_35.clone(), t_223.clone());
t_229 = ((t_228) ^ (1u8));
if (t_229) != 0 {
t_230 = k_strata_kernel_summary_drop_op_5e834778_u(t_223, x_219.clone());
r_231 = { let mut __t = t_222; let __v = t_230; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
} else {
r_231 = t_222;
}
t_222 = r_231;
t_224 = (t_224).wrapping_add(1u64);
}
x_232 = t_222;
t_233 = k_std_map_entries_0733fae9(x_35);
t_234 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(x_232)) };
t_235 = t_234;
t_237 = 0u64;
t_238 = (t_233.len() as u64);
'l_L_239: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_237) >= (t_238)) as u8)) != 0 {
break 'l_L_239;
} else {
}
t_236 = t_233[__nm_ix(t_237)].clone();
{ let __nm_s = t_235.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
v_240 = __f0.clone();
t_241 = t_236.f_1.clone();
t_242 = t_241.f_0.clone();
x_243 = t_242.f_1.clone();
t_244 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_245 = t_236.f_0.clone();
x_246 = k_std_map_get_fde456ee_u(t_244, x_31.clone(), t_245);
{ let __nm_s = x_246.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_251 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_247 = __f0.clone();
t_248 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(x_5.clone(), v_247);
t_249 = t_236.f_1.clone();
t_250 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(v_218.clone(), t_249);
r_251 = k_std_eq_str_3d2bf7a2_u(t_248, t_250);
}
_ => {
__nm_trap();
}
}
}
x_252 = r_251;
{ let __nm_s = x_246.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_259 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_253 = __f0.clone();
t_254 = v_253.f_2.clone();
t_255 = t_236.f_1.clone();
t_256 = t_255.f_2.clone();
t_257 = k_strata_types_SummaryDecl_eq_3a8cb45e_u(t_254, t_256);
if (t_257) != 0 {
r_258 = x_252;
} else {
r_258 = 0u8;
}
r_259 = r_258;
}
_ => {
__nm_trap();
}
}
}
x_260 = r_259;
t_261 = t_236.f_1.clone();
t_262 = k_strata_kernel_summary_eligibility_aee1c6dd_u(v_218.clone(), t_261);
{ let __nm_s = t_262;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_263 = __f0.clone();
{ let __nm_s = x_246;
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_269 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_264 = __f0.clone();
t_265 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_5.clone(), v_264);
{ let __nm_s = t_265;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_266 = __f0.clone();
r_268 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_267 = __f0.clone();
r_268 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_269 = r_268;
}
_ => {
__nm_trap();
}
}
}
x_270 = r_269;
t_271 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_272 = k_std_set_has_8a7a6b7d_u(t_271, x_88.clone(), x_243.clone());
t_273 = t_236.f_0.clone();
x_274 = k_strata_kernel_summary_unready_e9dcae5c_u(a0.clone(), v_2.clone(), t_273);
if (x_274) != 0 {
t_275 = a0.f_2.clone();
t_276 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(x_243.clone())) };
t_277 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_275, t_276);
r_278 = ((t_277) ^ (1u8));
} else {
r_278 = 0u8;
}
if (r_278) != 0 {
t_279 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(x_243)) };
t_280 = k_strata_kernel_rules_insufficient_f1fa08ec(t_279);
r_335 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_280)) };
} else {
t_281 = ((x_252) ^ (1u8));
t_282 = ((x_270) ^ (1u8));
t_283 = ((t_281) | (t_282));
t_284 = ((t_283) | (x_272));
t_285 = ((t_284) | (x_274));
if (t_285) != 0 {
t_286 = t_236.f_0.clone();
t_287 = k_strata_kernel_summary_build_in_commit_be172949_u(x_4.clone(), v_218.clone(), t_286, x_79.clone());
{ let __nm_s = t_287;
match &*__nm_s.v {
__nm_Tstd_Option_00c91c4d::C0 => {
t_288 = t_236.f_0.clone();
t_289 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C1(0u8)) };
t_290 = Tstrata_types_SummaryDelta { f_0: t_288, f_1: x_219.clone(), f_2: t_289 };
t_291 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_290)) };
t_292 = { let mut __t = v_240; let __v = t_291; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_333 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_292)) };
}
__nm_Tstd_Option_00c91c4d::C1(__f0) => {
v_293 = __f0.clone();
t_294 = ((x_252) ^ (1u8));
if (t_294) != 0 {
t_295 = t_236.f_1.clone();
t_296 = t_295.f_2.clone();
t_297 = t_296.f_1.clone();
{ let __nm_s = t_297;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_301 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_298 = __f0.clone();
t_299 = __nm_bofu(((v_298) as u128));
t_300 = v_293.f_1.clone();
r_301 = __nm_blt(t_299, t_300);
}
_ => {
__nm_trap();
}
}
}
r_302 = r_301;
} else {
r_302 = 0u8;
}
if (r_302) != 0 {
t_303 = t_236.f_0.clone();
t_304 = __nm_cat(&*(Arc::<str>::from("summary ")), &*(t_303));
t_305 = __nm_cat(&*(t_304), &*(Arc::<str>::from(" declares a fan-out cap of ")));
t_306 = t_236.f_1.clone();
t_307 = t_306.f_2.clone();
t_308 = t_307.f_1.clone();
{ let __nm_s = t_308;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_310 = 0u32;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_309 = __f0.clone();
r_310 = v_309;
}
_ => {
__nm_trap();
}
}
}
t_311 = __nm_bofu(((r_310) as u128));
t_312 = __nm_bdec(t_311);
t_313 = __nm_cat(&*(t_305), &*(t_312));
t_314 = __nm_cat(&*(t_313), &*(Arc::<str>::from(", but a record counts toward ")));
t_315 = v_293.f_1.clone();
t_316 = __nm_bdec(t_315);
t_317 = __nm_cat(&*(t_314), &*(t_316));
x_318 = __nm_cat(&*(t_317), &*(Arc::<str>::from(" of its groups")));
t_319 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_320 = k_strata_kernel_intent_DomainError_new_996df661_u(t_319, x_318.clone());
t_321 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_322 = k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(0u8);
t_323 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_322, x_318);
t_324 = { let mut __t = t_321; let __v = t_323; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
t_325 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_320, t_324);
r_332 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_325)) };
} else {
t_326 = t_236.f_0.clone();
t_327 = v_293.f_0.clone();
t_328 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C3(t_327)) };
t_329 = Tstrata_types_SummaryDelta { f_0: t_326, f_1: x_219.clone(), f_2: t_328 };
t_330 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_329)) };
t_331 = { let mut __t = v_240; let __v = t_330; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_332 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_331)) };
}
r_333 = r_332;
}
_ => {
__nm_trap();
}
}
}
r_334 = r_333;
} else {
r_334 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(v_240)) };
}
r_335 = r_334;
}
r_353 = r_335;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_336 = __f0.clone();
t_337 = ((x_260) ^ (1u8));
if (t_337) != 0 {
t_338 = t_236.f_0.clone();
t_339 = __nm_cat(&*(Arc::<str>::from("summary ")), &*(t_338));
t_340 = __nm_cat(&*(t_339), &*(Arc::<str>::from(" cannot be maintained: ")));
x_341 = __nm_cat(&*(t_340), &*(v_336));
t_342 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
t_343 = k_strata_kernel_intent_DomainError_new_996df661_u(t_342, x_341.clone());
t_344 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_345 = k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc(0u8);
t_346 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_345, x_341);
t_347 = { let mut __t = t_344; let __v = t_346; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
t_348 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_343, t_347);
r_352 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_348)) };
} else {
t_349 = t_236.f_0.clone();
t_350 = k_strata_kernel_summary_drop_op_5e834778_u(t_349, x_219.clone());
t_351 = { let mut __t = v_240; let __v = t_350; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_352 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_351)) };
}
r_353 = r_352;
}
_ => {
__nm_trap();
}
}
}
r_355 = r_353;
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
v_354 = __f0.clone();
r_355 = t_235;
}
_ => {
__nm_trap();
}
}
}
t_235 = r_355;
t_237 = (t_237).wrapping_add(1u64);
}
{ let __nm_s = t_235;
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
v_356 = __f0.clone();
t_357 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_358 = a1.f_0.clone();
t_359 = k_std_array_concat_a6e108f0_u(x_7, v_356);
t_360 = Tstrata_types_StateDelta { f_5: t_359, ..t_358 };
t_361 = Tstrata_types_TransitionResult { f_0: t_360, ..a1 };
r_364 = Tstd_Tuple2_e69f42ba { f_0: t_357, f_1: t_361 };
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
v_362 = __f0.clone();
t_363 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_362)) };
r_364 = Tstd_Tuple2_e69f42ba { f_0: t_363, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_365 = r_364;
}
_ => {
__nm_trap();
}
}
}
r_366 = r_365;
}
r_367 = r_366;
}
_ => {
__nm_trap();
}
}
}
return r_367;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_l_82(mut a0: Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId {
return a0.f_0.clone();
}

pub fn k_strata_kernel_summary_rebuild_op_bf4eba31_u(mut a0: Arc<str>, mut a1: Tstrata_types_SummaryState) -> Tstrata_types_DeltaOp {
let mut t_0: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_1: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_2: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C3(a1)) };
t_2 = Tstrata_types_SummaryDelta { f_0: a0, f_1: t_0, f_2: t_1 };
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_2)) };
}

pub fn k_strata_kernel_summary_selected_935e2e75_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstrata_types_Record) -> u8 {
let mut t_0: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_5: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_6: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_7: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_8: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_9: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_10: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_11: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_12: u8 = 0u8;
let mut v_13: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
t_0 = a0.f_2.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_15 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_1 = __f0.clone();
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1.clone())) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1.clone())) };
t_4 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1)) };
t_5 = k_std_map_empty_a5915e25();
t_6 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_7 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
t_8 = k_std_set_empty_1c7e9b02();
t_9 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
t_10 = Tstrata_kernel_expr_Env { f_0: t_2, f_1: t_3, f_2: t_4, f_3: t_5, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9 };
t_11 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_1, t_10);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_12 = __f0.clone();
r_14 = v_12;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_13 = __f0.clone();
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

pub fn k_strata_kernel_summary_to_groups_9e5814fd(mut a0: Tstd_Map_70813393) -> Arc<Vec<Tstrata_types_SummaryGroup>> {
let mut t_3: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_5136176b| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> u8>);
let mut t_4: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Tstrata_types_SummaryGroup> = (Arc::new(|_p0: Tstd_Tuple2_5136176b| -> Tstrata_types_SummaryGroup { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Tstrata_types_SummaryGroup>);
let mut t_10: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
t_3 = { (Arc::new(move |_a0: Tstd_Tuple2_5136176b| -> u8 { k_strata_kernel_summary_to_groups_9e5814fd_l_0(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> u8>) };
t_4 = k_std_map_entries_3d74ce94(a0);
t_5 = k_std_array_filter_778c3f36_u(t_3, t_4);
t_9 = { (Arc::new(move |_a0: Tstd_Tuple2_5136176b| -> Tstrata_types_SummaryGroup { k_strata_kernel_summary_to_groups_9e5814fd_l_6(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Tstrata_types_SummaryGroup>) };
t_10 = Arc::new(Vec::<Tstrata_types_SummaryGroup>::new());
t_11 = 0u64;
t_12 = (t_5.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.summary.to_groups");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
{ let __v = (&*(t_9.clone()))(t_5[__nm_ix(t_11)].clone()); __nm_push("strata.kernel.summary.to_groups", &mut t_10, __v); }
t_11 = (t_11).wrapping_add(1u64);
}
return t_10;
}

pub fn k_strata_kernel_summary_to_groups_9e5814fd_l_0(mut a0: Tstd_Tuple2_5136176b) -> u8 {
let mut t_1: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_2: u8 = 0u8;
t_1 = a0.f_1.clone();
t_2 = k_strata_kernel_summary_Acc_is_zero_08d3e92c(t_1);
return ((t_2) ^ (1u8));
}

pub fn k_strata_kernel_summary_to_groups_9e5814fd_l_6(mut a0: Tstd_Tuple2_5136176b) -> Tstrata_types_SummaryGroup {
let mut t_7: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
t_7 = a0.f_1.clone();
t_8 = a0.f_0.clone();
return k_strata_kernel_summary_Acc_group_c45bc7f4_u(t_7, t_8);
}

pub fn k_strata_kernel_summary_types_of_0fb3112a_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_AggregateDef) -> Tstd_Map_a09e0c29 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_3: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_5: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_6: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_7: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_8: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_9: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_10: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_11: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_12: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_13: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_14: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut v_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_21: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_22: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_23: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_24: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_25: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut r_26: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut r_27: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = a1.f_1.clone();
x_3 = k_std_map_get_72d7be2b_u(t_0, t_1, t_2);
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_27 = k_std_map_empty_7d07b3a5();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_4 = __f0.clone();
t_5 = Arc::new(Vec::<Tstd_Option_e67dac91>::new());
t_6 = a2.f_2.clone();
t_7 = { let mut __t = t_5; let __v = t_6; __nm_push("strata.kernel.summary.types_of", &mut __t, __v); __t };
t_8 = a2.f_3.clone();
t_9 = { let mut __t = t_7; let __v = t_8; __nm_push("strata.kernel.summary.types_of", &mut __t, __v); __t };
t_10 = a2.f_4.clone();
x_11 = { let mut __t = t_9; let __v = t_10; __nm_push("strata.kernel.summary.types_of", &mut __t, __v); __t };
t_12 = k_std_map_empty_7d07b3a5();
t_13 = t_12;
t_15 = 0u64;
t_16 = (x_11.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.summary.types_of");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = x_11[__nm_ix(t_15)].clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_26 = t_13;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_20 = v_4.f_2.clone();
t_21 = k_std_map_get_57f6cd71_u(t_19, t_20, v_18.clone());
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_25 = t_13;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_22 = __f0.clone();
t_23 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_24 = v_22.f_2.clone();
r_25 = k_std_map_insert_2ccd6ed1_u(t_23, t_13, v_18, t_24);
}
_ => {
__nm_trap();
}
}
}
r_26 = r_25;
}
_ => {
__nm_trap();
}
}
}
t_13 = r_26;
t_15 = (t_15).wrapping_add(1u64);
}
r_27 = t_13;
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

pub fn k_strata_kernel_summary_unready_e9dcae5c_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_4: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut v_7: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
t_0 = a0.f_2.clone();
t_1 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(a2.clone())) };
t_2 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_0, t_1);
if (t_2) != 0 {
t_3 = a1.f_10.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_4 = __f0.clone();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_38819e79_u(t_5, v_4, a2);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_987ee14d::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_7 = __f0.clone();
t_8 = v_7.f_1.clone();
r_9 = ((t_8) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
} else {
r_11 = 0u8;
}
return r_11;
}

pub fn k_strata_kernel_transition_decide_intent_e70eb5f4_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_0: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_1: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut t_2: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_3: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_6: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut t_7: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_8: u8 = 0u8;
let mut t_9: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_10: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_11: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_13: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_15: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_17: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
t_0 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u(a0.clone(), a1.clone(), a2, a3, a4);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_0.clone();
t_3 = k_strata_kernel_append_only_guard_35a2ce08_u(a0.clone(), a1, t_2);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_4 = __f0.clone();
t_5 = v_1.f_0.clone();
t_6 = k_strata_kernel_summary_maintain_32b32b98_u(a0, t_5);
t_7 = t_6.f_0.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_8 = __f0.clone();
t_9 = t_6.f_1.clone();
t_10 = v_1.f_1.clone();
t_11 = Tstd_Tuple2_4c634254 { f_0: t_9, f_1: t_10 };
r_13 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_11)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_12 = __f0.clone();
r_13 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_12)) };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_13;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_14 = __f0.clone();
r_15 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
v_16 = __f0.clone();
r_17 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_0: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_1: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_13: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_14: u8 = 0u8;
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_17: Tstd_Tuple2_5c9deaf4 = Tstd_Tuple2_5c9deaf4::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_19: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_20: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_22: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_23: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_28: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_29: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut v_31: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_32: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_33: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_34: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_35: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_36: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_37: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_39: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut v_41: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_42: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_43: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_45: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_48: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_49: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_52: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_53: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_54: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_55: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_56: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_57: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_58: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_59: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_60: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_61: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_62: u64 = 0u64;
let mut v_63: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_64: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_65: Arc<str> = Arc::<str>::from("");
let mut v_66: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_67: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_68: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_69: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_74: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_75: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_76: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_77: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_78: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_79: u64 = 0u64;
let mut v_80: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_81: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_82: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_84: Tstd_Option_5aae9829 = Tstd_Option_5aae9829::__nm_zero();
let mut x_85: Tstd_Option_5aae9829 = Tstd_Option_5aae9829::__nm_zero();
let mut v_86: Tstd_Tuple2_5c9deaf4 = Tstd_Tuple2_5c9deaf4::__nm_zero();
let mut t_87: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_88: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_91: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut r_92: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_93: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_94: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_95: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_96: Tstd_Tuple2_5c9deaf4 = Tstd_Tuple2_5c9deaf4::__nm_zero();
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_99: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_100: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_101: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_102: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_103: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_104: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_105: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_106: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_107: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_108: u8 = 0u8;
let mut t_109: u8 = 0u8;
let mut t_110: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_111: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_112: Tstd_Option_b1f4c429 = Tstd_Option_b1f4c429::__nm_zero();
let mut v_113: Tstrata_types_AgentCall = Tstrata_types_AgentCall::__nm_zero();
let mut t_114: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut v_115: Tstrata_kernel_agents_Gate = Tstrata_kernel_agents_Gate::__nm_zero();
let mut v_116: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_117: Tstd_Option_78041ebc = Tstd_Option_78041ebc::__nm_zero();
let mut r_118: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_119: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_120: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut v_121: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_122: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_123: Tstd_Option_f944c8a9 = Tstd_Option_f944c8a9::__nm_zero();
let mut t_124: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_125: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_126: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_127: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_128: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_129: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_130: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_131: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut v_132: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_133: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_134: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut r_135: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut r_136: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut t_137: Tstd_Option_78041ebc = Tstd_Option_78041ebc::__nm_zero();
let mut v_138: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_139: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut v_140: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_141: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_142: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_143: Tstd_Option_f944c8a9 = Tstd_Option_f944c8a9::__nm_zero();
let mut t_144: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_145: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_146: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_147: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_148: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_149: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_150: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut r_151: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut r_152: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut t_153: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_154: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_155: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_156: Arc<str> = Arc::<str>::from("");
let mut v_157: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_158: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_159: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_160: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_161: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_162: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut t_163: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_164: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_165: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_166: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_167: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_168: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_169: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_170: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_171: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_172: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_173: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_174: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_175: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_176: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_177: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_178: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_179: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_180: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_181: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_182: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_183: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_184: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_185: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_186: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_187: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_188: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_189: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_190: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_191: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_192: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_193: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_194: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_195: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_196: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_197: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_198: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_199: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_200: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_201: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_202: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_203: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_204: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_205: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_206: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_207: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_208: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_209: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_210: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_211: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_212: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_213: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_214: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_215: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_216: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_217: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_218: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_219: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_222: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_223: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_224: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_225: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_226: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_227: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_228: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_229: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_230: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_231: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_232: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_233: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_234: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_235: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_236: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_237: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_238: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_239: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_240: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_241: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_242: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_243: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_244: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_245: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_246: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_247: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_248: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_249: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_250: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_251: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_252: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_253: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_254: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_255: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_256: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_257: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_258: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_259: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_260: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_261: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_262: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_263: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_264: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_265: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_266: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_267: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_268: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_269: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_270: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_271: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_272: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_273: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_274: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_275: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_276: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_277: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_278: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_279: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_280: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_281: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_282: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_283: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_284: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_285: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_286: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_287: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_288: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_289: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_290: Arc<str> = Arc::<str>::from("");
let mut v_291: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_292: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_293: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_294: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_295: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_296: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_297: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_298: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_299: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_300: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_301: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_302: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_303: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_304: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_305: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_306: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_307: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_308: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_309: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_310: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_311: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_312: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_313: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_314: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_315: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_316: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_317: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_318: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_319: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_320: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_321: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_322: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_323: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_324: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_325: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_326: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_327: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_328: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_329: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_330: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_331: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_332: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_333: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_334: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_335: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_336: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_337: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_338: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_339: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_340: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_341: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_342: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_343: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_344: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_345: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_346: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_347: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_348: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_349: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_350: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_351: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_352: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_353: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_354: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_355: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_356: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_357: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_358: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_359: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_360: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_361: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_362: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_363: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_364: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_365: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_366: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_367: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_368: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_369: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_370: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_371: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_372: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_373: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_374: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_375: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_376: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_377: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_378: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_379: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_380: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_381: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_382: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_383: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_384: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_385: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_386: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_387: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_388: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_389: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_390: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_391: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_392: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_393: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_394: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_395: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_396: u64 = 0u64;
let mut t_397: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut v_398: Tstrata_kernel_settings_SettingDecision = Tstrata_kernel_settings_SettingDecision::__nm_zero();
let mut t_399: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_400: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_401: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_402: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_403: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_404: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_405: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_406: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_407: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_408: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_409: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_410: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_411: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_412: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_413: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_414: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_415: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_416: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_417: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_418: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_419: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_420: Arc<str> = Arc::<str>::from("");
let mut t_421: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_422: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_423: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_424: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_425: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_426: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_427: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_428: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_429: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_430: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut t_431: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_432: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_433: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_434: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_435: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_436: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_437: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_438: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_439: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_440: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_441: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_442: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_443: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_444: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_445: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_446: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_447: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_448: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_449: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_450: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_451: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_452: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_453: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_454: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_455: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_456: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_457: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_458: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_459: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_460: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_461: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_462: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_463: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_464: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_465: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_466: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_467: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_468: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_469: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_470: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_471: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_472: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_473: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_474: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_475: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_476: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_477: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_478: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_479: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_480: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_481: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_482: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_483: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_484: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_485: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_486: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_487: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_488: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_489: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_490: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_491: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_492: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_493: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_494: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_495: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_496: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_497: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_498: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_499: Tstrata_types_Result_8e5aa5ab = Tstrata_types_Result_8e5aa5ab::__nm_zero();
let mut v_500: Tstrata_kernel_retention_Expiry = Tstrata_kernel_retention_Expiry::__nm_zero();
let mut t_501: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_502: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_503: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_504: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_505: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_506: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_507: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_508: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_509: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_510: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_511: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_512: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_513: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_514: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_515: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_516: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_517: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_518: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_519: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_520: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_521: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_522: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_523: Tstrata_types_Result_c341a8c7 = Tstrata_types_Result_c341a8c7::__nm_zero();
let mut v_524: Tstrata_kernel_computed_Refresh = Tstrata_kernel_computed_Refresh::__nm_zero();
let mut t_525: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut t_526: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_527: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_528: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_529: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_530: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_531: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_532: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_533: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_534: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_535: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_536: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_537: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_538: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_539: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_540: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_541: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_542: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_543: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_544: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_545: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_546: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_547: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_548: Tstd_Option_f944c8a9 = Tstd_Option_f944c8a9::__nm_zero();
let mut t_549: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_550: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_551: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_552: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_553: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_554: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_555: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_556: u64 = 0u64;
let mut v_557: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_558: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_559: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_560: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_561: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_562: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_563: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_564: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_565: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_566: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_567: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_568: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_569: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_570: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_571: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_572: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_573: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_574: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_575: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_576: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_577: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_578: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_579: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_580: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_581: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_582: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_583: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_584: Tstd_Tuple2_5c9deaf4 = Tstd_Tuple2_5c9deaf4::__nm_zero();
let mut t_585: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_586: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_587: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_588: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_589: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_590: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_591: Arc<str> = Arc::<str>::from("");
let mut t_592: Arc<str> = Arc::<str>::from("");
let mut t_593: Arc<str> = Arc::<str>::from("");
let mut t_594: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_595: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_596: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_597: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_598: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a2.f_0.clone();
t_2 = k_strata_types_TenantId_eq_dc38ce95_u(t_0, t_1);
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
t_4 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_5 = a0.f_0.clone();
t_6 = t_5.f_0.clone();
t_7 = a2.f_0.clone();
t_8 = t_7.f_0.clone();
t_9 = __nm_cat(&*(Arc::<str>::from(", context names ")), &*(t_8));
t_10 = __nm_cat(&*(t_6), &*(t_9));
t_11 = __nm_cat(&*(Arc::<str>::from("snapshot is of ")), &*(t_10));
t_12 = k_strata_kernel_transition_refuse_021db25a_u(t_4, Arc::<str>::from("tenant:snapshot_matches_context"), t_11);
r_598 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_12)) };
} else {
t_13 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u(a1.clone(), a2.clone());
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_14 = __f0.clone();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
t_17 = Tstd_Tuple2_5c9deaf4 { f_0: v_15, f_1: v_16 };
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C1(t_17)) };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
v_20 = __f2.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
v_26 = __f3.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
v_41 = __f2.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_42 = __f0.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_43 = __f0.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
v_48 = __f2.clone();
v_49 = __f3.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
v_52 = __f2.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
v_55 = __f2.clone();
v_56 = __f3.clone();
v_57 = __f4.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
v_60 = __f2.clone();
v_61 = __f3.clone();
v_62 = __f4.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
v_65 = __f2.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_66 = __f0.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_67 = __f0.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
v_76 = __f2.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
v_79 = __f2.clone();
v_80 = __f3.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
v_83 = __f2.clone();
r_84 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}
_ => {
__nm_trap();
}
}
}
x_85 = r_84;
{ let __nm_s = x_85.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5aae9829::C0 => {
r_92 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
v_86 = __f0.clone();
t_87 = v_86.f_1.clone();
t_88 = k_strata_kernel_agents_agent_named_60dd6bb0(t_87);
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_91 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_89 = __f0.clone();
t_90 = v_86.f_1.clone();
r_91 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_90)) };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_91;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_92;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_93 = a0.f_1.clone();
{ let __nm_s = t_93;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
{ let __nm_s = x_85;
match &*__nm_s.v {
__nm_Tstd_Option_5aae9829::C0 => {
t_94 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_95 = k_strata_kernel_transition_refuse_021db25a_u(t_94, Arc::<str>::from("tenant:exists"), Arc::<str>::from("no such tenant"));
r_104 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_95)) };
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
v_96 = __f0.clone();
t_97 = v_96.f_0.clone();
t_98 = v_96.f_1.clone();
t_99 = k_strata_kernel_transition_create_tenant_f30c5cb9_u(a2, t_97, t_98);
{ let __nm_s = t_99;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_100 = __f0.clone();
t_101 = Tstd_Tuple2_4c634254 { f_0: v_100, f_1: a3 };
r_103 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_101)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_102 = __f0.clone();
r_103 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_102)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_103;
}
_ => {
__nm_trap();
}
}
}
r_588 = r_104;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_105 = __f0.clone();
{ let __nm_s = x_85;
match &*__nm_s.v {
__nm_Tstd_Option_5aae9829::C0 => {
t_106 = v_105.f_0.clone();
t_107 = a2.f_0.clone();
t_108 = k_strata_types_TenantId_eq_dc38ce95_u(t_106, t_107);
t_109 = ((t_108) ^ (1u8));
if (t_109) != 0 {
t_110 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_111 = k_strata_kernel_transition_refuse_021db25a_u(t_110, Arc::<str>::from("tenant:snapshot_matches_context"), Arc::<str>::from("snapshot holds another tenant"));
r_583 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_111)) };
} else {
if (a4) != 0 {
t_112 = a2.f_9.clone();
{ let __nm_s = t_112;
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_135 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C0) };
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
v_113 = __f0.clone();
t_114 = k_strata_kernel_agents_gate_3956e953_u(v_105.clone(), a2.clone(), v_113, a1.clone());
{ let __nm_s = t_114;
match &*__nm_s.v {
__nm_Tstrata_types_Result_43d5a869::C0(__f0) => {
v_115 = __f0.clone();
{ let __nm_s = v_115;
match &*__nm_s.v {
__nm_Tstrata_kernel_agents_Gate::C0 => {
r_131 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C0) };
}
__nm_Tstrata_kernel_agents_Gate::C1(__f0) => {
v_116 = __f0.clone();
t_117 = k_strata_kernel_holds_change_of_433a459d(a1.clone());
{ let __nm_s = t_117;
match &*__nm_s.v {
__nm_Tstd_Option_78041ebc::C0 => {
__nm_fail("strata.kernel.transition.decide_unguarded", &*(Arc::<str>::from("the gate holds a holdable change")));
r_130 = r_118;
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
v_119 = __f0.clone();
t_120 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_105.clone(), a2.clone(), v_119.clone());
{ let __nm_s = t_120;
match &*__nm_s.v {
__nm_Tstd_Option_e1c79640::C0 => {
r_123 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C0) };
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
v_121 = __f0.clone();
t_122 = v_121.f_0.clone();
r_123 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(t_122)) };
}
_ => {
__nm_trap();
}
}
}
t_124 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
t_125 = k_strata_kernel_holds_file_a8909d19_u(a0.clone(), v_105.clone(), a2.clone(), a3.clone(), v_119, v_116, r_123, t_124);
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_126 = __f0.clone();
t_127 = Tstd_Tuple2_4c634254 { f_0: v_126, f_1: a3.clone() };
r_129 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_127)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_128 = __f0.clone();
r_129 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_128)) };
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
}
_ => {
__nm_trap();
}
}
}
r_131 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(r_130)) };
}
_ => {
__nm_trap();
}
}
}
r_134 = r_131;
}
__nm_Tstrata_types_Result_43d5a869::C1(__f0) => {
v_132 = __f0.clone();
t_133 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_132)) };
r_134 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(t_133)) };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_134;
}
_ => {
__nm_trap();
}
}
}
r_136 = r_135;
} else {
r_136 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C0) };
}
{ let __nm_s = r_136;
match &*__nm_s.v {
__nm_Tstd_Option_db2de815::C0 => {
if (a4) != 0 {
t_137 = k_strata_kernel_holds_change_of_433a459d(a1.clone());
{ let __nm_s = t_137;
match &*__nm_s.v {
__nm_Tstd_Option_78041ebc::C0 => {
r_151 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C0) };
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
v_138 = __f0.clone();
t_139 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_105.clone(), a2.clone(), v_138.clone());
{ let __nm_s = t_139;
match &*__nm_s.v {
__nm_Tstd_Option_e1c79640::C0 => {
r_150 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C0) };
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
v_140 = __f0.clone();
t_141 = v_140.f_4.clone();
t_142 = v_140.f_0.clone();
t_143 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(t_142)) };
t_144 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
t_145 = k_strata_kernel_holds_file_a8909d19_u(a0.clone(), v_105.clone(), a2.clone(), a3.clone(), v_138, t_141, t_143, t_144);
{ let __nm_s = t_145;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_146 = __f0.clone();
t_147 = Tstd_Tuple2_4c634254 { f_0: v_146, f_1: a3.clone() };
r_149 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_147)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_148 = __f0.clone();
r_149 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_148)) };
}
_ => {
__nm_trap();
}
}
}
r_150 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(r_149)) };
}
_ => {
__nm_trap();
}
}
}
r_151 = r_150;
}
_ => {
__nm_trap();
}
}
}
r_152 = r_151;
} else {
r_152 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C0) };
}
{ let __nm_s = r_152;
match &*__nm_s.v {
__nm_Tstd_Option_db2de815::C0 => {
t_153 = a0.f_2.clone();
x_154 = Tstrata_kernel_rules_Lookup { f_0: v_105.clone(), f_1: t_153 };
x_155 = k_strata_kernel_transition_Draft_new_92826f61_u(v_105.clone(), a2.clone(), x_154.clone());
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_156 = __f0.clone();
v_157 = __f1.clone();
__nm_fail("strata.kernel.transition.decide_unguarded", &*(Arc::<str>::from("handled above")));
r_578 = r_158;
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_159 = __f0.clone();
v_160 = __f1.clone();
v_161 = __f2.clone();
t_162 = k_strata_kernel_transition_change_schema_546d09e2_u(x_155, x_154.clone(), v_159, v_160, v_161, a3);
t_163 = t_162.f_0.clone();
{ let __nm_s = t_163;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_164 = __f0.clone();
t_165 = t_162.f_1.clone();
t_166 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_165, v_164);
t_167 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_166);
{ let __nm_s = t_167;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_168 = __f0.clone();
t_169 = t_162.f_2.clone();
t_170 = Tstd_Tuple2_4c634254 { f_0: v_168, f_1: t_169 };
r_172 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_170)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_171 = __f0.clone();
r_172 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_171)) };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_172;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_173 = __f0.clone();
r_174 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_173)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_174;
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_175 = __f0.clone();
v_176 = __f1.clone();
t_177 = k_strata_kernel_transition_change_member_0a3a873d_u(x_155, v_175, v_176, 1u8);
t_178 = t_177.f_0.clone();
{ let __nm_s = t_178;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_179 = __f0.clone();
t_180 = t_177.f_1.clone();
t_181 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_180, v_179);
t_182 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_181);
{ let __nm_s = t_182;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_183 = __f0.clone();
t_184 = Tstd_Tuple2_4c634254 { f_0: v_183, f_1: a3 };
r_186 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_184)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_185 = __f0.clone();
r_186 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_185)) };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_186;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_187 = __f0.clone();
r_188 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_187)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_188;
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_189 = __f0.clone();
v_190 = __f1.clone();
v_191 = __f2.clone();
v_192 = __f3.clone();
t_193 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u(x_155, v_189, v_190, v_191, v_192);
t_194 = t_193.f_0.clone();
{ let __nm_s = t_194;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_195 = __f0.clone();
t_196 = t_193.f_1.clone();
t_197 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_196, v_195);
t_198 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_197);
{ let __nm_s = t_198;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_199 = __f0.clone();
t_200 = Tstd_Tuple2_4c634254 { f_0: v_199, f_1: a3 };
r_202 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_200)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_201 = __f0.clone();
r_202 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_201)) };
}
_ => {
__nm_trap();
}
}
}
r_204 = r_202;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_203 = __f0.clone();
r_204 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_203)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_204;
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_205 = __f0.clone();
v_206 = __f1.clone();
t_207 = k_strata_kernel_transition_change_member_0a3a873d_u(x_155, v_205, v_206, 0u8);
t_208 = t_207.f_0.clone();
{ let __nm_s = t_208;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_209 = __f0.clone();
t_210 = t_207.f_1.clone();
t_211 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_210, v_209);
t_212 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_211);
{ let __nm_s = t_212;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_213 = __f0.clone();
t_214 = Tstd_Tuple2_4c634254 { f_0: v_213, f_1: a3 };
r_216 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_214)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_215 = __f0.clone();
r_216 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_215)) };
}
_ => {
__nm_trap();
}
}
}
r_218 = r_216;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_217 = __f0.clone();
r_218 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_217)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_218;
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_219 = __f0.clone();
v_220 = __f1.clone();
t_221 = k_strata_kernel_transition_define_team_7857f300_u(x_155, v_219, v_220);
t_222 = t_221.f_0.clone();
{ let __nm_s = t_222;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_223 = __f0.clone();
t_224 = t_221.f_1.clone();
t_225 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_224, v_223);
t_226 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_225);
{ let __nm_s = t_226;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_227 = __f0.clone();
t_228 = Tstd_Tuple2_4c634254 { f_0: v_227, f_1: a3 };
r_230 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_228)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_229 = __f0.clone();
r_230 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_229)) };
}
_ => {
__nm_trap();
}
}
}
r_232 = r_230;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_231 = __f0.clone();
r_232 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_231)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_232;
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_233 = __f0.clone();
v_234 = __f1.clone();
t_235 = k_strata_kernel_transition_team_role_b7431923_u(x_155, v_233, v_234, 1u8);
t_236 = t_235.f_0.clone();
{ let __nm_s = t_236;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_237 = __f0.clone();
t_238 = t_235.f_1.clone();
t_239 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_238, v_237);
t_240 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_239);
{ let __nm_s = t_240;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_241 = __f0.clone();
t_242 = Tstd_Tuple2_4c634254 { f_0: v_241, f_1: a3 };
r_244 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_242)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_243 = __f0.clone();
r_244 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_243)) };
}
_ => {
__nm_trap();
}
}
}
r_246 = r_244;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_245 = __f0.clone();
r_246 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_245)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_246;
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_247 = __f0.clone();
v_248 = __f1.clone();
t_249 = k_strata_kernel_transition_team_role_b7431923_u(x_155, v_247, v_248, 0u8);
t_250 = t_249.f_0.clone();
{ let __nm_s = t_250;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_251 = __f0.clone();
t_252 = t_249.f_1.clone();
t_253 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_252, v_251);
t_254 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_253);
{ let __nm_s = t_254;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_255 = __f0.clone();
t_256 = Tstd_Tuple2_4c634254 { f_0: v_255, f_1: a3 };
r_258 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_256)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_257 = __f0.clone();
r_258 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_257)) };
}
_ => {
__nm_trap();
}
}
}
r_260 = r_258;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_259 = __f0.clone();
r_260 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_259)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_260;
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_261 = __f0.clone();
v_262 = __f1.clone();
t_263 = k_strata_kernel_transition_team_member_9506b316_u(x_155, v_261, v_262, 1u8);
t_264 = t_263.f_0.clone();
{ let __nm_s = t_264;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_265 = __f0.clone();
t_266 = t_263.f_1.clone();
t_267 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_266, v_265);
t_268 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_267);
{ let __nm_s = t_268;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_269 = __f0.clone();
t_270 = Tstd_Tuple2_4c634254 { f_0: v_269, f_1: a3 };
r_272 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_270)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_271 = __f0.clone();
r_272 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_271)) };
}
_ => {
__nm_trap();
}
}
}
r_274 = r_272;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_273 = __f0.clone();
r_274 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_273)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_274;
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_275 = __f0.clone();
v_276 = __f1.clone();
t_277 = k_strata_kernel_transition_team_member_9506b316_u(x_155, v_275, v_276, 0u8);
t_278 = t_277.f_0.clone();
{ let __nm_s = t_278;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_279 = __f0.clone();
t_280 = t_277.f_1.clone();
t_281 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_280, v_279);
t_282 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_281);
{ let __nm_s = t_282;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_283 = __f0.clone();
t_284 = Tstd_Tuple2_4c634254 { f_0: v_283, f_1: a3 };
r_286 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_284)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_285 = __f0.clone();
r_286 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_285)) };
}
_ => {
__nm_trap();
}
}
}
r_288 = r_286;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_287 = __f0.clone();
r_288 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_287)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_288;
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_289 = __f0.clone();
v_290 = __f1.clone();
v_291 = __f2.clone();
t_292 = k_strata_kernel_transition_create_invitati_32d39bbc_u(x_155, v_289, v_290, v_291);
t_293 = t_292.f_0.clone();
{ let __nm_s = t_293;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_294 = __f0.clone();
t_295 = t_292.f_1.clone();
t_296 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_295, v_294);
t_297 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_296);
{ let __nm_s = t_297;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_298 = __f0.clone();
t_299 = Tstd_Tuple2_4c634254 { f_0: v_298, f_1: a3 };
r_301 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_299)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_300 = __f0.clone();
r_301 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_300)) };
}
_ => {
__nm_trap();
}
}
}
r_303 = r_301;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_302 = __f0.clone();
r_303 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_302)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_303;
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_304 = __f0.clone();
t_305 = k_strata_kernel_transition_redeem_invitati_c8abee67_u(x_155, v_304);
t_306 = t_305.f_0.clone();
{ let __nm_s = t_306;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_307 = __f0.clone();
t_308 = t_305.f_1.clone();
t_309 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_308, v_307);
t_310 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_309);
{ let __nm_s = t_310;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_311 = __f0.clone();
t_312 = Tstd_Tuple2_4c634254 { f_0: v_311, f_1: a3 };
r_314 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_312)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_313 = __f0.clone();
r_314 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_313)) };
}
_ => {
__nm_trap();
}
}
}
r_316 = r_314;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_315 = __f0.clone();
r_316 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_315)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_316;
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_317 = __f0.clone();
t_318 = k_strata_kernel_transition_revoke_invitati_de52533c_u(x_155, v_317);
t_319 = t_318.f_0.clone();
{ let __nm_s = t_319;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_320 = __f0.clone();
t_321 = t_318.f_1.clone();
t_322 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_321, v_320);
t_323 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_322);
{ let __nm_s = t_323;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_324 = __f0.clone();
t_325 = Tstd_Tuple2_4c634254 { f_0: v_324, f_1: a3 };
r_327 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_325)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_326 = __f0.clone();
r_327 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_326)) };
}
_ => {
__nm_trap();
}
}
}
r_329 = r_327;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_328 = __f0.clone();
r_329 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_328)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_329;
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_330 = __f0.clone();
v_331 = __f1.clone();
t_332 = k_strata_kernel_transition_create_record_3fbdbfd9_u(x_155, x_154.clone(), v_330, v_331);
t_333 = t_332.f_0.clone();
{ let __nm_s = t_333;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_334 = __f0.clone();
t_335 = t_332.f_1.clone();
t_336 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_335, v_334);
t_337 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_336);
{ let __nm_s = t_337;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_338 = __f0.clone();
t_339 = Tstd_Tuple2_4c634254 { f_0: v_338, f_1: a3 };
r_341 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_339)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_340 = __f0.clone();
r_341 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_340)) };
}
_ => {
__nm_trap();
}
}
}
r_343 = r_341;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_342 = __f0.clone();
r_343 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_342)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_343;
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_344 = __f0.clone();
v_345 = __f1.clone();
v_346 = __f2.clone();
v_347 = __f3.clone();
t_348 = k_strata_kernel_transition_update_record_207d0249_u(x_155, x_154.clone(), v_344, v_345, v_346, v_347);
t_349 = t_348.f_0.clone();
{ let __nm_s = t_349;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_350 = __f0.clone();
t_351 = t_348.f_1.clone();
t_352 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_351, v_350);
t_353 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_352);
{ let __nm_s = t_353;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_354 = __f0.clone();
t_355 = Tstd_Tuple2_4c634254 { f_0: v_354, f_1: a3 };
r_357 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_355)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_356 = __f0.clone();
r_357 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_356)) };
}
_ => {
__nm_trap();
}
}
}
r_359 = r_357;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_358 = __f0.clone();
r_359 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_358)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_359;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_360 = __f0.clone();
v_361 = __f1.clone();
v_362 = __f2.clone();
t_363 = k_strata_kernel_transition_delete_record_a6b4552d_u(x_155, x_154.clone(), v_360, v_361, v_362);
t_364 = t_363.f_0.clone();
{ let __nm_s = t_364;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_365 = __f0.clone();
t_366 = t_363.f_1.clone();
t_367 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_366, v_365);
t_368 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_367);
{ let __nm_s = t_368;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_369 = __f0.clone();
t_370 = Tstd_Tuple2_4c634254 { f_0: v_369, f_1: a3 };
r_372 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_370)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_371 = __f0.clone();
r_372 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_371)) };
}
_ => {
__nm_trap();
}
}
}
r_374 = r_372;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_373 = __f0.clone();
r_374 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_373)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_374;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_375 = __f0.clone();
v_376 = __f1.clone();
v_377 = __f2.clone();
v_378 = __f3.clone();
v_379 = __f4.clone();
t_380 = k_strata_kernel_transition_erase_subject_394e9604_u(x_155, x_154.clone(), v_375, v_376, v_377, v_378, v_379);
t_381 = t_380.f_0.clone();
{ let __nm_s = t_381;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_382 = __f0.clone();
t_383 = t_380.f_1.clone();
t_384 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_383, v_382);
t_385 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_384);
{ let __nm_s = t_385;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_386 = __f0.clone();
t_387 = Tstd_Tuple2_4c634254 { f_0: v_386, f_1: a3 };
r_389 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_387)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_388 = __f0.clone();
r_389 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_388)) };
}
_ => {
__nm_trap();
}
}
}
r_391 = r_389;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_390 = __f0.clone();
r_391 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_390)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_391;
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_392 = __f0.clone();
v_393 = __f1.clone();
v_394 = __f2.clone();
v_395 = __f3.clone();
v_396 = __f4.clone();
t_397 = k_strata_kernel_settings_write_setting_0e5ebbcf_u(v_105, a2.clone(), v_392, v_393, v_394, v_395, v_396);
{ let __nm_s = t_397;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f661cfd8::C0(__f0) => {
v_398 = __f0.clone();
t_399 = x_155.f_3.clone();
t_400 = v_398.f_0.clone();
t_401 = k_std_array_concat_a6e108f0_u(t_399, t_400);
t_402 = x_155.f_4.clone();
t_403 = v_398.f_1.clone();
t_404 = k_std_array_concat_9aadabf5_u(t_402, t_403);
t_405 = x_155.f_6.clone();
t_406 = v_398.f_2.clone();
t_407 = k_std_array_concat_a022c4f7_u(t_405, t_406);
t_408 = Tstrata_kernel_transition_Draft { f_3: t_401, f_4: t_404, f_6: t_407, ..x_155 };
t_409 = v_398.f_3.clone();
t_410 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_408, t_409);
t_411 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_410);
{ let __nm_s = t_411;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_412 = __f0.clone();
t_413 = Tstd_Tuple2_4c634254 { f_0: v_412, f_1: a3 };
r_415 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_413)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_414 = __f0.clone();
r_415 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_414)) };
}
_ => {
__nm_trap();
}
}
}
r_417 = r_415;
}
__nm_Tstrata_types_Result_f661cfd8::C1(__f0) => {
v_416 = __f0.clone();
r_417 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_416)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_417;
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_418 = __f0.clone();
v_419 = __f1.clone();
v_420 = __f2.clone();
t_421 = a0.f_2.clone();
x_422 = k_strata_kernel_operations_invoke_e24596bf_u(v_105, t_421, a2.clone(), v_418, v_419, v_420);
{ let __nm_s = x_422;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_423 = __f0.clone();
r_425 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, v_423);
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_424 = __f0.clone();
r_425 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_424)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_425;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_426 = __f0.clone();
t_427 = Tstd_Tuple2_4c634254 { f_0: v_426, f_1: a3 };
r_429 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_427)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_428 = __f0.clone();
r_429 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_428)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_429;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_430 = __f0.clone();
t_431 = k_strata_kernel_ledger_decide_intent_5ed19a96_u(a0, v_430, a2.clone());
{ let __nm_s = t_431;
match &*__nm_s.v {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
v_432 = __f0.clone();
t_433 = x_155.f_3.clone();
t_434 = v_432.f_0.clone();
t_435 = k_std_array_concat_a6e108f0_u(t_433, t_434);
t_436 = x_155.f_4.clone();
t_437 = v_432.f_1.clone();
t_438 = k_std_array_concat_9aadabf5_u(t_436, t_437);
t_439 = x_155.f_6.clone();
t_440 = v_432.f_2.clone();
t_441 = k_std_array_concat_a022c4f7_u(t_439, t_440);
t_442 = Tstrata_kernel_transition_Draft { f_3: t_435, f_4: t_438, f_6: t_441, ..x_155 };
t_443 = v_432.f_3.clone();
t_444 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_442, t_443);
t_445 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_444);
{ let __nm_s = t_445;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_446 = __f0.clone();
t_447 = Tstd_Tuple2_4c634254 { f_0: v_446, f_1: a3 };
r_449 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_447)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_448 = __f0.clone();
r_449 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_448)) };
}
_ => {
__nm_trap();
}
}
}
r_451 = r_449;
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
v_450 = __f0.clone();
r_451 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_450)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_451;
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_452 = __f0.clone();
t_453 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u(a0, v_452, a2.clone());
{ let __nm_s = t_453;
match &*__nm_s.v {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
v_454 = __f0.clone();
t_455 = x_155.f_3.clone();
t_456 = v_454.f_0.clone();
t_457 = k_std_array_concat_a6e108f0_u(t_455, t_456);
t_458 = x_155.f_4.clone();
t_459 = v_454.f_1.clone();
t_460 = k_std_array_concat_9aadabf5_u(t_458, t_459);
t_461 = x_155.f_6.clone();
t_462 = v_454.f_2.clone();
t_463 = k_std_array_concat_a022c4f7_u(t_461, t_462);
t_464 = Tstrata_kernel_transition_Draft { f_3: t_457, f_4: t_460, f_6: t_463, ..x_155 };
t_465 = v_454.f_3.clone();
t_466 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_464, t_465);
t_467 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_466);
{ let __nm_s = t_467;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_468 = __f0.clone();
t_469 = Tstd_Tuple2_4c634254 { f_0: v_468, f_1: a3 };
r_471 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_469)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_470 = __f0.clone();
r_471 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_470)) };
}
_ => {
__nm_trap();
}
}
}
r_473 = r_471;
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
v_472 = __f0.clone();
r_473 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_472)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_473;
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_474 = __f0.clone();
v_475 = __f1.clone();
t_476 = k_strata_kernel_ledger_expiry_decide_3899c10b_u(a0, v_474, v_475, a2.clone());
{ let __nm_s = t_476;
match &*__nm_s.v {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
v_477 = __f0.clone();
t_478 = x_155.f_3.clone();
t_479 = v_477.f_0.clone();
t_480 = k_std_array_concat_a6e108f0_u(t_478, t_479);
t_481 = x_155.f_4.clone();
t_482 = v_477.f_1.clone();
t_483 = k_std_array_concat_9aadabf5_u(t_481, t_482);
t_484 = x_155.f_6.clone();
t_485 = v_477.f_2.clone();
t_486 = k_std_array_concat_a022c4f7_u(t_484, t_485);
t_487 = Tstrata_kernel_transition_Draft { f_3: t_480, f_4: t_483, f_6: t_486, ..x_155 };
t_488 = v_477.f_3.clone();
t_489 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_487, t_488);
t_490 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_489);
{ let __nm_s = t_490;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_491 = __f0.clone();
t_492 = Tstd_Tuple2_4c634254 { f_0: v_491, f_1: a3 };
r_494 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_492)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_493 = __f0.clone();
r_494 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_493)) };
}
_ => {
__nm_trap();
}
}
}
r_496 = r_494;
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
v_495 = __f0.clone();
r_496 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_495)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_496;
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_497 = __f0.clone();
v_498 = __f1.clone();
t_499 = k_strata_kernel_retention_decide_ed997a8e_u(x_154.clone(), a2.clone(), v_497, v_498);
{ let __nm_s = t_499;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e5aa5ab::C0(__f0) => {
v_500 = __f0.clone();
t_501 = x_155.f_3.clone();
t_502 = v_500.f_0.clone();
t_503 = k_std_array_concat_a6e108f0_u(t_501, t_502);
t_504 = x_155.f_4.clone();
t_505 = v_500.f_1.clone();
t_506 = k_std_array_concat_9aadabf5_u(t_504, t_505);
t_507 = x_155.f_6.clone();
t_508 = v_500.f_2.clone();
t_509 = k_std_array_concat_a022c4f7_u(t_507, t_508);
t_510 = Tstrata_kernel_transition_Draft { f_3: t_503, f_4: t_506, f_6: t_509, ..x_155 };
t_511 = v_500.f_3.clone();
t_512 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_510, t_511);
t_513 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_512);
{ let __nm_s = t_513;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_514 = __f0.clone();
t_515 = Tstd_Tuple2_4c634254 { f_0: v_514, f_1: a3 };
r_517 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_515)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_516 = __f0.clone();
r_517 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_516)) };
}
_ => {
__nm_trap();
}
}
}
r_519 = r_517;
}
__nm_Tstrata_types_Result_8e5aa5ab::C1(__f0) => {
v_518 = __f0.clone();
r_519 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_518)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_519;
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_520 = __f0.clone();
v_521 = __f1.clone();
t_522 = v_105.f_5.clone();
t_523 = k_strata_kernel_computed_decide_refresh_04657cd8_u(x_154.clone(), t_522, a2.clone(), v_520, v_521);
{ let __nm_s = t_523;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c341a8c7::C0(__f0) => {
v_524 = __f0.clone();
t_525 = v_524.f_0.clone();
t_526 = x_155.f_3.clone();
t_527 = t_525.f_0.clone();
t_528 = k_std_array_concat_a6e108f0_u(t_526, t_527);
t_529 = x_155.f_4.clone();
t_530 = t_525.f_1.clone();
t_531 = k_std_array_concat_9aadabf5_u(t_529, t_530);
t_532 = x_155.f_6.clone();
t_533 = t_525.f_2.clone();
t_534 = k_std_array_concat_a022c4f7_u(t_532, t_533);
t_535 = Tstrata_kernel_transition_Draft { f_3: t_528, f_4: t_531, f_6: t_534, ..x_155 };
t_536 = v_524.f_1.clone();
t_537 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_535, t_536);
t_538 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_537);
{ let __nm_s = t_538;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_539 = __f0.clone();
t_540 = Tstd_Tuple2_4c634254 { f_0: v_539, f_1: a3 };
r_542 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_540)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_541 = __f0.clone();
r_542 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_541)) };
}
_ => {
__nm_trap();
}
}
}
r_544 = r_542;
}
__nm_Tstrata_types_Result_c341a8c7::C1(__f0) => {
v_543 = __f0.clone();
r_544 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_543)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_544;
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_545 = __f0.clone();
v_546 = __f1.clone();
v_547 = __f2.clone();
t_548 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C0) };
t_549 = k_strata_kernel_holds_file_a8909d19_u(a0, v_105, a2, a3.clone(), v_545, v_546, t_548, v_547);
{ let __nm_s = t_549;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_550 = __f0.clone();
t_551 = Tstd_Tuple2_4c634254 { f_0: v_550, f_1: a3 };
r_553 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_551)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_552 = __f0.clone();
r_553 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_552)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_553;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_554 = __f0.clone();
v_555 = __f1.clone();
v_556 = __f2.clone();
v_557 = __f3.clone();
t_558 = k_strata_kernel_holds_decide_2123c8c5_u(a0, v_105, a2, a3.clone(), v_554, v_555, v_556, v_557);
{ let __nm_s = t_558;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_559 = __f0.clone();
t_560 = Tstd_Tuple2_4c634254 { f_0: v_559, f_1: a3 };
r_562 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_560)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_561 = __f0.clone();
r_562 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_561)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_562;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_563 = __f0.clone();
v_564 = __f1.clone();
v_565 = __f2.clone();
t_566 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u(x_155, v_563, v_564, v_565);
t_567 = t_566.f_0.clone();
{ let __nm_s = t_567;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_568 = __f0.clone();
t_569 = t_566.f_1.clone();
t_570 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_569, v_568);
t_571 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_154, a2, t_570);
{ let __nm_s = t_571;
match &*__nm_s.v {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_572 = __f0.clone();
t_573 = Tstd_Tuple2_4c634254 { f_0: v_572, f_1: a3 };
r_575 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_573)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_574 = __f0.clone();
r_575 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_574)) };
}
_ => {
__nm_trap();
}
}
}
r_577 = r_575;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_576 = __f0.clone();
r_577 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_576)) };
}
_ => {
__nm_trap();
}
}
}
r_578 = r_577;
}
_ => {
__nm_trap();
}
}
}
r_580 = r_578;
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
v_579 = __f0.clone();
r_580 = v_579;
}
_ => {
__nm_trap();
}
}
}
r_582 = r_580;
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
v_581 = __f0.clone();
r_582 = v_581;
}
_ => {
__nm_trap();
}
}
}
r_583 = r_582;
}
r_587 = r_583;
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
v_584 = __f0.clone();
t_585 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C1) };
t_586 = k_strata_kernel_transition_refuse_021db25a_u(t_585, Arc::<str>::from("tenant:does_not_exist"), Arc::<str>::from("the tenant already exists"));
r_587 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_586)) };
}
_ => {
__nm_trap();
}
}
}
r_588 = r_587;
}
_ => {
__nm_trap();
}
}
}
r_595 = r_588;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_589 = __f0.clone();
t_590 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C36) };
t_591 = v_589.f_0.clone();
t_592 = __nm_cat(&*(t_591), &*(Arc::<str>::from(" cannot own a tenant")));
t_593 = __nm_cat(&*(Arc::<str>::from("the agent ")), &*(t_592));
t_594 = k_strata_kernel_transition_refuse_021db25a_u(t_590, Arc::<str>::from("agent:no_admin_power"), t_593);
r_595 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_594)) };
}
_ => {
__nm_trap();
}
}
}
r_597 = r_595;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_596 = __f0.clone();
r_597 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_596)) };
}
_ => {
__nm_trap();
}
}
}
r_598 = r_597;
}
return r_598;
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId, mut a3: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_5: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_6: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_9: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_12: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_16: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_20: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_21: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_22: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_25: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_26: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_27: u8 = 0u8;
let mut t_28: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_29: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_30: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_31: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_32: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_42: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_43: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_44: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_45: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_47: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_49: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_50: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_51: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_52: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_54: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_55: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_56: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_57: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_59: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_60: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_61: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
t_1 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_4 = Tstrata_kernel_rules_Subject { f_0: t_2, f_1: t_3 };
t_5 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_4);
t_6 = t_5.f_0.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_7 = __f0.clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_9 = t_5.f_1.clone();
t_10 = t_9.f_0.clone();
t_11 = t_10.f_5.clone();
t_12 = t_11.f_2.clone();
t_13 = k_std_map_has_17017063_u(t_8, t_12, a2.clone());
t_14 = ((t_13) ^ (1u8));
if (t_14) != 0 {
t_15 = t_5.f_1.clone();
t_16 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C7) };
t_17 = a2.f_0.clone();
t_18 = __nm_cat(&*(Arc::<str>::from("no role ")), &*(t_17));
t_19 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_15, t_16, t_18);
t_20 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_19)) };
t_21 = t_5.f_1.clone();
r_57 = Tstd_Tuple2_a1f209cb { f_0: t_20, f_1: t_21 };
} else {
t_22 = t_5.f_1.clone();
t_23 = Arc::new(Vec::<Tstrata_types_RoleId>::new());
t_24 = { let mut __t = t_23; let __v = a2.clone(); __nm_push("strata.kernel.transition.revoke_scoped_role", &mut __t, __v); __t };
t_25 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_22, t_24);
t_26 = t_25.f_0.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_27 = __f0.clone();
t_28 = t_25.f_1.clone();
t_29 = t_28.f_0.clone();
t_30 = t_29.f_5.clone();
t_31 = k_strata_kernel_scoped_without_one_97ca4600_u(t_30, a1.clone(), a2.clone(), a3.clone());
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
t_32 = t_25.f_1.clone();
t_33 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_34 = a1.f_0.clone();
t_35 = __nm_cat(&*(t_34), &*(Arc::<str>::from(" holds no scoped role ")));
t_36 = a2.f_0.clone();
t_37 = __nm_cat(&*(t_35), &*(t_36));
t_38 = __nm_cat(&*(t_37), &*(Arc::<str>::from(" on ")));
t_39 = a3.f_0.clone();
t_40 = __nm_cat(&*(t_38), &*(t_39));
t_41 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_32, t_33, t_40);
t_42 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_41)) };
t_43 = t_25.f_1.clone();
r_52 = Tstd_Tuple2_a1f209cb { f_0: t_42, f_1: t_43 };
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_44 = __f0.clone();
t_45 = t_25.f_1.clone();
t_46 = t_45.f_3.clone();
t_47 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_44)) };
t_48 = { let mut __t = t_46; let __v = t_47; __nm_push("strata.kernel.transition.revoke_scoped_role", &mut __t, __v); __t };
x_49 = Tstrata_kernel_transition_Draft { f_3: t_48, ..t_45 };
t_50 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
t_51 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_50)) };
r_52 = Tstd_Tuple2_a1f209cb { f_0: t_51, f_1: x_49 };
}
_ => {
__nm_trap();
}
}
}
r_56 = r_52;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_53 = __f0.clone();
t_54 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_53)) };
t_55 = t_25.f_1.clone();
r_56 = Tstd_Tuple2_a1f209cb { f_0: t_54, f_1: t_55 };
}
_ => {
__nm_trap();
}
}
}
r_57 = r_56;
}
r_61 = r_57;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_58 = __f0.clone();
t_59 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_58)) };
t_60 = t_5.f_1.clone();
r_61 = Tstd_Tuple2_a1f209cb { f_0: t_59, f_1: t_60 };
}
_ => {
__nm_trap();
}
}
}
return r_61;
}

pub fn k_strata_kernel_transition_transition_3bc2a4c6_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_1: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_2: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut t_3: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_4: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_5: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut t_6: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_8: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
t_0 = k_std_map_empty_8547e1e9();
t_1 = k_std_map_empty_1508a53d();
t_2 = k_std_map_empty_4822490b();
t_3 = Tstrata_kernel_evolution_PinBook { f_0: t_0, f_1: t_1, f_2: t_2 };
t_4 = k_strata_kernel_transition_transition_pinn_cb4d19b3_u(a0, a1, a2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
v_5 = __f0.clone();
t_6 = v_5.f_0.clone();
r_8 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_6)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
v_7 = __f0.clone();
r_8 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_7)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_transition_transition_pinn_cb4d19b3_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
return k_strata_kernel_transition_decide_intent_e70eb5f4_u(a0, a1, a2, a3, 1u8);
}

pub fn k_strata_kernel_transition_transition_unhe_f2afef14_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_1: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut t_2: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_4: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
t_0 = k_strata_kernel_transition_decide_intent_e70eb5f4_u(a0, a1, a2, a3, 0u8);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_0.clone();
r_4 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_2)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

