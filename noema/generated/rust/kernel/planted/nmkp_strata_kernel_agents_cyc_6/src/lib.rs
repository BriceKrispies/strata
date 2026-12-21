#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc::*;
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

#[derive(Clone)]
pub struct Tstd_Map_70813393 {
pub f_0: Arc<Vec<Tstd_Tuple2_5136176b>>,
}

impl Tstd_Map_70813393 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_70813393 { f_0: Arc::new(Vec::new()) } }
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
pub struct Tstrata_kernel_summary_Recount {
pub f_0: Tstrata_kernel_summary_Declared,
pub f_1: Tstd_Map_a09e0c29,
pub f_2: Tstd_Map_70813393,
pub f_3: u64,
pub f_4: Big,
}

impl Tstrata_kernel_summary_Recount {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_summary_Recount { f_0: Tstrata_kernel_summary_Declared { f_0: Tstrata_types_QueryDef { f_0: Tstrata_types_QueryId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_3: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_4: Arc::new(Vec::new()), f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) }, f_7: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_8: Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) } }, f_1: Tstrata_types_AggregateDef { f_0: Tstrata_types_AggregateId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) }, f_2: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_3: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_4: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: 0u8, f_7: 0u32, f_8: Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) }, f_9: Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) } }, f_2: Tstrata_types_SummaryDecl { f_0: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) } } }, f_1: Tstd_Map_a09e0c29 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_70813393 { f_0: Arc::new(Vec::new()) }, f_3: 0u64, f_4: Big::default() } }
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
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_ec0dc7fe_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_ec0dc7fe_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>, mut a2: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a3: Arc<Vec<Tstrata_types_Value>>, mut a4: Big, mut a5: Big) -> Big {
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
let mut t_0: u8;
let mut r_14: Big;
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
let mut t_1: Big;
let mut t_2: Big;
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut x_5: Big;
let mut t_6: Big;
let mut t_7: Tstd_Tuple2_5136176b;
let mut t_8: Arc<Vec<Tstrata_types_Value>>;
let mut t_9: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut tcp_a3: Arc<Vec<Tstrata_types_Value>>;
let mut tcp_a4: Big;
let mut tcp_a5: Big;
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
let mut t_11: Big;
let mut t_12: Big;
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
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_5136176b;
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
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_array_filter_778c3f36_u_k8affa752();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
let mut t_2: Tstd_Tuple2_5136176b;
let mut t_6: u8;
let mut r_7: Arc<Vec<Tstd_Tuple2_5136176b>>;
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

fn k_std_array_filter_778c3f36_u_k8affa752__nm_init() -> Arc<Vec<Tstd_Tuple2_5136176b>> {
return Arc::new(Vec::<Tstd_Tuple2_5136176b>::new());
}

pub fn k_std_array_filter_778c3f36_u_k8affa752() -> Arc<Vec<Tstd_Tuple2_5136176b>> { __nm_konst(13500020670133093899u64, "k_std_array_filter_778c3f36_u_k8affa752", k_std_array_filter_778c3f36_u_k8affa752__nm_init) }

pub fn k_std_array_insert_at_3af9d128_u(mut a0: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a1: Big, mut a2: Tstd_Tuple2_5136176b) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_5136176b>>;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_f118d8b3_u(t_3, t_7);
}

pub fn k_std_fst_bbfb9977(mut a0: Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>> {
return a0.f_0;
}

fn k_std_map_empty_dce0a4cc__nm_init() -> Tstd_Map_70813393 {
return k_std_map_empty_dce0a4cc_k8a86f1f5();
}

pub fn k_std_map_empty_dce0a4cc() -> Tstd_Map_70813393 { __nm_konst(2588874292376350614u64, "k_std_map_empty_dce0a4cc", k_std_map_empty_dce0a4cc__nm_init) }

fn k_std_map_empty_dce0a4cc_k8a86f1f5__nm_init() -> Tstd_Map_70813393 {
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_5136176b>::new());
return Tstd_Map_70813393 { f_0: t_0 };
}

pub fn k_std_map_empty_dce0a4cc_k8a86f1f5() -> Tstd_Map_70813393 { __nm_konst(11527204088322661292u64, "k_std_map_empty_dce0a4cc_k8a86f1f5", k_std_map_empty_dce0a4cc_k8a86f1f5__nm_init) }

pub fn k_std_map_entries_3d74ce94(mut a0: Tstd_Map_70813393) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
return a0.f_0;
}

pub fn k_std_map_get_22c543c1_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>) -> Tstd_Option_f4e30456 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_f4e30456;
x_0 = k_std_map_search_1e9c4c68_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_5136176b;
t_3 = k_std_map_entries_3d74ce94(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_f4e30456 { v: Arc::new(__nm_Tstd_Option_f4e30456::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_22c543c1_u_k2c1e3cee();
}
return r_6;
}

fn k_std_map_get_22c543c1_u_k2c1e3cee__nm_init() -> Tstd_Option_f4e30456 {
return Tstd_Option_f4e30456 { v: Arc::new(__nm_Tstd_Option_f4e30456::C0) };
}

pub fn k_std_map_get_22c543c1_u_k2c1e3cee() -> Tstd_Option_f4e30456 { __nm_konst(12901757403310169762u64, "k_std_map_get_22c543c1_u_k2c1e3cee", k_std_map_get_22c543c1_u_k2c1e3cee__nm_init) }

pub fn k_std_map_has_0cafb61a_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<String>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = k_std_map_search_a86fbae0_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_0cc4fda7_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>, mut a3: Tstrata_kernel_summary_Acc) -> Tstd_Map_70813393 {
let mut x_0: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_5136176b>>;
x_0 = k_std_map_entries_3d74ce94(a1.clone());
x_1 = k_std_map_search_1e9c4c68_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_5136176b;
let mut t_5: Big;
t_4 = Tstd_Tuple2_5136176b { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstd_Tuple2_5136176b;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_5136176b { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_3af9d128_u(x_0, t_8, t_9);
}
return Tstd_Map_70813393 { f_0: r_10 };
}

pub fn k_std_map_keys_de534487(mut a0: Tstd_Map_e838bb02) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_entries_0733fae9(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_adeac801| -> Arc<String> { k_std_fst_0cc6cba2(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>) };
t_2 = Arc::new(Vec::<Arc<String>>::new());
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
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_5136176b>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_5136176b| -> Arc<Vec<Tstrata_types_Value>> { k_std_fst_bbfb9977(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>) };
t_1 = k_std_map_entries_3d74ce94(a1);
return k_std_array_bsearch_5987092e_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_size_69493af4(mut a0: Tstd_Map_e838bb02) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>>;
t_0 = k_std_map_entries_0733fae9(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_strata_kernel_agents_recheck_7d5b1f0e_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Intent) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Set_284063f7;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_16: Tstd_Option_ac72a09a;
t_0 = k_strata_kernel_agents_admin_powers_9aa32daf_u(a0.f_6.clone(), a0.f_5.clone(), a1.clone());
t_1 = k_std_set_elements_d9bfcab4(t_0);
t_2 = k_strata_kernel_agents_recheck_7d5b1f0e_u_kd81f5ab9();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.agents.recheck");
let mut t_4: Arc<String>;
let mut r_9: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_4)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_8: Arc<String>;
v_8 = __f0;
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_8)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_9;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u(a0, a1, a2);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
v_10 = __f0;
t_11 = k_strata_kernel_agents_recheck_7d5b1f0e_u_k9cb55d95();
t_12 = k_strata_kernel_agents_recheck_7d5b1f0e_u_kfcc6ccf9();
t_13 = __nm_cat(t_12, &*{v_10});
t_14 = __nm_cat(a1.f_0, &*{t_13});
t_15 = __nm_cat(t_11, &*{t_14});
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_15)) };
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

fn k_strata_kernel_agents_recheck_7d5b1f0e_u_k9cb55d95__nm_init() -> Arc<String> {
return Arc::new(String::from("the agent "));
}

pub fn k_strata_kernel_agents_recheck_7d5b1f0e_u_k9cb55d95() -> Arc<String> { __nm_konst(8145031340816651300u64, "k_strata_kernel_agents_recheck_7d5b1f0e_u_k9cb55d95", k_strata_kernel_agents_recheck_7d5b1f0e_u_k9cb55d95__nm_init) }

fn k_strata_kernel_agents_recheck_7d5b1f0e_u_kd81f5ab9__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_agents_recheck_7d5b1f0e_u_kd81f5ab9() -> Tstd_Option_ac72a09a { __nm_konst(4601663182118872470u64, "k_strata_kernel_agents_recheck_7d5b1f0e_u_kd81f5ab9", k_strata_kernel_agents_recheck_7d5b1f0e_u_kd81f5ab9__nm_init) }

fn k_strata_kernel_agents_recheck_7d5b1f0e_u_kfcc6ccf9__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds an administration power: "));
}

pub fn k_strata_kernel_agents_recheck_7d5b1f0e_u_kfcc6ccf9() -> Arc<String> { __nm_konst(16514585892775269748u64, "k_strata_kernel_agents_recheck_7d5b1f0e_u_kfcc6ccf9", k_strata_kernel_agents_recheck_7d5b1f0e_u_kfcc6ccf9__nm_init) }

pub fn k_strata_kernel_aggregates_run_aae142fb(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> { k_strata_kernel_aggregates_run_aae142fb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>>) };
}

fn k_strata_kernel_aggregates_run_aae142fb_k067441a8__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k067441a8() -> Tstrata_types_ErrorKind { __nm_konst(16744039564620505570u64, "k_strata_kernel_aggregates_run_aae142fb_k067441a8", k_strata_kernel_aggregates_run_aae142fb_k067441a8__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k1a46a29e__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k1a46a29e() -> Arc<String> { __nm_konst(3625271829427675339u64, "k_strata_kernel_aggregates_run_aae142fb_k1a46a29e", k_strata_kernel_aggregates_run_aae142fb_k1a46a29e__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k1db91813__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no field "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k1db91813() -> Arc<String> { __nm_konst(7820515414613626918u64, "k_strata_kernel_aggregates_run_aae142fb_k1db91813", k_strata_kernel_aggregates_run_aae142fb_k1db91813__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k1e443bdb__nm_init() -> Arc<String> {
return Arc::new(String::from("snapshot is of another tenant"));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k1e443bdb() -> Arc<String> { __nm_konst(7366041820416799852u64, "k_strata_kernel_aggregates_run_aae142fb_k1e443bdb", k_strata_kernel_aggregates_run_aae142fb_k1e443bdb__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k270563eb__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k270563eb() -> Arc<String> { __nm_konst(9711040521311345385u64, "k_strata_kernel_aggregates_run_aae142fb_k270563eb", k_strata_kernel_aggregates_run_aae142fb_k270563eb__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k2c301600__nm_init() -> Tstd_Option_6699705b {
return Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k2c301600() -> Tstd_Option_6699705b { __nm_konst(4772148809737229694u64, "k_strata_kernel_aggregates_run_aae142fb_k2c301600", k_strata_kernel_aggregates_run_aae142fb_k2c301600__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k3627e44f__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares no aggregate "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k3627e44f() -> Arc<String> { __nm_konst(3860367195757303998u64, "k_strata_kernel_aggregates_run_aae142fb_k3627e44f", k_strata_kernel_aggregates_run_aae142fb_k3627e44f__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k3baf35e0__nm_init() -> Tstd_Option_414b82b7 {
return Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k3baf35e0() -> Tstd_Option_414b82b7 { __nm_konst(10170186159357841372u64, "k_strata_kernel_aggregates_run_aae142fb_k3baf35e0", k_strata_kernel_aggregates_run_aae142fb_k3baf35e0__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k45476a7d__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k45476a7d() -> Arc<String> { __nm_konst(1970866499464809588u64, "k_strata_kernel_aggregates_run_aae142fb_k45476a7d", k_strata_kernel_aggregates_run_aae142fb_k45476a7d__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k4564acc5__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k4564acc5() -> Tstd_Option_9c2dd50d { __nm_konst(3716246918462528314u64, "k_strata_kernel_aggregates_run_aae142fb_k4564acc5", k_strata_kernel_aggregates_run_aae142fb_k4564acc5__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k4ab59f30__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not declare "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k4ab59f30() -> Arc<String> { __nm_konst(9850403399343189806u64, "k_strata_kernel_aggregates_run_aae142fb_k4ab59f30", k_strata_kernel_aggregates_run_aae142fb_k4ab59f30__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k4ff69fa8__nm_init() -> Arc<String> {
return Arc::new(String::from(", which holds more records than the scan window of "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k4ff69fa8() -> Arc<String> { __nm_konst(3465032739417031121u64, "k_strata_kernel_aggregates_run_aae142fb_k4ff69fa8", k_strata_kernel_aggregates_run_aae142fb_k4ff69fa8__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k72357652__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k72357652() -> Tstrata_types_ErrorKind { __nm_konst(3117459753567794237u64, "k_strata_kernel_aggregates_run_aae142fb_k72357652", k_strata_kernel_aggregates_run_aae142fb_k72357652__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k7ac330cf__nm_init() -> Arc<String> {
return Arc::new(String::from("query "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k7ac330cf() -> Arc<String> { __nm_konst(12563229015611899348u64, "k_strata_kernel_aggregates_run_aae142fb_k7ac330cf", k_strata_kernel_aggregates_run_aae142fb_k7ac330cf__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k8477be5f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k8477be5f() -> Tstrata_types_ErrorKind { __nm_konst(10260091834220463385u64, "k_strata_kernel_aggregates_run_aae142fb_k8477be5f", k_strata_kernel_aggregates_run_aae142fb_k8477be5f__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k8581eed0__nm_init() -> Arc<String> {
return Arc::new(String::from(" records through the index of "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k8581eed0() -> Arc<String> { __nm_konst(17057340048670878859u64, "k_strata_kernel_aggregates_run_aae142fb_k8581eed0", k_strata_kernel_aggregates_run_aae142fb_k8581eed0__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k8dd53816__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k8dd53816() -> Tstrata_types_ErrorKind { __nm_konst(18419453160120652217u64, "k_strata_kernel_aggregates_run_aae142fb_k8dd53816", k_strata_kernel_aggregates_run_aae142fb_k8dd53816__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k9335ddfa__nm_init() -> Arc<String> {
return Arc::new(String::from(", more than the scan window of "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k9335ddfa() -> Arc<String> { __nm_konst(5924270808134843997u64, "k_strata_kernel_aggregates_run_aae142fb_k9335ddfa", k_strata_kernel_aggregates_run_aae142fb_k9335ddfa__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k9495d90d__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k9495d90d() -> Arc<String> { __nm_konst(3079331240212787785u64, "k_strata_kernel_aggregates_run_aae142fb_k9495d90d", k_strata_kernel_aggregates_run_aae142fb_k9495d90d__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_k9518fa16__nm_init() -> Tstrata_types_Result_ead41353 {
let mut t_0: Arc<Vec<Tstrata_types_Record>>;
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
return Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_0)) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k9518fa16() -> Tstrata_types_Result_ead41353 { __nm_konst(1461257896128248270u64, "k_strata_kernel_aggregates_run_aae142fb_k9518fa16", k_strata_kernel_aggregates_run_aae142fb_k9518fa16__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_ka8db4ce1__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate-filter:"));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_ka8db4ce1() -> Arc<String> { __nm_konst(6326148796811526925u64, "k_strata_kernel_aggregates_run_aae142fb_ka8db4ce1", k_strata_kernel_aggregates_run_aae142fb_ka8db4ce1__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_ka994c913__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_ka994c913() -> Tstrata_types_ErrorKind { __nm_konst(6763088095720326967u64, "k_strata_kernel_aggregates_run_aae142fb_ka994c913", k_strata_kernel_aggregates_run_aae142fb_ka994c913__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kabc57612__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no parameter "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kabc57612() -> Arc<String> { __nm_konst(12397598728480569471u64, "k_strata_kernel_aggregates_run_aae142fb_kabc57612", k_strata_kernel_aggregates_run_aae142fb_kabc57612__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kb373e67f__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kb373e67f() -> Tstd_Option_ac72a09a { __nm_konst(16987156458776696913u64, "k_strata_kernel_aggregates_run_aae142fb_kb373e67f", k_strata_kernel_aggregates_run_aae142fb_kb373e67f__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kba377a2c__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kba377a2c() -> Tstrata_types_ErrorKind { __nm_konst(1039193368532541779u64, "k_strata_kernel_aggregates_run_aae142fb_kba377a2c", k_strata_kernel_aggregates_run_aae142fb_kba377a2c__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kbf6bcc39__nm_init() -> Arc<String> {
return Arc::new(String::from(" matches "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kbf6bcc39() -> Arc<String> { __nm_konst(3187962724756532163u64, "k_strata_kernel_aggregates_run_aae142fb_kbf6bcc39", k_strata_kernel_aggregates_run_aae142fb_kbf6bcc39__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kc2870fb8__nm_init() -> Arc<String> {
return Arc::new(String::from("no query "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kc2870fb8() -> Arc<String> { __nm_konst(9669080583390188872u64, "k_strata_kernel_aggregates_run_aae142fb_kc2870fb8", k_strata_kernel_aggregates_run_aae142fb_kc2870fb8__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(10015746977826747999u64, "k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0", k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(10301365623314470663u64, "k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b", k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kd44fd4d9__nm_init() -> Arc<String> {
return Arc::new(String::from(" of query "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kd44fd4d9() -> Arc<String> { __nm_konst(9064645157382371121u64, "k_strata_kernel_aggregates_run_aae142fb_kd44fd4d9", k_strata_kernel_aggregates_run_aae142fb_kd44fd4d9__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_ke481a0ac__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C5) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_ke481a0ac() -> Tstrata_types_ErrorKind { __nm_konst(7487483873762345467u64, "k_strata_kernel_aggregates_run_aae142fb_ke481a0ac", k_strata_kernel_aggregates_run_aae142fb_ke481a0ac__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kecc9fb94__nm_init() -> Tstrata_types_Result_dc975978 {
let mut t_0: Tstd_Map_a09e0c29;
let mut t_1: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_2: Tstd_Tuple2_a62a8eea;
t_0 = k_std_map_empty_7d07b3a5();
t_1 = Arc::new(Vec::<Tstd_Tuple2_a2ca5eaf>::new());
t_2 = Tstd_Tuple2_a62a8eea { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_2)) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kecc9fb94() -> Tstrata_types_Result_dc975978 { __nm_konst(8378082351516347837u64, "k_strata_kernel_aggregates_run_aae142fb_kecc9fb94", k_strata_kernel_aggregates_run_aae142fb_kecc9fb94__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kf31458c7__nm_init() -> Arc<String> {
return Arc::new(String::from(" reads "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kf31458c7() -> Arc<String> { __nm_konst(4762480797537750619u64, "k_strata_kernel_aggregates_run_aae142fb_kf31458c7", k_strata_kernel_aggregates_run_aae142fb_kf31458c7__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_kff222fe5__nm_init() -> Arc<String> {
return Arc::new(String::from(" as a field to filter on"));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kff222fe5() -> Arc<String> { __nm_konst(8292819404516051728u64, "k_strata_kernel_aggregates_run_aae142fb_kff222fe5", k_strata_kernel_aggregates_run_aae142fb_kff222fe5__nm_init) }

pub fn k_strata_kernel_aggregates_run_aae142fb_l_0(mut cp_295: Tstrata_types_State, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> {
return { let __c0 = cp_295; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3a3c1d24 { k_strata_kernel_aggregates_run_aae142fb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1(mut cp_2: Tstrata_types_State, mut cp_15: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut t_3: u8;
let mut t_4: u8;
let mut r_294: Tstrata_types_Result_3a3c1d24;
t_3 = k_strata_types_TenantId_eq_dc38ce95_u(cp_2.f_0.clone(), a0.f_0.clone());
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
let mut t_5: Tstrata_types_ErrorKind;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_DomainError;
t_5 = k_strata_kernel_aggregates_run_aae142fb_k72357652();
t_6 = k_strata_kernel_aggregates_run_aae142fb_k1e443bdb();
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_5, t_6);
r_294 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_7)) };
} else {
r_294 = k_strata_kernel_aggregates_run_aae142fb_l_1_o0(cp_2, a0, cp_15);
}
return r_294;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o0(mut cp_2: Tstrata_types_State, mut a0: Tstrata_types_Context, mut cp_15: Tstrata_types_AggregateRequest) -> Tstrata_types_Result_3a3c1d24 {
let mut r_293: Tstrata_types_Result_3a3c1d24;
let mut r_294: Tstrata_types_Result_3a3c1d24;
{ let __nm_s = cp_2.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_8: Tstrata_types_ErrorKind;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_DomainError;
t_8 = k_strata_kernel_aggregates_run_aae142fb_k067441a8();
t_9 = k_strata_kernel_aggregates_run_aae142fb_k45476a7d();
t_10 = k_strata_kernel_intent_DomainError_new_996df661_u(t_8, t_9);
r_293 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_10)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_11: Tstrata_types_TenantState;
v_11 = __f0.clone();
r_293 = k_strata_kernel_aggregates_run_aae142fb_l_1_o1(v_11, a0, cp_2, cp_15);
}
_ => {
__nm_trap();
}
}
}
r_294 = r_293;
return r_294;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o1(mut v_11: Tstrata_types_TenantState, mut a0: Tstrata_types_Context, mut cp_2: Tstrata_types_State, mut cp_15: Tstrata_types_AggregateRequest) -> Tstrata_types_Result_3a3c1d24 {
let mut t_12: u8;
let mut r_292: Tstrata_types_Result_3a3c1d24;
let mut r_293: Tstrata_types_Result_3a3c1d24;
t_12 = k_strata_types_TenantId_eq_dc38ce95_u(v_11.f_0.clone(), a0.f_0.clone());
if (t_12) != 0 {
r_292 = k_strata_kernel_aggregates_run_aae142fb_l_1_o2(v_11, cp_2, cp_15, a0);
} else {
let mut t_289: Tstrata_types_ErrorKind;
let mut t_290: Arc<String>;
let mut t_291: Tstrata_types_DomainError;
t_289 = k_strata_kernel_aggregates_run_aae142fb_k067441a8();
t_290 = k_strata_kernel_aggregates_run_aae142fb_k45476a7d();
t_291 = k_strata_kernel_intent_DomainError_new_996df661_u(t_289, t_290);
r_292 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_291)) };
}
r_293 = r_292;
return r_293;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o10(mut v_68: Tstrata_types_ObjectTypeDef, mut t_116: Tstrata_types_FieldId, mut v_120: Tstd_Tuple2_a62a8eea) -> Tstrata_types_Result_dc975978 {
let mut t_121: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_122: Tstd_Option_0e9265c3;
let mut r_138: Tstrata_types_Result_dc975978;
let mut r_140: Tstrata_types_Result_dc975978;
t_121 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_122 = k_std_map_get_57f6cd71_u(t_121, v_68.f_2, t_116.clone());
{ let __nm_s = t_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_123: Tstrata_types_ErrorKind;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Tstrata_types_DomainError;
t_123 = k_strata_kernel_aggregates_run_aae142fb_ke481a0ac();
t_124 = v_68.f_0.f_0;
t_125 = k_strata_kernel_aggregates_run_aae142fb_k1db91813();
t_126 = __nm_cat(t_124, &*{t_125});
t_127 = __nm_cat(t_126, &*{t_116.f_0});
t_128 = k_strata_kernel_intent_DomainError_new_996df661_u(t_123, t_127);
r_138 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C1(t_128)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_129: Tstrata_types_FieldDef;
let mut x_130: Tstrata_types_FieldType;
let mut x_131: Tstd_Option_28e54c83;
let mut t_132: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_133: Tstd_Map_a09e0c29;
let mut r_136: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_137: Tstd_Tuple2_a62a8eea;
v_129 = __f0;
x_130 = v_129.f_2;
x_131 = v_129.f_6;
t_132 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_133 = k_std_map_insert_2ccd6ed1_u(t_132, v_120.f_0, t_116.clone(), x_130);
{ let __nm_s = x_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_136 = v_120.f_1;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_134: Tstrata_types_Expr;
let mut t_135: Tstd_Tuple2_a2ca5eaf;
v_134 = __f0;
t_135 = Tstd_Tuple2_a2ca5eaf { f_0: t_116, f_1: v_134 };
r_136 = { let mut __t = v_120.f_1; let __v = t_135; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_137 = Tstd_Tuple2_a62a8eea { f_0: t_133, f_1: r_136 };
r_138 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_137)) };
}
_ => {
__nm_trap();
}
}
}
r_140 = r_138;
return r_140;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o11(mut v_47: Tstrata_types_AggregateDef, mut x_17: Tstrata_types_Principal, mut x_14: Tstrata_types_TenantSchema, mut v_27: Tstrata_types_QueryDef, mut x_19: Tstd_Map_7ba94ddd, mut x_13: Tstrata_kernel_rules_Lookup, mut x_16: Tstrata_types_QueryId, mut v_141: Tstd_Tuple2_a62a8eea, mut x_20: Tstd_Set_a4e5261e, mut x_18: Tstrata_types_Timestamp, mut v_11: Tstrata_types_TenantState, mut cp_15: Tstrata_types_AggregateRequest) -> Tstrata_types_Result_3a3c1d24 {
let mut t_142: Big;
let mut t_143: u32;
let mut t_144: Big;
let mut t_145: u8;
let mut r_147: Big;
let mut x_148: Big;
let mut t_149: Tstd_Option_661ee55f;
let mut t_150: Tstrata_kernel_query_plan_FilterAccess;
let mut r_265: Tstrata_types_Result_ead41353;
let mut r_270: Tstrata_types_Result_3a3c1d24;
let mut r_272: Tstrata_types_Result_3a3c1d24;
t_142 = __nm_bofu(((v_47.f_7.clone()) as u128));
t_143 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_144 = __nm_bofu(((t_143) as u128));
t_145 = __nm_blt(t_142, t_144);
if (t_145) != 0 {
r_147 = __nm_bofu(((v_47.f_7.clone()) as u128));
} else {
let mut t_146: u32;
t_146 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
r_147 = __nm_bofu(((t_146) as u128));
}
x_148 = r_147;
t_149 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_17.clone())) };
t_150 = k_strata_kernel_query_plan_filter_access_441a7a56_u(x_14.clone(), v_27.clone(), x_19.clone(), t_149);
{ let __nm_s = t_150;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
let mut v_213: Tstrata_types_FieldId;
let mut v_214: Arc<Vec<Tstrata_types_Value>>;
let mut t_215: Tstrata_types_Result_ead41353;
let mut t_216: Tstrata_types_Result_ead41353;
let mut t_218: u64;
let mut t_219: u64;
let mut r_264: Tstrata_types_Result_ead41353;
v_213 = __f0;
v_214 = __f1;
t_215 = k_strata_kernel_aggregates_run_aae142fb_k9518fa16();
t_216 = t_215;
t_218 = 0u64;
t_219 = (v_214.len() as u64);
'l_L_220: loop {
__nm_tick("strata.kernel.aggregates.run");
let mut t_217: Tstrata_types_Value;
let mut r_228: Tstrata_types_Result_ead41353;
if ((((t_218) >= (t_219)) as u8)) != 0 {
break 'l_L_220;
} else {
}
t_217 = v_214[__nm_ix(t_218)].clone();
{ let __nm_s = t_216.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_221: Arc<Vec<Tstrata_types_Record>>;
let mut t_222: Tstrata_types_Result_ead41353;
let mut r_226: Tstrata_types_Result_ead41353;
v_221 = __f0.clone();
t_222 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(x_13.clone(), v_27.f_1.clone(), v_213.clone(), t_217);
{ let __nm_s = t_222;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_223: Arc<Vec<Tstrata_types_Record>>;
let mut t_224: Arc<Vec<Tstrata_types_Record>>;
v_223 = __f0;
t_224 = k_std_array_concat_4edfa6b5_u(v_221, v_223);
r_226 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_224)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_225: Tstrata_types_DomainError;
v_225 = __f0;
r_226 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_225)) };
}
_ => {
__nm_trap();
}
}
}
r_228 = r_226;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
r_228 = t_216;
}
_ => {
__nm_trap();
}
}
}
t_216 = r_228;
t_218 = (t_218).wrapping_add(1u64);
}
{ let __nm_s = t_216;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_229: Arc<Vec<Tstrata_types_Record>>;
let mut t_230: u32;
let mut t_231: Big;
let mut t_232: Big;
let mut t_233: u8;
let mut r_262: Tstrata_types_Result_ead41353;
v_229 = __f0;
t_230 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_231 = __nm_bofu(((t_230) as u128));
t_232 = __nm_bofu((((v_229.len() as u64)) as u128));
t_233 = __nm_blt(t_231, t_232);
if (t_233) != 0 {
let mut t_234: Tstrata_types_ErrorKind;
let mut t_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
let mut t_239: Arc<String>;
let mut t_240: Arc<String>;
let mut t_241: Arc<String>;
let mut t_242: Arc<String>;
let mut t_243: Arc<String>;
let mut t_244: Big;
let mut t_245: Arc<String>;
let mut t_246: Arc<String>;
let mut t_247: Arc<String>;
let mut t_248: Arc<String>;
let mut t_249: Arc<String>;
let mut t_250: Arc<String>;
let mut t_251: Arc<String>;
let mut t_252: u32;
let mut t_253: Big;
let mut t_254: Arc<String>;
let mut t_255: Arc<String>;
let mut t_256: Tstrata_types_DomainError;
t_234 = k_strata_kernel_aggregates_run_aae142fb_k8477be5f();
t_235 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_236 = k_strata_kernel_aggregates_run_aae142fb_k270563eb();
t_237 = v_47.f_0.f_0.clone();
t_238 = __nm_cat(t_236, &*{t_237});
t_239 = k_strata_kernel_aggregates_run_aae142fb_kd44fd4d9();
t_240 = __nm_cat(t_238, &*{t_239});
t_241 = __nm_cat(t_240, &*{x_16.f_0.clone()});
t_242 = k_strata_kernel_aggregates_run_aae142fb_kbf6bcc39();
t_243 = __nm_cat(t_241, &*{t_242});
t_244 = __nm_bofu(((({v_229}.len() as u64)) as u128));
t_245 = __nm_bdec(t_244);
t_246 = __nm_cat(t_243, &*{t_245});
t_247 = k_strata_kernel_aggregates_run_aae142fb_k8581eed0();
t_248 = __nm_cat(t_246, &*{t_247});
t_249 = __nm_cat(t_248, &*{v_213.f_0});
t_250 = k_strata_kernel_aggregates_run_aae142fb_k9335ddfa();
t_251 = __nm_cat(t_249, &*{t_250});
t_252 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_253 = __nm_bofu(((t_252) as u128));
t_254 = __nm_bdec(t_253);
t_255 = __nm_cat(t_251, &*{t_254});
t_256 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_234, t_235, t_255);
r_262 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_256)) };
} else {
let mut t_260: Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>;
let mut t_261: Arc<Vec<Tstrata_types_Record>>;
t_260 = { (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { k_strata_kernel_aggregates_run_aae142fb_l_257(_a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>) };
t_261 = k_std_array_sort_35bf9234_u(t_260, v_229);
r_262 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_261)) };
}
r_264 = r_262;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_263: Tstrata_types_DomainError;
v_263 = __f0;
r_264 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_263)) };
}
_ => {
__nm_trap();
}
}
}
r_265 = r_264;
}
_ => {
let mut t_151: Tstd_Option_9c2dd50d;
let mut t_152: u32;
let mut t_153: u32;
let mut t_154: Tstrata_types_Result_ead41353;
let mut r_181: Tstrata_types_Result_ead41353;
t_151 = k_strata_kernel_aggregates_run_aae142fb_k4564acc5();
t_152 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_153 = (t_152).wrapping_add(1u32);
t_154 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_13.clone(), v_27.f_1.clone(), t_151, t_153);
{ let __nm_s = t_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_155: Arc<Vec<Tstrata_types_Record>>;
let mut t_156: u32;
let mut t_157: Big;
let mut t_158: Big;
let mut t_159: u8;
let mut r_179: Tstrata_types_Result_ead41353;
v_155 = __f0;
t_156 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_157 = __nm_bofu(((t_156) as u128));
t_158 = __nm_bofu((((v_155.len() as u64)) as u128));
t_159 = __nm_blt(t_157, t_158);
if (t_159) != 0 {
let mut t_160: Tstrata_types_ErrorKind;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Arc<String>;
let mut t_167: Arc<String>;
let mut t_168: Arc<String>;
let mut t_169: Arc<String>;
let mut t_170: Arc<String>;
let mut t_171: Arc<String>;
let mut t_172: Arc<String>;
let mut t_173: Arc<String>;
let mut t_174: u32;
let mut t_175: Big;
let mut t_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Tstrata_types_DomainError;
t_160 = k_strata_kernel_aggregates_run_aae142fb_k8477be5f();
t_161 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_162 = k_strata_kernel_aggregates_run_aae142fb_k270563eb();
t_163 = v_47.f_0.f_0.clone();
t_164 = __nm_cat(t_162, &*{t_163});
t_165 = k_strata_kernel_aggregates_run_aae142fb_kd44fd4d9();
t_166 = __nm_cat(t_164, &*{t_165});
t_167 = __nm_cat(t_166, &*{x_16.f_0.clone()});
t_168 = k_strata_kernel_aggregates_run_aae142fb_kf31458c7();
t_169 = __nm_cat(t_167, &*{t_168});
t_170 = v_27.f_1.f_0.clone();
t_171 = __nm_cat(t_169, &*{t_170});
t_172 = k_strata_kernel_aggregates_run_aae142fb_k4ff69fa8();
t_173 = __nm_cat(t_171, &*{t_172});
t_174 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_175 = __nm_bofu(((t_174) as u128));
t_176 = __nm_bdec(t_175);
t_177 = __nm_cat(t_173, &*{t_176});
t_178 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_160, t_161, t_177);
r_179 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_178)) };
} else {
r_179 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_155)) };
}
r_181 = r_179;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_180: Tstrata_types_DomainError;
v_180 = __f0;
r_181 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_180)) };
}
_ => {
__nm_trap();
}
}
}
r_265 = r_181;
}
}
}
{ let __nm_s = r_265;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_266: Arc<Vec<Tstrata_types_Record>>;
let mut t_267: Big;
let mut t_268: Arc<Vec<Tstrata_types_Record>>;
v_266 = __f0;
t_267 = Big::S(0i64);
t_268 = k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0();
r_270 = k_strata_kernel_aggregates_run_loop0_16b6b066_u(v_266, x_148, v_141.f_1, v_141.f_0, v_47, v_27, x_20, x_19, x_18, x_17, x_16, x_14, x_13, v_11, cp_15, t_267, t_268);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_269: Tstrata_types_DomainError;
v_269 = __f0;
r_270 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_269)) };
}
_ => {
__nm_trap();
}
}
}
r_272 = r_270;
return r_272;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o2(mut v_11: Tstrata_types_TenantState, mut cp_2: Tstrata_types_State, mut cp_15: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut x_13: Tstrata_kernel_rules_Lookup;
let mut x_14: Tstrata_types_TenantSchema;
let mut x_16: Tstrata_types_QueryId;
let mut x_17: Tstrata_types_Principal;
let mut x_18: Tstrata_types_Timestamp;
let mut x_19: Tstd_Map_7ba94ddd;
let mut x_20: Tstd_Set_a4e5261e;
let mut t_21: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_22: Tstd_Option_deb6976a;
let mut r_288: Tstrata_types_Result_3a3c1d24;
let mut r_292: Tstrata_types_Result_3a3c1d24;
x_13 = Tstrata_kernel_rules_Lookup { f_0: v_11.clone(), f_1: cp_2.f_2.clone() };
x_14 = v_11.f_5.clone();
x_16 = cp_15.f_0.clone();
x_17 = a0.f_1.clone();
x_18 = a0.f_3.clone();
x_19 = cp_15.f_2.clone();
x_20 = k_strata_kernel_rules_roles_of_b70b3808_u(v_11.clone(), a0.f_1.clone());
t_21 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_22 = k_std_map_get_44a7418e_u(t_21, x_14.f_8.clone(), x_16.clone());
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
let mut t_23: Tstrata_types_ErrorKind;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Tstrata_types_DomainError;
t_23 = k_strata_kernel_aggregates_run_aae142fb_k8dd53816();
t_24 = k_strata_kernel_aggregates_run_aae142fb_kc2870fb8();
t_25 = __nm_cat(t_24, &*{x_16.f_0});
t_26 = k_strata_kernel_intent_DomainError_new_996df661_u(t_23, t_25);
r_288 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_26)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_27: Tstrata_types_QueryDef;
v_27 = __f0;
r_288 = k_strata_kernel_aggregates_run_aae142fb_l_1_o3(v_27, cp_15, x_16, x_14, cp_2, a0, x_17, x_19, x_13, x_20, x_18, v_11);
}
_ => {
__nm_trap();
}
}
}
r_292 = r_288;
return r_292;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o3(mut v_27: Tstrata_types_QueryDef, mut cp_15: Tstrata_types_AggregateRequest, mut x_16: Tstrata_types_QueryId, mut x_14: Tstrata_types_TenantSchema, mut cp_2: Tstrata_types_State, mut a0: Tstrata_types_Context, mut x_17: Tstrata_types_Principal, mut x_19: Tstd_Map_7ba94ddd, mut x_13: Tstrata_kernel_rules_Lookup, mut x_20: Tstd_Set_a4e5261e, mut x_18: Tstrata_types_Timestamp, mut v_11: Tstrata_types_TenantState) -> Tstrata_types_Result_3a3c1d24 {
let mut t_28: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_29: Tstd_Option_414b82b7;
let mut t_30: Tstd_Option_414b82b7;
let mut t_32: u64;
let mut t_33: u64;
let mut r_287: Tstrata_types_Result_3a3c1d24;
let mut r_288: Tstrata_types_Result_3a3c1d24;
t_28 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_27.clone());
t_29 = k_strata_kernel_aggregates_run_aae142fb_k3baf35e0();
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.aggregates.run");
let mut t_31: Tstrata_types_AggregateDef;
let mut r_38: Tstd_Option_414b82b7;
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
{ let __nm_s = t_30.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
let mut t_35: u8;
let mut r_36: Tstd_Option_414b82b7;
t_35 = k_strata_types_AggregateId_eq_ff20ac64_u(t_31.f_0.clone(), cp_15.f_1.clone());
if (t_35) != 0 {
r_36 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_31)) };
} else {
r_36 = k_strata_kernel_aggregates_run_aae142fb_k3baf35e0();
}
r_38 = r_36;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
r_38 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_30 = r_38;
t_32 = (t_32).wrapping_add(1u64);
}
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_414b82b7::C0 => {
let mut t_39: Tstrata_types_ErrorKind;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Tstrata_types_DomainError;
t_39 = k_strata_kernel_aggregates_run_aae142fb_k8dd53816();
t_40 = k_strata_kernel_aggregates_run_aae142fb_k7ac330cf();
t_41 = __nm_cat(t_40, &*{x_16.f_0});
t_42 = k_strata_kernel_aggregates_run_aae142fb_k3627e44f();
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = cp_15.f_1.f_0;
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = k_strata_kernel_intent_DomainError_new_996df661_u(t_39, t_45);
r_287 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_46)) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
let mut v_47: Tstrata_types_AggregateDef;
v_47 = __f0;
r_287 = k_strata_kernel_aggregates_run_aae142fb_l_1_o4(cp_15, v_27, x_14, x_16, cp_2, a0, v_47, x_17, x_19, x_13, x_20, x_18, v_11);
}
_ => {
__nm_trap();
}
}
}
r_288 = r_287;
return r_288;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o4(mut cp_15: Tstrata_types_AggregateRequest, mut v_27: Tstrata_types_QueryDef, mut x_14: Tstrata_types_TenantSchema, mut x_16: Tstrata_types_QueryId, mut cp_2: Tstrata_types_State, mut a0: Tstrata_types_Context, mut v_47: Tstrata_types_AggregateDef, mut x_17: Tstrata_types_Principal, mut x_19: Tstd_Map_7ba94ddd, mut x_13: Tstrata_kernel_rules_Lookup, mut x_20: Tstd_Set_a4e5261e, mut x_18: Tstrata_types_Timestamp, mut v_11: Tstrata_types_TenantState) -> Tstrata_types_Result_3a3c1d24 {
let mut t_48: Arc<Vec<Arc<String>>>;
let mut t_49: Tstd_Option_ac72a09a;
let mut t_50: Tstd_Option_ac72a09a;
let mut t_52: u64;
let mut t_53: u64;
let mut r_286: Tstrata_types_Result_3a3c1d24;
let mut r_287: Tstrata_types_Result_3a3c1d24;
t_48 = k_std_map_keys_28cb092c(cp_15.f_2.clone());
t_49 = k_strata_kernel_aggregates_run_aae142fb_kb373e67f();
t_50 = t_49;
t_52 = 0u64;
t_53 = (t_48.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.aggregates.run");
let mut t_51: Arc<String>;
let mut r_60: Tstd_Option_ac72a09a;
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_48[__nm_ix(t_52)].clone();
{ let __nm_s = t_50.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: u8;
let mut t_57: u8;
let mut r_58: Tstd_Option_ac72a09a;
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_set_has_d3ea80de_u(t_55, v_27.f_3.clone(), t_51.clone());
t_57 = ((t_56) ^ (1u8));
if (t_57) != 0 {
r_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_51)) };
} else {
r_58 = k_strata_kernel_aggregates_run_aae142fb_kb373e67f();
}
r_60 = r_58;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_60 = t_50;
}
_ => {
__nm_trap();
}
}
}
t_50 = r_60;
t_52 = (t_52).wrapping_add(1u64);
}
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_286 = k_strata_kernel_aggregates_run_aae142fb_l_1_o5(x_14, v_27, cp_15, x_16, cp_2, a0, v_47, x_17, x_19, x_13, x_20, x_18, v_11);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_278: Arc<String>;
let mut t_279: Tstrata_types_ErrorKind;
let mut t_280: Arc<String>;
let mut t_281: Arc<String>;
let mut t_282: Arc<String>;
let mut t_283: Arc<String>;
let mut t_284: Arc<String>;
let mut t_285: Tstrata_types_DomainError;
v_278 = __f0;
t_279 = k_strata_kernel_aggregates_run_aae142fb_kba377a2c();
t_280 = k_strata_kernel_aggregates_run_aae142fb_k7ac330cf();
t_281 = __nm_cat(t_280, &*{x_16.f_0});
t_282 = k_strata_kernel_aggregates_run_aae142fb_kabc57612();
t_283 = __nm_cat(t_281, &*{t_282});
t_284 = __nm_cat(t_283, &*{v_278});
t_285 = k_strata_kernel_intent_DomainError_new_996df661_u(t_279, t_284);
r_286 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_285)) };
}
_ => {
__nm_trap();
}
}
}
r_287 = r_286;
return r_287;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o5(mut x_14: Tstrata_types_TenantSchema, mut v_27: Tstrata_types_QueryDef, mut cp_15: Tstrata_types_AggregateRequest, mut x_16: Tstrata_types_QueryId, mut cp_2: Tstrata_types_State, mut a0: Tstrata_types_Context, mut v_47: Tstrata_types_AggregateDef, mut x_17: Tstrata_types_Principal, mut x_19: Tstd_Map_7ba94ddd, mut x_13: Tstrata_kernel_rules_Lookup, mut x_20: Tstd_Set_a4e5261e, mut x_18: Tstrata_types_Timestamp, mut v_11: Tstrata_types_TenantState) -> Tstrata_types_Result_3a3c1d24 {
let mut t_61: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_62: Tstd_Option_c840c1c2;
let mut r_277: Tstrata_types_Result_3a3c1d24;
let mut r_286: Tstrata_types_Result_3a3c1d24;
t_61 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_62 = k_std_map_get_72d7be2b_u(t_61, x_14.f_1.clone(), v_27.f_1.clone());
{ let __nm_s = t_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_63: Tstrata_types_ErrorKind;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Tstrata_types_DomainError;
t_63 = k_strata_kernel_aggregates_run_aae142fb_ka994c913();
t_64 = k_strata_kernel_aggregates_run_aae142fb_k9495d90d();
t_65 = v_27.f_1.f_0;
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_strata_kernel_intent_DomainError_new_996df661_u(t_63, t_66);
r_277 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_67)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_68: Tstrata_types_ObjectTypeDef;
v_68 = __f0;
r_277 = k_strata_kernel_aggregates_run_aae142fb_l_1_o6(cp_15, v_27, x_16, cp_2, a0, v_47, v_68, x_17, x_14, x_19, x_13, x_20, x_18, v_11);
}
_ => {
__nm_trap();
}
}
}
r_286 = r_277;
return r_286;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o6(mut cp_15: Tstrata_types_AggregateRequest, mut v_27: Tstrata_types_QueryDef, mut x_16: Tstrata_types_QueryId, mut cp_2: Tstrata_types_State, mut a0: Tstrata_types_Context, mut v_47: Tstrata_types_AggregateDef, mut v_68: Tstrata_types_ObjectTypeDef, mut x_17: Tstrata_types_Principal, mut x_14: Tstrata_types_TenantSchema, mut x_19: Tstd_Map_7ba94ddd, mut x_13: Tstrata_kernel_rules_Lookup, mut x_20: Tstd_Set_a4e5261e, mut x_18: Tstrata_types_Timestamp, mut v_11: Tstrata_types_TenantState) -> Tstrata_types_Result_3a3c1d24 {
let mut t_69: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_70: Tstd_Option_6699705b;
let mut t_71: Tstd_Option_6699705b;
let mut t_73: u64;
let mut t_74: u64;
let mut r_276: Tstrata_types_Result_3a3c1d24;
let mut r_277: Tstrata_types_Result_3a3c1d24;
t_69 = k_std_map_keys_4df52101(cp_15.f_3.clone());
t_70 = k_strata_kernel_aggregates_run_aae142fb_k2c301600();
t_71 = t_70;
t_73 = 0u64;
t_74 = (t_69.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.aggregates.run");
let mut t_72: Tstrata_types_FieldId;
let mut r_96: Tstd_Option_6699705b;
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
t_72 = t_69[__nm_ix(t_73)].clone();
{ let __nm_s = t_71.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_96 = k_strata_kernel_aggregates_run_aae142fb_l_1_o7(t_72, v_27.clone(), x_16.clone());
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
r_96 = t_71;
}
_ => {
__nm_trap();
}
}
}
t_71 = r_96;
t_73 = (t_73).wrapping_add(1u64);
}
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_276 = k_strata_kernel_aggregates_run_aae142fb_l_1_o8(cp_2, cp_15, a0, v_47, v_68, x_17, x_14, v_27, x_19, x_13, x_16, x_20, x_18, v_11);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_275: Tstrata_types_DomainError;
v_275 = __f0;
r_276 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_275)) };
}
_ => {
__nm_trap();
}
}
}
r_277 = r_276;
return r_277;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o7(mut t_72: Tstrata_types_FieldId, mut v_27: Tstrata_types_QueryDef, mut x_16: Tstrata_types_QueryId) -> Tstd_Option_6699705b {
let mut t_76: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_77: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_78: u8;
let mut t_79: u8;
let mut r_94: Tstd_Option_6699705b;
let mut r_96: Tstd_Option_6699705b;
t_76 = k_strata_types_FieldId_eq_929a38f5(t_72.clone());
t_77 = k_strata_kernel_aggregates_declared_of_bb9a615b(v_27);
t_78 = k_std_array_any_5fb98682_u(t_76, t_77);
t_79 = ((t_78) ^ (1u8));
if (t_79) != 0 {
let mut t_80: Tstrata_types_ErrorKind;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Tstrata_types_DomainError;
t_80 = k_strata_kernel_aggregates_run_aae142fb_kba377a2c();
t_81 = k_strata_kernel_aggregates_run_aae142fb_ka8db4ce1();
t_82 = __nm_cat(t_81, &*{x_16.f_0.clone()});
t_83 = k_strata_kernel_aggregates_run_aae142fb_k1a46a29e();
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = __nm_cat(t_84, &*{t_72.f_0.clone()});
t_86 = k_strata_kernel_aggregates_run_aae142fb_k7ac330cf();
t_87 = __nm_cat(t_86, &*{x_16.f_0});
t_88 = k_strata_kernel_aggregates_run_aae142fb_k4ab59f30();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = __nm_cat(t_89, &*{t_72.f_0});
t_91 = k_strata_kernel_aggregates_run_aae142fb_kff222fe5();
t_92 = __nm_cat(t_90, &*{t_91});
t_93 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_80, t_85, t_92);
r_94 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_93)) };
} else {
r_94 = k_strata_kernel_aggregates_run_aae142fb_k2c301600();
}
r_96 = r_94;
return r_96;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o8(mut cp_2: Tstrata_types_State, mut cp_15: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context, mut v_47: Tstrata_types_AggregateDef, mut v_68: Tstrata_types_ObjectTypeDef, mut x_17: Tstrata_types_Principal, mut x_14: Tstrata_types_TenantSchema, mut v_27: Tstrata_types_QueryDef, mut x_19: Tstd_Map_7ba94ddd, mut x_13: Tstrata_kernel_rules_Lookup, mut x_16: Tstrata_types_QueryId, mut x_20: Tstd_Set_a4e5261e, mut x_18: Tstrata_types_Timestamp, mut v_11: Tstrata_types_TenantState) -> Tstrata_types_Result_3a3c1d24 {
let mut t_97: Tstd_Option_a43afa2c;
let mut r_274: Tstrata_types_Result_3a3c1d24;
let mut r_276: Tstrata_types_Result_3a3c1d24;
t_97 = k_strata_kernel_summary_answer_94a35133_u(cp_2, cp_15.clone(), a0);
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a43afa2c::C0 => {
r_274 = k_strata_kernel_aggregates_run_aae142fb_l_1_o9(cp_15, v_47, v_68, x_17, x_14, v_27, x_19, x_13, x_16, x_20, x_18, v_11);
}
__nm_Tstd_Option_a43afa2c::C1(__f0) => {
let mut v_273: Tstrata_types_Result_3a3c1d24;
v_273 = __f0;
r_274 = v_273;
}
_ => {
__nm_trap();
}
}
}
r_276 = r_274;
return r_276;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o9(mut cp_15: Tstrata_types_AggregateRequest, mut v_47: Tstrata_types_AggregateDef, mut v_68: Tstrata_types_ObjectTypeDef, mut x_17: Tstrata_types_Principal, mut x_14: Tstrata_types_TenantSchema, mut v_27: Tstrata_types_QueryDef, mut x_19: Tstd_Map_7ba94ddd, mut x_13: Tstrata_kernel_rules_Lookup, mut x_16: Tstrata_types_QueryId, mut x_20: Tstd_Set_a4e5261e, mut x_18: Tstrata_types_Timestamp, mut v_11: Tstrata_types_TenantState) -> Tstrata_types_Result_3a3c1d24 {
let mut t_98: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_99: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_102: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_103: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_106: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_107: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_110: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_111: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_112: Tstd_Set_9f8c6afd;
let mut t_113: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_114: Tstrata_types_Result_dc975978;
let mut t_115: Tstrata_types_Result_dc975978;
let mut t_117: u64;
let mut t_118: u64;
let mut r_272: Tstrata_types_Result_3a3c1d24;
let mut r_274: Tstrata_types_Result_3a3c1d24;
t_98 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_99 = k_std_map_keys_4df52101(cp_15.f_3.clone());
{ let __nm_s = v_47.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_102 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_100: Tstrata_types_FieldId;
let mut t_101: Arc<Vec<Tstrata_types_FieldId>>;
v_100 = __f0.clone();
t_101 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
r_102 = { let mut __t = t_101; let __v = v_100; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_103 = k_std_array_concat_02eb6597_u(t_99, r_102);
{ let __nm_s = v_47.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_106 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_104: Tstrata_types_FieldId;
let mut t_105: Arc<Vec<Tstrata_types_FieldId>>;
v_104 = __f0.clone();
t_105 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
r_106 = { let mut __t = t_105; let __v = v_104; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_107 = k_std_array_concat_02eb6597_u(t_103, r_106);
{ let __nm_s = v_47.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_110 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_108: Tstrata_types_FieldId;
let mut t_109: Arc<Vec<Tstrata_types_FieldId>>;
v_108 = __f0.clone();
t_109 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
r_110 = { let mut __t = t_109; let __v = v_108; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_111 = k_std_array_concat_02eb6597_u(t_107, r_110);
t_112 = k_std_set_of_array_9490bc44_u(t_98, t_111);
t_113 = k_std_set_elements_78e553b6(t_112);
t_114 = k_strata_kernel_aggregates_run_aae142fb_kecc9fb94();
t_115 = t_114;
t_117 = 0u64;
t_118 = (t_113.len() as u64);
'l_L_119: loop {
__nm_tick("strata.kernel.aggregates.run");
let mut t_116: Tstrata_types_FieldId;
let mut r_140: Tstrata_types_Result_dc975978;
if ((((t_117) >= (t_118)) as u8)) != 0 {
break 'l_L_119;
} else {
}
t_116 = t_113[__nm_ix(t_117)].clone();
{ let __nm_s = t_115.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
let mut v_120: Tstd_Tuple2_a62a8eea;
v_120 = __f0.clone();
r_140 = k_strata_kernel_aggregates_run_aae142fb_l_1_o10(v_68.clone(), t_116, v_120);
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
r_140 = t_115;
}
_ => {
__nm_trap();
}
}
}
t_115 = r_140;
t_117 = (t_117).wrapping_add(1u64);
}
{ let __nm_s = t_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
let mut v_141: Tstd_Tuple2_a62a8eea;
v_141 = __f0;
r_272 = k_strata_kernel_aggregates_run_aae142fb_l_1_o11(v_47, x_17, x_14, v_27, x_19, x_13, x_16, v_141, x_20, x_18, v_11, cp_15);
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
let mut v_271: Tstrata_types_DomainError;
v_271 = __f0;
r_272 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_271)) };
}
_ => {
__nm_trap();
}
}
}
r_274 = r_272;
return r_274;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_257(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Ordering { k_strata_kernel_aggregates_run_aae142fb_l_258(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_258(mut cp_259: Tstrata_types_Record, mut a0: Tstrata_types_Record) -> Tstd_Ordering {
return k_strata_types_RecordId_cmp_56318dd7_u(cp_259.f_0, a0.f_0);
}

pub fn k_strata_kernel_definitions_posts_ledger_t_a4030f28(mut a0: Tstrata_types_TenantOperationDef) -> u8 {
let mut t_43: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>;
let mut t_44: Arc<Vec<Tstrata_types_TenantOperationStep>>;
t_43 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_posts_ledger_t_a4030f28_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_44 = k_strata_kernel_definitions_all_steps_a0492d2e(a0.f_6);
return k_std_array_any_ffc70134_u(t_43, t_44);
}

pub fn k_strata_kernel_definitions_posts_ledger_t_a4030f28_l_0(mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut r_42: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
r_42 = 1u8;
}
_ => {
r_42 = 0u8;
}
}
}
return r_42;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldOperationId, mut a5: Tstrata_types_HoldDecision, mut a6: u64, mut a7: Tstd_Option_ac72a09a) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Option_8d0e0e39;
let mut r_3: Tstd_Option_e85340a8;
let mut x_4: Tstd_Option_e85340a8;
let mut r_315: Tstrata_types_Result_738e0f60;
t_0 = a1.f_5.f_23.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_3 = k_strata_kernel_holds_decide_2123c8c5_u_ka4c900a0();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_1: Tstd_Map_1df81b76;
let mut t_2: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_6b3d96d6_u(t_2, v_1, a4.clone());
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e85340a8::C0 => {
let mut t_5: Arc<Vec<Tstrata_types_Check>>;
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_DomainError;
t_5 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_6 = k_strata_kernel_holds_decide_2123c8c5_u_ka46181d2();
t_7 = k_strata_kernel_holds_decide_2123c8c5_u_kedbb5d45();
t_8 = k_strata_kernel_holds_decide_2123c8c5_u_kf54ad5d3();
t_9 = __nm_cat(t_8, &*{a4.f_0});
t_10 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_5, t_6, t_7, t_9);
r_315 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_10)) };
}
__nm_Tstd_Option_e85340a8::C1(__f0) => {
let mut v_11: Tstrata_types_HeldOperation;
v_11 = __f0;
r_315 = k_strata_kernel_holds_decide_2123c8c5_u_o0(a2, v_11, a1, a4, a6, a5, a7, a0, a3);
}
_ => {
__nm_trap();
}
}
}
return r_315;
}

fn k_strata_kernel_holds_decide_2123c8c5_u_k00ad9ebe__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:requester_authority"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k00ad9ebe() -> Arc<String> { __nm_konst(13623327347439612658u64, "k_strata_kernel_holds_decide_2123c8c5_u_k00ad9ebe", k_strata_kernel_holds_decide_2123c8c5_u_k00ad9ebe__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3__nm_init() -> Tstrata_types_HoldDecision {
return Tstrata_types_HoldDecision { v: Arc::new(__nm_Tstrata_types_HoldDecision::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3() -> Tstrata_types_HoldDecision { __nm_konst(7394230416639821098u64, "k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3", k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k171f3f52__nm_init() -> Arc<String> {
return Arc::new(String::from(" needs the permission "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k171f3f52() -> Arc<String> { __nm_konst(6503862081687161159u64, "k_strata_kernel_holds_decide_2123c8c5_u_k171f3f52", k_strata_kernel_holds_decide_2123c8c5_u_k171f3f52__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a__nm_init() -> Tstrata_types_HoldState {
return Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C1) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a() -> Tstrata_types_HoldState { __nm_konst(13552170250358327045u64, "k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a", k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k1b21ef11__nm_init() -> Arc<String> {
return Arc::new(String::from("the change no longer applies as "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k1b21ef11() -> Arc<String> { __nm_konst(5194534701897684657u64, "k_strata_kernel_holds_decide_2123c8c5_u_k1b21ef11", k_strata_kernel_holds_decide_2123c8c5_u_k1b21ef11__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k221209e7__nm_init() -> Tstrata_types_HoldState {
return Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k221209e7() -> Tstrata_types_HoldState { __nm_konst(10438103274718222701u64, "k_strata_kernel_holds_decide_2123c8c5_u_k221209e7", k_strata_kernel_holds_decide_2123c8c5_u_k221209e7__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k23b35884__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k23b35884() -> Tstrata_types_ErrorKind { __nm_konst(10503639297974031323u64, "k_strata_kernel_holds_decide_2123c8c5_u_k23b35884", k_strata_kernel_holds_decide_2123c8c5_u_k23b35884__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k3843d3fb__nm_init() -> Arc<String> {
return Arc::new(String::from(" at revision "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k3843d3fb() -> Arc<String> { __nm_konst(13159536953520325742u64, "k_strata_kernel_holds_decide_2123c8c5_u_k3843d3fb", k_strata_kernel_holds_decide_2123c8c5_u_k3843d3fb__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a__nm_init() -> Arc<String> {
return Arc::new(String::from("only a signed-in person decides a held operation"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a() -> Arc<String> { __nm_konst(13709066888909883011u64, "k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a", k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k4dec1ab1__nm_init() -> Tstd_Option_a1cfebd0 {
return Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k4dec1ab1() -> Tstd_Option_a1cfebd0 { __nm_konst(10126628560045236809u64, "k_strata_kernel_holds_decide_2123c8c5_u_k4dec1ab1", k_strata_kernel_holds_decide_2123c8c5_u_k4dec1ab1__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k50053f90__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C31) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k50053f90() -> Tstrata_types_ErrorKind { __nm_konst(13885620190061713188u64, "k_strata_kernel_holds_decide_2123c8c5_u_k50053f90", k_strata_kernel_holds_decide_2123c8c5_u_k50053f90__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k5398562b__nm_init() -> Arc<String> {
return Arc::new(String::from("the state "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k5398562b() -> Arc<String> { __nm_konst(12360037037989195076u64, "k_strata_kernel_holds_decide_2123c8c5_u_k5398562b", k_strata_kernel_holds_decide_2123c8c5_u_k5398562b__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k5558f534__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C32) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k5558f534() -> Tstrata_types_ErrorKind { __nm_konst(15185581724141567670u64, "k_strata_kernel_holds_decide_2123c8c5_u_k5558f534", k_strata_kernel_holds_decide_2123c8c5_u_k5558f534__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k569aa1d3__nm_init() -> Arc<String> {
return Arc::new(String::from(" filed "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k569aa1d3() -> Arc<String> { __nm_konst(7599887982539068221u64, "k_strata_kernel_holds_decide_2123c8c5_u_k569aa1d3", k_strata_kernel_holds_decide_2123c8c5_u_k569aa1d3__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k646abc70__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:expiry"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k646abc70() -> Arc<String> { __nm_konst(5146482855189696220u64, "k_strata_kernel_holds_decide_2123c8c5_u_k646abc70", k_strata_kernel_holds_decide_2123c8c5_u_k646abc70__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(11929353352447046654u64, "k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b", k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k73d5ce1c__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k73d5ce1c() -> Tstrata_types_ErrorKind { __nm_konst(11329856122398618678u64, "k_strata_kernel_holds_decide_2123c8c5_u_k73d5ce1c", k_strata_kernel_holds_decide_2123c8c5_u_k73d5ce1c__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:agent_ceiling"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e() -> Arc<String> { __nm_konst(9404354463776934902u64, "k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e", k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k7be926e9__nm_init() -> Tstd_Option_fe180200 {
return Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k7be926e9() -> Tstd_Option_fe180200 { __nm_konst(2389603716830911505u64, "k_strata_kernel_holds_decide_2123c8c5_u_k7be926e9", k_strata_kernel_holds_decide_2123c8c5_u_k7be926e9__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k7ca5f592__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k7ca5f592() -> Arc<String> { __nm_konst(3920865182736505359u64, "k_strata_kernel_holds_decide_2123c8c5_u_k7ca5f592", k_strata_kernel_holds_decide_2123c8c5_u_k7ca5f592__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k80a27a58__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C25) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k80a27a58() -> Tstrata_types_ErrorKind { __nm_konst(2472087502099363644u64, "k_strata_kernel_holds_decide_2123c8c5_u_k80a27a58", k_strata_kernel_holds_decide_2123c8c5_u_k80a27a58__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k9f911d5c__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:self-approval"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k9f911d5c() -> Arc<String> { __nm_konst(15999093301725879209u64, "k_strata_kernel_holds_decide_2123c8c5_u_k9f911d5c", k_strata_kernel_holds_decide_2123c8c5_u_k9f911d5c__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_ka46181d2__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_ka46181d2() -> Tstrata_types_ErrorKind { __nm_konst(3959528860354365372u64, "k_strata_kernel_holds_decide_2123c8c5_u_ka46181d2", k_strata_kernel_holds_decide_2123c8c5_u_ka46181d2__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_ka4c900a0__nm_init() -> Tstd_Option_e85340a8 {
return Tstd_Option_e85340a8 { v: Arc::new(__nm_Tstd_Option_e85340a8::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_ka4c900a0() -> Tstd_Option_e85340a8 { __nm_konst(1598861359792160158u64, "k_strata_kernel_holds_decide_2123c8c5_u_ka4c900a0", k_strata_kernel_holds_decide_2123c8c5_u_ka4c900a0__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C33) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd() -> Tstrata_types_ErrorKind { __nm_konst(2403874011904129585u64, "k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd", k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:input_hash"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b() -> Arc<String> { __nm_konst(5706723843584045346u64, "k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b", k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kbf85492e__nm_init() -> Arc<String> {
return Arc::new(String::from(" or is the person it acts for"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kbf85492e() -> Arc<String> { __nm_konst(1543863421036766983u64, "k_strata_kernel_holds_decide_2123c8c5_u_kbf85492e", k_strata_kernel_holds_decide_2123c8c5_u_kbf85492e__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:approver_permission"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c() -> Arc<String> { __nm_konst(10724962523206626656u64, "k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c", k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:revision"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb() -> Arc<String> { __nm_konst(5831966363212356368u64, "k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb", k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kc487ec5c__nm_init() -> Arc<String> {
return Arc::new(String::from("deciding "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kc487ec5c() -> Arc<String> { __nm_konst(15808452998773102900u64, "k_strata_kernel_holds_decide_2123c8c5_u_kc487ec5c", k_strata_kernel_holds_decide_2123c8c5_u_kc487ec5c__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kc4c3adf1__nm_init() -> Tstd_Option_6699705b {
return Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kc4c3adf1() -> Tstd_Option_6699705b { __nm_konst(4825862858654245587u64, "k_strata_kernel_holds_decide_2123c8c5_u_kc4c3adf1", k_strata_kernel_holds_decide_2123c8c5_u_kc4c3adf1__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:not_the_requester"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4() -> Arc<String> { __nm_konst(2198902127640073825u64, "k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4", k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kcc646acf__nm_init() -> Tstrata_types_HoldDecision {
return Tstrata_types_HoldDecision { v: Arc::new(__nm_Tstrata_types_HoldDecision::C1) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kcc646acf() -> Tstrata_types_HoldDecision { __nm_konst(8664903207781617390u64, "k_strata_kernel_holds_decide_2123c8c5_u_kcc646acf", k_strata_kernel_holds_decide_2123c8c5_u_kcc646acf__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb__nm_init() -> Arc<String> {
return Arc::new(String::from(" no longer applies: "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb() -> Arc<String> { __nm_konst(10595717686222698820u64, "k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb", k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kd397a75a__nm_init() -> Arc<String> {
return Arc::new(String::from(" expired at "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kd397a75a() -> Arc<String> { __nm_konst(9186713007011128377u64, "k_strata_kernel_holds_decide_2123c8c5_u_kd397a75a", k_strata_kernel_holds_decide_2123c8c5_u_kd397a75a__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kd5257847__nm_init() -> Arc<String> {
return Arc::new(String::from("the approver is neither the actor of the held transaction nor the person it was made for"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kd5257847() -> Arc<String> { __nm_konst(7299294793813420550u64, "k_strata_kernel_holds_decide_2123c8c5_u_kd5257847", k_strata_kernel_holds_decide_2123c8c5_u_kd5257847__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kd922e117__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kd922e117() -> Arc<String> { __nm_konst(5973751711554512124u64, "k_strata_kernel_holds_decide_2123c8c5_u_kd922e117", k_strata_kernel_holds_decide_2123c8c5_u_kd922e117__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kdbf2160a__nm_init() -> Arc<String> {
return Arc::new(String::from(", not pending at revision "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kdbf2160a() -> Arc<String> { __nm_konst(13451767796939348292u64, "k_strata_kernel_holds_decide_2123c8c5_u_kdbf2160a", k_strata_kernel_holds_decide_2123c8c5_u_kdbf2160a__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kdd069717__nm_init() -> Tstrata_types_HoldState {
return Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C2) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kdd069717() -> Tstrata_types_HoldState { __nm_konst(16590679382502868245u64, "k_strata_kernel_holds_decide_2123c8c5_u_kdd069717", k_strata_kernel_holds_decide_2123c8c5_u_kdd069717__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_ke4184b46__nm_init() -> Arc<String> {
return Arc::new(String::from(" read has changed since it was filed"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_ke4184b46() -> Arc<String> { __nm_konst(980535310939724381u64, "k_strata_kernel_holds_decide_2123c8c5_u_ke4184b46", k_strata_kernel_holds_decide_2123c8c5_u_ke4184b46__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:decider_is_a_person"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03() -> Arc<String> { __nm_konst(13481178939081745600u64, "k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03", k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kedbb5d45__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:exists"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kedbb5d45() -> Arc<String> { __nm_konst(1535515176034532047u64, "k_strata_kernel_holds_decide_2123c8c5_u_kedbb5d45", k_strata_kernel_holds_decide_2123c8c5_u_kedbb5d45__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb() -> Tstd_Option_ac72a09a { __nm_konst(11954744053611054880u64, "k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb", k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kf54ad5d3__nm_init() -> Arc<String> {
return Arc::new(String::from("no held operation "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kf54ad5d3() -> Arc<String> { __nm_konst(7746167743239397703u64, "k_strata_kernel_holds_decide_2123c8c5_u_kf54ad5d3", k_strata_kernel_holds_decide_2123c8c5_u_kf54ad5d3__nm_init) }

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o0(mut a2: Tstrata_types_Context, mut v_11: Tstrata_types_HeldOperation, mut a1: Tstrata_types_TenantState, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut r_314: Tstrata_types_Result_738e0f60;
let mut r_315: Tstrata_types_Result_738e0f60;
{ let __nm_s = a2.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_22: Tstrata_types_PrincipalId;
v_22 = __f0.clone();
r_314 = k_strata_kernel_holds_decide_2123c8c5_u_o1(v_22, a2, v_11, a1, a4, a6, a5, a7, a0, a3);
}
_ => {
let mut t_12: Arc<Vec<Tstrata_types_Check>>;
let mut t_13: Tstrata_types_ErrorKind;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_DomainError;
t_12 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_13 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_14 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_15 = k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a();
t_16 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_12, t_13, t_14, t_15);
r_314 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_16)) };
}
}
}
r_315 = r_314;
return r_315;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o1(mut v_22: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut v_11: Tstrata_types_HeldOperation, mut a1: Tstrata_types_TenantState, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_23: Tstd_Option_ac72a09a;
let mut r_25: u8;
let mut t_26: Tstd_Option_ac72a09a;
let mut r_28: u8;
let mut r_30: u8;
let mut t_31: u8;
let mut t_32: u8;
let mut r_313: Tstrata_types_Result_738e0f60;
let mut r_314: Tstrata_types_Result_738e0f60;
t_23 = k_strata_kernel_automation_automation_name_41922c09(v_22.clone());
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_25 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_25 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_26 = k_strata_kernel_agents_agent_named_60dd6bb0(v_22.clone());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_28 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_28 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_30 = 1u8;
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
r_30 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_31 = ((r_28) & (r_30));
t_32 = ((r_25) & (t_31));
if (t_32) != 0 {
r_313 = k_strata_kernel_holds_decide_2123c8c5_u_o2(v_22, v_11, a1, a2, a4, a6, a5, a7, a0, a3);
} else {
let mut t_308: Arc<Vec<Tstrata_types_Check>>;
let mut t_309: Tstrata_types_ErrorKind;
let mut t_310: Arc<String>;
let mut t_311: Arc<String>;
let mut t_312: Tstrata_types_DomainError;
t_308 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_309 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_310 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_311 = k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a();
t_312 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_308, t_309, t_310, t_311);
r_313 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_312)) };
}
r_314 = r_313;
return r_314;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o10(mut v_11: Tstrata_types_HeldOperation, mut v_22: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut a7: Tstd_Option_ac72a09a, mut a1: Tstrata_types_TenantState, mut x_131: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_738e0f60 {
let mut t_134: u64;
let mut t_135: Tstrata_types_HoldState;
let mut t_136: Tstd_Option_1e1b3699;
let mut t_137: Tstd_Option_b2614e51;
let mut x_138: Tstrata_types_HeldOperation;
let mut t_139: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_140: Tstd_Option_8d0e0e39;
let mut r_142: Tstd_Map_1df81b76;
let mut t_143: Tstd_Map_1df81b76;
let mut t_144: Tstd_Option_8d0e0e39;
let mut t_145: Tstrata_types_TenantSchema;
let mut t_146: Tstrata_types_HoldState;
let mut t_147: u64;
let mut t_148: Tstrata_types_Output;
let mut t_149: Tstrata_types_TransitionResult;
let mut r_282: Tstrata_types_Result_738e0f60;
t_134 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_134) < (v_11.f_9.clone())) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_135 = k_strata_kernel_holds_decide_2123c8c5_u_kdd069717();
t_136 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_22)) };
t_137 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a2.f_3)) };
x_138 = Tstrata_types_HeldOperation { f_0: v_11.f_0.clone(), f_1: v_11.f_1, f_2: v_11.f_2, f_3: v_11.f_3, f_4: v_11.f_4, f_5: v_11.f_5, f_6: v_11.f_6, f_7: v_11.f_7, f_8: v_11.f_8, f_9: t_134, f_10: t_135, f_11: t_136, f_12: t_137, f_13: a7, f_14: v_11.f_14 };
t_139 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_140 = a1.f_5.f_23.clone();
{ let __nm_s = t_140;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_142 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_141: Tstd_Map_1df81b76;
v_141 = __f0;
r_142 = v_141;
}
_ => {
__nm_trap();
}
}
}
t_143 = k_std_map_insert_391452eb_u(t_139, r_142, v_11.f_0.clone(), x_138);
t_144 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_143)) };
t_145 = Tstrata_types_TenantSchema { f_23: t_144, ..a1.f_5.clone() };
t_146 = k_strata_kernel_holds_decide_2123c8c5_u_kdd069717();
t_147 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_147) < (v_11.f_9)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_148 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C12(v_11.f_0, t_146, t_147)) };
t_149 = k_strata_kernel_holds_schema_transition_47fcf75e_u(a1, t_145, x_131, t_148);
r_282 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_149)) };
return r_282;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o11(mut a1: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut v_11: Tstrata_types_HeldOperation, mut a4: Tstrata_types_HeldOperationId, mut x_131: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut v_22: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a) -> Tstrata_types_Result_738e0f60 {
let mut t_150: Tstrata_kernel_rules_Lookup;
let mut t_151: Tstrata_types_Result_e830d00b;
let mut r_281: Tstrata_types_Result_738e0f60;
let mut r_282: Tstrata_types_Result_738e0f60;
t_150 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: a0.f_2.clone() };
t_151 = k_strata_kernel_holds_input_hash_829adf54_u(t_150, v_11.f_3.clone());
{ let __nm_s = t_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_152: Arc<String>;
v_152 = __f0;
r_281 = k_strata_kernel_holds_decide_2123c8c5_u_o12(v_152, v_11, a4, x_131, a2, a0, a3, v_22, a7, a1);
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_280: Tstrata_types_DomainError;
v_280 = __f0;
r_281 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_280)) };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_281;
return r_282;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o12(mut v_152: Arc<String>, mut v_11: Tstrata_types_HeldOperation, mut a4: Tstrata_types_HeldOperationId, mut x_131: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook, mut v_22: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a, mut a1: Tstrata_types_TenantState) -> Tstrata_types_Result_738e0f60 {
let mut t_153: u8;
let mut t_154: u8;
let mut r_279: Tstrata_types_Result_738e0f60;
let mut r_281: Tstrata_types_Result_738e0f60;
t_153 = __nm_seq(&*{v_152}, &*{v_11.f_8.clone()});
t_154 = ((t_153) ^ (1u8));
if (t_154) != 0 {
let mut t_155: Tstrata_types_ErrorKind;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
let mut t_161: Tstrata_types_DomainError;
t_155 = k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd();
t_156 = k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b();
t_157 = k_strata_kernel_holds_decide_2123c8c5_u_k5398562b();
t_158 = k_strata_kernel_holds_decide_2123c8c5_u_ke4184b46();
t_159 = __nm_cat(a4.f_0, &*{t_158});
t_160 = __nm_cat(t_157, &*{t_159});
t_161 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_131, t_155, t_156, t_160);
r_279 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_161)) };
} else {
r_279 = k_strata_kernel_holds_decide_2123c8c5_u_o13(v_11, x_131, a2, a0, a3, v_22, a7, a1, a4);
}
r_281 = r_279;
return r_281;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o13(mut v_11: Tstrata_types_HeldOperation, mut x_131: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook, mut v_22: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a, mut a1: Tstrata_types_TenantState, mut a4: Tstrata_types_HeldOperationId) -> Tstrata_types_Result_738e0f60 {
let mut t_162: Arc<String>;
let mut t_163: Tstrata_types_Check;
let mut x_164: Arc<Vec<Tstrata_types_Check>>;
let mut t_165: Tstrata_types_Principal;
let mut t_166: Tstd_Option_a1cfebd0;
let mut x_167: Tstrata_types_Context;
let mut t_168: Tstrata_types_Intent;
let mut x_169: Tstrata_types_Result_738e0f60;
let mut r_278: Tstrata_types_Result_738e0f60;
let mut r_279: Tstrata_types_Result_738e0f60;
t_162 = k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b();
t_163 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_162, v_11.f_8.clone());
x_164 = { let mut __t = x_131; let __v = t_163; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_165 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_11.f_4.clone())) };
t_166 = k_strata_kernel_holds_decide_2123c8c5_u_k4dec1ab1();
x_167 = Tstrata_types_Context { f_0: a2.f_0, f_1: t_165, f_2: t_166, f_3: a2.f_3.clone(), f_4: a2.f_4, f_5: a2.f_5, f_6: a2.f_6, f_7: a2.f_7, f_8: a2.f_8, f_9: a2.f_9 };
t_168 = k_strata_kernel_holds_intent_of_c57e0e9d(v_11.f_3.clone());
x_169 = k_strata_kernel_transition_transition_unhe_f2afef14_u(a0, t_168, x_167, a3);
{ let __nm_s = x_169;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_170: Tstrata_types_TransitionResult;
let mut t_171: u64;
let mut t_172: Tstrata_types_HoldState;
let mut t_173: Tstd_Option_1e1b3699;
let mut t_174: Tstd_Option_b2614e51;
let mut x_175: Tstrata_types_HeldOperation;
let mut x_176: Tstrata_types_StateDelta;
let mut x_177: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_178: Big;
let mut t_179: Big;
let mut t_180: Arc<Vec<Big>>;
let mut t_181: Tstd_Option_fe180200;
let mut t_182: Tstd_Option_fe180200;
let mut t_184: u64;
let mut t_185: u64;
let mut x_206: Tstd_Option_fe180200;
let mut r_250: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_251: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_252: Tstrata_types_StateDelta;
let mut t_253: Arc<Vec<Tstrata_types_Check>>;
let mut t_254: Tstrata_types_HoldState;
let mut t_255: u64;
let mut t_256: Tstrata_types_Output;
let mut t_257: Tstrata_types_TransitionResult;
v_170 = __f0;
t_171 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_171) < (v_11.f_9.clone())) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_172 = k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a();
t_173 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_22)) };
t_174 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a2.f_3)) };
x_175 = Tstrata_types_HeldOperation { f_0: v_11.f_0.clone(), f_1: v_11.f_1, f_2: v_11.f_2, f_3: v_11.f_3, f_4: v_11.f_4, f_5: v_11.f_5, f_6: v_11.f_6, f_7: v_11.f_7, f_8: v_11.f_8, f_9: t_171, f_10: t_172, f_11: t_173, f_12: t_174, f_13: a7, f_14: v_11.f_14 };
x_176 = v_170.f_0;
x_177 = x_176.f_5;
t_178 = Big::S(0i64);
t_179 = __nm_bofu((((x_177.len() as u64)) as u128));
t_180 = k_std_array_range_b5e8a0dd_u(t_178, t_179);
t_181 = k_strata_kernel_holds_decide_2123c8c5_u_k7be926e9();
t_182 = t_181;
t_184 = 0u64;
t_185 = (t_180.len() as u64);
'l_L_186: loop {
__nm_tick("strata.kernel.holds.decide");
let mut t_183: Big;
let mut t_187: Big;
let mut t_188: Tstrata_types_DeltaOp;
let mut r_204: u8;
let mut r_205: Tstd_Option_fe180200;
if ((((t_184) >= (t_185)) as u8)) != 0 {
break 'l_L_186;
} else {
}
t_183 = t_180[__nm_ix(t_184)].clone();
t_187 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(t_183.clone(), Big::S(0i64))) | (__nm_ble(t_187, t_183.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_188 = x_177[__nm_ix(((__nm_btos(t_183.clone())) as u64))].clone();
{ let __nm_s = t_188;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
r_204 = 1u8;
}
_ => {
r_204 = 0u8;
}
}
}
if (r_204) != 0 {
r_205 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_183)) };
} else {
r_205 = t_182;
}
t_182 = r_205;
t_184 = (t_184).wrapping_add(1u64);
}
x_206 = t_182;
{ let __nm_s = x_206;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
let mut t_207: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_208: Tstd_Option_8d0e0e39;
let mut r_210: Tstd_Map_1df81b76;
let mut t_211: Tstd_Map_1df81b76;
let mut t_212: Tstd_Option_8d0e0e39;
let mut t_213: Tstrata_types_TenantSchema;
let mut t_214: Tstrata_types_DeltaOp;
t_207 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_208 = a1.f_5.f_23.clone();
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_210 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_209: Tstd_Map_1df81b76;
v_209 = __f0;
r_210 = v_209;
}
_ => {
__nm_trap();
}
}
}
t_211 = k_std_map_insert_391452eb_u(t_207, r_210, v_11.f_0.clone(), x_175);
t_212 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_211)) };
t_213 = Tstrata_types_TenantSchema { f_23: t_212, ..a1.f_5 };
t_214 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_213)) };
r_250 = { let mut __t = x_177; let __v = t_214; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_215: Big;
let mut t_216: Big;
let mut t_217: Tstrata_types_DeltaOp;
let mut r_248: Tstrata_types_DeltaOp;
let mut t_249: Big;
v_215 = __f0;
t_216 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_216, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_217 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
{ let __nm_s = t_217;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
let mut v_220: Tstrata_types_TenantSchema;
let mut t_221: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut r_223: Tstd_Map_1df81b76;
let mut t_224: Tstd_Map_1df81b76;
let mut t_225: Tstd_Option_8d0e0e39;
let mut t_226: Tstrata_types_TenantSchema;
v_220 = __f0;
t_221 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
{ let __nm_s = v_220.f_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_223 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_222: Tstd_Map_1df81b76;
v_222 = __f0;
r_223 = v_222;
}
_ => {
__nm_trap();
}
}
}
t_224 = k_std_map_insert_391452eb_u(t_221, r_223, v_11.f_0.clone(), x_175);
t_225 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_224)) };
t_226 = Tstrata_types_TenantSchema { f_0: v_220.f_0, f_1: v_220.f_1, f_2: v_220.f_2, f_3: v_220.f_3, f_4: v_220.f_4, f_5: v_220.f_5, f_6: v_220.f_6, f_7: v_220.f_7, f_8: v_220.f_8, f_9: v_220.f_9, f_10: v_220.f_10, f_11: v_220.f_11, f_12: v_220.f_12, f_13: v_220.f_13, f_14: v_220.f_14, f_15: v_220.f_15, f_16: v_220.f_16, f_17: v_220.f_17, f_18: v_220.f_18, f_19: v_220.f_19, f_20: v_220.f_20, f_21: v_220.f_21, f_22: v_220.f_22, f_23: t_225, f_24: v_220.f_24 };
r_248 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_226)) };
}
_ => {
let mut t_219: Big;
t_219 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_219, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
}
}
t_249 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_249, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_250 = { let mut __t = x_177; let __i = __nm_ix(((__nm_btos(v_215)) as u64)); let __v = r_248; __nm_set("strata.kernel.holds.decide", &mut __t, __i, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_251 = r_250;
t_252 = Tstrata_types_StateDelta { f_0: x_176.f_0, f_1: x_176.f_1, f_2: x_176.f_2, f_3: x_176.f_3, f_4: x_176.f_4, f_5: x_251 };
t_253 = k_std_array_concat_a022c4f7_u(x_164, v_170.f_3);
t_254 = k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a();
t_255 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_255) < (v_11.f_9)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_256 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C12(v_11.f_0, t_254, t_255)) };
t_257 = Tstrata_types_TransitionResult { f_0: t_252, f_1: v_170.f_1, f_2: v_170.f_2, f_3: t_253, f_4: t_256 };
r_278 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_257)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_258: Tstrata_types_DomainError;
let mut t_259: Tstrata_types_ErrorKind;
let mut t_260: u8;
let mut r_277: Tstrata_types_Result_738e0f60;
v_258 = __f0;
t_259 = k_strata_kernel_holds_decide_2123c8c5_u_k23b35884();
t_260 = k_strata_types_ErrorKind_eq_2f326402_u(v_258.f_0.clone(), t_259);
if (t_260) != 0 {
r_277 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_258)) };
} else {
let mut t_261: Tstrata_types_ErrorKind;
let mut t_262: Arc<String>;
let mut t_263: Arc<String>;
let mut t_264: Arc<String>;
let mut t_265: Tstrata_types_DomainError;
let mut t_266: Arc<Vec<Tstrata_types_Check>>;
let mut t_267: Arc<String>;
let mut t_268: Arc<String>;
let mut t_269: Arc<String>;
let mut t_270: Arc<String>;
let mut t_271: Arc<String>;
let mut t_272: Arc<String>;
let mut t_273: Arc<String>;
let mut t_274: Tstrata_types_Check;
let mut t_275: Arc<Vec<Tstrata_types_Check>>;
let mut t_276: Tstrata_types_DomainError;
t_261 = k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd();
t_262 = k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb();
t_263 = __nm_cat(t_262, &*{v_258.f_1.clone()});
t_264 = __nm_cat(a4.f_0, &*{t_263});
t_265 = k_strata_kernel_intent_DomainError_new_996df661_u(t_261, t_264);
t_266 = k_std_array_concat_a022c4f7_u(x_164, v_258.f_2);
t_267 = k_strata_kernel_holds_decide_2123c8c5_u_k00ad9ebe();
t_268 = k_strata_kernel_holds_decide_2123c8c5_u_k1b21ef11();
t_269 = v_11.f_4.f_0;
t_270 = k_strata_kernel_holds_decide_2123c8c5_u_k7ca5f592();
t_271 = __nm_cat(t_270, &*{v_258.f_1});
t_272 = __nm_cat(t_269, &*{t_271});
t_273 = __nm_cat(t_268, &*{t_272});
t_274 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_267, t_273);
t_275 = { let mut __t = t_266; let __v = t_274; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_276 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_265, t_275);
r_277 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_276)) };
}
r_278 = r_277;
}
_ => {
__nm_trap();
}
}
}
r_279 = r_278;
return r_279;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o2(mut v_22: Tstrata_types_PrincipalId, mut v_11: Tstrata_types_HeldOperation, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_33: Arc<Vec<Tstrata_types_Check>>;
let mut t_34: Arc<String>;
let mut t_35: Tstrata_types_Check;
let mut x_36: Arc<Vec<Tstrata_types_Check>>;
let mut t_37: Arc<String>;
let mut t_38: Tstrata_types_Grant;
let mut t_39: Tstd_Set_1aa56dfa;
let mut t_40: u8;
let mut r_307: Tstrata_types_Result_738e0f60;
let mut r_313: Tstrata_types_Result_738e0f60;
t_33 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_34 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_35 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_34, v_22.f_0.clone());
x_36 = { let mut __t = t_33; let __v = t_35; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_37 = v_11.f_2.f_0.clone();
t_38 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_37)) };
t_39 = k_std_set_singleton_448112f6(t_38);
t_40 = k_strata_kernel_rules_holds_any_eacfda35_u(a1.clone(), a2.f_1.clone(), t_39);
if (t_40) != 0 {
r_307 = k_strata_kernel_holds_decide_2123c8c5_u_o3(v_11, x_36, a1, a2, v_22, a4, a6, a5, a7, a0, a3);
} else {
let mut t_298: Tstrata_types_ErrorKind;
let mut t_299: Arc<String>;
let mut t_300: Arc<String>;
let mut t_301: Arc<String>;
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
let mut t_304: Arc<String>;
let mut t_305: Arc<String>;
let mut t_306: Tstrata_types_DomainError;
t_298 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_299 = k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c();
t_300 = k_strata_kernel_holds_decide_2123c8c5_u_kc487ec5c();
t_301 = k_strata_kernel_holds_decide_2123c8c5_u_k171f3f52();
t_302 = v_11.f_2.f_0;
t_303 = __nm_cat(t_301, &*{t_302});
t_304 = __nm_cat(a4.f_0, &*{t_303});
t_305 = __nm_cat(t_300, &*{t_304});
t_306 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_36, t_298, t_299, t_305);
r_307 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_306)) };
}
r_313 = r_307;
return r_313;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o3(mut v_11: Tstrata_types_HeldOperation, mut x_36: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut v_22: Tstrata_types_PrincipalId, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Tstrata_types_Check;
let mut x_44: Arc<Vec<Tstrata_types_Check>>;
let mut t_45: u8;
let mut r_46: Tstd_Option_6699705b;
let mut x_47: Tstd_Option_6699705b;
let mut r_297: Tstrata_types_Result_738e0f60;
let mut r_307: Tstrata_types_Result_738e0f60;
t_41 = k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c();
t_42 = v_11.f_2.f_0.clone();
t_43 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_41, t_42);
x_44 = { let mut __t = x_36; let __v = t_43; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_45 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), v_11.f_3.clone());
if (t_45) != 0 {
r_46 = k_strata_kernel_ledger_transaction_approva_8343325b_u(a2.f_1.clone(), v_11.f_4.clone(), v_11.f_5.clone());
} else {
r_46 = k_strata_kernel_holds_decide_2123c8c5_u_kc4c3adf1();
}
x_47 = r_46;
{ let __nm_s = x_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_297 = k_strata_kernel_holds_decide_2123c8c5_u_o4(a1, v_11, x_44, v_22, a4, a6, a2, a5, a7, a0, a3);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_294: Tstrata_types_DomainError;
let mut t_295: Arc<Vec<Tstrata_types_Check>>;
let mut t_296: Tstrata_types_DomainError;
v_294 = __f0;
t_295 = k_std_array_concat_a022c4f7_u(x_44, v_294.f_2);
t_296 = Tstrata_types_DomainError { f_0: v_294.f_0, f_1: v_294.f_1, f_2: t_295, f_3: v_294.f_3 };
r_297 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_296)) };
}
_ => {
__nm_trap();
}
}
}
r_307 = r_297;
return r_307;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o4(mut a1: Tstrata_types_TenantState, mut v_11: Tstrata_types_HeldOperation, mut x_44: Arc<Vec<Tstrata_types_Check>>, mut v_22: Tstrata_types_PrincipalId, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a2: Tstrata_types_Context, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_48: u8;
let mut r_52: Arc<Vec<Tstrata_types_Check>>;
let mut x_53: Arc<Vec<Tstrata_types_Check>>;
let mut t_54: u8;
let mut r_56: u8;
let mut t_57: u8;
let mut r_293: Tstrata_types_Result_738e0f60;
let mut r_297: Tstrata_types_Result_738e0f60;
t_48 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), v_11.f_3.clone());
if (t_48) != 0 {
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Tstrata_types_Check;
t_49 = k_strata_kernel_holds_decide_2123c8c5_u_k9f911d5c();
t_50 = k_strata_kernel_holds_decide_2123c8c5_u_kd5257847();
t_51 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_49, t_50);
r_52 = { let mut __t = x_44; let __v = t_51; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
} else {
r_52 = x_44;
}
x_53 = r_52;
t_54 = k_strata_types_PrincipalId_eq_f32e258b_u(v_22.clone(), v_11.f_4.clone());
{ let __nm_s = v_11.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_56 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_55: Tstrata_types_PrincipalId;
v_55 = __f0.clone();
r_56 = k_strata_types_PrincipalId_eq_f32e258b_u(v_55, v_22.clone());
}
_ => {
__nm_trap();
}
}
}
t_57 = ((t_54) | (r_56));
if (t_57) != 0 {
let mut t_58: Tstrata_types_ErrorKind;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Tstrata_types_DomainError;
t_58 = k_strata_kernel_holds_decide_2123c8c5_u_k80a27a58();
t_59 = k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4();
t_60 = k_strata_kernel_holds_decide_2123c8c5_u_k569aa1d3();
t_61 = k_strata_kernel_holds_decide_2123c8c5_u_kbf85492e();
t_62 = __nm_cat(a4.f_0, &*{t_61});
t_63 = __nm_cat(t_60, &*{t_62});
t_64 = __nm_cat(v_22.f_0, &*{t_63});
t_65 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_53, t_58, t_59, t_64);
r_293 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_65)) };
} else {
r_293 = k_strata_kernel_holds_decide_2123c8c5_u_o5(v_22, x_53, v_11, a6, a4, a2, a5, a1, a7, a0, a3);
}
r_297 = r_293;
return r_297;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o5(mut v_22: Tstrata_types_PrincipalId, mut x_53: Arc<Vec<Tstrata_types_Check>>, mut v_11: Tstrata_types_HeldOperation, mut a6: u64, mut a4: Tstrata_types_HeldOperationId, mut a2: Tstrata_types_Context, mut a5: Tstrata_types_HoldDecision, mut a1: Tstrata_types_TenantState, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_66: Arc<String>;
let mut t_67: Tstrata_types_Check;
let mut x_68: Arc<Vec<Tstrata_types_Check>>;
let mut t_69: Tstrata_types_HoldState;
let mut t_70: u8;
let mut t_71: u8;
let mut t_72: u8;
let mut t_73: u8;
let mut t_74: u8;
let mut r_292: Tstrata_types_Result_738e0f60;
let mut r_293: Tstrata_types_Result_738e0f60;
t_66 = k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4();
t_67 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_66, v_22.f_0.clone());
x_68 = { let mut __t = x_53; let __v = t_67; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_69 = k_strata_kernel_holds_decide_2123c8c5_u_k221209e7();
t_70 = k_strata_types_HoldState_eq_953db6cf_u(v_11.f_10.clone(), t_69);
t_71 = ((t_70) ^ (1u8));
t_72 = (((v_11.f_9.clone()) == (a6)) as u8);
t_73 = ((t_72) ^ (1u8));
t_74 = ((t_71) | (t_73));
if (t_74) != 0 {
r_292 = k_strata_kernel_holds_decide_2123c8c5_u_o6(v_11, a6, a4, x_68);
} else {
r_292 = k_strata_kernel_holds_decide_2123c8c5_u_o7(a6, x_68, v_11, a2, a4, a5, a1, v_22, a7, a0, a3);
}
r_293 = r_292;
return r_293;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o6(mut v_11: Tstrata_types_HeldOperation, mut a6: u64, mut a4: Tstrata_types_HeldOperationId, mut x_68: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_738e0f60 {
let mut t_75: Tstrata_types_ErrorKind;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Big;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Big;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Tstrata_types_DomainError;
let mut r_292: Tstrata_types_Result_738e0f60;
t_75 = k_strata_kernel_holds_decide_2123c8c5_u_k73d5ce1c();
t_76 = k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb();
t_77 = k_strata_kernel_holds_decide_2123c8c5_u_kd922e117();
t_78 = k_strata_kernel_debug_types_HoldState_b4a637c5(v_11.f_10);
t_79 = k_strata_kernel_holds_decide_2123c8c5_u_k3843d3fb();
t_80 = __nm_bofu(((v_11.f_9) as u128));
t_81 = __nm_bdec(t_80);
t_82 = k_strata_kernel_holds_decide_2123c8c5_u_kdbf2160a();
t_83 = __nm_bofu(((a6) as u128));
t_84 = __nm_bdec(t_83);
t_85 = __nm_cat(t_82, &*{t_84});
t_86 = __nm_cat(t_81, &*{t_85});
t_87 = __nm_cat(t_79, &*{t_86});
t_88 = __nm_cat(t_78, &*{t_87});
t_89 = __nm_cat(t_77, &*{t_88});
t_90 = __nm_cat(a4.f_0, &*{t_89});
t_91 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_68, t_75, t_76, t_90);
r_292 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_91)) };
return r_292;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o7(mut a6: u64, mut x_68: Arc<Vec<Tstrata_types_Check>>, mut v_11: Tstrata_types_HeldOperation, mut a2: Tstrata_types_Context, mut a4: Tstrata_types_HeldOperationId, mut a5: Tstrata_types_HoldDecision, mut a1: Tstrata_types_TenantState, mut v_22: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_92: Arc<String>;
let mut t_93: Big;
let mut t_94: Arc<String>;
let mut t_95: Tstrata_types_Check;
let mut x_96: Arc<Vec<Tstrata_types_Check>>;
let mut t_97: i64;
let mut t_98: Big;
let mut t_99: i64;
let mut t_100: Big;
let mut t_101: u8;
let mut r_291: Tstrata_types_Result_738e0f60;
let mut r_292: Tstrata_types_Result_738e0f60;
t_92 = k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb();
t_93 = __nm_bofu(((a6) as u128));
t_94 = __nm_bdec(t_93);
t_95 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_92, t_94);
x_96 = { let mut __t = x_68; let __v = t_95; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_97 = v_11.f_7.f_0.clone();
t_98 = __nm_bofs(((t_97) as i128));
t_99 = a2.f_3.f_0.clone();
t_100 = __nm_bofs(((t_99) as i128));
t_101 = __nm_blt(t_98, t_100);
if (t_101) != 0 {
let mut t_102: Tstrata_types_ErrorKind;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: i64;
let mut t_106: Big;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Tstrata_types_DomainError;
t_102 = k_strata_kernel_holds_decide_2123c8c5_u_k5558f534();
t_103 = k_strata_kernel_holds_decide_2123c8c5_u_k646abc70();
t_104 = k_strata_kernel_holds_decide_2123c8c5_u_kd397a75a();
t_105 = v_11.f_7.f_0;
t_106 = __nm_bofs(((t_105) as i128));
t_107 = __nm_bdec(t_106);
t_108 = __nm_cat(t_104, &*{t_107});
t_109 = __nm_cat(a4.f_0, &*{t_108});
t_110 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_96, t_102, t_103, t_109);
r_291 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_110)) };
} else {
r_291 = k_strata_kernel_holds_decide_2123c8c5_u_o8(v_11, x_96, a5, a1, v_22, a2, a7, a0, a4, a3);
}
r_292 = r_291;
return r_292;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o8(mut v_11: Tstrata_types_HeldOperation, mut x_96: Arc<Vec<Tstrata_types_Check>>, mut a5: Tstrata_types_HoldDecision, mut a1: Tstrata_types_TenantState, mut v_22: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a4: Tstrata_types_HeldOperationId, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_111: Arc<String>;
let mut t_112: i64;
let mut t_113: Big;
let mut t_114: Arc<String>;
let mut t_115: Tstrata_types_Check;
let mut x_116: Arc<Vec<Tstrata_types_Check>>;
let mut t_117: Tstrata_types_HoldDecision;
let mut t_118: u8;
let mut r_122: Tstd_Option_ac72a09a;
let mut x_123: Tstd_Option_ac72a09a;
let mut r_290: Tstrata_types_Result_738e0f60;
let mut r_291: Tstrata_types_Result_738e0f60;
t_111 = k_strata_kernel_holds_decide_2123c8c5_u_k646abc70();
t_112 = v_11.f_7.f_0.clone();
t_113 = __nm_bofs(((t_112) as i128));
t_114 = __nm_bdec(t_113);
t_115 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_111, t_114);
x_116 = { let mut __t = x_96; let __v = t_115; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_117 = k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3();
t_118 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_117);
if (t_118) != 0 {
let mut r_121: Tstd_Option_ac72a09a;
{ let __nm_s = v_11.f_14.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_121 = k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_119: Tstrata_types_PrincipalId;
let mut t_120: Tstrata_types_Intent;
v_119 = __f0.clone();
t_120 = k_strata_kernel_holds_intent_of_c57e0e9d(v_11.f_3.clone());
r_121 = k_strata_kernel_agents_recheck_7d5b1f0e_u(a1.clone(), v_119, t_120);
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
} else {
r_122 = k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb();
}
x_123 = r_122;
{ let __nm_s = x_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_290 = k_strata_kernel_holds_decide_2123c8c5_u_o9(a5, v_11, x_116, v_22, a2, a7, a1, a0, a4, a3);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_283: Arc<String>;
let mut t_284: Tstrata_types_ErrorKind;
let mut t_285: Arc<String>;
let mut t_286: Arc<String>;
let mut t_287: Arc<String>;
let mut t_288: Arc<String>;
let mut t_289: Tstrata_types_DomainError;
v_283 = __f0;
t_284 = k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd();
t_285 = k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e();
t_286 = k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb();
t_287 = __nm_cat(t_286, &*{v_283});
t_288 = __nm_cat(a4.f_0, &*{t_287});
t_289 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_116, t_284, t_285, t_288);
r_290 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_289)) };
}
_ => {
__nm_trap();
}
}
}
r_291 = r_290;
return r_291;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o9(mut a5: Tstrata_types_HoldDecision, mut v_11: Tstrata_types_HeldOperation, mut x_116: Arc<Vec<Tstrata_types_Check>>, mut v_22: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut a7: Tstd_Option_ac72a09a, mut a1: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut a4: Tstrata_types_HeldOperationId, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_124: Tstrata_types_HoldDecision;
let mut t_125: u8;
let mut r_130: Arc<Vec<Tstrata_types_Check>>;
let mut x_131: Arc<Vec<Tstrata_types_Check>>;
let mut t_132: Tstrata_types_HoldDecision;
let mut t_133: u8;
let mut r_282: Tstrata_types_Result_738e0f60;
let mut r_290: Tstrata_types_Result_738e0f60;
t_124 = k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3();
t_125 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_124);
if (t_125) != 0 {
let mut r_129: Arc<Vec<Tstrata_types_Check>>;
{ let __nm_s = v_11.f_14.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_129 = x_116;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_126: Tstrata_types_PrincipalId;
let mut t_127: Arc<String>;
let mut t_128: Tstrata_types_Check;
v_126 = __f0.clone();
t_127 = k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e();
t_128 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_127, v_126.f_0);
r_129 = { let mut __t = x_116; let __v = t_128; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
} else {
r_130 = x_116;
}
x_131 = r_130;
t_132 = k_strata_kernel_holds_decide_2123c8c5_u_kcc646acf();
t_133 = k_strata_types_HoldDecision_eq_7f08681b_u(a5, t_132);
if (t_133) != 0 {
r_282 = k_strata_kernel_holds_decide_2123c8c5_u_o10(v_11, v_22, a2, a7, a1, x_131);
} else {
r_282 = k_strata_kernel_holds_decide_2123c8c5_u_o11(a1, a0, v_11, a4, x_131, a2, a3, v_22, a7);
}
r_290 = r_282;
return r_290;
}

pub fn k_strata_kernel_holds_file_a8909d19_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldChange, mut a5: Tstrata_types_CapabilityName, mut a6: Tstd_Option_f944c8a9, mut a7: Tstd_Option_1e1b3699) -> Tstrata_types_Result_738e0f60 {
let mut r_1: Tstd_Option_1e1b3699;
let mut x_2: Tstd_Option_1e1b3699;
let mut r_151: Tstrata_types_Result_738e0f60;
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_1 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
let mut v_0: Tstrata_types_AgentCall;
v_0 = __f0.clone();
r_1 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_0.f_0)) };
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_13: Tstrata_types_PrincipalId;
v_13 = __f0.clone();
r_151 = k_strata_kernel_holds_file_a8909d19_u_o0(v_13, a6, a1, a5, a4, a0, a2, a3, a7, x_2);
}
_ => {
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
let mut t_4: Tstrata_types_ErrorKind;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_DomainError;
t_3 = k_strata_kernel_holds_file_a8909d19_u_k08b76974();
t_4 = k_strata_kernel_holds_file_a8909d19_u_kff279ff7();
t_5 = k_strata_kernel_holds_file_a8909d19_u_kb9406d8b();
t_6 = k_strata_kernel_holds_file_a8909d19_u_k28a4d935();
t_7 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_3, t_4, t_5, t_6);
r_151 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_7)) };
}
}
}
return r_151;
}

pub fn k_strata_kernel_holds_file_a8909d19_u_o0(mut v_13: Tstrata_types_PrincipalId, mut a6: Tstd_Option_f944c8a9, mut a1: Tstrata_types_TenantState, mut a5: Tstrata_types_CapabilityName, mut a4: Tstrata_types_HeldChange, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a7: Tstd_Option_1e1b3699, mut x_2: Tstd_Option_1e1b3699) -> Tstrata_types_Result_738e0f60 {
let mut t_14: Arc<Vec<Tstrata_types_Check>>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Check;
let mut x_17: Arc<Vec<Tstrata_types_Check>>;
let mut r_19: Tstd_Option_ac72a09a;
let mut x_20: Tstd_Option_ac72a09a;
let mut r_150: Tstrata_types_Result_738e0f60;
let mut r_151: Tstrata_types_Result_738e0f60;
t_14 = k_strata_kernel_holds_file_a8909d19_u_k08b76974();
t_15 = k_strata_kernel_holds_file_a8909d19_u_kb9406d8b();
t_16 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_15, v_13.f_0.clone());
x_17 = { let mut __t = t_14; let __v = t_16; __nm_push("strata.kernel.holds.file", &mut __t, __v); __t };
{ let __nm_s = a6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f944c8a9::C0 => {
r_19 = k_strata_kernel_holds_approver_problem_c6c0a820_u(a1.f_5.clone(), a5.f_0.clone());
}
__nm_Tstd_Option_f944c8a9::C1(__f0) => {
r_19 = k_strata_kernel_holds_file_a8909d19_u_k1a3b3189();
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_150 = k_strata_kernel_holds_file_a8909d19_u_o1(a1, x_17, a4, a0, a2, a3, a5, v_13, a7, x_2, a6);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_146: Arc<String>;
let mut t_147: Tstrata_types_ErrorKind;
let mut t_148: Arc<String>;
let mut t_149: Tstrata_types_DomainError;
v_146 = __f0;
t_147 = k_strata_kernel_holds_file_a8909d19_u_kff279ff7();
t_148 = k_strata_kernel_holds_file_a8909d19_u_k6b1e9161();
t_149 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_17, t_147, t_148, v_146);
r_150 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_149)) };
}
_ => {
__nm_trap();
}
}
}
r_151 = r_150;
return r_151;
}

pub fn k_strata_kernel_holds_file_a8909d19_u_o1(mut a1: Tstrata_types_TenantState, mut x_17: Arc<Vec<Tstrata_types_Check>>, mut a4: Tstrata_types_HeldChange, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a5: Tstrata_types_CapabilityName, mut v_13: Tstrata_types_PrincipalId, mut a7: Tstd_Option_1e1b3699, mut x_2: Tstd_Option_1e1b3699, mut a6: Tstd_Option_f944c8a9) -> Tstrata_types_Result_738e0f60 {
let mut t_21: Tstd_Option_8d0e0e39;
let mut r_23: Arc<Vec<Tstrata_types_HeldOperation>>;
let mut x_24: Arc<Vec<Tstrata_types_HeldOperation>>;
let mut t_27: Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>;
let mut t_28: Arc<Vec<Tstrata_types_HeldOperation>>;
let mut x_29: Big;
let mut t_30: Big;
let mut t_31: u8;
let mut r_145: Tstrata_types_Result_738e0f60;
let mut r_150: Tstrata_types_Result_738e0f60;
t_21 = a1.f_5.f_23.clone();
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_23 = k_strata_kernel_holds_file_a8909d19_u_ke3d7f03e();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_22: Tstd_Map_1df81b76;
v_22 = __f0;
r_23 = k_std_map_values_074bcf29(v_22);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_27 = { (Arc::new(move |_a0: Tstrata_types_HeldOperation| -> u8 { k_strata_kernel_holds_file_a8909d19_u_l_25(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>) };
t_28 = k_std_array_filter_006e2f36_u(t_27, x_24);
x_29 = __nm_bofu(((({t_28}.len() as u64)) as u128));
t_30 = k_strata_kernel_holds_MAX_PENDING_HOLDS_9b3aa698(0u8);
t_31 = __nm_ble(t_30, x_29.clone());
if (t_31) != 0 {
let mut t_32: Tstrata_types_ErrorKind;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Tstrata_types_DomainError;
t_32 = k_strata_kernel_holds_file_a8909d19_u_k333c4262();
t_33 = k_strata_kernel_holds_file_a8909d19_u_ka3a622f3();
t_34 = __nm_bdec(x_29);
t_35 = k_strata_kernel_holds_file_a8909d19_u_k198988e5();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_17, t_32, t_33, t_36);
r_145 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_37)) };
} else {
r_145 = k_strata_kernel_holds_file_a8909d19_u_o2(a4, a0, a2, a3, x_17, a1, a5, v_13, a7, x_2, a6);
}
r_150 = r_145;
return r_150;
}

pub fn k_strata_kernel_holds_file_a8909d19_u_o2(mut a4: Tstrata_types_HeldChange, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut x_17: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_TenantState, mut a5: Tstrata_types_CapabilityName, mut v_13: Tstrata_types_PrincipalId, mut a7: Tstd_Option_1e1b3699, mut x_2: Tstd_Option_1e1b3699, mut a6: Tstd_Option_f944c8a9) -> Tstrata_types_Result_738e0f60 {
let mut t_38: Tstrata_types_Intent;
let mut t_39: Tstrata_types_Result_738e0f60;
let mut r_144: Tstrata_types_Result_738e0f60;
let mut r_145: Tstrata_types_Result_738e0f60;
t_38 = k_strata_kernel_holds_intent_of_c57e0e9d(a4.clone());
t_39 = k_strata_kernel_transition_transition_unhe_f2afef14_u(a0.clone(), t_38, a2.clone(), a3);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_40: Tstrata_types_TransitionResult;
let mut x_41: Arc<Vec<Tstrata_types_Check>>;
let mut t_42: Tstrata_kernel_rules_Lookup;
let mut t_43: Tstrata_types_Result_e830d00b;
let mut r_142: Tstrata_types_Result_738e0f60;
v_40 = __f0;
x_41 = k_std_array_concat_a022c4f7_u(x_17, v_40.f_3);
t_42 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: a0.f_2 };
t_43 = k_strata_kernel_holds_input_hash_829adf54_u(t_42, a4.clone());
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_44: Arc<String>;
let mut t_45: Tstd_Option_8d0e0e39;
let mut r_47: Tstd_Map_1df81b76;
let mut x_48: Tstd_Map_1df81b76;
let mut t_49: Arc<Vec<Tstrata_types_HeldOperationId>>;
let mut t_50: u64;
let mut t_52: u64;
let mut t_53: u64;
let mut x_58: u64;
let mut t_59: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_78: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>;
let mut t_79: Arc<Vec<Tstd_Tuple2_e6fda874>>;
let mut t_80: Arc<Vec<Tstd_Tuple2_e6fda874>>;
let mut x_81: Tstd_Map_1df81b76;
let mut t_82: Arc<String>;
let mut t_83: u64;
let mut t_84: Big;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Tstrata_types_Result_07e2054f;
let mut r_91: Tstrata_types_HeldOperationId;
let mut x_92: Tstrata_types_HeldOperationId;
let mut t_93: i64;
let mut t_94: Big;
let mut t_95: i64;
let mut t_96: Big;
let mut x_97: Big;
let mut t_98: Big;
let mut t_99: u8;
let mut r_103: Big;
let mut x_104: Big;
let mut t_105: i64;
let mut x_106: Tstrata_types_Timestamp;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Big;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Tstrata_types_Check;
let mut x_124: Arc<Vec<Tstrata_types_Check>>;
let mut r_128: Tstd_Option_1e1b3699;
let mut x_129: Tstd_Option_1e1b3699;
let mut t_130: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_131: Tstrata_types_HoldState;
let mut t_132: Tstd_Option_1e1b3699;
let mut t_133: Tstd_Option_b2614e51;
let mut t_134: Tstd_Option_ac72a09a;
let mut t_135: Tstrata_types_HeldOperation;
let mut t_136: Tstd_Map_1df81b76;
let mut t_137: Tstd_Option_8d0e0e39;
let mut t_138: Tstrata_types_TenantSchema;
let mut t_139: Tstrata_types_Output;
let mut t_140: Tstrata_types_TransitionResult;
v_44 = __f0;
t_45 = a1.f_5.f_23.clone();
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_47 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_46: Tstd_Map_1df81b76;
v_46 = __f0;
r_47 = v_46;
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
t_49 = k_std_map_keys_5249b320(x_48.clone());
t_50 = 0u64;
t_52 = 0u64;
t_53 = (t_49.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.holds.file");
let mut t_51: Tstrata_types_HeldOperationId;
let mut x_55: u64;
let mut t_56: u8;
let mut r_57: u64;
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_49[__nm_ix(t_52)].clone();
x_55 = k_strata_kernel_holds_number_of_8700ed1c(t_51);
t_56 = (((t_50) < (x_55)) as u8);
if (t_56) != 0 {
r_57 = x_55;
} else {
r_57 = t_50;
}
t_50 = r_57;
t_52 = (t_52).wrapping_add(1u64);
}
x_58 = t_50;
t_59 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_78 = { let __c0 = x_58; let __c1 = a2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_e6fda874| -> u8 { k_strata_kernel_holds_file_a8909d19_u_l_60(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>) };
t_79 = k_std_map_entries_8e3646ce(x_48);
t_80 = k_std_array_filter_3eb33eb5_u(t_78, t_79);
x_81 = k_std_map_of_entries_752415e7_u(t_59, t_80);
t_82 = k_strata_kernel_holds_file_a8909d19_u_k2cc1ff61();
t_83 = (x_58).wrapping_add(1u64);
if ((((t_83) < (x_58)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.file", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_84 = __nm_bofu(((t_83) as u128));
t_85 = __nm_bdec(t_84);
t_86 = __nm_cat(t_82, &*{t_85});
t_87 = k_strata_kernel_model_HeldOperationId_new_11c7084d(t_86);
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_07e2054f::C0(__f0) => {
let mut v_88: Tstrata_types_HeldOperationId;
v_88 = __f0;
r_91 = v_88;
}
__nm_Tstrata_types_Result_07e2054f::C1(__f0) => {
let mut r_90: Tstrata_types_HeldOperationId;
__nm_fail("strata.kernel.holds.file", &*{Arc::new(String::from("h-<n> is a hold id"))});
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
t_93 = a2.f_3.f_0.clone();
t_94 = __nm_bofs(((t_93) as i128));
t_95 = k_strata_kernel_holds_HOLD_LIFETIME_MS_9701f018(0u8);
t_96 = __nm_bofs(((t_95) as i128));
x_97 = __nm_badd(t_94, t_96);
t_98 = Big::S(9223372036854775807i64);
t_99 = __nm_blt(t_98, x_97.clone());
if (t_99) != 0 {
r_103 = Big::S(9223372036854775807i64);
} else {
let mut t_100: Big;
let mut t_101: u8;
let mut r_102: Big;
t_100 = k_strata_kernel_holds_file_a8909d19_u_k458e5e7d();
t_101 = __nm_blt(x_97.clone(), t_100);
if (t_101) != 0 {
r_102 = k_strata_kernel_holds_file_a8909d19_u_k458e5e7d();
} else {
r_102 = x_97;
}
r_103 = r_102;
}
x_104 = r_103;
if (((__nm_blt(x_104.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_104.clone())))) != 0 {
__nm_fail("strata.kernel.holds.file", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_105 = ((__nm_btos(x_104)) as i64);
x_106 = Tstrata_types_Timestamp { f_0: t_105 };
t_107 = k_strata_kernel_holds_file_a8909d19_u_k3515895d();
t_108 = k_strata_kernel_holds_file_a8909d19_u_k5aaebd1e();
t_109 = k_strata_kernel_holds_file_a8909d19_u_kfd40b843();
t_110 = k_strata_kernel_holds_intent_name_02dcf8c8(a4.clone());
t_111 = k_strata_kernel_holds_file_a8909d19_u_ke791b547();
t_112 = k_strata_kernel_holds_file_a8909d19_u_kcd049a68();
t_113 = __nm_bofs(((x_106.f_0.clone()) as i128));
t_114 = __nm_bdec(t_113);
t_115 = __nm_cat(t_112, &*{t_114});
t_116 = __nm_cat(a5.f_0.clone(), &*{t_115});
t_117 = __nm_cat(t_111, &*{t_116});
t_118 = __nm_cat(t_110, &*{t_117});
t_119 = __nm_cat(t_109, &*{t_118});
t_120 = __nm_cat(v_13.f_0.clone(), &*{t_119});
t_121 = __nm_cat(t_108, &*{t_120});
t_122 = __nm_cat(x_92.f_0.clone(), &*{t_121});
t_123 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_107, t_122);
x_124 = { let mut __t = x_41; let __v = t_123; __nm_push("strata.kernel.holds.file", &mut __t, __v); __t };
{ let __nm_s = a7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
let mut r_126: Tstd_Option_1e1b3699;
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_126 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_126 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_13.clone())) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_126;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_127: Tstrata_types_PrincipalId;
v_127 = __f0;
r_128 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_127)) };
}
_ => {
__nm_trap();
}
}
}
x_129 = r_128;
t_130 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_131 = k_strata_kernel_holds_file_a8909d19_u_k5e1bf241();
t_132 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
t_133 = k_strata_kernel_holds_file_a8909d19_u_k701dabcd();
t_134 = k_strata_kernel_holds_file_a8909d19_u_k1a3b3189();
t_135 = Tstrata_types_HeldOperation { f_0: x_92.clone(), f_1: a6, f_2: a5.clone(), f_3: a4, f_4: v_13, f_5: x_129, f_6: a2.f_3, f_7: x_106.clone(), f_8: v_44, f_9: 1u64, f_10: t_131, f_11: t_132, f_12: t_133, f_13: t_134, f_14: x_2 };
t_136 = k_std_map_insert_391452eb_u(t_130, x_81, x_92.clone(), t_135);
t_137 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_136)) };
t_138 = Tstrata_types_TenantSchema { f_23: t_137, ..a1.f_5.clone() };
t_139 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C11(x_92, a5, x_106)) };
t_140 = k_strata_kernel_holds_schema_transition_47fcf75e_u(a1, t_138, x_124, t_139);
r_142 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_140)) };
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_141: Tstrata_types_DomainError;
v_141 = __f0;
r_142 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_141)) };
}
_ => {
__nm_trap();
}
}
}
r_144 = r_142;
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_143: Tstrata_types_DomainError;
v_143 = __f0;
r_144 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_143)) };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_144;
return r_145;
}

pub fn k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_HeldChange) -> u8 {
let mut r_30: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
let mut v_0: Tstrata_types_TenantOperationId;
let mut t_3: Tstd_Option_3723395b;
let mut r_9: u8;
v_0 = __f0;
t_3 = a0.f_5.f_12;
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_4: Tstd_Map_4319e4a8;
let mut t_5: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut t_6: Tstd_Option_113152d7;
let mut r_8: u8;
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_086d788b_u(t_5, v_4, v_0);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_8 = 0u8;
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
let mut v_7: Tstrata_types_TenantOperationDef;
v_7 = __f0;
r_8 = k_strata_kernel_definitions_posts_ledger_t_a4030f28(v_7);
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
r_30 = r_9;
}
_ => {
r_30 = 0u8;
}
}
}
return r_30;
}

pub fn k_strata_kernel_ledger_transaction_approva_8343325b_u(mut a0: Tstrata_types_Principal, mut a1: Tstrata_types_PrincipalId, mut a2: Tstd_Option_1e1b3699) -> Tstd_Option_6699705b {
let mut r_10: Tstd_Option_6699705b;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut t_1: u8;
let mut r_3: u8;
let mut x_4: u8;
let mut r_9: Tstd_Option_6699705b;
v_0 = __f0;
t_1 = k_strata_types_PrincipalId_eq_f32e258b_u(v_0.clone(), a1);
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_2: Tstrata_types_PrincipalId;
v_2 = __f0;
r_3 = k_strata_types_PrincipalId_eq_f32e258b_u(v_2, v_0);
}
_ => {
__nm_trap();
}
}
}
x_4 = ((t_1) | (r_3));
if (x_4) != 0 {
let mut t_5: Tstrata_types_ErrorKind;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_DomainError;
t_5 = k_strata_kernel_ledger_transaction_approva_8343325b_u_k7bd5e77b();
t_6 = k_strata_kernel_ledger_transaction_approva_8343325b_u_kaddb4fe2();
t_7 = k_strata_kernel_ledger_transaction_approva_8343325b_u_k50741a32();
t_8 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_5, t_6, t_7);
r_9 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_8)) };
} else {
r_9 = k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4();
}
r_10 = r_9;
}
_ => {
r_10 = k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4();
}
}
}
return r_10;
}

fn k_strata_kernel_ledger_transaction_approva_8343325b_u_k50741a32__nm_init() -> Arc<String> {
return Arc::new(String::from("a held transaction is not approved by its actor or by the person it was made for"));
}

pub fn k_strata_kernel_ledger_transaction_approva_8343325b_u_k50741a32() -> Arc<String> { __nm_konst(5036643719339096599u64, "k_strata_kernel_ledger_transaction_approva_8343325b_u_k50741a32", k_strata_kernel_ledger_transaction_approva_8343325b_u_k50741a32__nm_init) }

fn k_strata_kernel_ledger_transaction_approva_8343325b_u_k7bd5e77b__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_ledger_transaction_approva_8343325b_u_k7bd5e77b() -> Tstrata_types_ErrorKind { __nm_konst(13072318511892042681u64, "k_strata_kernel_ledger_transaction_approva_8343325b_u_k7bd5e77b", k_strata_kernel_ledger_transaction_approva_8343325b_u_k7bd5e77b__nm_init) }

fn k_strata_kernel_ledger_transaction_approva_8343325b_u_kaddb4fe2__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:self-approval"));
}

pub fn k_strata_kernel_ledger_transaction_approva_8343325b_u_kaddb4fe2() -> Arc<String> { __nm_konst(4383168044338320881u64, "k_strata_kernel_ledger_transaction_approva_8343325b_u_kaddb4fe2", k_strata_kernel_ledger_transaction_approva_8343325b_u_kaddb4fe2__nm_init) }

fn k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4__nm_init() -> Tstd_Option_6699705b {
return Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}

pub fn k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4() -> Tstd_Option_6699705b { __nm_konst(18391697104368573607u64, "k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4", k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4__nm_init) }

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Big, mut a2: Arc<Vec<Tstrata_types_LedgerLeg>>, mut a3: Arc<String>, mut a4: Tstrata_types_TenantId, mut a5: Tstrata_types_Context, mut a6: Arc<String>, mut a7: Arc<String>, mut a8: Tstrata_types_LedgerTransaction, mut a9: Arc<Vec<Tstrata_types_DeltaOp>>, mut a10: Tstrata_types_State, mut a11: Big, mut a12: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Result_cbcfbeac {
'l_tail: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
let mut t_0: u8;
let mut r_155: Tstrata_types_Result_cbcfbeac;
t_0 = __nm_blt(a11.clone(), a1.clone());
if (t_0) != 0 {
let mut t_1: Tstrata_types_LedgerPostingRequest;
let mut t_2: Arc<String>;
let mut x_3: Tstrata_types_LedgerAccountId;
let mut x_4: Tstrata_types_Result_dbc2092e;
let mut r_21: Tstrata_types_Result_cbcfbeac;
t_1 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(a8.clone(), a11.clone());
t_2 = k_strata_kernel_ledger_scope_text_dc8db58d(t_1.f_6);
x_3 = k_strata_kernel_ledger_account_id_baae09fe_u(a4.clone(), t_1.f_0, t_1.f_1, t_2);
x_4 = k_strata_kernel_ledger_entry_by_key_023798ef_u(a10.clone(), a9.clone(), x_3, t_1.f_3);
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
let mut v_5: Tstd_Option_7a827052;
let mut r_19: Tstrata_types_Result_cbcfbeac;
v_5 = __f0;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Tstrata_types_DomainError;
t_6 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_kefd7aded();
t_7 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k0545408b();
t_8 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k456e083c();
t_9 = __nm_cat(t_8, &*{a3});
t_10 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k1ad398b1();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = __nm_bdec(a11);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a0, t_6, t_7, t_13);
r_19 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_14)) };
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
let mut v_15: Tstrata_types_LedgerEntry;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut tcp_a0: Arc<Vec<Tstrata_types_Check>>;
let mut tcp_a1: Big;
let mut tcp_a2: Arc<Vec<Tstrata_types_LedgerLeg>>;
let mut tcp_a3: Arc<String>;
let mut tcp_a4: Tstrata_types_TenantId;
let mut tcp_a5: Tstrata_types_Context;
let mut tcp_a6: Arc<String>;
let mut tcp_a7: Arc<String>;
let mut tcp_a8: Tstrata_types_LedgerTransaction;
let mut tcp_a9: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut tcp_a10: Tstrata_types_State;
let mut tcp_a11: Big;
let mut tcp_a12: Arc<Vec<Tstrata_types_LedgerEntry>>;
v_15 = __f0;
t_16 = Big::S(1i64);
t_17 = __nm_badd(a11, t_16);
t_18 = { let mut __t = a12; let __v = v_15; __nm_push("strata.kernel.ledger_transaction.reverse_after/loop0", &mut __t, __v); __t };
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
tcp_a11 = t_17;
tcp_a12 = t_18;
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
r_21 = r_19;
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
let mut v_20: Tstrata_types_DomainError;
v_20 = __f0;
r_21 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_21;
} else {
r_155 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_o0(a8, a7, a4, a9, a10, a12, a6, a3, a0, a2, a5);
}
return r_155;
}
}

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k0545408b__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:transaction-not-found"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k0545408b() -> Arc<String> { __nm_konst(16637048894490541415u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k0545408b", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k0545408b__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k1ad398b1__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds an entry for leg "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k1ad398b1() -> Arc<String> { __nm_konst(17158685402199128622u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k1ad398b1", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k1ad398b1__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k39add825__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:overdraft"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k39add825() -> Arc<String> { __nm_konst(17221522833379639640u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k39add825", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k39add825__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k456e083c__nm_init() -> Arc<String> {
return Arc::new(String::from("no transaction under the key "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k456e083c() -> Arc<String> { __nm_konst(16039018069606111131u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k456e083c", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k456e083c__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k54f0367f__nm_init() -> Arc<String> {
return Arc::new(String::from("the transaction under the key "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k54f0367f() -> Arc<String> { __nm_konst(6245714119169241839u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k54f0367f", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k54f0367f__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k5b370db9__nm_init() -> Arc<String> {
return Arc::new(String::from(" are reversed once"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k5b370db9() -> Arc<String> { __nm_konst(1666835127120691105u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k5b370db9", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k5b370db9__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k65fc6249__nm_init() -> Arc<String> {
return Arc::new(String::from(" entries of the transaction under the key "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k65fc6249() -> Arc<String> { __nm_konst(13498050045574365183u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k65fc6249", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k65fc6249__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k69483649__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:already-reversed"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k69483649() -> Arc<String> { __nm_konst(15431684977737002806u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k69483649", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k69483649__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k6adf3854__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:below-floor"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k6adf3854() -> Arc<String> { __nm_konst(10540139677417910662u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k6adf3854", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k6adf3854__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k9ae11a21__nm_init() -> Arc<String> {
return Arc::new(String::from("reversing the transaction under the key "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k9ae11a21() -> Arc<String> { __nm_konst(1378791860702622270u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k9ae11a21", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k9ae11a21__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka05c524c__nm_init() -> Arc<String> {
return Arc::new(String::from(" was reversed already"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka05c524c() -> Arc<String> { __nm_konst(7970538994103710819u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka05c524c", k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka05c524c__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka284d9c0__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka284d9c0() -> Tstrata_types_ErrorKind { __nm_konst(10116519418661101543u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka284d9c0", k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka284d9c0__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kce392183__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:reversal"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kce392183() -> Arc<String> { __nm_konst(17585909625349273841u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_kce392183", k_strata_kernel_ledger_transaction_reverse_814782e9_u_kce392183__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kda5c1558__nm_init() -> Arc<String> {
return Arc::new(String::from(" would take a balance below its floor: "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kda5c1558() -> Arc<String> { __nm_konst(12652560317423966545u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_kda5c1558", k_strata_kernel_ledger_transaction_reverse_814782e9_u_kda5c1558__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kefd7aded__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kefd7aded() -> Tstrata_types_ErrorKind { __nm_konst(10677797016459831951u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_kefd7aded", k_strata_kernel_ledger_transaction_reverse_814782e9_u_kefd7aded__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kfc7c13a9__nm_init() -> Arc<String> {
return Arc::new(String::from("the "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kfc7c13a9() -> Arc<String> { __nm_konst(4625489156485506057u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_kfc7c13a9", k_strata_kernel_ledger_transaction_reverse_814782e9_u_kfc7c13a9__nm_init) }

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_101(mut cp_102: Arc<Vec<Tstrata_types_LedgerLeg>>, mut cp_105: Arc<Vec<Tstrata_types_LedgerEntry>>, mut a0: Big) -> Tstrata_types_LedgerLeg {
let mut t_103: Big;
let mut x_104: Tstrata_types_LedgerLeg;
let mut t_106: Big;
let mut x_107: Tstrata_types_LedgerEntry;
let mut t_108: i64;
let mut t_109: Big;
let mut t_110: Big;
let mut t_111: i64;
let mut t_112: Tstrata_types_LedgerAmount;
t_103 = __nm_bofu((((cp_102.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_103, a0.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.reverse_after/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_104 = {cp_102}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_106 = __nm_bofu((((cp_105.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_106, a0.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.reverse_after/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_107 = {cp_105}[__nm_ix(((__nm_btos(a0)) as u64))].clone();
t_108 = x_107.f_2.f_0;
t_109 = __nm_bofs(((t_108) as i128));
t_110 = __nm_bneg(t_109);
if (((__nm_blt(t_110.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_110.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.reverse_after/loop0", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_111 = ((__nm_btos(t_110)) as i64);
t_112 = Tstrata_types_LedgerAmount { f_0: t_111 };
return Tstrata_types_LedgerLeg { f_0: x_104.f_0, f_1: x_104.f_1, f_2: t_112, f_3: x_104.f_3 };
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_116(mut a0: Tstrata_types_LedgerEntry) -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(a0.f_1)) };
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_138(mut a0: Tstrata_types_Check) -> u8 {
return a0.f_1;
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_o0(mut a8: Tstrata_types_LedgerTransaction, mut a7: Arc<String>, mut a4: Tstrata_types_TenantId, mut a9: Arc<Vec<Tstrata_types_DeltaOp>>, mut a10: Tstrata_types_State, mut a12: Arc<Vec<Tstrata_types_LedgerEntry>>, mut a6: Arc<String>, mut a3: Arc<String>, mut a0: Arc<Vec<Tstrata_types_Check>>, mut a2: Arc<Vec<Tstrata_types_LedgerLeg>>, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut x_22: Tstrata_types_LedgerTransaction;
let mut t_23: Big;
let mut t_24: Tstrata_types_LedgerPostingRequest;
let mut t_25: Arc<String>;
let mut x_26: Tstrata_types_LedgerAccountId;
let mut t_27: u8;
let mut t_29: u64;
let mut t_30: u64;
let mut x_58: u8;
let mut x_59: Tstrata_types_Result_dbc2092e;
let mut t_60: Big;
let mut t_61: Big;
let mut x_62: Tstrata_types_LedgerEntry;
let mut x_63: u64;
let mut x_64: Tstrata_types_LedgerAmount;
let mut r_154: Tstrata_types_Result_cbcfbeac;
let mut r_155: Tstrata_types_Result_cbcfbeac;
x_22 = Tstrata_types_LedgerTransaction { f_0: a8.f_0.clone(), f_1: a7.clone(), f_2: a8.f_2.clone(), f_3: a8.f_3.clone(), f_4: a8.f_4.clone() };
t_23 = Big::S(0i64);
t_24 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(x_22, t_23);
t_25 = k_strata_kernel_ledger_scope_text_dc8db58d(t_24.f_6);
x_26 = k_strata_kernel_ledger_account_id_baae09fe_u(a4, t_24.f_0, t_24.f_1, t_25);
t_27 = 0u8;
t_29 = 0u64;
t_30 = (a9.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
let mut t_28: Tstrata_types_DeltaOp;
let mut r_57: u8;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = a9[__nm_ix(t_29)].clone();
if (t_27) != 0 {
r_57 = 1u8;
} else {
let mut r_56: u8;
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
let mut v_45: Tstrata_types_LedgerDelta;
let mut r_54: u8;
v_45 = __f0;
{ let __nm_s = v_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
let mut v_47: Tstrata_types_LedgerEntry;
let mut t_48: u8;
let mut t_49: u8;
v_47 = __f0;
t_48 = k_strata_types_LedgerAccountId_eq_9271b7db_u(v_47.f_0, x_26.clone());
t_49 = __nm_seq(&*{v_47.f_3}, &*{t_24.f_3.clone()});
r_54 = ((t_48) & (t_49));
}
_ => {
r_54 = 0u8;
}
}
}
r_56 = r_54;
}
_ => {
r_56 = 0u8;
}
}
}
r_57 = r_56;
}
t_27 = r_57;
t_29 = (t_29).wrapping_add(1u64);
}
x_58 = t_27;
x_59 = k_strata_kernel_ledger_entry_by_key_023798ef_u(a10.clone(), a9.clone(), x_26, t_24.f_3);
t_60 = Big::S(0i64);
t_61 = __nm_bofu((((a12.len() as u64)) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (__nm_ble(t_61, t_60.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.reverse_after/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_62 = a12[__nm_ix(((__nm_btos(t_60)) as u64))].clone();
x_63 = x_62.f_1;
x_64 = x_62.f_2;
{ let __nm_s = x_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
let mut v_65: Tstd_Option_7a827052;
v_65 = __f0;
r_154 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_o1(v_65, x_58, a6, x_63, x_64, a3, a0, a12, a2, a8, a7, a10, a9, a5);
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
let mut v_153: Tstrata_types_DomainError;
v_153 = __f0;
r_154 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_153)) };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_154;
return r_155;
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_o1(mut v_65: Tstd_Option_7a827052, mut x_58: u8, mut a6: Arc<String>, mut x_63: u64, mut x_64: Tstrata_types_LedgerAmount, mut a3: Arc<String>, mut a0: Arc<Vec<Tstrata_types_Check>>, mut a12: Arc<Vec<Tstrata_types_LedgerEntry>>, mut a2: Arc<Vec<Tstrata_types_LedgerLeg>>, mut a8: Tstrata_types_LedgerTransaction, mut a7: Arc<String>, mut a10: Tstrata_types_State, mut a9: Arc<Vec<Tstrata_types_DeltaOp>>, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut r_79: u8;
let mut x_80: u8;
let mut r_152: Tstrata_types_Result_cbcfbeac;
let mut r_154: Tstrata_types_Result_cbcfbeac;
{ let __nm_s = v_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
r_79 = 0u8;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
let mut v_66: Tstrata_types_LedgerEntry;
let mut t_67: u8;
let mut t_68: u8;
let mut r_70: u8;
let mut t_71: i64;
let mut t_72: Big;
let mut t_73: Big;
let mut t_74: Big;
let mut t_75: u8;
let mut t_76: u8;
let mut t_77: u8;
let mut t_78: u8;
v_66 = __f0;
t_67 = ((x_58) ^ (1u8));
t_68 = __nm_seq(&*{v_66.f_4}, &*{a6.clone()});
{ let __nm_s = v_66.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_70 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_69: u64;
v_69 = __f0;
r_70 = (((v_69) == (x_63)) as u8);
}
_ => {
__nm_trap();
}
}
}
t_71 = v_66.f_2.f_0;
t_72 = __nm_bofs(((t_71) as i128));
t_73 = __nm_bofs(((x_64.f_0) as i128));
t_74 = __nm_bneg(t_73);
t_75 = __nm_beq(t_72, t_74);
t_76 = ((r_70) & (t_75));
t_77 = ((t_68) & (t_76));
t_78 = ((t_67) & (t_77));
r_79 = ((t_78) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
x_80 = r_79;
if (x_80) != 0 {
let mut t_81: Tstrata_types_ErrorKind;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Tstrata_types_DomainError;
t_81 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka284d9c0();
t_82 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k69483649();
t_83 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k54f0367f();
t_84 = __nm_cat(t_83, &*{a3});
t_85 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka05c524c();
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a0, t_81, t_82, t_86);
r_152 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_87)) };
} else {
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Big;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Tstrata_types_Check;
let mut x_99: Arc<Vec<Tstrata_types_Check>>;
let mut t_100: Big;
let mut t_113: Arc<dyn Fn(Big) -> Tstrata_types_LedgerLeg>;
let mut t_114: Arc<Vec<Tstrata_types_LedgerLeg>>;
let mut x_115: Tstrata_types_LedgerTransaction;
let mut t_117: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstd_Option_dc91a3d8>;
let mut t_118: Arc<Vec<Tstd_Option_dc91a3d8>>;
let mut t_119: u64;
let mut t_120: u64;
let mut x_122: Arc<Vec<Tstd_Option_dc91a3d8>>;
let mut t_123: Tstrata_types_Result_cbcfbeac;
let mut r_151: Tstrata_types_Result_cbcfbeac;
t_88 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_kce392183();
t_89 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_kfc7c13a9();
t_90 = __nm_bofu((((a12.len() as u64)) as u128));
t_91 = __nm_bdec(t_90);
t_92 = __nm_cat(t_89, &*{t_91});
t_93 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k65fc6249();
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = __nm_cat(t_94, &*{a3.clone()});
t_96 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k5b370db9();
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_88, t_97);
x_99 = { let mut __t = a0; let __v = t_98; __nm_push("strata.kernel.ledger_transaction.reverse_after/loop0", &mut __t, __v); __t };
t_100 = __nm_bofu((((a2.len() as u64)) as u128));
t_113 = { let __c0 = a2; let __c1 = a12.clone(); (Arc::new(move |_a0: Big| -> Tstrata_types_LedgerLeg { k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_101(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstrata_types_LedgerLeg>) };
t_114 = k_std_array_tabulate_27efa9fe_u(t_100, t_113);
x_115 = Tstrata_types_LedgerTransaction { f_0: a8.f_0, f_1: a7, f_2: a6, f_3: a8.f_3, f_4: t_114 };
t_117 = { (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> Tstd_Option_dc91a3d8 { k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_116(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstd_Option_dc91a3d8>) };
t_118 = Arc::new(Vec::<Tstd_Option_dc91a3d8>::new());
t_119 = 0u64;
t_120 = (a12.len() as u64);
'l_L_121: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
if ((((t_119) >= (t_120)) as u8)) != 0 {
break 'l_L_121;
} else {
}
{ let __v = (&*(t_117.clone()))(a12[__nm_ix(t_119)].clone()); __nm_push("strata.kernel.ledger_transaction.reverse_after/loop0", &mut t_118, __v); }
t_119 = (t_119).wrapping_add(1u64);
}
x_122 = t_118;
t_123 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u(a10, a9, x_115, x_122, a5);
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
let mut v_124: Tstrata_kernel_ledger_Decided;
let mut t_125: Arc<Vec<Tstrata_types_Check>>;
let mut t_126: Tstrata_kernel_ledger_Decided;
v_124 = __f0;
t_125 = k_std_array_concat_a022c4f7_u(x_99, v_124.f_2);
t_126 = Tstrata_kernel_ledger_Decided { f_0: v_124.f_0, f_1: v_124.f_1, f_2: t_125, f_3: v_124.f_3 };
r_151 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(t_126)) };
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
let mut v_127: Tstrata_types_DomainError;
let mut t_128: u8;
let mut t_130: u64;
let mut t_131: u64;
let mut x_137: u8;
let mut r_150: Tstrata_types_Result_cbcfbeac;
v_127 = __f0;
t_128 = 0u8;
t_130 = 0u64;
t_131 = (v_127.f_2.len() as u64);
'l_L_132: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
let mut t_129: Tstrata_types_Check;
let mut t_133: u8;
let mut t_134: Arc<String>;
let mut t_135: u8;
let mut t_136: u8;
if ((((t_130) >= (t_131)) as u8)) != 0 {
break 'l_L_132;
} else {
}
t_129 = v_127.f_2[__nm_ix(t_130)].clone();
t_133 = ((t_129.f_1) ^ (1u8));
t_134 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k6adf3854();
t_135 = __nm_seq(&*{t_129.f_0}, &*{t_134});
t_136 = ((t_133) & (t_135));
t_128 = ((t_128) | (t_136));
t_130 = (t_130).wrapping_add(1u64);
}
x_137 = t_128;
if (x_137) != 0 {
let mut t_139: Arc<dyn Fn(Tstrata_types_Check) -> u8>;
let mut t_140: Arc<Vec<Tstrata_types_Check>>;
let mut t_141: Arc<Vec<Tstrata_types_Check>>;
let mut t_142: Tstrata_types_ErrorKind;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Tstrata_types_DomainError;
t_139 = { (Arc::new(move |_a0: Tstrata_types_Check| -> u8 { k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_138(_a0) }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>) };
t_140 = k_std_array_filter_14da5d95_u(t_139, v_127.f_2);
t_141 = k_std_array_concat_a022c4f7_u(x_99, t_140);
t_142 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka284d9c0();
t_143 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k39add825();
t_144 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k9ae11a21();
t_145 = __nm_cat(t_144, &*{a3});
t_146 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_kda5c1558();
t_147 = __nm_cat(t_145, &*{t_146});
t_148 = __nm_cat(t_147, &*{v_127.f_1});
t_149 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(t_141, t_142, t_143, t_148);
r_150 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_149)) };
} else {
r_150 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_127)) };
}
r_151 = r_150;
}
_ => {
__nm_trap();
}
}
}
r_152 = r_151;
}
r_154 = r_152;
return r_154;
}

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerTransaction, mut a3: Arc<String>, mut a4: Arc<String>, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut r_12: Tstrata_types_Result_cbcfbeac;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_DomainError;
t_0 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k30dca115();
t_1 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k3aa021d3();
t_2 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_ke8f8d462();
t_3 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, t_1, t_2);
r_12 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_3)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_4: Tstrata_types_TenantState;
let mut x_5: Tstrata_types_TenantId;
let mut x_6: Arc<String>;
let mut x_7: Arc<Vec<Tstrata_types_LedgerLeg>>;
let mut x_8: Big;
let mut x_9: Arc<Vec<Tstrata_types_Check>>;
let mut t_10: Big;
let mut t_11: Arc<Vec<Tstrata_types_LedgerEntry>>;
v_4 = __f0.clone();
x_5 = v_4.f_0;
x_6 = a2.f_1.clone();
x_7 = a2.f_4.clone();
x_8 = __nm_bofu((((x_7.len() as u64)) as u128));
x_9 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k881b68ea();
t_10 = Big::S(0i64);
t_11 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k03bd77cb();
r_12 = k_strata_kernel_ledger_transaction_reverse_814782e9_u(x_9, x_8, x_7, x_6, x_5, a5, a4, a3, a2, a1, a0, t_10, t_11);
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k03bd77cb__nm_init() -> Arc<Vec<Tstrata_types_LedgerEntry>> {
return Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k03bd77cb() -> Arc<Vec<Tstrata_types_LedgerEntry>> { __nm_konst(5402745647085776299u64, "k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k03bd77cb", k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k03bd77cb__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k30dca115__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k30dca115() -> Tstrata_types_ErrorKind { __nm_konst(4525981519915953602u64, "k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k30dca115", k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k30dca115__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k3aa021d3__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant:exists"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k3aa021d3() -> Arc<String> { __nm_konst(5826129373502759965u64, "k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k3aa021d3", k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k3aa021d3__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k881b68ea__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k881b68ea() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(17485186715939466050u64, "k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k881b68ea", k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k881b68ea__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_ke8f8d462__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_ke8f8d462() -> Arc<String> { __nm_konst(16994136728063992091u64, "k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_ke8f8d462", k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_ke8f8d462__nm_init) }

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_BranchTest, mut a3: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut a4: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Tstd_Tuple2_5c75fa23 {
let mut r_120: Tstrata_types_Result_c4a3b3f7;
let mut x_121: Tstrata_types_Result_c4a3b3f7;
let mut r_194: Tstd_Tuple2_5c75fa23;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
let mut v_0: Arc<String>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_c822ccc5;
let mut r_116: Tstrata_types_Result_c4a3b3f7;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_ede6dc89_u(t_1, a0.f_7.clone(), v_0.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_116 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_3: Tstrata_types_Value;
let mut r_115: Tstrata_types_Result_c4a3b3f7;
v_3 = __f0;
{ let __nm_s = v_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_115 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111();
}
__nm_Tstrata_types_Value::C5(__f0) => {
r_115 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k9fa5a7a8();
}
_ => {
let mut t_5: Tstrata_types_ErrorKind;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Tstrata_types_DomainError;
t_5 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995();
t_6 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad();
t_7 = a0.f_2.f_0.clone();
t_8 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc();
t_9 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052();
t_10 = __nm_cat(a1.clone(), &*{t_9});
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = __nm_cat(t_7, &*{t_11});
t_13 = __nm_cat(t_6, &*{t_12});
t_14 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351();
t_15 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871();
t_16 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3();
t_17 = k_strata_kernel_types_Value_kind_9a8444fc(v_3);
t_18 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1();
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = __nm_cat(t_16, &*{t_19});
t_21 = __nm_cat(v_0, &*{t_20});
t_22 = __nm_cat(t_15, &*{t_21});
t_23 = __nm_cat(a1.clone(), &*{t_22});
t_24 = __nm_cat(t_14, &*{t_23});
t_25 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_5, t_13, t_24);
r_115 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_25)) };
}
}
}
r_116 = r_115;
}
_ => {
__nm_trap();
}
}
}
r_120 = r_116;
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
let mut v_117: Tstrata_types_Expr;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
v_117 = __f0;
t_118 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052();
t_119 = __nm_cat(a1.clone(), &*{t_118});
r_120 = k_strata_kernel_operations_Run_holds_68773a95_u(a0.clone(), t_119, v_117);
}
_ => {
__nm_trap();
}
}
}
x_121 = r_120;
{ let __nm_s = x_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_122: u8;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut r_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Tstrata_types_Check;
let mut t_136: Arc<Vec<Tstrata_types_Check>>;
let mut x_137: Tstrata_kernel_operations_Run;
let mut r_138: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_139: Tstrata_types_Result_bf6b37d9;
let mut t_140: Tstd_Tuple2_5c75fa23;
let mut t_141: Tstd_Tuple2_5c75fa23;
let mut t_143: u64;
let mut t_144: u64;
let mut x_157: Tstd_Tuple2_5c75fa23;
let mut r_191: Tstd_Tuple2_5c75fa23;
v_122 = __f0;
t_123 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad();
t_124 = a0.f_2.f_0.clone();
t_125 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc();
t_126 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052();
t_127 = __nm_cat(a1.clone(), &*{t_126});
t_128 = __nm_cat(t_125, &*{t_127});
t_129 = __nm_cat(t_124, &*{t_128});
t_130 = __nm_cat(t_123, &*{t_129});
t_131 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k7f53df88();
if (v_122) != 0 {
r_132 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kdc80c420();
} else {
r_132 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k48c84dfa();
}
t_133 = __nm_cat(t_131, &*{r_132});
t_134 = __nm_cat(a1, &*{t_133});
t_135 = Tstrata_types_Check { f_0: t_130, f_1: 1u8, f_2: t_134 };
t_136 = { let mut __t = a0.f_12; let __v = t_135; __nm_push("strata.kernel.operations.Run.branch", &mut __t, __v); __t };
x_137 = Tstrata_kernel_operations_Run { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7.clone(), f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: t_136, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16 };
if (v_122) != 0 {
r_138 = a3;
} else {
r_138 = a4;
}
t_139 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d();
t_140 = Tstd_Tuple2_5c75fa23 { f_0: t_139, f_1: x_137 };
t_141 = t_140;
t_143 = 0u64;
t_144 = (r_138.len() as u64);
'l_L_145: loop {
__nm_tick("strata.kernel.operations.Run.branch");
let mut t_142: Tstrata_types_TenantOperationStep;
let mut r_156: Tstd_Tuple2_5c75fa23;
if ((((t_143) >= (t_144)) as u8)) != 0 {
break 'l_L_145;
} else {
}
t_142 = r_138[__nm_ix(t_143)].clone();
{ let __nm_s = t_141.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_147: Tstd_Tuple2_5c75fa23;
let mut r_154: Tstd_Tuple2_5c75fa23;
t_147 = k_strata_kernel_operations_Run_step_4a55c8be_u(t_141.f_1, t_142.clone());
{ let __nm_s = t_147.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_149: Tstrata_types_Result_bf6b37d9;
t_149 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d();
r_154 = Tstd_Tuple2_5c75fa23 { f_0: t_149, f_1: t_147.f_1 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_150: Tstrata_types_DomainError;
let mut t_151: Arc<String>;
let mut t_152: Tstrata_types_DomainError;
let mut t_153: Tstrata_types_Result_bf6b37d9;
v_150 = __f0;
t_151 = k_strata_kernel_operations_step_id_655837f6(t_142);
t_152 = k_strata_kernel_operations_Run_refused_79d8c18d_u(t_147.f_1.clone(), t_151, v_150);
t_153 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_152)) };
r_154 = Tstd_Tuple2_5c75fa23 { f_0: t_153, f_1: t_147.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_156 = r_154;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
r_156 = t_141;
}
_ => {
__nm_trap();
}
}
}
t_141 = r_156;
t_143 = (t_143).wrapping_add(1u64);
}
x_157 = t_141;
{ let __nm_s = x_157.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_159: Tstrata_types_Result_bf6b37d9;
let mut t_160: Tstrata_types_Context;
let mut t_161: Tstrata_types_TenantOperationDef;
let mut t_162: Tstrata_types_TenantOperationId;
let mut t_163: Tstrata_types_PrincipalId;
let mut t_164: Arc<String>;
let mut t_165: Tstd_Set_a4e5261e;
let mut t_166: Tstd_Option_f8e46209;
let mut t_167: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_174: Arc<dyn Fn(Tstd_Tuple2_21f6e423) -> u8>;
let mut t_175: Tstd_Map_7ba94ddd;
let mut t_176: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_177: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_178: Tstd_Map_7ba94ddd;
let mut t_179: Tstrata_types_TenantState;
let mut t_180: Tstrata_types_Coverage;
let mut t_181: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_182: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_183: Arc<Vec<Tstrata_types_Check>>;
let mut t_184: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_185: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_186: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_187: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_188: Tstrata_kernel_operations_Run;
t_159 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d();
t_160 = x_157.f_1.f_0.clone();
t_161 = x_157.f_1.f_1.clone();
t_162 = x_157.f_1.f_2.clone();
t_163 = x_157.f_1.f_3.clone();
t_164 = x_157.f_1.f_4.clone();
t_165 = x_157.f_1.f_5.clone();
t_166 = x_157.f_1.f_6.clone();
t_167 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_174 = { let __c0 = a0.f_7; (Arc::new(move |_a0: Tstd_Tuple2_21f6e423| -> u8 { k_strata_kernel_operations_Run_branch_92dcbb42_u_l_168(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_21f6e423) -> u8>) };
t_175 = x_157.f_1.f_7.clone();
t_176 = k_std_map_entries_a322c2ae(t_175);
t_177 = k_std_array_filter_46c624f8_u(t_174, t_176);
t_178 = k_std_map_of_entries_2a251d8e_u(t_167, t_177);
t_179 = x_157.f_1.f_8.clone();
t_180 = x_157.f_1.f_9.clone();
t_181 = x_157.f_1.f_10.clone();
t_182 = x_157.f_1.f_11.clone();
t_183 = x_157.f_1.f_12.clone();
t_184 = x_157.f_1.f_13.clone();
t_185 = x_157.f_1.f_14.clone();
t_186 = x_157.f_1.f_15.clone();
t_187 = x_157.f_1.f_16;
t_188 = Tstrata_kernel_operations_Run { f_0: t_160, f_1: t_161, f_2: t_162, f_3: t_163, f_4: t_164, f_5: t_165, f_6: t_166, f_7: t_178, f_8: t_179, f_9: t_180, f_10: t_181, f_11: t_182, f_12: t_183, f_13: t_184, f_14: t_185, f_15: t_186, f_16: t_187 };
r_191 = Tstd_Tuple2_5c75fa23 { f_0: t_159, f_1: t_188 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_189: Tstrata_types_DomainError;
let mut t_190: Tstrata_types_Result_bf6b37d9;
v_189 = __f0;
t_190 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_189)) };
r_191 = Tstd_Tuple2_5c75fa23 { f_0: t_190, f_1: x_157.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_194 = r_191;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_192: Tstrata_types_DomainError;
let mut t_193: Tstrata_types_Result_bf6b37d9;
v_192 = __f0;
t_193 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_192)) };
r_194 = Tstd_Tuple2_5c75fa23 { f_0: t_193, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_194;
}

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351__nm_init() -> Arc<String> {
return Arc::new(String::from("step "));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351() -> Arc<String> { __nm_konst(17397881307409262572u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351", k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(9642221324724877126u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d", k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871__nm_init() -> Arc<String> {
return Arc::new(String::from(" tests "));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871() -> Arc<String> { __nm_konst(5028528373328359646u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871", k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k48c84dfa__nm_init() -> Arc<String> {
return Arc::new(String::from("unmatched"));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k48c84dfa() -> Arc<String> { __nm_konst(3376734439888948458u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k48c84dfa", k_strata_kernel_operations_Run_branch_92dcbb42_u_k48c84dfa__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995() -> Tstrata_types_ErrorKind { __nm_konst(13454888081740134094u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995", k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is "));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3() -> Arc<String> { __nm_konst(15487307575807755863u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3", k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k7f53df88__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k7f53df88() -> Arc<String> { __nm_konst(13032567478983006930u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k7f53df88", k_strata_kernel_operations_Run_branch_92dcbb42_u_k7f53df88__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k9fa5a7a8__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k9fa5a7a8() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(13545011931090981990u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k9fa5a7a8", k_strata_kernel_operations_Run_branch_92dcbb42_u_k9fa5a7a8__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(3683978017199405347u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111", k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad() -> Arc<String> { __nm_konst(12675317908350510303u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad", k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc() -> Arc<String> { __nm_konst(4491667580956219619u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc", k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052__nm_init() -> Arc<String> {
return Arc::new(String::from(".test"));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052() -> Arc<String> { __nm_konst(3884756776250638936u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052", k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1__nm_init() -> Arc<String> {
return Arc::new(String::from(", not a found record"));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1() -> Arc<String> { __nm_konst(3170279481403974892u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1", k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kdc80c420__nm_init() -> Arc<String> {
return Arc::new(String::from("matched"));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kdc80c420() -> Arc<String> { __nm_konst(4671703473887894526u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_kdc80c420", k_strata_kernel_operations_Run_branch_92dcbb42_u_kdc80c420__nm_init) }

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_l_168(mut cp_171: Tstd_Map_7ba94ddd, mut a0: Tstd_Tuple2_21f6e423) -> u8 {
let mut t_169: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_170: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_172: Arc<Vec<Arc<String>>>;
let mut t_173: Tstd_Set_284063f7;
t_169 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_170 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_172 = k_std_map_keys_28cb092c(cp_171);
t_173 = k_std_set_of_array_7ceb5b19_u(t_170, t_172);
return k_std_set_has_d3ea80de_u(t_169, t_173, a0.f_0);
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Expr, mut a4: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut x_0: Tstrata_types_Timestamp;
let mut x_1: Tstrata_types_Principal;
let mut x_2: Tstrata_kernel_rules_Lookup;
let mut x_3: Tstrata_types_TenantSchema;
let mut x_4: Tstd_Map_8000f1a8;
let mut x_5: Tstrata_types_Result_ead41353;
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_7: u8;
let mut r_151: Tstd_Tuple2_5c75fa23;
x_0 = a0.f_0.f_3.clone();
x_1 = a0.f_0.f_1.clone();
x_2 = k_strata_kernel_operations_Run_lookup_53ff18c6(a0.clone());
x_3 = a0.f_8.f_5.clone();
x_4 = x_3.f_1;
x_5 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(x_2.clone(), a2.clone());
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_map_has_603daa88_u(t_6, x_4, a2.clone());
if (t_7) != 0 {
r_151 = k_strata_kernel_operations_Run_find_493ed76d_u_o0(x_5, x_2, x_1, x_0, a0, a3, a1, a2, a4);
} else {
r_151 = k_strata_kernel_operations_Run_find_493ed76d_u_o4(a0, a1, a2);
}
return r_151;
}

fn k_strata_kernel_operations_Run_find_493ed76d_u_k07358f7d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k07358f7d() -> Tstrata_types_ErrorKind { __nm_konst(931569340141408896u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k07358f7d", k_strata_kernel_operations_Run_find_493ed76d_u_k07358f7d__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k10362183__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k10362183() -> Tstrata_types_Value { __nm_konst(2675029342180287052u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k10362183", k_strata_kernel_operations_Run_find_493ed76d_u_k10362183__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k12be726b__nm_init() -> Arc<String> {
return Arc::new(String::from("no "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k12be726b() -> Arc<String> { __nm_konst(14384695879419387935u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k12be726b", k_strata_kernel_operations_Run_find_493ed76d_u_k12be726b__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k14e455ce__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k14e455ce() -> Tstrata_types_ErrorKind { __nm_konst(2924187714786460751u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k14e455ce", k_strata_kernel_operations_Run_find_493ed76d_u_k14e455ce__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k1b34b632__nm_init() -> Arc<String> {
return Arc::new(String::from(" matches "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k1b34b632() -> Arc<String> { __nm_konst(6845665126038172141u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k1b34b632", k_strata_kernel_operations_Run_find_493ed76d_u_k1b34b632__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k1e213941__nm_init() -> Arc<String> {
return Arc::new(String::from(".predicate"));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k1e213941() -> Arc<String> { __nm_konst(6535125190634172857u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k1e213941", k_strata_kernel_operations_Run_find_493ed76d_u_k1e213941__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k2f1ee6f6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k2f1ee6f6() -> Tstrata_types_ErrorKind { __nm_konst(12185074841566023616u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k2f1ee6f6", k_strata_kernel_operations_Run_find_493ed76d_u_k2f1ee6f6__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k3278faaf__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k3278faaf() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(2320956481530894567u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k3278faaf", k_strata_kernel_operations_Run_find_493ed76d_u_k3278faaf__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d() -> Arc<String> { __nm_konst(6152452555326361677u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d", k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k3d58a02a__nm_init() -> Tstrata_types_Result_ef3e8f43 {
let mut t_0: Arc<Vec<Tstrata_types_RecordId>>;
t_0 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
return Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(t_0)) };
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k3d58a02a() -> Tstrata_types_Result_ef3e8f43 { __nm_konst(10204315047852418285u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k3d58a02a", k_strata_kernel_operations_Run_find_493ed76d_u_k3d58a02a__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae() -> Arc<String> { __nm_konst(4387284882763528225u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae", k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k6eb851e4__nm_init() -> Arc<String> {
return Arc::new(String::from(".predicate: "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k6eb851e4() -> Arc<String> { __nm_konst(16696312325456724794u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k6eb851e4", k_strata_kernel_operations_Run_find_493ed76d_u_k6eb851e4__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k7077cef5__nm_init() -> Arc<String> {
return Arc::new(String::from(" records match step "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k7077cef5() -> Arc<String> { __nm_konst(18020223133890507010u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k7077cef5", k_strata_kernel_operations_Run_find_493ed76d_u_k7077cef5__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k75f96d57__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k75f96d57() -> Arc<String> { __nm_konst(16183447834260515926u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k75f96d57", k_strata_kernel_operations_Run_find_493ed76d_u_k75f96d57__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k91be2a11__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k91be2a11() -> Arc<String> { __nm_konst(13634828013082519379u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k91be2a11", k_strata_kernel_operations_Run_find_493ed76d_u_k91be2a11__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_kb609b6d8__nm_init() -> Arc<String> {
return Arc::new(String::from(", where at most one may"));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_kb609b6d8() -> Arc<String> { __nm_konst(12715644028706640361u64, "k_strata_kernel_operations_Run_find_493ed76d_u_kb609b6d8", k_strata_kernel_operations_Run_find_493ed76d_u_kb609b6d8__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_kc44447bf__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_kc44447bf() -> Arc<String> { __nm_konst(15528891596325360420u64, "k_strata_kernel_operations_Run_find_493ed76d_u_kc44447bf", k_strata_kernel_operations_Run_find_493ed76d_u_kc44447bf__nm_init) }

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_o0(mut x_5: Tstrata_types_Result_ead41353, mut x_2: Tstrata_kernel_rules_Lookup, mut x_1: Tstrata_types_Principal, mut x_0: Tstrata_types_Timestamp, mut a0: Tstrata_kernel_operations_Run, mut a3: Tstrata_types_Expr, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a4: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut r_139: Tstd_Tuple2_5c75fa23;
let mut r_151: Tstd_Tuple2_5c75fa23;
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_8: Arc<Vec<Tstrata_types_Record>>;
v_8 = __f0;
r_139 = k_strata_kernel_operations_Run_find_493ed76d_u_o1(v_8, x_2, x_1, x_0, a0, a3, a1, a2, a4);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_137: Tstrata_types_DomainError;
let mut t_138: Tstrata_types_Result_bf6b37d9;
v_137 = __f0;
t_138 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_137)) };
r_139 = Tstd_Tuple2_5c75fa23 { f_0: t_138, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_151 = r_139;
return r_151;
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_o1(mut v_8: Arc<Vec<Tstrata_types_Record>>, mut x_2: Tstrata_kernel_rules_Lookup, mut x_1: Tstrata_types_Principal, mut x_0: Tstrata_types_Timestamp, mut a0: Tstrata_kernel_operations_Run, mut a3: Tstrata_types_Expr, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a4: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut t_9: Tstrata_types_Result_ef3e8f43;
let mut t_10: Tstrata_types_Result_ef3e8f43;
let mut t_12: u64;
let mut t_13: u64;
let mut r_136: Tstd_Tuple2_5c75fa23;
let mut r_139: Tstd_Tuple2_5c75fa23;
t_9 = k_strata_kernel_operations_Run_find_493ed76d_u_k3d58a02a();
t_10 = t_9;
t_12 = 0u64;
t_13 = (v_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.operations.Run.find");
let mut t_11: Tstrata_types_Record;
let mut r_57: Tstrata_types_Result_ef3e8f43;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = v_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ef3e8f43::C0(__f0) => {
let mut v_15: Arc<Vec<Tstrata_types_RecordId>>;
v_15 = __f0.clone();
r_57 = k_strata_kernel_operations_Run_find_493ed76d_u_o2(x_2.clone(), x_1.clone(), t_11, x_0.clone(), a0.clone(), a3.clone(), v_15, a1.clone());
}
__nm_Tstrata_types_Result_ef3e8f43::C1(__f0) => {
r_57 = t_10;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_57;
t_12 = (t_12).wrapping_add(1u64);
}
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ef3e8f43::C0(__f0) => {
let mut v_58: Arc<Vec<Tstrata_types_RecordId>>;
v_58 = __f0;
r_136 = k_strata_kernel_operations_Run_find_493ed76d_u_o3(v_58, a0, a1, a2, a4);
}
__nm_Tstrata_types_Result_ef3e8f43::C1(__f0) => {
let mut v_134: Tstrata_types_DomainError;
let mut t_135: Tstrata_types_Result_bf6b37d9;
v_134 = __f0;
t_135 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_134)) };
r_136 = Tstd_Tuple2_5c75fa23 { f_0: t_135, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_139 = r_136;
return r_139;
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_o2(mut x_2: Tstrata_kernel_rules_Lookup, mut x_1: Tstrata_types_Principal, mut t_11: Tstrata_types_Record, mut x_0: Tstrata_types_Timestamp, mut a0: Tstrata_kernel_operations_Run, mut a3: Tstrata_types_Expr, mut v_15: Arc<Vec<Tstrata_types_RecordId>>, mut a1: Arc<String>) -> Tstrata_types_Result_ef3e8f43 {
let mut t_16: Tstrata_types_Result_c4a3b3f7;
let mut r_55: Tstrata_types_Result_ef3e8f43;
let mut r_57: Tstrata_types_Result_ef3e8f43;
t_16 = k_strata_kernel_read_visible_in_a16c2a52_u(x_2.clone(), x_1.clone(), t_11.clone(), x_0.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_17: u8;
let mut r_53: Tstrata_types_Result_ef3e8f43;
v_17 = __f0;
if (v_17) != 0 {
let mut t_18: Tstd_Option_f8e46209;
let mut t_19: Tstd_Option_f8e46209;
let mut t_20: Tstd_Option_f8e46209;
let mut t_21: Tstd_Option_af2ab5ca;
let mut t_22: Tstrata_kernel_expr_Env;
let mut t_23: Tstrata_types_Result_f9bc265d;
let mut r_52: Tstrata_types_Result_ef3e8f43;
t_18 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_19 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_20 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_21 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(x_2.clone())) };
t_22 = Tstrata_kernel_expr_Env { f_0: t_18, f_1: t_19, f_2: t_20, f_3: a0.f_7.clone(), f_4: x_0.clone(), f_5: x_1.clone(), f_6: a0.f_5.clone(), f_7: t_21 };
t_23 = k_strata_kernel_expr_holds_7b3c8b1f_u(a3.clone(), t_22);
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_24: u8;
let mut r_26: Tstrata_types_Result_ef3e8f43;
v_24 = __f0;
if (v_24) != 0 {
let mut t_25: Arc<Vec<Tstrata_types_RecordId>>;
t_25 = { let mut __t = v_15; let __v = t_11.f_0; __nm_push("strata.kernel.operations.Run.find", &mut __t, __v); __t };
r_26 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(t_25)) };
} else {
r_26 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(v_15)) };
}
r_52 = r_26;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_27: Tstrata_types_EvalError;
let mut t_28: Tstd_Option_f8e46209;
let mut t_29: Tstd_Option_f8e46209;
let mut t_30: Tstd_Option_f8e46209;
let mut t_31: Tstd_Option_af2ab5ca;
let mut t_32: Tstrata_kernel_expr_Env;
let mut t_33: Tstd_Option_6699705b;
let mut r_51: Tstrata_types_DomainError;
v_27 = __f0;
t_28 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_29 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_30 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11)) };
t_31 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(x_2)) };
t_32 = Tstrata_kernel_expr_Env { f_0: t_28, f_1: t_29, f_2: t_30, f_3: a0.f_7.clone(), f_4: x_0, f_5: x_1, f_6: a0.f_5.clone(), f_7: t_31 };
t_33 = k_strata_kernel_rules_missing_error_4c4b271b_u(a3.clone(), t_32);
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_34: Tstrata_types_ErrorKind;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
t_34 = k_strata_kernel_operations_Run_find_493ed76d_u_k2f1ee6f6();
t_35 = k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae();
t_36 = a0.f_2.f_0.clone();
t_37 = k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d();
t_38 = k_strata_kernel_operations_Run_find_493ed76d_u_k1e213941();
t_39 = __nm_cat(a1.clone(), &*{t_38});
t_40 = __nm_cat(t_37, &*{t_39});
t_41 = __nm_cat(t_36, &*{t_40});
t_42 = __nm_cat(t_35, &*{t_41});
t_43 = k_strata_kernel_operations_Run_find_493ed76d_u_k6eb851e4();
t_44 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(a3);
t_45 = k_strata_kernel_operations_Run_find_493ed76d_u_k91be2a11();
t_46 = __nm_cat(t_45, &*{v_27.f_0});
t_47 = __nm_cat(t_44, &*{t_46});
t_48 = __nm_cat(t_43, &*{t_47});
t_49 = __nm_cat(a1, &*{t_48});
r_51 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_34, t_42, t_49);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_50: Tstrata_types_DomainError;
v_50 = __f0;
r_51 = v_50;
}
_ => {
__nm_trap();
}
}
}
r_52 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C1(r_51)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
} else {
r_53 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(v_15)) };
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_54: Tstrata_types_DomainError;
v_54 = __f0;
r_55 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C1(v_54)) };
}
_ => {
__nm_trap();
}
}
}
r_57 = r_55;
return r_57;
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_o3(mut v_58: Arc<Vec<Tstrata_types_RecordId>>, mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a4: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut t_59: Big;
let mut t_60: Big;
let mut t_61: u8;
let mut r_133: Tstd_Tuple2_5c75fa23;
let mut r_136: Tstd_Tuple2_5c75fa23;
t_59 = __nm_bofu((((v_58.len() as u64)) as u128));
t_60 = Big::S(0i64);
t_61 = __nm_beq(t_59, t_60);
if (t_61) != 0 {
let mut t_62: Tstrata_types_Result_bf6b37d9;
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_64: Tstrata_types_Value;
let mut t_65: Tstd_Map_7ba94ddd;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Tstrata_types_Check;
let mut t_78: Arc<Vec<Tstrata_types_Check>>;
let mut t_79: Tstrata_kernel_operations_Run;
t_62 = k_strata_kernel_operations_Run_find_493ed76d_u_k3278faaf();
t_63 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_operations_Run_find_493ed76d_u_k10362183();
t_65 = k_std_map_insert_6f72ce72_u(t_63, a0.f_7, a1.clone(), t_64);
t_66 = k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae();
t_67 = a0.f_2.f_0.clone();
t_68 = k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d();
t_69 = __nm_cat(t_68, &*{a1.clone()});
t_70 = __nm_cat(t_67, &*{t_69});
t_71 = __nm_cat(t_66, &*{t_70});
t_72 = k_strata_kernel_operations_Run_find_493ed76d_u_k12be726b();
t_73 = k_strata_kernel_operations_Run_find_493ed76d_u_k1b34b632();
t_74 = __nm_cat(t_73, &*{a1});
t_75 = __nm_cat(a2.f_0, &*{t_74});
t_76 = __nm_cat(t_72, &*{t_75});
t_77 = Tstrata_types_Check { f_0: t_71, f_1: 1u8, f_2: t_76 };
t_78 = { let mut __t = a0.f_12; let __v = t_77; __nm_push("strata.kernel.operations.Run.find", &mut __t, __v); __t };
t_79 = Tstrata_kernel_operations_Run { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: t_65, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: t_78, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16 };
r_133 = Tstd_Tuple2_5c75fa23 { f_0: t_62, f_1: t_79 };
} else {
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: u8;
let mut r_132: Tstd_Tuple2_5c75fa23;
t_80 = __nm_bofu((((v_58.len() as u64)) as u128));
t_81 = Big::S(1i64);
t_82 = __nm_beq(t_80, t_81);
if (t_82) != 0 {
let mut t_83: Tstrata_types_Result_bf6b37d9;
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_85: Big;
let mut t_86: Big;
let mut t_87: Tstrata_types_RecordId;
let mut t_88: Tstrata_types_Value;
let mut t_89: Tstd_Map_7ba94ddd;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Big;
let mut t_98: Big;
let mut t_99: Tstrata_types_RecordId;
let mut t_100: Big;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Tstrata_types_Check;
let mut t_108: Arc<Vec<Tstrata_types_Check>>;
let mut t_109: Tstrata_kernel_operations_Run;
t_83 = k_strata_kernel_operations_Run_find_493ed76d_u_k3278faaf();
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = Big::S(0i64);
t_86 = __nm_bofu((((v_58.len() as u64)) as u128));
if (((__nm_blt(t_85.clone(), Big::S(0i64))) | (__nm_ble(t_86, t_85.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.find", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_87 = v_58[__nm_ix(((__nm_btos(t_85)) as u64))].clone();
t_88 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_87)) };
t_89 = k_std_map_insert_6f72ce72_u(t_84, a0.f_7, a1.clone(), t_88);
t_90 = k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae();
t_91 = a0.f_2.f_0.clone();
t_92 = k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d();
t_93 = __nm_cat(t_92, &*{a1.clone()});
t_94 = __nm_cat(t_91, &*{t_93});
t_95 = __nm_cat(t_90, &*{t_94});
t_96 = k_strata_kernel_operations_Run_find_493ed76d_u_k75f96d57();
t_97 = Big::S(0i64);
t_98 = __nm_bofu((((v_58.len() as u64)) as u128));
if (((__nm_blt(t_97.clone(), Big::S(0i64))) | (__nm_ble(t_98, t_97.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.find", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_99 = {v_58}[__nm_ix(((__nm_btos(t_97)) as u64))].clone();
t_100 = __nm_bofu(((t_99.f_0) as u128));
t_101 = __nm_bdec(t_100);
t_102 = k_strata_kernel_operations_Run_find_493ed76d_u_k1b34b632();
t_103 = __nm_cat(t_102, &*{a1});
t_104 = __nm_cat(t_101, &*{t_103});
t_105 = __nm_cat(t_96, &*{t_104});
t_106 = __nm_cat(a2.f_0, &*{t_105});
t_107 = Tstrata_types_Check { f_0: t_95, f_1: 1u8, f_2: t_106 };
t_108 = { let mut __t = a0.f_12; let __v = t_107; __nm_push("strata.kernel.operations.Run.find", &mut __t, __v); __t };
t_109 = Tstrata_kernel_operations_Run { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: t_89, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: t_108, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16 };
r_132 = Tstd_Tuple2_5c75fa23 { f_0: t_83, f_1: t_109 };
} else {
let mut t_110: Tstrata_types_ErrorKind;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Big;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Tstrata_types_DomainError;
let mut t_131: Tstrata_types_Result_bf6b37d9;
t_110 = k_strata_kernel_operations_Run_find_493ed76d_u_k07358f7d();
t_111 = k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae();
t_112 = a0.f_2.f_0.clone();
t_113 = k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d();
t_114 = __nm_cat(t_113, &*{a1.clone()});
t_115 = __nm_cat(t_112, &*{t_114});
t_116 = __nm_cat(t_111, &*{t_115});
t_117 = k_strata_kernel_operations_Run_find_493ed76d_u_k91be2a11();
t_118 = __nm_bofu(((({v_58}.len() as u64)) as u128));
t_119 = __nm_bdec(t_118);
t_120 = k_strata_kernel_operations_Run_find_493ed76d_u_k75f96d57();
t_121 = k_strata_kernel_operations_Run_find_493ed76d_u_k7077cef5();
t_122 = k_strata_kernel_operations_Run_find_493ed76d_u_kb609b6d8();
t_123 = __nm_cat(a1, &*{t_122});
t_124 = __nm_cat(t_121, &*{t_123});
t_125 = __nm_cat(a2.f_0, &*{t_124});
t_126 = __nm_cat(t_120, &*{t_125});
t_127 = __nm_cat(t_119, &*{t_126});
t_128 = __nm_cat(t_117, &*{t_127});
t_129 = __nm_cat(a4, &*{t_128});
t_130 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_110, t_116, t_129);
t_131 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_130)) };
r_132 = Tstd_Tuple2_5c75fa23 { f_0: t_131, f_1: a0 };
}
r_133 = r_132;
}
r_136 = r_133;
return r_136;
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_o4(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_5c75fa23 {
let mut t_140: Tstrata_types_ErrorKind;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Tstrata_types_DomainError;
let mut t_150: Tstrata_types_Result_bf6b37d9;
let mut r_151: Tstd_Tuple2_5c75fa23;
t_140 = k_strata_kernel_operations_Run_find_493ed76d_u_k14e455ce();
t_141 = k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae();
t_142 = a0.f_2.f_0.clone();
t_143 = k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d();
t_144 = __nm_cat(t_143, &*{a1});
t_145 = __nm_cat(t_142, &*{t_144});
t_146 = __nm_cat(t_141, &*{t_145});
t_147 = k_strata_kernel_operations_Run_find_493ed76d_u_kc44447bf();
t_148 = __nm_cat(t_147, &*{a2.f_0});
t_149 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_140, t_146, t_148);
t_150 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_149)) };
r_151 = Tstd_Tuple2_5c75fa23 { f_0: t_150, f_1: a0 };
return r_151;
}

pub fn k_strata_kernel_operations_Run_finish_8c83633b_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_TenantState) -> Tstrata_types_TransitionResult {
let mut x_0: u64;
let mut t_1: Big;
let mut t_2: u64;
let mut t_3: u64;
let mut x_4: Tstrata_types_StateRevision;
let mut t_5: Big;
let mut t_6: u64;
let mut x_7: u64;
let mut t_8: Big;
let mut t_21: Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent>;
let mut x_22: Arc<Vec<Tstrata_types_DomainEvent>>;
let mut t_24: Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect>;
let mut t_25: Arc<Vec<Tstrata_types_Effect>>;
let mut t_26: u64;
let mut t_27: u64;
let mut x_29: Arc<Vec<Tstrata_types_Effect>>;
let mut t_30: Tstd_Option_41bef1c5;
let mut t_31: u64;
let mut t_32: Big;
let mut t_33: u64;
let mut t_34: u64;
let mut x_35: Tstrata_types_StateDelta;
let mut t_36: Tstrata_types_Output;
x_0 = a1.f_2.f_0.clone();
t_1 = Big::S(1i64);
if (((__nm_blt(t_1.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_1.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_2 = ((__nm_btos(t_1)) as u64);
t_3 = (x_0).wrapping_add(t_2);
x_4 = Tstrata_types_StateRevision { f_0: t_3 };
t_5 = Big::S(1i64);
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_5.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_6 = ((__nm_btos(t_5)) as u64);
x_7 = (a1.f_4.clone()).wrapping_add(t_6);
t_8 = __nm_bofu((((a0.f_11.len() as u64)) as u128));
t_21 = { let __c0 = a1.f_0.clone(); let __c1 = x_7; let __c2 = x_4.clone(); let __c3 = a0.f_0.f_3.clone(); let __c4 = a0.f_0.f_1.clone(); let __c5 = a0.f_0.f_4.clone(); let __c6 = a0.f_11; (Arc::new(move |_a0: Big| -> Tstrata_types_DomainEvent { k_strata_kernel_operations_Run_finish_8c83633b_u_l_9(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent>) };
x_22 = k_std_array_tabulate_baa081a8_u(t_8, t_21);
t_24 = { (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstrata_types_Effect { k_strata_kernel_operations_Run_finish_8c83633b_u_l_23(_a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect>) };
t_25 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_26 = 0u64;
t_27 = (x_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.operations.Run.finish");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
{ let __v = (&*(t_24.clone()))(x_22[__nm_ix(t_26)].clone()); __nm_push("strata.kernel.operations.Run.finish", &mut t_25, __v); }
t_26 = (t_26).wrapping_add(1u64);
}
x_29 = t_25;
t_30 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(a1.f_2)) };
t_31 = a0.f_8.f_3;
t_32 = __nm_bofu((((x_22.len() as u64)) as u128));
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_32.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_33 = ((__nm_btos(t_32)) as u64);
t_34 = (a1.f_4).wrapping_add(t_33);
x_35 = Tstrata_types_StateDelta { f_0: a1.f_0, f_1: t_30, f_2: x_4, f_3: t_31, f_4: t_34, f_5: a0.f_10 };
t_36 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C8(a0.f_2, a0.f_13, a0.f_14, a0.f_15, a0.f_16)) };
return Tstrata_types_TransitionResult { f_0: x_35, f_1: x_22, f_2: x_29, f_3: a0.f_12, f_4: t_36 };
}

pub fn k_strata_kernel_operations_Run_finish_8c83633b_u_l_23(mut a0: Tstrata_types_DomainEvent) -> Tstrata_types_Effect {
return Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C0(a0.f_1)) };
}

pub fn k_strata_kernel_operations_Run_finish_8c83633b_u_l_9(mut cp_10: Tstrata_types_TenantId, mut cp_11: u64, mut cp_14: Tstrata_types_StateRevision, mut cp_15: Tstrata_types_Timestamp, mut cp_16: Tstrata_types_Principal, mut cp_17: Arc<String>, mut cp_18: Arc<Vec<Tstrata_types_EventBody>>, mut a0: Big) -> Tstrata_types_DomainEvent {
let mut t_12: u64;
let mut t_13: u64;
let mut t_19: Big;
let mut t_20: Tstrata_types_EventBody;
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), a0.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_12 = ((__nm_btos(a0.clone())) as u64);
t_13 = (cp_11).wrapping_add(t_12);
t_19 = __nm_bofu((((cp_18.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_19, a0.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_20 = {cp_18}[__nm_ix(((__nm_btos(a0)) as u64))].clone();
return Tstrata_types_DomainEvent { f_0: cp_10, f_1: t_13, f_2: cp_14, f_3: cp_15, f_4: cp_16, f_5: cp_17, f_6: t_20 };
}

pub fn k_strata_kernel_operations_Run_holds_68773a95_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_c4a3b3f7 {
let mut x_0: Tstrata_types_Timestamp;
let mut x_1: Tstrata_types_Principal;
let mut x_2: Tstrata_kernel_rules_Lookup;
let mut t_3: Tstd_Option_af2ab5ca;
let mut x_4: Tstrata_kernel_expr_Env;
let mut x_5: Tstrata_types_Result_f9bc265d;
let mut r_26: Tstrata_types_Result_c4a3b3f7;
x_0 = a0.f_0.f_3.clone();
x_1 = a0.f_0.f_1.clone();
x_2 = k_strata_kernel_operations_Run_lookup_53ff18c6(a0.clone());
t_3 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(x_2)) };
x_4 = Tstrata_kernel_expr_Env { f_0: a0.f_6.clone(), f_1: a0.f_6.clone(), f_2: a0.f_6.clone(), f_3: a0.f_7.clone(), f_4: x_0, f_5: x_1, f_6: a0.f_5.clone(), f_7: t_3 };
x_5 = k_strata_kernel_expr_holds_7b3c8b1f_u(a2.clone(), x_4.clone());
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_6: u8;
v_6 = __f0;
r_26 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(v_6)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_7: Tstrata_types_EvalError;
let mut t_8: Tstd_Option_6699705b;
let mut r_25: Tstrata_types_Result_c4a3b3f7;
v_7 = __f0;
t_8 = k_strata_kernel_rules_missing_error_4c4b271b_u(a2.clone(), x_4);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_9: Tstrata_types_ErrorKind;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Tstrata_types_DomainError;
t_9 = k_strata_kernel_operations_Run_holds_68773a95_u_kf7a817e7();
t_10 = k_strata_kernel_operations_Run_holds_68773a95_u_k327375ab();
t_11 = a0.f_2.f_0.clone();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_operations_Run_holds_68773a95_u_k016eaf22();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = __nm_cat(t_14, &*{a1.clone()});
t_16 = k_strata_kernel_operations_Run_holds_68773a95_u_k359ef3c2();
t_17 = __nm_cat(a1, &*{t_16});
t_18 = k_strata_fn_lang_print_cf1bc3af(a2);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_operations_Run_holds_68773a95_u_k359ef3c2();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = __nm_cat(t_21, &*{v_7.f_0});
t_23 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_9, t_15, t_22);
r_25 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_23)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_24: Tstrata_types_DomainError;
v_24 = __f0;
r_25 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_24)) };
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
return r_26;
}

fn k_strata_kernel_operations_Run_holds_68773a95_u_k016eaf22__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_holds_68773a95_u_k016eaf22() -> Arc<String> { __nm_konst(13249255680980772820u64, "k_strata_kernel_operations_Run_holds_68773a95_u_k016eaf22", k_strata_kernel_operations_Run_holds_68773a95_u_k016eaf22__nm_init) }

fn k_strata_kernel_operations_Run_holds_68773a95_u_k327375ab__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_holds_68773a95_u_k327375ab() -> Arc<String> { __nm_konst(12975486593993573981u64, "k_strata_kernel_operations_Run_holds_68773a95_u_k327375ab", k_strata_kernel_operations_Run_holds_68773a95_u_k327375ab__nm_init) }

fn k_strata_kernel_operations_Run_holds_68773a95_u_k359ef3c2__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_operations_Run_holds_68773a95_u_k359ef3c2() -> Arc<String> { __nm_konst(12352740308610941023u64, "k_strata_kernel_operations_Run_holds_68773a95_u_k359ef3c2", k_strata_kernel_operations_Run_holds_68773a95_u_k359ef3c2__nm_init) }

fn k_strata_kernel_operations_Run_holds_68773a95_u_kf7a817e7__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_operations_Run_holds_68773a95_u_kf7a817e7() -> Tstrata_types_ErrorKind { __nm_konst(2809636850107897452u64, "k_strata_kernel_operations_Run_holds_68773a95_u_kf7a817e7", k_strata_kernel_operations_Run_holds_68773a95_u_kf7a817e7__nm_init) }

pub fn k_strata_kernel_operations_Run_refused_79d8c18d_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_DomainError) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: u8;
let mut r_20: Tstrata_types_DomainError;
t_0 = k_strata_kernel_operations_Run_refused_79d8c18d_u_kb1cdaed7();
t_1 = k_strata_types_ErrorKind_eq_2f326402_u(a2.f_0.clone(), t_0);
if (t_1) != 0 {
r_20 = a2;
} else {
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_5: Arc<Vec<Tstrata_types_Check>>;
let mut x_6: Arc<Vec<Tstrata_types_Check>>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_Check;
let mut t_19: Arc<Vec<Tstrata_types_Check>>;
t_2 = __nm_bofu((((a2.f_2.len() as u64)) as u128));
t_3 = Big::S(0i64);
t_4 = __nm_beq(t_2, t_3);
if (t_4) != 0 {
r_5 = a0.f_12;
} else {
r_5 = a2.f_2;
}
x_6 = r_5;
t_7 = k_strata_kernel_operations_Run_refused_79d8c18d_u_k87bd17c2();
t_8 = __nm_cat(t_7, &*{a1.clone()});
t_9 = k_strata_kernel_operations_Run_refused_79d8c18d_u_k3718560e();
t_10 = __nm_cat(t_9, &*{a2.f_1.clone()});
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_operations_Run_refused_79d8c18d_u_ke6fe27c6();
t_13 = a0.f_2.f_0;
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_operations_Run_refused_79d8c18d_u_ke583c674();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(t_16, &*{a1});
t_18 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_17, a2.f_1);
t_19 = { let mut __t = x_6; let __v = t_18; __nm_push("strata.kernel.operations.Run.refused", &mut __t, __v); __t };
r_20 = Tstrata_types_DomainError { f_0: a2.f_0, f_1: t_11, f_2: t_19, f_3: a2.f_3 };
}
return r_20;
}

fn k_strata_kernel_operations_Run_refused_79d8c18d_u_k3718560e__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_operations_Run_refused_79d8c18d_u_k3718560e() -> Arc<String> { __nm_konst(8499153633276705843u64, "k_strata_kernel_operations_Run_refused_79d8c18d_u_k3718560e", k_strata_kernel_operations_Run_refused_79d8c18d_u_k3718560e__nm_init) }

fn k_strata_kernel_operations_Run_refused_79d8c18d_u_k87bd17c2__nm_init() -> Arc<String> {
return Arc::new(String::from("step "));
}

pub fn k_strata_kernel_operations_Run_refused_79d8c18d_u_k87bd17c2() -> Arc<String> { __nm_konst(3692902282593600049u64, "k_strata_kernel_operations_Run_refused_79d8c18d_u_k87bd17c2", k_strata_kernel_operations_Run_refused_79d8c18d_u_k87bd17c2__nm_init) }

fn k_strata_kernel_operations_Run_refused_79d8c18d_u_kb1cdaed7__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
}

pub fn k_strata_kernel_operations_Run_refused_79d8c18d_u_kb1cdaed7() -> Tstrata_types_ErrorKind { __nm_konst(13666310170503557488u64, "k_strata_kernel_operations_Run_refused_79d8c18d_u_kb1cdaed7", k_strata_kernel_operations_Run_refused_79d8c18d_u_kb1cdaed7__nm_init) }

fn k_strata_kernel_operations_Run_refused_79d8c18d_u_ke583c674__nm_init() -> Arc<String> {
return Arc::new(String::from(":step:"));
}

pub fn k_strata_kernel_operations_Run_refused_79d8c18d_u_ke583c674() -> Arc<String> { __nm_konst(13623831523140319680u64, "k_strata_kernel_operations_Run_refused_79d8c18d_u_ke583c674", k_strata_kernel_operations_Run_refused_79d8c18d_u_ke583c674__nm_init) }

fn k_strata_kernel_operations_Run_refused_79d8c18d_u_ke6fe27c6__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_refused_79d8c18d_u_ke6fe27c6() -> Arc<String> { __nm_konst(8432739852119729371u64, "k_strata_kernel_operations_Run_refused_79d8c18d_u_ke6fe27c6", k_strata_kernel_operations_Run_refused_79d8c18d_u_ke6fe27c6__nm_init) }

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Tstrata_types_Expr, mut a4: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_2: Tstd_Option_3580dc77;
let mut t_3: Tstd_Option_3580dc77;
let mut t_5: u64;
let mut t_6: u64;
let mut r_117: Tstd_Tuple2_5c75fa23;
t_0 = a0.f_1.f_6.clone();
t_1 = k_strata_kernel_definitions_all_steps_a0492d2e(t_0);
t_2 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.operations.Run.reverse_transaction");
let mut t_4: Tstrata_types_TenantOperationStep;
let mut r_53: Tstd_Option_3580dc77;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3580dc77::C0 => {
let mut r_51: Tstd_Option_3580dc77;
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_29: Arc<String>;
let mut v_30: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
let mut t_33: u8;
let mut r_34: Tstd_Option_3580dc77;
v_29 = __f0;
v_30 = __f1;
t_33 = k_std_eq_str_3d2bf7a2_u(v_29, a2.clone());
if (t_33) != 0 {
r_34 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C1(v_30)) };
} else {
r_34 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
r_51 = r_34;
}
_ => {
r_51 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
}
}
r_53 = r_51;
}
__nm_Tstd_Option_3580dc77::C1(__f0) => {
r_53 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_53;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3580dc77::C0 => {
let mut t_54: Tstrata_types_ErrorKind;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Tstrata_types_DomainError;
let mut t_71: Tstrata_types_Result_bf6b37d9;
t_54 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_ka30b7db4();
t_55 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k4ee51912();
t_56 = a0.f_2.f_0.clone();
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k01e1167a();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = __nm_cat(t_59, &*{a1.clone()});
t_61 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k11733405();
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k14d3b517();
t_64 = __nm_cat(t_63, &*{a1});
t_65 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k3bc96e5e();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = __nm_cat(t_66, &*{a2});
t_68 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kd414b741();
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_54, t_62, t_69);
t_71 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_70)) };
r_117 = Tstd_Tuple2_5c75fa23 { f_0: t_71, f_1: a0 };
}
__nm_Tstd_Option_3580dc77::C1(__f0) => {
let mut v_72: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
let mut t_73: Tstrata_types_Result_e830d00b;
let mut r_116: Tstd_Tuple2_5c75fa23;
v_72 = __f0;
t_73 = k_strata_kernel_operations_Run_reference_t_44b88126_u(a0.clone(), a1.clone(), a3);
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_74: Arc<String>;
let mut t_75: Tstrata_types_Result_32aef005;
let mut t_76: Tstrata_types_Result_32aef005;
let mut t_78: u64;
let mut t_79: u64;
let mut r_113: Tstd_Tuple2_5c75fa23;
v_74 = __f0;
t_75 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k8f1f6bcf();
t_76 = t_75;
t_78 = 0u64;
t_79 = (v_72.len() as u64);
'l_L_80: loop {
__nm_tick("strata.kernel.operations.Run.reverse_transaction");
let mut t_77: Tstrata_types_TenantOperationLeg;
let mut r_96: Tstrata_types_Result_32aef005;
if ((((t_78) >= (t_79)) as u8)) != 0 {
break 'l_L_80;
} else {
}
t_77 = v_72[__nm_ix(t_78)].clone();
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_32aef005::C0(__f0) => {
let mut v_81: Arc<Vec<Tstrata_types_LedgerLeg>>;
let mut t_82: Tstrata_types_Result_3847f1f4;
let mut r_94: Tstrata_types_Result_32aef005;
v_81 = __f0;
t_82 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u(a0.clone(), a1.clone(), t_77.f_0);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3847f1f4::C0(__f0) => {
let mut v_83: Tstrata_types_LedgerOwner;
let mut t_84: Tstrata_types_Result_3b9ac4ba;
let mut r_92: Tstrata_types_Result_32aef005;
v_83 = __f0;
t_84 = k_strata_kernel_operations_Run_posting_sco_c0767987_u(a0.clone(), a1.clone(), t_77.f_2);
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3b9ac4ba::C0(__f0) => {
let mut v_85: Tstd_Option_19a690c6;
let mut t_86: Big;
let mut t_87: i64;
let mut t_88: Tstrata_types_LedgerAmount;
let mut t_89: Tstrata_types_LedgerLeg;
let mut t_90: Arc<Vec<Tstrata_types_LedgerLeg>>;
v_85 = __f0;
t_86 = Big::S(0i64);
if (((__nm_blt(t_86.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_86.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.reverse_transaction", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_87 = ((__nm_btos(t_86)) as i64);
t_88 = Tstrata_types_LedgerAmount { f_0: t_87 };
t_89 = Tstrata_types_LedgerLeg { f_0: v_83, f_1: t_77.f_1, f_2: t_88, f_3: v_85 };
t_90 = { let mut __t = v_81; let __v = t_89; __nm_push("strata.kernel.operations.Run.reverse_transaction", &mut __t, __v); __t };
r_92 = Tstrata_types_Result_32aef005 { v: Arc::new(__nm_Tstrata_types_Result_32aef005::C0(t_90)) };
}
__nm_Tstrata_types_Result_3b9ac4ba::C1(__f0) => {
let mut v_91: Tstrata_types_DomainError;
v_91 = __f0;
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
let mut v_93: Tstrata_types_DomainError;
v_93 = __f0;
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
let mut v_95: Tstrata_types_DomainError;
v_95 = __f0;
r_96 = Tstrata_types_Result_32aef005 { v: Arc::new(__nm_Tstrata_types_Result_32aef005::C1(v_95)) };
}
_ => {
__nm_trap();
}
}
}
t_76 = r_96;
t_78 = (t_78).wrapping_add(1u64);
}
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_32aef005::C0(__f0) => {
let mut v_97: Arc<Vec<Tstrata_types_LedgerLeg>>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Tstd_Option_1e1b3699;
let mut x_101: Tstrata_types_LedgerTransaction;
let mut t_102: Tstrata_types_State;
let mut t_103: Arc<String>;
let mut t_104: Tstrata_types_Result_cbcfbeac;
let mut r_110: Tstd_Tuple2_5c75fa23;
v_97 = __f0;
t_98 = a0.f_2.f_0.clone();
t_99 = k_strata_kernel_operations_reference_key_c7658476_u(a0.f_2.clone(), v_74.clone(), a2.clone());
t_100 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k2bf5bb2b();
x_101 = Tstrata_types_LedgerTransaction { f_0: t_98, f_1: t_99, f_2: a4.clone(), f_3: t_100, f_4: v_97 };
t_102 = k_strata_kernel_operations_Run_ledger_stat_30f74622(a0.clone());
t_103 = k_strata_kernel_operations_reversal_key_f4f91027_u(a0.f_2.clone(), v_74, a2);
t_104 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u(t_102, a0.f_10.clone(), x_101, t_103, a4, a0.f_0.clone());
{ let __nm_s = t_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
let mut v_105: Tstrata_kernel_ledger_Decided;
let mut t_106: Tstrata_types_Result_bf6b37d9;
let mut t_107: Tstrata_kernel_operations_Run;
v_105 = __f0;
t_106 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_ke8e8967d();
t_107 = k_strata_kernel_operations_Run_absorb_tran_a918e34a_u(a0, v_105);
r_110 = Tstd_Tuple2_5c75fa23 { f_0: t_106, f_1: t_107 };
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
let mut v_108: Tstrata_types_DomainError;
let mut t_109: Tstrata_types_Result_bf6b37d9;
v_108 = __f0;
t_109 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_108)) };
r_110 = Tstd_Tuple2_5c75fa23 { f_0: t_109, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_110;
}
__nm_Tstrata_types_Result_32aef005::C1(__f0) => {
let mut v_111: Tstrata_types_DomainError;
let mut t_112: Tstrata_types_Result_bf6b37d9;
v_111 = __f0;
t_112 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_111)) };
r_113 = Tstd_Tuple2_5c75fa23 { f_0: t_112, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_113;
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_114: Tstrata_types_DomainError;
let mut t_115: Tstrata_types_Result_bf6b37d9;
v_114 = __f0;
t_115 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_114)) };
r_116 = Tstd_Tuple2_5c75fa23 { f_0: t_115, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_116;
}
_ => {
__nm_trap();
}
}
}
return r_117;
}

pub fn k_strata_kernel_operations_Run_step_4a55c8be_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_TenantOperationStep) -> Tstd_Tuple2_5c75fa23 {
let mut r_41: Tstd_Tuple2_5c75fa23;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
let mut v_0: Arc<String>;
let mut v_1: Tstrata_types_ObjectTypeId;
let mut v_2: Tstd_Map_43abfc77;
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_41 = k_strata_kernel_operations_Run_create_f82b0a67_u(a0, v_0, v_1, v_2);
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
let mut v_3: Arc<String>;
let mut v_4: Tstrata_types_ObjectTypeId;
let mut v_5: Tstrata_types_Expr;
let mut v_6: Tstd_Map_43abfc77;
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
v_6 = __f3;
r_41 = k_strata_kernel_operations_Run_update_52cb69fd_u(a0, v_3, v_4, v_5, v_6);
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
let mut v_7: Arc<String>;
let mut v_8: Tstrata_types_ObjectTypeId;
let mut v_9: Tstrata_types_Expr;
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
r_41 = k_strata_kernel_operations_Run_delete_3da58a39_u(a0, v_7, v_8, v_9);
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_10: Arc<String>;
let mut v_11: Tstrata_types_TenantOperationPostingOwner;
let mut v_12: Tstrata_types_LedgerUnit;
let mut v_13: Tstd_Option_28e54c83;
let mut v_14: Tstrata_types_Expr;
let mut v_15: Arc<String>;
let mut v_16: Tstd_Option_28e54c83;
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
v_13 = __f3;
v_14 = __f4;
v_15 = __f5;
v_16 = __f6;
r_41 = k_strata_kernel_operations_Run_post_4eba9b3e_u(a0, v_10, v_11, v_12, v_13, v_14, v_15, v_16);
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
let mut v_17: Arc<String>;
let mut v_18: Arc<String>;
let mut v_19: Tstrata_types_Expr;
let mut v_20: Arc<String>;
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
v_20 = __f3;
r_41 = k_strata_kernel_operations_Run_reverse_2c634c88_u(a0, v_17, v_18, v_19, v_20);
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_21: Arc<String>;
let mut v_22: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
let mut v_23: Arc<String>;
let mut v_24: Tstd_Option_28e54c83;
v_21 = __f0;
v_22 = __f1;
v_23 = __f2;
v_24 = __f3;
r_41 = k_strata_kernel_operations_Run_post_transa_471e04c4_u(a0, v_21, v_22, v_23, v_24);
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
let mut v_25: Arc<String>;
let mut v_26: Arc<String>;
let mut v_27: Tstrata_types_Expr;
let mut v_28: Arc<String>;
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
v_28 = __f3;
r_41 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u(a0, v_25, v_26, v_27, v_28);
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
let mut v_29: Arc<String>;
let mut v_30: Tstrata_types_ObjectTypeId;
let mut v_31: Tstrata_types_Expr;
let mut v_32: Arc<String>;
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
v_32 = __f3;
r_41 = k_strata_kernel_operations_Run_find_493ed76d_u(a0, v_29, v_30, v_31, v_32);
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
let mut v_33: Arc<String>;
let mut v_34: Tstrata_types_BranchTest;
let mut v_35: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut v_36: Arc<Vec<Tstrata_types_TenantOperationStep>>;
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
v_36 = __f3;
r_41 = k_strata_kernel_operations_Run_branch_92dcbb42_u(a0, v_33, v_34, v_35, v_36);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
let mut v_37: Arc<String>;
let mut v_38: Tstrata_types_SettingId;
let mut v_39: Tstrata_types_OperationSettingLevel;
let mut v_40: Tstrata_types_Expr;
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
v_40 = __f3;
r_41 = k_strata_kernel_operations_Run_write_setti_8792b78b_u(a0, v_37, v_38, v_39, v_40);
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

pub fn k_strata_kernel_operations_Run_write_setti_8792b78b_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_OperationSettingLevel, mut a4: Tstrata_types_Expr) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Tstrata_types_Result_bfc7cff4;
let mut r_27: Tstd_Tuple2_5c75fa23;
t_0 = k_strata_kernel_operations_Run_write_setti_8792b78b_u_k1512adc0();
t_1 = __nm_cat(a1, &*{t_0});
t_2 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_1, a4);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
let mut v_3: Tstrata_types_Value;
let mut r_4: Tstrata_types_SettingLevel;
let mut x_5: Tstrata_types_SettingLevel;
let mut x_6: u64;
let mut t_7: Tstd_Option_55a4d743;
let mut t_8: Tstd_Option_c822ccc5;
let mut t_9: Tstrata_types_Result_f661cfd8;
let mut r_24: Tstd_Tuple2_5c75fa23;
v_3 = __f0;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_4 = k_strata_kernel_operations_Run_write_setti_8792b78b_u_kfaabe099();
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_4 = k_strata_kernel_operations_Run_write_setti_8792b78b_u_k66db364b();
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
x_6 = k_strata_kernel_settings_held_revision_7c92cec4_u(a0.f_8.clone(), a2.clone(), x_5.clone(), a0.f_3.clone());
t_7 = k_strata_kernel_operations_Run_write_setti_8792b78b_u_k6761bb3b();
t_8 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_3)) };
t_9 = k_strata_kernel_settings_write_setting_0e5ebbcf_u(a0.f_8.clone(), a0.f_0.clone(), a2, x_5, t_7, t_8, x_6);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f661cfd8::C0(__f0) => {
let mut v_10: Tstrata_kernel_settings_SettingDecision;
let mut t_11: Tstrata_types_TenantState;
let mut t_13: u64;
let mut t_14: u64;
let mut x_16: Tstrata_types_TenantState;
let mut t_17: Tstrata_types_Result_bf6b37d9;
let mut t_18: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_19: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_20: Arc<Vec<Tstrata_types_Check>>;
let mut t_21: Tstrata_kernel_operations_Run;
v_10 = __f0;
t_11 = a0.f_8;
t_13 = 0u64;
t_14 = (v_10.f_0.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.operations.Run.write_setting");
let mut t_12: Tstrata_types_DeltaOp;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = v_10.f_0[__nm_ix(t_13)].clone();
t_11 = k_strata_kernel_settings_apply_op_718af6f7_u(t_11, t_12);
t_13 = (t_13).wrapping_add(1u64);
}
x_16 = t_11;
t_17 = k_strata_kernel_operations_Run_write_setti_8792b78b_u_k9d7200df();
t_18 = k_std_array_concat_a6e108f0_u(a0.f_10, v_10.f_0);
t_19 = k_std_array_concat_9aadabf5_u(a0.f_11, v_10.f_1);
t_20 = k_std_array_concat_a022c4f7_u(a0.f_12, v_10.f_2);
t_21 = Tstrata_kernel_operations_Run { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: x_16, f_9: a0.f_9, f_10: t_18, f_11: t_19, f_12: t_20, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16 };
r_24 = Tstd_Tuple2_5c75fa23 { f_0: t_17, f_1: t_21 };
}
__nm_Tstrata_types_Result_f661cfd8::C1(__f0) => {
let mut v_22: Tstrata_types_DomainError;
let mut t_23: Tstrata_types_Result_bf6b37d9;
v_22 = __f0;
t_23 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_22)) };
r_24 = Tstd_Tuple2_5c75fa23 { f_0: t_23, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_24;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
let mut v_25: Tstrata_types_DomainError;
let mut t_26: Tstrata_types_Result_bf6b37d9;
v_25 = __f0;
t_26 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_25)) };
r_27 = Tstd_Tuple2_5c75fa23 { f_0: t_26, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k1512adc0__nm_init() -> Arc<String> {
return Arc::new(String::from(".value"));
}

pub fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k1512adc0() -> Arc<String> { __nm_konst(12975935518422188565u64, "k_strata_kernel_operations_Run_write_setti_8792b78b_u_k1512adc0", k_strata_kernel_operations_Run_write_setti_8792b78b_u_k1512adc0__nm_init) }

fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k66db364b__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k66db364b() -> Tstrata_types_SettingLevel { __nm_konst(15189463055443326856u64, "k_strata_kernel_operations_Run_write_setti_8792b78b_u_k66db364b", k_strata_kernel_operations_Run_write_setti_8792b78b_u_k66db364b__nm_init) }

fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k6761bb3b__nm_init() -> Tstd_Option_55a4d743 {
return Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) };
}

pub fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k6761bb3b() -> Tstd_Option_55a4d743 { __nm_konst(1515258320341858859u64, "k_strata_kernel_operations_Run_write_setti_8792b78b_u_k6761bb3b", k_strata_kernel_operations_Run_write_setti_8792b78b_u_k6761bb3b__nm_init) }

fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k9d7200df__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k9d7200df() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(1234606374816016496u64, "k_strata_kernel_operations_Run_write_setti_8792b78b_u_k9d7200df", k_strata_kernel_operations_Run_write_setti_8792b78b_u_k9d7200df__nm_init) }

fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_kfaabe099__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
}

pub fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_kfaabe099() -> Tstrata_types_SettingLevel { __nm_konst(8249487173558373871u64, "k_strata_kernel_operations_Run_write_setti_8792b78b_u_kfaabe099", k_strata_kernel_operations_Run_write_setti_8792b78b_u_kfaabe099__nm_init) }

pub fn k_strata_kernel_operations_invoke_e24596bf_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Coverage, mut a2: Tstrata_types_Context, mut a3: Tstrata_types_TenantOperationId, mut a4: Tstd_Map_7ba94ddd, mut a5: Arc<String>) -> Tstrata_types_Result_738e0f60 {
let mut x_0: Tstrata_types_TenantSchema;
let mut t_1: Tstd_Option_113152d7;
let mut r_54: Tstrata_types_Result_738e0f60;
x_0 = a0.f_5.clone();
t_1 = k_strata_kernel_operations_operation_of_668aa93b_u(x_0, a3.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
let mut t_2: Arc<Vec<Tstrata_types_Check>>;
let mut t_3: Tstrata_types_ErrorKind;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_DomainError;
t_2 = k_strata_kernel_operations_invoke_e24596bf_u_kccee727c();
t_3 = k_strata_kernel_operations_invoke_e24596bf_u_k28d2295d();
t_4 = k_strata_kernel_operations_invoke_e24596bf_u_ke146ca45();
t_5 = k_strata_kernel_operations_invoke_e24596bf_u_k69224b83();
t_6 = __nm_cat(t_5, &*{a3.f_0});
t_7 = k_strata_kernel_operations_refusal_7ee76be5_u(t_2, t_3, t_4, t_6);
r_54 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_7)) };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
let mut v_8: Tstrata_types_TenantOperationDef;
let mut x_9: Tstrata_kernel_rules_Lookup;
let mut x_10: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut x_11: Arc<Vec<Tstrata_types_Check>>;
let mut t_12: Tstd_Tuple2_c0967632;
let mut r_53: Tstrata_types_Result_738e0f60;
v_8 = __f0;
x_9 = Tstrata_kernel_rules_Lookup { f_0: a0.clone(), f_1: a1.clone() };
x_10 = v_8.f_6.clone();
x_11 = k_strata_kernel_operations_invoke_e24596bf_u_kccee727c();
t_12 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u(a0.clone(), a2.clone(), a3.clone(), v_8.clone(), a5.clone(), x_11);
{ let __nm_s = t_12.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6e16587e::C0(__f0) => {
let mut v_13: Tstrata_kernel_operations_Invoker;
let mut t_14: Tstd_Tuple2_868c1875;
let mut r_51: Tstrata_types_Result_738e0f60;
v_13 = __f0;
t_14 = k_strata_kernel_operations_stage_inputs_bb45d167_u(a3.clone(), v_8.clone(), a4, t_12.f_1);
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a5566697::C0(__f0) => {
let mut v_15: Tstd_Map_7ba94ddd;
let mut t_16: Tstd_Tuple2_75b16f8d;
let mut r_49: Tstrata_types_Result_738e0f60;
v_15 = __f0;
t_16 = k_strata_kernel_operations_stage_subject_4dc94d13_u(x_9.clone(), a2.clone(), a3.clone(), v_8.clone(), v_15.clone(), t_14.f_1);
{ let __nm_s = t_16.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_17: Tstd_Option_f8e46209;
let mut t_18: Tstd_Tuple2_4e3a805f;
let mut r_47: Tstrata_types_Result_738e0f60;
v_17 = __f0;
t_18 = k_strata_kernel_operations_stage_condition_fa9352fa_u(x_9, a2.clone(), a3.clone(), v_8.clone(), v_13.f_1.clone(), v_15.clone(), v_17.clone(), t_16.f_1);
{ let __nm_s = t_18.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_20: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_21: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_22: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_23: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_24: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_25: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_26: Tstrata_kernel_operations_Run;
let mut t_27: Tstrata_types_Result_8bc0bff1;
let mut t_28: Tstrata_types_Result_8bc0bff1;
let mut t_30: u64;
let mut t_31: u64;
let mut r_45: Tstrata_types_Result_738e0f60;
t_20 = k_strata_kernel_operations_invoke_e24596bf_u_k4fb02c4a();
t_21 = k_strata_kernel_operations_invoke_e24596bf_u_k2ba2c68a();
t_22 = k_strata_kernel_operations_invoke_e24596bf_u_kfec158cb();
t_23 = k_strata_kernel_operations_invoke_e24596bf_u_kfec158cb();
t_24 = k_strata_kernel_operations_invoke_e24596bf_u_kfec158cb();
t_25 = k_strata_kernel_operations_invoke_e24596bf_u_k36cde2f4();
t_26 = Tstrata_kernel_operations_Run { f_0: a2, f_1: v_8, f_2: a3, f_3: v_13.f_0, f_4: a5, f_5: v_13.f_1, f_6: v_17, f_7: v_15, f_8: a0.clone(), f_9: a1, f_10: t_20, f_11: t_21, f_12: t_18.f_1, f_13: t_22, f_14: t_23, f_15: t_24, f_16: t_25 };
t_27 = Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C0(t_26)) };
t_28 = t_27;
t_30 = 0u64;
t_31 = (x_10.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.operations.invoke");
let mut t_29: Tstrata_types_TenantOperationStep;
let mut r_41: Tstrata_types_Result_8bc0bff1;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = x_10[__nm_ix(t_30)].clone();
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8bc0bff1::C0(__f0) => {
let mut v_33: Tstrata_kernel_operations_Run;
let mut t_34: Tstd_Tuple2_5c75fa23;
let mut r_39: Tstrata_types_Result_8bc0bff1;
v_33 = __f0;
t_34 = k_strata_kernel_operations_Run_step_4a55c8be_u(v_33, t_29.clone());
{ let __nm_s = t_34.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_39 = Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C0(t_34.f_1)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_36: Tstrata_types_DomainError;
let mut t_37: Arc<String>;
let mut t_38: Tstrata_types_DomainError;
v_36 = __f0;
t_37 = k_strata_kernel_operations_step_id_655837f6(t_29);
t_38 = k_strata_kernel_operations_Run_refused_79d8c18d_u(t_34.f_1, t_37, v_36);
r_39 = Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C1(t_38)) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_8bc0bff1::C1(__f0) => {
let mut v_40: Tstrata_types_DomainError;
v_40 = __f0;
r_41 = Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
t_28 = r_41;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8bc0bff1::C0(__f0) => {
let mut v_42: Tstrata_kernel_operations_Run;
let mut t_43: Tstrata_types_TransitionResult;
v_42 = __f0;
t_43 = k_strata_kernel_operations_Run_finish_8c83633b_u(v_42, a0);
r_45 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_43)) };
}
__nm_Tstrata_types_Result_8bc0bff1::C1(__f0) => {
let mut v_44: Tstrata_types_DomainError;
v_44 = __f0;
r_45 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_46: Tstrata_types_DomainError;
v_46 = __f0;
r_47 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_48: Tstrata_types_DomainError;
v_48 = __f0;
r_49 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_48)) };
}
_ => {
__nm_trap();
}
}
}
r_51 = r_49;
}
__nm_Tstrata_types_Result_a5566697::C1(__f0) => {
let mut v_50: Tstrata_types_DomainError;
v_50 = __f0;
r_51 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_50)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_51;
}
__nm_Tstrata_types_Result_6e16587e::C1(__f0) => {
let mut v_52: Tstrata_types_DomainError;
v_52 = __f0;
r_53 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_52)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_53;
}
_ => {
__nm_trap();
}
}
}
return r_54;
}

pub fn k_strata_kernel_settings_held_revision_7c92cec4_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingId, mut a2: Tstrata_types_SettingLevel, mut a3: Tstrata_types_PrincipalId) -> u64 {
let mut r_15: u64;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C1 => {
let mut r_5: Tstd_Option_deb35bda;
let mut r_7: u64;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_5 = k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_0: Tstrata_types_SettingValues;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_SettingLevel;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_settings_held_revision_7c92cec4_u_k8c4ee9b4();
t_3 = a0.f_0.f_0;
t_4 = k_strata_kernel_settings_override_key_33b5d0f9_u(a1, t_2, t_3);
r_5 = k_std_map_get_13336c4e_u(t_1, v_0.f_0, t_4);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_7 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_6: Tstrata_types_SettingOverride;
v_6 = __f0;
r_7 = v_6.f_4;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_7;
}
__nm_Tstrata_types_SettingLevel::C3 => {
let mut r_12: Tstd_Option_deb35bda;
let mut r_14: u64;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_12 = k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_8: Tstrata_types_SettingValues;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Tstrata_types_SettingLevel;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_settings_held_revision_7c92cec4_u_k265adb34();
t_11 = k_strata_kernel_settings_override_key_33b5d0f9_u(a1, t_10, a3.f_0);
r_12 = k_std_map_get_13336c4e_u(t_9, v_8.f_0, t_11);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_14 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_13: Tstrata_types_SettingOverride;
v_13 = __f0;
r_14 = v_13.f_4;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
_ => {
r_15 = 0u64;
}
}
}
return r_15;
}

fn k_strata_kernel_settings_held_revision_7c92cec4_u_k265adb34__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
}

pub fn k_strata_kernel_settings_held_revision_7c92cec4_u_k265adb34() -> Tstrata_types_SettingLevel { __nm_konst(5242955136459688450u64, "k_strata_kernel_settings_held_revision_7c92cec4_u_k265adb34", k_strata_kernel_settings_held_revision_7c92cec4_u_k265adb34__nm_init) }

fn k_strata_kernel_settings_held_revision_7c92cec4_u_k8c4ee9b4__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_settings_held_revision_7c92cec4_u_k8c4ee9b4() -> Tstrata_types_SettingLevel { __nm_konst(14078433292934810821u64, "k_strata_kernel_settings_held_revision_7c92cec4_u_k8c4ee9b4", k_strata_kernel_settings_held_revision_7c92cec4_u_k8c4ee9b4__nm_init) }

fn k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5__nm_init() -> Tstd_Option_deb35bda {
return Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}

pub fn k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5() -> Tstd_Option_deb35bda { __nm_konst(6403704621975874305u64, "k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5", k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5__nm_init) }

pub fn k_strata_kernel_summary_Declared_key_486709be(mut a0: Tstrata_kernel_summary_Declared) -> Arc<String> {
let mut t_0: Tstrata_types_QueryId;
let mut t_1: Tstrata_types_AggregateId;
t_0 = a0.f_0.f_0;
t_1 = a0.f_1.f_0;
return k_strata_kernel_summary_key_fbce29db_u(t_0.f_0, t_1.f_0);
}

pub fn k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(mut a0: u8) -> Arc<String> {
return k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b_kaf5055ac();
}

fn k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b_kaf5055ac__nm_init() -> Arc<String> {
return Arc::new(String::from("summary-fan-out-exceeded"));
}

pub fn k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b_kaf5055ac() -> Arc<String> { __nm_konst(3321318088294122844u64, "k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b_kaf5055ac", k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b_kaf5055ac__nm_init) }

pub fn k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc(mut a0: u8) -> Arc<String> {
return k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc_kdda7f44d();
}

fn k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc_kdda7f44d__nm_init() -> Arc<String> {
return Arc::new(String::from("summary-not-eligible"));
}

pub fn k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc_kdda7f44d() -> Arc<String> { __nm_konst(9550355441157166288u64, "k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc_kdda7f44d", k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc_kdda7f44d__nm_init) }

pub fn k_strata_kernel_summary_Recount_add_60caf3e1_u(mut a0: Tstrata_kernel_summary_Recount, mut a1: Arc<Vec<Tstrata_types_Record>>) -> Tstrata_kernel_summary_Recount {
let mut t_0: Tstrata_kernel_summary_Recount;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.summary.Recount.add");
let mut t_1: Tstrata_types_Record;
let mut x_5: u64;
let mut t_6: Tstrata_types_QueryDef;
let mut t_7: u8;
let mut r_16: Tstrata_kernel_summary_Recount;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
x_5 = (t_0.f_3).wrapping_add(1u64);
t_6 = t_0.f_0.f_0.clone();
t_7 = k_strata_kernel_summary_selected_935e2e75_u(t_6, t_1.clone());
if (t_7) != 0 {
let mut t_8: Tstrata_types_AggregateDef;
let mut x_9: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
let mut t_10: Big;
let mut x_11: Big;
let mut t_12: Tstrata_types_AggregateDef;
let mut t_13: Big;
let mut t_14: i128;
let mut x_15: Tstd_Map_70813393;
t_8 = t_0.f_0.f_1.clone();
x_9 = k_strata_kernel_summary_group_keys_9c9ebc17_u(t_1.clone(), t_8, t_0.f_1.clone());
t_10 = __nm_bofu((((x_9.len() as u64)) as u128));
x_11 = k_std_int_max_e3d80f03_u(t_0.f_4, t_10);
t_12 = t_0.f_0.f_1.clone();
t_13 = Big::S(1i64);
if (((__nm_blt(t_13.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Recount.add", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_14 = ((__nm_btos(t_13)) as i128);
x_15 = k_strata_kernel_summary_count_in_f7b5c95d_u(t_0.f_2, t_12, t_0.f_1.clone(), t_1, x_9, t_14);
r_16 = Tstrata_kernel_summary_Recount { f_0: t_0.f_0, f_1: t_0.f_1, f_2: x_15, f_3: x_5, f_4: x_11 };
} else {
r_16 = Tstrata_kernel_summary_Recount { f_0: t_0.f_0, f_1: t_0.f_1, f_2: t_0.f_2, f_3: x_5, f_4: t_0.f_4 };
}
t_0 = r_16;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_strata_kernel_summary_Recount_finish_1792b553_u(mut a0: Tstrata_kernel_summary_Recount, mut a1: Tstrata_types_SchemaVersion) -> Tstrata_types_SummaryState {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstrata_types_SummaryGroup>>;
let mut t_4: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524>;
let mut t_5: Arc<Vec<Tstd_Tuple2_2dbfe524>>;
let mut t_6: u64;
let mut t_7: u64;
let mut t_9: Tstd_Map_37b1562c;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_summary_to_groups_9e5814fd(a0.f_2);
t_4 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstd_Tuple2_2dbfe524 { k_strata_kernel_summary_Recount_finish_1792b553_u_l_2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524>) };
t_5 = Arc::new(Vec::<Tstd_Tuple2_2dbfe524>::new());
t_6 = 0u64;
t_7 = (t_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.summary.Recount.finish");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
{ let __v = (&*(t_4.clone()))(t_1[__nm_ix(t_6)].clone()); __nm_push("strata.kernel.summary.Recount.finish", &mut t_5, __v); }
t_6 = (t_6).wrapping_add(1u64);
}
t_9 = k_std_map_of_entries_850b5aae_u(t_0, t_5);
return Tstrata_types_SummaryState { f_0: a1, f_1: 1u8, f_2: t_9 };
}

pub fn k_strata_kernel_summary_Recount_finish_1792b553_u_l_2(mut a0: Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524 {
let mut t_3: Arc<String>;
t_3 = k_strata_kernel_summary_group_id_cddc7b72(a0.f_0.clone());
return Tstd_Tuple2_2dbfe524 { f_0: t_3, f_1: a0 };
}

pub fn k_strata_kernel_summary_Recount_new_607fe1ea_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_35bbee93 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Tstd_Map_e838bb02;
let mut t_2: Tstd_Option_0802e22f;
let mut r_8: Tstd_Option_35bbee93;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_summary_declared_36903441(a0.clone());
t_2 = k_std_map_get_fde456ee_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_8 = k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1();
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_3: Tstrata_kernel_summary_Declared;
let mut t_4: Tstd_Map_a09e0c29;
let mut t_5: Tstd_Map_70813393;
let mut t_6: Big;
let mut t_7: Tstrata_kernel_summary_Recount;
v_3 = __f0;
t_4 = k_strata_kernel_summary_types_of_0fb3112a_u(a0, v_3.f_0.clone(), v_3.f_1.clone());
t_5 = k_std_map_empty_dce0a4cc();
t_6 = Big::S(0i64);
t_7 = Tstrata_kernel_summary_Recount { f_0: v_3, f_1: t_4, f_2: t_5, f_3: 0u64, f_4: t_6 };
r_8 = Tstd_Option_35bbee93 { v: Arc::new(__nm_Tstd_Option_35bbee93::C1(t_7)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

fn k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1__nm_init() -> Tstd_Option_35bbee93 {
return Tstd_Option_35bbee93 { v: Arc::new(__nm_Tstd_Option_35bbee93::C0) };
}

pub fn k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1() -> Tstd_Option_35bbee93 { __nm_konst(6695528457530964536u64, "k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1", k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1__nm_init) }

pub fn k_strata_kernel_summary_Recount_object_9e8c453a(mut a0: Tstrata_kernel_summary_Recount) -> Tstrata_types_ObjectTypeId {
let mut t_0: Tstrata_types_QueryDef;
t_0 = a0.f_0.f_0;
return t_0.f_1;
}

pub fn k_strata_kernel_summary_build_in_commit_be172949_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<String>, mut a3: Tstd_Map_3aa39e81) -> Tstd_Option_00c91c4d {
let mut t_0: Tstd_Option_35bbee93;
let mut r_35: Tstd_Option_00c91c4d;
t_0 = k_strata_kernel_summary_Recount_new_607fe1ea_u(a1.clone(), a2);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_35bbee93::C0 => {
r_35 = k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a();
}
__nm_Tstd_Option_35bbee93::C1(__f0) => {
let mut v_1: Tstrata_kernel_summary_Recount;
let mut x_2: Tstrata_types_ObjectTypeId;
let mut t_3: Tstrata_types_Result_ead41353;
let mut r_34: Tstd_Option_00c91c4d;
v_1 = __f0;
x_2 = k_strata_kernel_summary_Recount_object_9e8c453a(v_1.clone());
t_3 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0, x_2.clone());
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_4: Arc<Vec<Tstrata_types_Record>>;
let mut t_14: Arc<dyn Fn(Tstrata_types_Record) -> u8>;
let mut x_15: Arc<Vec<Tstrata_types_Record>>;
let mut t_16: Arc<Vec<Tstd_Tuple2_ad008f3c>>;
let mut t_17: Arc<Vec<Tstrata_types_Record>>;
let mut t_18: Arc<Vec<Tstrata_types_Record>>;
let mut t_20: u64;
let mut t_21: u64;
let mut x_28: Arc<Vec<Tstrata_types_Record>>;
let mut t_29: Arc<Vec<Tstrata_types_Record>>;
let mut x_30: Tstrata_kernel_summary_Recount;
let mut t_31: Tstrata_types_SummaryState;
let mut t_32: Tstd_Tuple2_0451acd2;
v_4 = __f0;
t_14 = { let __c0 = a3.clone(); let __c1 = x_2.clone(); (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_summary_build_in_commit_be172949_u_l_5(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_15 = k_std_array_filter_7cea53a3_u(t_14, v_4);
t_16 = k_std_map_entries_cec10773(a3);
t_17 = k_strata_kernel_summary_build_in_commit_be172949_u_k587a07d6();
t_18 = t_17;
t_20 = 0u64;
t_21 = (t_16.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.summary.build_in_commit");
let mut t_19: Tstd_Tuple2_ad008f3c;
let mut t_23: Tstrata_types_ObjectTypeId;
let mut t_24: u8;
let mut r_27: Arc<Vec<Tstrata_types_Record>>;
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_16[__nm_ix(t_20)].clone();
t_23 = t_19.f_0.f_0;
t_24 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_23, x_2.clone());
if (t_24) != 0 {
let mut r_26: Arc<Vec<Tstrata_types_Record>>;
{ let __nm_s = t_19.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_26 = t_18;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_25: Tstrata_types_Record;
v_25 = __f0;
r_26 = { let mut __t = t_18; let __v = v_25; __nm_push("strata.kernel.summary.build_in_commit", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
} else {
r_27 = t_18;
}
t_18 = r_27;
t_20 = (t_20).wrapping_add(1u64);
}
x_28 = t_18;
t_29 = k_std_array_concat_4edfa6b5_u(x_15, x_28);
x_30 = k_strata_kernel_summary_Recount_add_60caf3e1_u(v_1, t_29);
t_31 = k_strata_kernel_summary_Recount_finish_1792b553_u(x_30.clone(), a1.f_0);
t_32 = Tstd_Tuple2_0451acd2 { f_0: t_31, f_1: x_30.f_4 };
r_34 = Tstd_Option_00c91c4d { v: Arc::new(__nm_Tstd_Option_00c91c4d::C1(t_32)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
r_34 = k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a();
}
_ => {
__nm_trap();
}
}
}
r_35 = r_34;
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

fn k_strata_kernel_summary_build_in_commit_be172949_u_k587a07d6__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_summary_build_in_commit_be172949_u_k587a07d6() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(12010599401249822788u64, "k_strata_kernel_summary_build_in_commit_be172949_u_k587a07d6", k_strata_kernel_summary_build_in_commit_be172949_u_k587a07d6__nm_init) }

fn k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a__nm_init() -> Tstd_Option_00c91c4d {
return Tstd_Option_00c91c4d { v: Arc::new(__nm_Tstd_Option_00c91c4d::C0) };
}

pub fn k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a() -> Tstd_Option_00c91c4d { __nm_konst(8768446969304106392u64, "k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a", k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a__nm_init) }

pub fn k_strata_kernel_summary_build_in_commit_be172949_u_l_5(mut cp_10: Tstd_Map_3aa39e81, mut cp_11: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_Record) -> u8 {
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_7: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_12: Tstd_Tuple2_da862ef4;
let mut t_13: u8;
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_Tuple2_cmp_5f72b2af(t_6);
t_8 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_9 = (&*(t_7))(t_8);
t_12 = Tstd_Tuple2_da862ef4 { f_0: cp_11, f_1: a0.f_0 };
t_13 = k_std_map_has_f1ddf89c_u(t_9, cp_10, t_12);
return ((t_13) ^ (1u8));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u(mut a0: Tstd_Map_70813393, mut a1: Tstrata_kernel_summary_Declared, mut a2: Tstd_Map_a09e0c29, mut a3: Tstrata_types_Record, mut a4: i128, mut a5: Big) -> Tstd_Tuple2_5c771781 {
let mut t_0: u8;
let mut t_1: u8;
let mut r_45: Tstd_Tuple2_5c771781;
t_0 = k_strata_kernel_summary_selected_935e2e75_u(a1.f_0.clone(), a3.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
let mut t_2: Tstrata_types_Result_bf6b37d9;
t_2 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
r_45 = Tstd_Tuple2_5c771781 { f_0: t_2, f_1: a0 };
} else {
let mut x_3: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
let mut t_4: Tstd_Option_e029f5cd;
let mut r_44: Tstd_Tuple2_5c771781;
x_3 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a3.clone(), a1.f_1.clone(), a2.clone());
t_4 = a1.f_2.f_1.clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
let mut t_5: Tstrata_types_Result_bf6b37d9;
let mut t_6: Tstd_Map_70813393;
t_5 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
t_6 = k_strata_kernel_summary_count_in_f7b5c95d_u(a0, a1.f_1, a2, a3, x_3, a4);
r_44 = Tstd_Tuple2_5c771781 { f_0: t_5, f_1: t_6 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_7: u32;
let mut t_8: Big;
let mut t_9: i128;
let mut t_10: u8;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: Big;
let mut t_15: u8;
let mut t_16: u8;
let mut t_17: u8;
let mut r_43: Tstd_Tuple2_5c771781;
v_7 = __f0;
t_8 = Big::S(0i64);
if (((__nm_blt(t_8.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_8.clone())))) != 0 {
__nm_fail("strata.kernel.summary.contribute", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_9 = ((__nm_btos(t_8)) as i128);
t_10 = (((t_9) < (a4)) as u8);
t_11 = __nm_bofu(((v_7) as u128));
t_12 = __nm_bofu((((x_3.len() as u64)) as u128));
t_13 = __nm_blt(t_11, t_12);
t_14 = __nm_bofu((((x_3.len() as u64)) as u128));
t_15 = __nm_blt(a5, t_14);
t_16 = ((t_13) & (t_15));
t_17 = ((t_10) & (t_16));
if (t_17) != 0 {
let mut t_18: Tstrata_types_ErrorKind;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: u64;
let mut t_22: Big;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Big;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Big;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Tstrata_types_DomainError;
let mut t_40: Tstrata_types_Result_bf6b37d9;
t_18 = k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf();
t_19 = k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(0u8);
t_20 = k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e();
t_21 = a3.f_0.f_0;
t_22 = __nm_bofu(((t_21) as u128));
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(t_20, &*{t_23});
t_25 = k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = __nm_bofu(((({x_3}.len() as u64)) as u128));
t_28 = __nm_bdec(t_27);
t_29 = __nm_cat(t_26, &*{t_28});
t_30 = k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_summary_Declared_key_486709be(a1);
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_summary_contribute_d04267b6_u_k319e413b();
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = __nm_bofu(((v_7) as u128));
t_37 = __nm_bdec(t_36);
t_38 = __nm_cat(t_35, &*{t_37});
t_39 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_18, t_19, t_38);
t_40 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_39)) };
r_43 = Tstd_Tuple2_5c771781 { f_0: t_40, f_1: a0 };
} else {
let mut t_41: Tstrata_types_Result_bf6b37d9;
let mut t_42: Tstd_Map_70813393;
t_41 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
t_42 = k_strata_kernel_summary_count_in_f7b5c95d_u(a0, a1.f_1, a2, a3, x_3, a4);
r_43 = Tstd_Tuple2_5c771781 { f_0: t_41, f_1: t_42 };
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
r_45 = r_44;
}
return r_45;
}

fn k_strata_kernel_summary_contribute_d04267b6_u_k319e413b__nm_init() -> Arc<String> {
return Arc::new(String::from(", more than its fan-out cap of "));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k319e413b() -> Arc<String> { __nm_konst(14632563812126011526u64, "k_strata_kernel_summary_contribute_d04267b6_u_k319e413b", k_strata_kernel_summary_contribute_d04267b6_u_k319e413b__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf() -> Tstrata_types_ErrorKind { __nm_konst(11431179507459793742u64, "k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf", k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0__nm_init() -> Arc<String> {
return Arc::new(String::from(" counts toward "));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0() -> Arc<String> { __nm_konst(14171447011653846089u64, "k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0", k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3__nm_init() -> Arc<String> {
return Arc::new(String::from(" groups of summary "));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3() -> Arc<String> { __nm_konst(12165030086020196353u64, "k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3", k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(6146112222984316056u64, "k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d", k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e__nm_init() -> Arc<String> {
return Arc::new(String::from("record "));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e() -> Arc<String> { __nm_konst(7650768918793057512u64, "k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e", k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e__nm_init) }

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u(mut a0: Tstd_Map_70813393, mut a1: Tstrata_types_AggregateDef, mut a2: Tstd_Map_a09e0c29, mut a3: Tstrata_types_Record, mut a4: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>, mut a5: i128) -> Tstd_Map_70813393 {
let mut x_0: Tstd_Option_e67dac91;
let mut r_2: Tstd_Option_c822ccc5;
let mut x_3: Tstd_Option_c822ccc5;
let mut x_4: Tstrata_types_AggregateKind;
let mut t_5: Tstd_Map_70813393;
let mut t_7: u64;
let mut t_8: u64;
x_0 = a1.f_2;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_2 = k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_1: Tstrata_types_FieldId;
v_1 = __f0;
r_2 = k_strata_kernel_summary_admitted_626bdf3f_u(a3, v_1, a2);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
x_4 = a1.f_1;
t_5 = a0;
t_7 = 0u64;
t_8 = (a4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.summary.count_in");
let mut t_6: Arc<Vec<Tstrata_types_Value>>;
let mut t_10: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut t_11: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>;
let mut t_12: Tstd_Option_f4e30456;
let mut r_21: Tstrata_kernel_summary_Acc;
let mut x_22: Tstrata_kernel_summary_Acc;
let mut t_23: i128;
let mut x_24: i128;
let mut r_27: i128;
let mut x_28: i128;
let mut r_51: i128;
let mut x_52: i128;
let mut r_83: Tstd_Map_787012b6;
let mut x_84: Tstd_Map_787012b6;
let mut x_85: Tstrata_kernel_summary_Acc;
let mut t_86: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut t_87: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a4[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_11 = k_std_cmp_array_d35884dd(t_10);
t_12 = k_std_map_get_22c543c1_u(t_11, t_5.clone(), t_6.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f4e30456::C0 => {
let mut t_13: Big;
let mut t_14: i128;
let mut t_15: Big;
let mut t_16: i128;
let mut t_17: Big;
let mut t_18: i128;
let mut t_19: Tstd_Map_787012b6;
t_13 = Big::S(0i64);
if (((__nm_blt(t_13.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_14 = ((__nm_btos(t_13)) as i128);
t_15 = Big::S(0i64);
if (((__nm_blt(t_15.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_15.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_16 = ((__nm_btos(t_15)) as i128);
t_17 = Big::S(0i64);
if (((__nm_blt(t_17.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_18 = ((__nm_btos(t_17)) as i128);
t_19 = k_std_map_empty_7a2b7f79();
r_21 = Tstrata_kernel_summary_Acc { f_0: t_14, f_1: t_16, f_2: t_18, f_3: t_19 };
}
__nm_Tstd_Option_f4e30456::C1(__f0) => {
let mut v_20: Tstrata_kernel_summary_Acc;
v_20 = __f0;
r_21 = v_20;
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
t_23 = (x_22.f_0.clone()).wrapping_add(a5);
if ((((((((x_22.f_0.clone()) ^ (t_23))) & (((a5) ^ (t_23))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
x_24 = t_23;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_27 = x_22.f_1.clone();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut t_26: i128;
t_26 = (x_22.f_1.clone()).wrapping_add(a5);
if ((((((((x_22.f_1.clone()) ^ (t_26))) & (((a5) ^ (t_26))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
r_27 = t_26;
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_51 = x_22.f_2.clone();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_29: Tstrata_types_Value;
v_29 = __f0.clone();
r_51 = k_strata_kernel_summary_count_in_f7b5c95d_u_o0(x_4.clone(), v_29, a5, x_22.clone());
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_83 = x_22.f_3;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_53: Tstrata_types_Value;
v_53 = __f0.clone();
r_83 = k_strata_kernel_summary_count_in_f7b5c95d_u_o1(x_4.clone(), x_22, v_53, a5);
}
_ => {
__nm_trap();
}
}
}
x_84 = r_83;
x_85 = Tstrata_kernel_summary_Acc { f_0: x_24, f_1: x_28, f_2: x_52, f_3: x_84 };
t_86 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_87 = k_std_cmp_array_d35884dd(t_86);
t_5 = k_std_map_insert_0cc4fda7_u(t_87, t_5, t_6, x_85);
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

fn k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee() -> Tstd_Option_c822ccc5 { __nm_konst(1043459583269723149u64, "k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee", k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee__nm_init) }

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u_o0(mut x_4: Tstrata_types_AggregateKind, mut v_29: Tstrata_types_Value, mut a5: i128, mut x_22: Tstrata_kernel_summary_Acc) -> i128 {
let mut r_50: i128;
let mut r_51: i128;
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C1 => {
let mut r_39: i128;
{ let __nm_s = v_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_31: i64;
let mut t_32: i128;
let mut t_33: i128;
let mut t_34: i128;
v_31 = __f0;
t_32 = ((v_31) as i128);
t_33 = (a5).wrapping_mul(t_32);
if ((((((a5) == ((340282366920938463463374607431768211455u128 as i128))) as u8)) & ((((t_32) == ((170141183460469231731687303715884105728u128 as i128))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
if ((((a5) != ((0u128 as i128))) as u8)) != 0 {
if ((((((t_33) / (a5))) != (t_32)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
} else {
}
}
t_34 = (x_22.f_2.clone()).wrapping_add(t_33);
if ((((((((x_22.f_2) ^ (t_34))) & (((t_33) ^ (t_34))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
r_39 = t_34;
}
_ => {
r_39 = x_22.f_2;
}
}
}
r_50 = r_39;
}
__nm_Tstrata_types_AggregateKind::C2 => {
let mut r_49: i128;
{ let __nm_s = v_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_41: i64;
let mut t_42: i128;
let mut t_43: i128;
let mut t_44: i128;
v_41 = __f0;
t_42 = ((v_41) as i128);
t_43 = (a5).wrapping_mul(t_42);
if ((((((a5) == ((340282366920938463463374607431768211455u128 as i128))) as u8)) & ((((t_42) == ((170141183460469231731687303715884105728u128 as i128))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
if ((((a5) != ((0u128 as i128))) as u8)) != 0 {
if ((((((t_43) / (a5))) != (t_42)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
} else {
}
}
t_44 = (x_22.f_2.clone()).wrapping_add(t_43);
if ((((((((x_22.f_2) ^ (t_44))) & (((t_43) ^ (t_44))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
r_49 = t_44;
}
_ => {
r_49 = x_22.f_2;
}
}
}
r_50 = r_49;
}
_ => {
r_50 = x_22.f_2;
}
}
}
r_51 = r_50;
return r_51;
}

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u_o1(mut x_4: Tstrata_types_AggregateKind, mut x_22: Tstrata_kernel_summary_Acc, mut v_53: Tstrata_types_Value, mut a5: i128) -> Tstd_Map_787012b6 {
let mut r_82: Tstd_Map_787012b6;
let mut r_83: Tstd_Map_787012b6;
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C3 => {
let mut t_54: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut t_55: Tstd_Option_187c1f22;
let mut r_58: i128;
let mut x_59: i128;
let mut t_60: i128;
let mut x_61: i128;
let mut t_62: Big;
let mut t_63: i128;
let mut t_64: u8;
let mut r_67: Tstd_Map_787012b6;
t_54 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_55 = k_std_map_get_ad644dec_u(t_54, x_22.f_3.clone(), v_53.clone());
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_187c1f22::C0 => {
let mut t_56: Big;
t_56 = Big::S(0i64);
if (((__nm_blt(t_56.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_56.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
r_58 = ((__nm_btos(t_56)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
let mut v_57: i128;
v_57 = __f0;
r_58 = v_57;
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = (x_59).wrapping_add(a5);
if ((((((((x_59) ^ (t_60))) & (((a5) ^ (t_60))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
x_61 = t_60;
t_62 = Big::S(0i64);
if (((__nm_blt(t_62.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_62.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_63 = ((__nm_btos(t_62)) as i128);
t_64 = (((x_61) == (t_63)) as u8);
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
t_65 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_67 = k_std_map_remove_a2a9cecd_u(t_65, x_22.f_3, v_53);
} else {
let mut t_66: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
t_66 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_67 = k_std_map_insert_a1f5ebd0_u(t_66, x_22.f_3, v_53, x_61);
}
r_82 = r_67;
}
__nm_Tstrata_types_AggregateKind::C4 => {
let mut t_68: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut t_69: Tstd_Option_187c1f22;
let mut r_72: i128;
let mut x_73: i128;
let mut t_74: i128;
let mut x_75: i128;
let mut t_76: Big;
let mut t_77: i128;
let mut t_78: u8;
let mut r_81: Tstd_Map_787012b6;
t_68 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_69 = k_std_map_get_ad644dec_u(t_68, x_22.f_3.clone(), v_53.clone());
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_187c1f22::C0 => {
let mut t_70: Big;
t_70 = Big::S(0i64);
if (((__nm_blt(t_70.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_70.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
r_72 = ((__nm_btos(t_70)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
let mut v_71: i128;
v_71 = __f0;
r_72 = v_71;
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
t_74 = (x_73).wrapping_add(a5);
if ((((((((x_73) ^ (t_74))) & (((a5) ^ (t_74))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
x_75 = t_74;
t_76 = Big::S(0i64);
if (((__nm_blt(t_76.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_76.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_77 = ((__nm_btos(t_76)) as i128);
t_78 = (((x_75) == (t_77)) as u8);
if (t_78) != 0 {
let mut t_79: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
t_79 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_81 = k_std_map_remove_a2a9cecd_u(t_79, x_22.f_3, v_53);
} else {
let mut t_80: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
t_80 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_81 = k_std_map_insert_a1f5ebd0_u(t_80, x_22.f_3, v_53, x_75);
}
r_82 = r_81;
}
_ => {
r_82 = x_22.f_3;
}
}
}
r_83 = r_82;
return r_83;
}

pub fn k_strata_kernel_summary_drop_op_5e834778_u(mut a0: Arc<String>, mut a1: Tstrata_types_SchemaVersion) -> Tstrata_types_DeltaOp {
let mut t_0: Tstrata_types_SummaryChange;
let mut t_1: Tstrata_types_SummaryDelta;
t_0 = k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1();
t_1 = Tstrata_types_SummaryDelta { f_0: a0, f_1: a1, f_2: t_0 };
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_1)) };
}

fn k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1__nm_init() -> Tstrata_types_SummaryChange {
return Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C2) };
}

pub fn k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1() -> Tstrata_types_SummaryChange { __nm_konst(8457680777546065777u64, "k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1", k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1__nm_init) }

pub fn k_strata_kernel_summary_fan_out_of_39fb5deb_u(mut a0: Tstrata_kernel_summary_Declared, mut a1: Tstd_Map_a09e0c29, mut a2: Tstrata_types_Record) -> Big {
let mut t_0: u8;
let mut r_2: Big;
t_0 = k_strata_kernel_summary_selected_935e2e75_u(a0.f_0, a2.clone());
if (t_0) != 0 {
let mut t_1: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
t_1 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a2, a0.f_1, a1);
r_2 = __nm_bofu(((({t_1}.len() as u64)) as u128));
} else {
r_2 = Big::S(0i64);
}
return r_2;
}

pub fn k_strata_kernel_summary_fingerprint_b7fb0d1c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared) -> Arc<String> {
let mut t_0: Tstrata_types_AggregateId;
let mut t_1: Tstrata_types_AggregateKind;
let mut t_2: Tstd_Option_e67dac91;
let mut t_3: Tstd_Option_e67dac91;
let mut t_4: Tstd_Option_e67dac91;
let mut t_5: Tstd_Option_e029f5cd;
let mut t_6: u8;
let mut t_7: u32;
let mut t_8: Tstd_Option_d2b846bf;
let mut t_9: Tstd_Option_2ff8609c;
let mut r_13: Tstd_Option_2ff8609c;
let mut x_14: Tstrata_types_AggregateDef;
let mut x_15: Tstd_Map_a09e0c29;
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>;
let mut t_17: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_18: Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json>;
let mut t_19: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>;
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>;
let mut t_21: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>>;
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>;
let mut t_23: Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>;
let mut t_24: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json>;
let mut t_25: Tstrata_types_ObjectTypeId;
let mut t_26: Tstd_Option_28e54c83;
let mut t_27: Arc<Vec<Tstd_Tuple2_51a06575>>;
let mut t_28: Tstd_Tuple4_c8c9642c;
let mut t_29: Tstrata_types_Json;
t_0 = a1.f_1.f_0.clone();
t_1 = a1.f_1.f_1.clone();
t_2 = a1.f_1.f_2.clone();
t_3 = a1.f_1.f_3.clone();
t_4 = a1.f_1.f_4.clone();
t_5 = a1.f_1.f_5.clone();
t_6 = a1.f_1.f_6.clone();
t_7 = a1.f_1.f_7.clone();
t_8 = a1.f_1.f_8.clone();
t_9 = a1.f_1.f_9.clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_13 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc();
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
let mut v_10: Tstrata_types_SummaryDecl;
let mut t_11: Tstd_Set_a4e5261e;
let mut t_12: Tstrata_types_SummaryDecl;
v_10 = __f0;
t_11 = k_std_set_empty_1c7e9b02();
t_12 = Tstrata_types_SummaryDecl { f_0: t_11, f_1: v_10.f_1 };
r_13 = Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
x_14 = Tstrata_types_AggregateDef { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: r_13 };
x_15 = k_strata_kernel_summary_types_of_0fb3112a_u(a0, a1.f_0.clone(), a1.f_1);
t_16 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_18 = k_strata_kernel_json_option_267e642b(t_17);
t_19 = { (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> Tstrata_types_Json { k_strata_kernel_json_types_AggregateDef_b87d28b2(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>) };
t_20 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_21 = k_strata_kernel_json_tuple2_0a2ec1e0(t_20);
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldType_82f7fbc6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) };
t_23 = (&*(t_21))(t_22);
t_24 = k_strata_kernel_json_array_77b9ccd3(t_23);
t_25 = a1.f_0.f_1.clone();
t_26 = a1.f_0.f_2;
t_27 = k_std_map_entries_1368d713(x_15);
t_28 = Tstd_Tuple4_c8c9642c { f_0: t_25, f_1: t_26, f_2: x_14, f_3: t_27 };
t_29 = k_strata_kernel_json_tuple4_ec23b125_u(t_16, t_18, t_19, t_24, t_28);
return k_strata_kernel_canon_canonical_json_57023ca2(t_29);
}

fn k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc__nm_init() -> Tstd_Option_2ff8609c {
return Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) };
}

pub fn k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc() -> Tstd_Option_2ff8609c { __nm_konst(5553376993742851336u64, "k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc", k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc__nm_init) }

pub fn k_strata_kernel_summary_maintain_32b32b98_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut r_317: Tstd_Tuple2_e69f42ba;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_0: Tstrata_types_Result_bf6b37d9;
t_0 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
r_317 = Tstd_Tuple2_e69f42ba { f_0: t_0, f_1: a1 };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_1: Tstrata_types_TenantState;
v_1 = __f0.clone();
r_317 = k_strata_kernel_summary_maintain_32b32b98_u_o0(v_1, a0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_317;
}

fn k_strata_kernel_summary_maintain_32b32b98_u_k0207b766__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares a fan-out cap of "));
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k0207b766() -> Arc<String> { __nm_konst(3398607833485863486u64, "k_strata_kernel_summary_maintain_32b32b98_u_k0207b766", k_strata_kernel_summary_maintain_32b32b98_u_k0207b766__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k15b30178__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k15b30178() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(16568597105679927633u64, "k_strata_kernel_summary_maintain_32b32b98_u_k15b30178", k_strata_kernel_summary_maintain_32b32b98_u_k15b30178__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k1ae6301b__nm_init() -> Arc<String> {
return Arc::new(String::from(" cannot be maintained: "));
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k1ae6301b() -> Arc<String> { __nm_konst(9435938926954832278u64, "k_strata_kernel_summary_maintain_32b32b98_u_k1ae6301b", k_strata_kernel_summary_maintain_32b32b98_u_k1ae6301b__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7__nm_init() -> Tstrata_types_SummaryChange {
return Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C1(0u8)) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7() -> Tstrata_types_SummaryChange { __nm_konst(12856189822450680912u64, "k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7", k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k1d34798b__nm_init() -> Tstd_Option_7beab53f {
return Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C0) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k1d34798b() -> Tstd_Option_7beab53f { __nm_konst(10014464519267303637u64, "k_strata_kernel_summary_maintain_32b32b98_u_k1d34798b", k_strata_kernel_summary_maintain_32b32b98_u_k1d34798b__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(1300558932820442904u64, "k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd", k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k1e19d28b__nm_init() -> Tstrata_types_Result_b549d27f {
let mut t_0: Tstd_Map_70813393;
t_0 = k_std_map_empty_dce0a4cc();
return Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_0)) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k1e19d28b() -> Tstrata_types_Result_b549d27f { __nm_konst(14351356068269217241u64, "k_strata_kernel_summary_maintain_32b32b98_u_k1e19d28b", k_strata_kernel_summary_maintain_32b32b98_u_k1e19d28b__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k37293767__nm_init() -> Arc<String> {
return Arc::new(String::from(", but a record counts toward "));
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k37293767() -> Arc<String> { __nm_konst(18131940878673964436u64, "k_strata_kernel_summary_maintain_32b32b98_u_k37293767", k_strata_kernel_summary_maintain_32b32b98_u_k37293767__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k3edbd054__nm_init() -> Arc<String> {
return Arc::new(String::from(" of its groups"));
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k3edbd054() -> Arc<String> { __nm_konst(8024178163749812277u64, "k_strata_kernel_summary_maintain_32b32b98_u_k3edbd054", k_strata_kernel_summary_maintain_32b32b98_u_k3edbd054__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k4d4e8f4a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k4d4e8f4a() -> Tstrata_types_ErrorKind { __nm_konst(6841677532672231961u64, "k_strata_kernel_summary_maintain_32b32b98_u_k4d4e8f4a", k_strata_kernel_summary_maintain_32b32b98_u_k4d4e8f4a__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k56122e69__nm_init() -> Tstrata_types_Result_96164c01 {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>>;
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
return Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_0)) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k56122e69() -> Tstrata_types_Result_96164c01 { __nm_konst(593669072703952944u64, "k_strata_kernel_summary_maintain_32b32b98_u_k56122e69", k_strata_kernel_summary_maintain_32b32b98_u_k56122e69__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k5bd3e22c__nm_init() -> Tstrata_types_Result_0fb4ac60 {
let mut t_0: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_0)) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k5bd3e22c() -> Tstrata_types_Result_0fb4ac60 { __nm_konst(15522461618705158714u64, "k_strata_kernel_summary_maintain_32b32b98_u_k5bd3e22c", k_strata_kernel_summary_maintain_32b32b98_u_k5bd3e22c__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k6ec855f0__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k6ec855f0() -> Tstrata_types_ErrorKind { __nm_konst(8522150685142853624u64, "k_strata_kernel_summary_maintain_32b32b98_u_k6ec855f0", k_strata_kernel_summary_maintain_32b32b98_u_k6ec855f0__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k8c986cf8__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k8c986cf8() -> Tstd_Option_f8e46209 { __nm_konst(17435243339276560527u64, "k_strata_kernel_summary_maintain_32b32b98_u_k8c986cf8", k_strata_kernel_summary_maintain_32b32b98_u_k8c986cf8__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(5005435333659362168u64, "k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed", k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_kd8bb1d88__nm_init() -> Tstd_Option_00c91c4d {
return Tstd_Option_00c91c4d { v: Arc::new(__nm_Tstd_Option_00c91c4d::C0) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_kd8bb1d88() -> Tstd_Option_00c91c4d { __nm_konst(13041936120184233283u64, "k_strata_kernel_summary_maintain_32b32b98_u_kd8bb1d88", k_strata_kernel_summary_maintain_32b32b98_u_kd8bb1d88__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a__nm_init() -> Arc<String> {
return Arc::new(String::from("summary "));
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a() -> Arc<String> { __nm_konst(4226934067716503706u64, "k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a", k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a__nm_init) }

pub fn k_strata_kernel_summary_maintain_32b32b98_u_l_77(mut a0: Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId {
return a0.f_0;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o0(mut v_1: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut x_2: Tstrata_kernel_rules_Lookup;
let mut x_3: Tstrata_types_TenantSchema;
let mut x_4: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_5: Tstd_Option_7beab53f;
let mut t_6: Tstd_Option_7beab53f;
let mut t_8: u64;
let mut t_9: u64;
let mut x_27: Tstd_Option_7beab53f;
let mut x_28: Tstd_Map_e838bb02;
let mut r_30: Tstrata_types_TenantSchema;
let mut x_31: Tstrata_types_TenantSchema;
let mut x_32: Tstd_Map_e838bb02;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: u8;
let mut r_38: u8;
let mut r_316: Tstd_Tuple2_e69f42ba;
let mut r_317: Tstd_Tuple2_e69f42ba;
x_2 = Tstrata_kernel_rules_Lookup { f_0: v_1.clone(), f_1: a0.f_2.clone() };
x_3 = v_1.f_5.clone();
x_4 = a1.f_0.f_5.clone();
t_5 = k_strata_kernel_summary_maintain_32b32b98_u_k1d34798b();
t_6 = t_5;
t_8 = 0u64;
t_9 = (x_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_7: Tstrata_types_DeltaOp;
let mut r_26: Tstd_Option_7beab53f;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = x_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
let mut v_12: Tstrata_types_TenantSchema;
v_12 = __f0;
r_26 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_12)) };
}
_ => {
r_26 = t_6;
}
}
}
t_6 = r_26;
t_8 = (t_8).wrapping_add(1u64);
}
x_27 = t_6;
x_28 = k_strata_kernel_summary_declared_36903441(x_3.clone());
{ let __nm_s = x_27.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
r_30 = x_3.clone();
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
let mut v_29: Tstrata_types_TenantSchema;
v_29 = __f0.clone();
r_30 = v_29;
}
_ => {
__nm_trap();
}
}
}
x_31 = r_30;
x_32 = k_strata_kernel_summary_declared_36903441(x_31.clone());
t_33 = k_std_map_size_69493af4(x_28.clone());
t_34 = Big::S(0i64);
t_35 = __nm_beq(t_33, t_34);
if (t_35) != 0 {
let mut t_36: Big;
let mut t_37: Big;
t_36 = k_std_map_size_69493af4(x_32.clone());
t_37 = Big::S(0i64);
r_38 = __nm_beq(t_36, t_37);
} else {
r_38 = 0u8;
}
if (r_38) != 0 {
let mut t_39: Tstrata_types_Result_bf6b37d9;
t_39 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
r_316 = Tstd_Tuple2_e69f42ba { f_0: t_39, f_1: a1 };
} else {
r_316 = k_strata_kernel_summary_maintain_32b32b98_u_o1(x_4, x_27, x_3, x_32, a0, v_1, x_2, x_31, a1, x_28);
}
r_317 = r_316;
return r_317;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o1(mut x_4: Arc<Vec<Tstrata_types_DeltaOp>>, mut x_27: Tstd_Option_7beab53f, mut x_3: Tstrata_types_TenantSchema, mut x_32: Tstd_Map_e838bb02, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut x_2: Tstrata_kernel_rules_Lookup, mut x_31: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TransitionResult, mut x_28: Tstd_Map_e838bb02) -> Tstd_Tuple2_e69f42ba {
let mut t_40: Tstd_Map_3aa39e81;
let mut t_41: Tstd_Map_3aa39e81;
let mut t_43: u64;
let mut t_44: u64;
let mut x_74: Tstd_Map_3aa39e81;
let mut t_75: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_76: Arc<Vec<Tstd_Tuple2_da862ef4>>;
let mut t_78: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId>;
let mut t_79: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_80: u64;
let mut t_81: u64;
let mut x_83: Tstd_Set_ea0251ef;
let mut r_315: Tstd_Tuple2_e69f42ba;
let mut r_316: Tstd_Tuple2_e69f42ba;
t_40 = k_std_map_empty_8dff5603();
t_41 = t_40;
t_43 = 0u64;
t_44 = (x_4.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_42: Tstrata_types_DeltaOp;
let mut r_73: Tstd_Map_3aa39e81;
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = x_4[__nm_ix(t_43)].clone();
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
let mut v_50: Tstrata_types_Record;
let mut t_51: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_52: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_53: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_54: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_55: Tstd_Tuple2_da862ef4;
let mut t_56: Tstd_Option_f8e46209;
v_50 = __f0;
t_51 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_52 = k_std_Tuple2_cmp_5f72b2af(t_51);
t_53 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_54 = (&*(t_52))(t_53);
t_55 = Tstd_Tuple2_da862ef4 { f_0: v_50.f_1.clone(), f_1: v_50.f_0.clone() };
t_56 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_50)) };
r_73 = k_std_map_insert_29d0893e_u(t_54, t_41, t_55, t_56);
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
let mut v_57: Tstrata_types_ObjectTypeId;
let mut v_58: Tstrata_types_RecordId;
let mut t_59: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_60: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_61: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_62: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_63: Tstd_Tuple2_da862ef4;
let mut t_64: Tstd_Option_f8e46209;
v_57 = __f0;
v_58 = __f1;
t_59 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_60 = k_std_Tuple2_cmp_5f72b2af(t_59);
t_61 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_62 = (&*(t_60))(t_61);
t_63 = Tstd_Tuple2_da862ef4 { f_0: v_57, f_1: v_58 };
t_64 = k_strata_kernel_summary_maintain_32b32b98_u_k8c986cf8();
r_73 = k_std_map_insert_29d0893e_u(t_62, t_41, t_63, t_64);
}
_ => {
r_73 = t_41;
}
}
}
t_41 = r_73;
t_43 = (t_43).wrapping_add(1u64);
}
x_74 = t_41;
t_75 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_76 = k_std_map_keys_df7e4cb9(x_74.clone());
t_78 = { (Arc::new(move |_a0: Tstd_Tuple2_da862ef4| -> Tstrata_types_ObjectTypeId { k_strata_kernel_summary_maintain_32b32b98_u_l_77(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId>) };
t_79 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_80 = 0u64;
t_81 = (t_76.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
{ let __v = (&*(t_78.clone()))(t_76[__nm_ix(t_80)].clone()); __nm_push("strata.kernel.summary.maintain", &mut t_79, __v); }
t_80 = (t_80).wrapping_add(1u64);
}
x_83 = k_std_set_of_array_d9fc5f50_u(t_75, t_79);
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
r_315 = k_strata_kernel_summary_maintain_32b32b98_u_o2(x_3, x_32, a0, v_1, x_2, x_31, x_74, x_4, a1);
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
let mut v_184: Tstrata_types_TenantSchema;
v_184 = __f0;
r_315 = k_strata_kernel_summary_maintain_32b32b98_u_o4(v_184, x_28, x_32, x_3, x_83, a0, v_1, x_2, x_74, x_4, a1);
}
_ => {
__nm_trap();
}
}
}
r_316 = r_315;
return r_316;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o2(mut x_3: Tstrata_types_TenantSchema, mut x_32: Tstd_Map_e838bb02, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut x_2: Tstrata_kernel_rules_Lookup, mut x_31: Tstrata_types_TenantSchema, mut x_74: Tstd_Map_3aa39e81, mut x_4: Arc<Vec<Tstrata_types_DeltaOp>>, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut x_84: Tstrata_types_SchemaVersion;
let mut t_85: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_86: Tstrata_types_Result_96164c01;
let mut t_87: Tstrata_types_Result_96164c01;
let mut t_89: u64;
let mut t_90: u64;
let mut r_183: Tstd_Tuple2_e69f42ba;
let mut r_315: Tstd_Tuple2_e69f42ba;
x_84 = x_3.f_0;
t_85 = k_std_map_entries_0733fae9(x_32);
t_86 = k_strata_kernel_summary_maintain_32b32b98_u_k56122e69();
t_87 = t_86;
t_89 = 0u64;
t_90 = (t_85.len() as u64);
'l_L_91: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_88: Tstd_Tuple2_adeac801;
let mut r_175: Tstrata_types_Result_96164c01;
if ((((t_89) >= (t_90)) as u8)) != 0 {
break 'l_L_91;
} else {
}
t_88 = t_85[__nm_ix(t_89)].clone();
{ let __nm_s = t_87.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
let mut v_92: Arc<Vec<Tstrata_types_DeltaOp>>;
v_92 = __f0.clone();
r_175 = k_strata_kernel_summary_maintain_32b32b98_u_o3(a0.clone(), v_1.clone(), t_88, x_2.clone(), x_31.clone(), x_74.clone(), x_84.clone(), v_92);
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
r_175 = t_87;
}
_ => {
__nm_trap();
}
}
}
t_87 = r_175;
t_89 = (t_89).wrapping_add(1u64);
}
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
let mut v_176: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_177: Tstrata_types_Result_bf6b37d9;
let mut t_178: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_179: Tstrata_types_StateDelta;
let mut t_180: Tstrata_types_TransitionResult;
v_176 = __f0;
t_177 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
t_178 = k_std_array_concat_a6e108f0_u(x_4, v_176);
t_179 = Tstrata_types_StateDelta { f_5: t_178, ..a1.f_0 };
t_180 = Tstrata_types_TransitionResult { f_0: t_179, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_183 = Tstd_Tuple2_e69f42ba { f_0: t_177, f_1: t_180 };
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
let mut v_181: Tstrata_types_DomainError;
let mut t_182: Tstrata_types_Result_bf6b37d9;
v_181 = __f0;
t_182 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_181)) };
r_183 = Tstd_Tuple2_e69f42ba { f_0: t_182, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_183;
return r_315;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o3(mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut t_88: Tstd_Tuple2_adeac801, mut x_2: Tstrata_kernel_rules_Lookup, mut x_31: Tstrata_types_TenantSchema, mut x_74: Tstd_Map_3aa39e81, mut x_84: Tstrata_types_SchemaVersion, mut v_92: Arc<Vec<Tstrata_types_DeltaOp>>) -> Tstrata_types_Result_96164c01 {
let mut t_93: u8;
let mut r_94: Tstd_Option_00c91c4d;
let mut x_95: Tstd_Option_00c91c4d;
let mut r_173: Tstrata_types_Result_96164c01;
let mut r_175: Tstrata_types_Result_96164c01;
t_93 = k_strata_kernel_summary_unready_e9dcae5c_u(a0, v_1, t_88.f_0.clone());
if (t_93) != 0 {
r_94 = k_strata_kernel_summary_build_in_commit_be172949_u(x_2.clone(), x_31.clone(), t_88.f_0.clone(), x_74.clone());
} else {
r_94 = k_strata_kernel_summary_maintain_32b32b98_u_kd8bb1d88();
}
x_95 = r_94;
{ let __nm_s = x_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_00c91c4d::C0 => {
let mut t_96: Tstrata_types_QueryDef;
let mut t_97: Tstrata_types_AggregateDef;
let mut x_98: Tstd_Map_a09e0c29;
let mut t_99: Arc<Vec<Tstd_Tuple2_ad008f3c>>;
let mut t_100: Tstrata_types_Result_b549d27f;
let mut t_101: Tstrata_types_Result_b549d27f;
let mut t_103: u64;
let mut t_104: u64;
let mut r_169: Tstrata_types_Result_96164c01;
t_96 = t_88.f_1.f_0.clone();
t_97 = t_88.f_1.f_1.clone();
x_98 = k_strata_kernel_summary_types_of_0fb3112a_u(x_31, t_96, t_97);
t_99 = k_std_map_entries_cec10773(x_74);
t_100 = k_strata_kernel_summary_maintain_32b32b98_u_k1e19d28b();
t_101 = t_100;
t_103 = 0u64;
t_104 = (t_99.len() as u64);
'l_L_105: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_102: Tstd_Tuple2_ad008f3c;
let mut r_155: Tstrata_types_Result_b549d27f;
if ((((t_103) >= (t_104)) as u8)) != 0 {
break 'l_L_105;
} else {
}
t_102 = t_99[__nm_ix(t_103)].clone();
{ let __nm_s = t_101.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_b549d27f::C0(__f0) => {
let mut v_106: Tstd_Map_70813393;
let mut t_107: Tstrata_types_ObjectTypeId;
let mut t_108: Tstrata_types_QueryDef;
let mut t_109: u8;
let mut t_110: u8;
let mut r_153: Tstrata_types_Result_b549d27f;
v_106 = __f0.clone();
t_107 = t_102.f_0.f_0.clone();
t_108 = t_88.f_1.f_0.clone();
t_109 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_107, t_108.f_1);
t_110 = ((t_109) ^ (1u8));
if (t_110) != 0 {
r_153 = t_101;
} else {
let mut r_112: u8;
let mut x_113: u8;
let mut t_114: Tstrata_types_ObjectTypeId;
let mut t_115: Tstrata_types_RecordId;
let mut t_116: Tstrata_types_Result_0fb4ac60;
let mut r_120: Tstrata_types_Result_0fb4ac60;
let mut r_152: Tstrata_types_Result_b549d27f;
{ let __nm_s = t_102.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_112 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_111: Tstrata_types_Record;
v_111 = __f0.clone();
r_112 = (((v_111.f_2) == (1u64)) as u8);
}
_ => {
__nm_trap();
}
}
}
x_113 = r_112;
t_114 = t_102.f_0.f_0.clone();
t_115 = t_102.f_0.f_1;
t_116 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(x_2.clone(), t_114, t_115);
{ let __nm_s = t_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_117: Tstd_Option_f8e46209;
v_117 = __f0;
r_120 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_117)) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_118: Tstrata_types_DomainError;
let mut r_119: Tstrata_types_Result_0fb4ac60;
v_118 = __f0;
if (x_113) != 0 {
r_119 = k_strata_kernel_summary_maintain_32b32b98_u_k5bd3e22c();
} else {
r_119 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_118)) };
}
r_120 = r_119;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_121: Tstd_Option_f8e46209;
let mut r_123: Big;
let mut x_124: Big;
let mut r_150: Tstrata_types_Result_b549d27f;
v_121 = __f0;
{ let __nm_s = v_121.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_123 = Big::S(0i64);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_122: Tstrata_types_Record;
v_122 = __f0.clone();
r_123 = k_strata_kernel_summary_fan_out_of_39fb5deb_u(t_88.f_1.clone(), x_98.clone(), v_122);
}
_ => {
__nm_trap();
}
}
}
x_124 = r_123;
{ let __nm_s = v_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
let mut r_132: Tstrata_types_Result_b549d27f;
{ let __nm_s = t_102.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_132 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(v_106)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_125: Tstrata_types_Record;
let mut t_126: Big;
let mut t_127: i128;
let mut t_128: Tstd_Tuple2_5c771781;
let mut r_131: Tstrata_types_Result_b549d27f;
v_125 = __f0;
t_126 = Big::S(1i64);
if (((__nm_blt(t_126.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_126.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_127 = ((__nm_btos(t_126)) as i128);
t_128 = k_strata_kernel_summary_contribute_d04267b6_u(v_106, t_88.f_1.clone(), x_98.clone(), v_125, t_127, x_124);
{ let __nm_s = t_128.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_131 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_128.f_1)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_130: Tstrata_types_DomainError;
v_130 = __f0;
r_131 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_130)) };
}
_ => {
__nm_trap();
}
}
}
r_132 = r_131;
}
_ => {
__nm_trap();
}
}
}
r_150 = r_132;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_133: Tstrata_types_Record;
let mut t_134: Big;
let mut t_135: i128;
let mut t_136: i128;
let mut t_137: Big;
let mut t_138: Tstd_Tuple2_5c771781;
let mut r_149: Tstrata_types_Result_b549d27f;
v_133 = __f0;
t_134 = Big::S(1i64);
if (((__nm_blt(t_134.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_134.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_135 = ((__nm_btos(t_134)) as i128);
t_136 = ((0u128 as i128)).wrapping_sub(t_135);
t_137 = Big::S(0i64);
t_138 = k_strata_kernel_summary_contribute_d04267b6_u(v_106, t_88.f_1.clone(), x_98.clone(), v_133, t_136, t_137);
{ let __nm_s = t_138.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut r_147: Tstrata_types_Result_b549d27f;
{ let __nm_s = t_102.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_147 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_138.f_1)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_140: Tstrata_types_Record;
let mut t_141: Big;
let mut t_142: i128;
let mut t_143: Tstd_Tuple2_5c771781;
let mut r_146: Tstrata_types_Result_b549d27f;
v_140 = __f0;
t_141 = Big::S(1i64);
if (((__nm_blt(t_141.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_141.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_142 = ((__nm_btos(t_141)) as i128);
t_143 = k_strata_kernel_summary_contribute_d04267b6_u(t_138.f_1, t_88.f_1.clone(), x_98.clone(), v_140, t_142, x_124);
{ let __nm_s = t_143.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_146 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_143.f_1)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_145: Tstrata_types_DomainError;
v_145 = __f0;
r_146 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_145)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_146;
}
_ => {
__nm_trap();
}
}
}
r_149 = r_147;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_148: Tstrata_types_DomainError;
v_148 = __f0;
r_149 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_148)) };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_149;
}
_ => {
__nm_trap();
}
}
}
r_152 = r_150;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_151: Tstrata_types_DomainError;
v_151 = __f0;
r_152 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_151)) };
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
}
r_155 = r_153;
}
__nm_Tstrata_types_Result_b549d27f::C1(__f0) => {
r_155 = t_101;
}
_ => {
__nm_trap();
}
}
}
t_101 = r_155;
t_103 = (t_103).wrapping_add(1u64);
}
{ let __nm_s = t_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b549d27f::C0(__f0) => {
let mut v_156: Tstd_Map_70813393;
let mut x_157: Arc<Vec<Tstrata_types_SummaryGroup>>;
let mut t_158: Big;
let mut t_159: Big;
let mut t_160: u8;
let mut t_161: u8;
let mut r_167: Tstrata_types_Result_96164c01;
v_156 = __f0;
x_157 = k_strata_kernel_summary_to_groups_9e5814fd(v_156);
t_158 = __nm_bofu((((x_157.len() as u64)) as u128));
t_159 = Big::S(0i64);
t_160 = __nm_beq(t_158, t_159);
t_161 = ((t_160) ^ (1u8));
if (t_161) != 0 {
let mut t_162: Arc<String>;
let mut t_163: Tstrata_types_SummaryChange;
let mut t_164: Tstrata_types_SummaryDelta;
let mut t_165: Tstrata_types_DeltaOp;
let mut t_166: Arc<Vec<Tstrata_types_DeltaOp>>;
t_162 = k_strata_kernel_summary_Declared_key_486709be(t_88.f_1);
t_163 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C0(x_157)) };
t_164 = Tstrata_types_SummaryDelta { f_0: t_162, f_1: x_84, f_2: t_163 };
t_165 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_164)) };
t_166 = { let mut __t = v_92; let __v = t_165; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_167 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_166)) };
} else {
r_167 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(v_92)) };
}
r_169 = r_167;
}
__nm_Tstrata_types_Result_b549d27f::C1(__f0) => {
let mut v_168: Tstrata_types_DomainError;
v_168 = __f0;
r_169 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(v_168)) };
}
_ => {
__nm_trap();
}
}
}
r_173 = r_169;
}
__nm_Tstd_Option_00c91c4d::C1(__f0) => {
let mut v_170: Tstd_Tuple2_0451acd2;
let mut t_171: Tstrata_types_DeltaOp;
let mut t_172: Arc<Vec<Tstrata_types_DeltaOp>>;
v_170 = __f0;
t_171 = k_strata_kernel_summary_rebuild_op_bf4eba31_u(t_88.f_0, v_170.f_0);
t_172 = { let mut __t = v_92; let __v = t_171; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_173 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_172)) };
}
_ => {
__nm_trap();
}
}
}
r_175 = r_173;
return r_175;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o4(mut v_184: Tstrata_types_TenantSchema, mut x_28: Tstd_Map_e838bb02, mut x_32: Tstd_Map_e838bb02, mut x_3: Tstrata_types_TenantSchema, mut x_83: Tstd_Set_ea0251ef, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut x_2: Tstrata_kernel_rules_Lookup, mut x_74: Tstd_Map_3aa39e81, mut x_4: Arc<Vec<Tstrata_types_DeltaOp>>, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut x_185: Tstrata_types_SchemaVersion;
let mut t_186: Arc<Vec<Arc<String>>>;
let mut t_187: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_188: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_190: u64;
let mut t_191: u64;
let mut x_198: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_199: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_200: Tstrata_types_Result_96164c01;
let mut t_201: Tstrata_types_Result_96164c01;
let mut t_203: u64;
let mut t_204: u64;
let mut r_314: Tstd_Tuple2_e69f42ba;
let mut r_315: Tstd_Tuple2_e69f42ba;
x_185 = v_184.f_0.clone();
t_186 = k_std_map_keys_de534487(x_28.clone());
t_187 = k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed();
t_188 = t_187;
t_190 = 0u64;
t_191 = (t_186.len() as u64);
'l_L_192: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_189: Arc<String>;
let mut t_193: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_194: u8;
let mut t_195: u8;
let mut r_197: Arc<Vec<Tstrata_types_DeltaOp>>;
if ((((t_190) >= (t_191)) as u8)) != 0 {
break 'l_L_192;
} else {
}
t_189 = t_186[__nm_ix(t_190)].clone();
t_193 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_194 = k_std_map_has_0cafb61a_u(t_193, x_32.clone(), t_189.clone());
t_195 = ((t_194) ^ (1u8));
if (t_195) != 0 {
let mut t_196: Tstrata_types_DeltaOp;
t_196 = k_strata_kernel_summary_drop_op_5e834778_u(t_189, x_185.clone());
r_197 = { let mut __t = t_188; let __v = t_196; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
} else {
r_197 = t_188;
}
t_188 = r_197;
t_190 = (t_190).wrapping_add(1u64);
}
x_198 = t_188;
t_199 = k_std_map_entries_0733fae9(x_32);
t_200 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(x_198)) };
t_201 = t_200;
t_203 = 0u64;
t_204 = (t_199.len() as u64);
'l_L_205: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_202: Tstd_Tuple2_adeac801;
let mut r_306: Tstrata_types_Result_96164c01;
if ((((t_203) >= (t_204)) as u8)) != 0 {
break 'l_L_205;
} else {
}
t_202 = t_199[__nm_ix(t_203)].clone();
{ let __nm_s = t_201.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
let mut v_206: Arc<Vec<Tstrata_types_DeltaOp>>;
v_206 = __f0.clone();
r_306 = k_strata_kernel_summary_maintain_32b32b98_u_o5(t_202, x_28.clone(), x_3.clone(), v_184.clone(), x_83.clone(), a0.clone(), v_1.clone(), x_2.clone(), x_74.clone(), x_185.clone(), v_206);
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
r_306 = t_201;
}
_ => {
__nm_trap();
}
}
}
t_201 = r_306;
t_203 = (t_203).wrapping_add(1u64);
}
{ let __nm_s = t_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
let mut v_307: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_308: Tstrata_types_Result_bf6b37d9;
let mut t_309: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_310: Tstrata_types_StateDelta;
let mut t_311: Tstrata_types_TransitionResult;
v_307 = __f0;
t_308 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
t_309 = k_std_array_concat_a6e108f0_u(x_4, v_307);
t_310 = Tstrata_types_StateDelta { f_5: t_309, ..a1.f_0 };
t_311 = Tstrata_types_TransitionResult { f_0: t_310, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_314 = Tstd_Tuple2_e69f42ba { f_0: t_308, f_1: t_311 };
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
let mut v_312: Tstrata_types_DomainError;
let mut t_313: Tstrata_types_Result_bf6b37d9;
v_312 = __f0;
t_313 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_312)) };
r_314 = Tstd_Tuple2_e69f42ba { f_0: t_313, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_314;
return r_315;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o5(mut t_202: Tstd_Tuple2_adeac801, mut x_28: Tstd_Map_e838bb02, mut x_3: Tstrata_types_TenantSchema, mut v_184: Tstrata_types_TenantSchema, mut x_83: Tstd_Set_ea0251ef, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut x_2: Tstrata_kernel_rules_Lookup, mut x_74: Tstd_Map_3aa39e81, mut x_185: Tstrata_types_SchemaVersion, mut v_206: Arc<Vec<Tstrata_types_DeltaOp>>) -> Tstrata_types_Result_96164c01 {
let mut t_207: Tstrata_types_QueryDef;
let mut x_208: Tstrata_types_ObjectTypeId;
let mut t_209: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_210: Tstd_Option_0802e22f;
let mut r_214: u8;
let mut x_215: u8;
let mut r_220: u8;
let mut x_221: u8;
let mut t_222: Tstrata_types_Result_6525f067;
let mut r_304: Tstrata_types_Result_96164c01;
let mut r_306: Tstrata_types_Result_96164c01;
t_207 = t_202.f_1.f_0.clone();
x_208 = t_207.f_1;
t_209 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_210 = k_std_map_get_fde456ee_u(t_209, x_28, t_202.f_0.clone());
{ let __nm_s = x_210.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_214 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_211: Tstrata_kernel_summary_Declared;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
v_211 = __f0.clone();
t_212 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(x_3.clone(), v_211);
t_213 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(v_184.clone(), t_202.f_1.clone());
r_214 = k_std_eq_str_3d2bf7a2_u(t_212, t_213);
}
_ => {
__nm_trap();
}
}
}
x_215 = r_214;
{ let __nm_s = x_210.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_220 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_216: Tstrata_kernel_summary_Declared;
let mut t_217: Tstrata_types_SummaryDecl;
let mut t_218: u8;
let mut r_219: u8;
v_216 = __f0.clone();
t_217 = t_202.f_1.f_2.clone();
t_218 = k_strata_types_SummaryDecl_eq_3a8cb45e_u(v_216.f_2, t_217);
if (t_218) != 0 {
r_219 = x_215;
} else {
r_219 = 0u8;
}
r_220 = r_219;
}
_ => {
__nm_trap();
}
}
}
x_221 = r_220;
t_222 = k_strata_kernel_summary_eligibility_aee1c6dd_u(v_184.clone(), t_202.f_1.clone());
{ let __nm_s = t_222;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_304 = k_strata_kernel_summary_maintain_32b32b98_u_o6(x_210, x_3, x_83, x_208, a0, v_1, t_202, x_215, x_2, v_184, x_74, x_185, v_206);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_287: Arc<String>;
v_287 = __f0;
r_304 = k_strata_kernel_summary_maintain_32b32b98_u_o7(x_221, t_202, v_287, x_185, v_206);
}
_ => {
__nm_trap();
}
}
}
r_306 = r_304;
return r_306;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o6(mut x_210: Tstd_Option_0802e22f, mut x_3: Tstrata_types_TenantSchema, mut x_83: Tstd_Set_ea0251ef, mut x_208: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut t_202: Tstd_Tuple2_adeac801, mut x_215: u8, mut x_2: Tstrata_kernel_rules_Lookup, mut v_184: Tstrata_types_TenantSchema, mut x_74: Tstd_Map_3aa39e81, mut x_185: Tstrata_types_SchemaVersion, mut v_206: Arc<Vec<Tstrata_types_DeltaOp>>) -> Tstrata_types_Result_96164c01 {
let mut r_229: u8;
let mut x_230: u8;
let mut t_231: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_232: u8;
let mut x_233: u8;
let mut r_236: u8;
let mut r_286: Tstrata_types_Result_96164c01;
let mut r_304: Tstrata_types_Result_96164c01;
{ let __nm_s = x_210;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_229 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_224: Tstrata_kernel_summary_Declared;
let mut t_225: Tstrata_types_Result_6525f067;
let mut r_228: u8;
v_224 = __f0;
t_225 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_3, v_224);
{ let __nm_s = t_225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_228 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_228 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_229 = r_228;
}
_ => {
__nm_trap();
}
}
}
x_230 = r_229;
t_231 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_232 = k_std_set_has_8a7a6b7d_u(t_231, x_83, x_208.clone());
x_233 = k_strata_kernel_summary_unready_e9dcae5c_u(a0.clone(), v_1, t_202.f_0.clone());
if (x_233) != 0 {
let mut t_234: Tstrata_types_StateNeed;
let mut t_235: u8;
t_234 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(x_208.clone())) };
t_235 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_2, t_234);
r_236 = ((t_235) ^ (1u8));
} else {
r_236 = 0u8;
}
if (r_236) != 0 {
let mut t_237: Tstrata_types_StateNeed;
let mut t_238: Tstrata_types_DomainError;
t_237 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(x_208)) };
t_238 = k_strata_kernel_rules_insufficient_f1fa08ec(t_237);
r_286 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_238)) };
} else {
let mut t_239: u8;
let mut t_240: u8;
let mut t_241: u8;
let mut t_242: u8;
let mut t_243: u8;
let mut r_285: Tstrata_types_Result_96164c01;
t_239 = ((x_215) ^ (1u8));
t_240 = ((x_230) ^ (1u8));
t_241 = ((t_239) | (t_240));
t_242 = ((t_241) | (x_232));
t_243 = ((t_242) | (x_233));
if (t_243) != 0 {
let mut t_244: Tstd_Option_00c91c4d;
let mut r_284: Tstrata_types_Result_96164c01;
t_244 = k_strata_kernel_summary_build_in_commit_be172949_u(x_2, v_184, t_202.f_0.clone(), x_74);
{ let __nm_s = t_244;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_00c91c4d::C0 => {
let mut t_245: Tstrata_types_SummaryChange;
let mut t_246: Tstrata_types_SummaryDelta;
let mut t_247: Tstrata_types_DeltaOp;
let mut t_248: Arc<Vec<Tstrata_types_DeltaOp>>;
t_245 = k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7();
t_246 = Tstrata_types_SummaryDelta { f_0: t_202.f_0, f_1: x_185, f_2: t_245 };
t_247 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_246)) };
t_248 = { let mut __t = v_206; let __v = t_247; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_284 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_248)) };
}
__nm_Tstd_Option_00c91c4d::C1(__f0) => {
let mut v_249: Tstd_Tuple2_0451acd2;
let mut t_250: u8;
let mut r_255: u8;
let mut r_283: Tstrata_types_Result_96164c01;
v_249 = __f0;
t_250 = ((x_215) ^ (1u8));
if (t_250) != 0 {
let mut t_251: Tstrata_types_SummaryDecl;
let mut r_254: u8;
t_251 = t_202.f_1.f_2.clone();
{ let __nm_s = t_251.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_254 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_252: u32;
let mut t_253: Big;
v_252 = __f0;
t_253 = __nm_bofu(((v_252) as u128));
r_254 = __nm_blt(t_253, v_249.f_1.clone());
}
_ => {
__nm_trap();
}
}
}
r_255 = r_254;
} else {
r_255 = 0u8;
}
if (r_255) != 0 {
let mut t_256: Arc<String>;
let mut t_257: Arc<String>;
let mut t_258: Arc<String>;
let mut t_259: Arc<String>;
let mut t_260: Tstrata_types_SummaryDecl;
let mut r_262: u32;
let mut t_263: Big;
let mut t_264: Arc<String>;
let mut t_265: Arc<String>;
let mut t_266: Arc<String>;
let mut t_267: Arc<String>;
let mut t_268: Arc<String>;
let mut t_269: Arc<String>;
let mut t_270: Arc<String>;
let mut x_271: Arc<String>;
let mut t_272: Tstrata_types_ErrorKind;
let mut t_273: Tstrata_types_DomainError;
let mut t_274: Arc<Vec<Tstrata_types_Check>>;
let mut t_275: Arc<String>;
let mut t_276: Tstrata_types_Check;
let mut t_277: Arc<Vec<Tstrata_types_Check>>;
let mut t_278: Tstrata_types_DomainError;
t_256 = k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a();
t_257 = __nm_cat(t_256, &*{t_202.f_0});
t_258 = k_strata_kernel_summary_maintain_32b32b98_u_k0207b766();
t_259 = __nm_cat(t_257, &*{t_258});
t_260 = t_202.f_1.f_2;
{ let __nm_s = t_260.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_262 = 0u32;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_261: u32;
v_261 = __f0;
r_262 = v_261;
}
_ => {
__nm_trap();
}
}
}
t_263 = __nm_bofu(((r_262) as u128));
t_264 = __nm_bdec(t_263);
t_265 = __nm_cat(t_259, &*{t_264});
t_266 = k_strata_kernel_summary_maintain_32b32b98_u_k37293767();
t_267 = __nm_cat(t_265, &*{t_266});
t_268 = __nm_bdec(v_249.f_1);
t_269 = __nm_cat(t_267, &*{t_268});
t_270 = k_strata_kernel_summary_maintain_32b32b98_u_k3edbd054();
x_271 = __nm_cat(t_269, &*{t_270});
t_272 = k_strata_kernel_summary_maintain_32b32b98_u_k4d4e8f4a();
t_273 = k_strata_kernel_intent_DomainError_new_996df661_u(t_272, x_271.clone());
t_274 = k_strata_kernel_summary_maintain_32b32b98_u_k15b30178();
t_275 = k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(0u8);
t_276 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_275, x_271);
t_277 = { let mut __t = t_274; let __v = t_276; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
t_278 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_273, t_277);
r_283 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_278)) };
} else {
let mut t_279: Tstrata_types_SummaryChange;
let mut t_280: Tstrata_types_SummaryDelta;
let mut t_281: Tstrata_types_DeltaOp;
let mut t_282: Arc<Vec<Tstrata_types_DeltaOp>>;
t_279 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C3(v_249.f_0)) };
t_280 = Tstrata_types_SummaryDelta { f_0: t_202.f_0, f_1: x_185, f_2: t_279 };
t_281 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_280)) };
t_282 = { let mut __t = v_206; let __v = t_281; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_283 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_282)) };
}
r_284 = r_283;
}
_ => {
__nm_trap();
}
}
}
r_285 = r_284;
} else {
r_285 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(v_206)) };
}
r_286 = r_285;
}
r_304 = r_286;
return r_304;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o7(mut x_221: u8, mut t_202: Tstd_Tuple2_adeac801, mut v_287: Arc<String>, mut x_185: Tstrata_types_SchemaVersion, mut v_206: Arc<Vec<Tstrata_types_DeltaOp>>) -> Tstrata_types_Result_96164c01 {
let mut t_288: u8;
let mut r_303: Tstrata_types_Result_96164c01;
let mut r_304: Tstrata_types_Result_96164c01;
t_288 = ((x_221) ^ (1u8));
if (t_288) != 0 {
let mut t_289: Arc<String>;
let mut t_290: Arc<String>;
let mut t_291: Arc<String>;
let mut t_292: Arc<String>;
let mut x_293: Arc<String>;
let mut t_294: Tstrata_types_ErrorKind;
let mut t_295: Tstrata_types_DomainError;
let mut t_296: Arc<Vec<Tstrata_types_Check>>;
let mut t_297: Arc<String>;
let mut t_298: Tstrata_types_Check;
let mut t_299: Arc<Vec<Tstrata_types_Check>>;
let mut t_300: Tstrata_types_DomainError;
t_289 = k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a();
t_290 = __nm_cat(t_289, &*{t_202.f_0});
t_291 = k_strata_kernel_summary_maintain_32b32b98_u_k1ae6301b();
t_292 = __nm_cat(t_290, &*{t_291});
x_293 = __nm_cat(t_292, &*{v_287});
t_294 = k_strata_kernel_summary_maintain_32b32b98_u_k6ec855f0();
t_295 = k_strata_kernel_intent_DomainError_new_996df661_u(t_294, x_293.clone());
t_296 = k_strata_kernel_summary_maintain_32b32b98_u_k15b30178();
t_297 = k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc(0u8);
t_298 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_297, x_293);
t_299 = { let mut __t = t_296; let __v = t_298; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
t_300 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_295, t_299);
r_303 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_300)) };
} else {
let mut t_301: Tstrata_types_DeltaOp;
let mut t_302: Arc<Vec<Tstrata_types_DeltaOp>>;
t_301 = k_strata_kernel_summary_drop_op_5e834778_u(t_202.f_0, x_185);
t_302 = { let mut __t = v_206; let __v = t_301; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_303 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_302)) };
}
r_304 = r_303;
return r_304;
}

pub fn k_strata_kernel_summary_rebuild_op_bf4eba31_u(mut a0: Arc<String>, mut a1: Tstrata_types_SummaryState) -> Tstrata_types_DeltaOp {
let mut t_0: Tstrata_types_SummaryChange;
let mut t_1: Tstrata_types_SummaryDelta;
t_0 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C3(a1.clone())) };
t_1 = Tstrata_types_SummaryDelta { f_0: a0, f_1: a1.f_0, f_2: t_0 };
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_1)) };
}

pub fn k_strata_kernel_summary_selected_935e2e75_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstrata_types_Record) -> u8 {
let mut r_14: u8;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_14 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_0: Tstrata_types_Expr;
let mut t_1: Tstd_Option_f8e46209;
let mut t_2: Tstd_Option_f8e46209;
let mut t_3: Tstd_Option_f8e46209;
let mut t_4: Tstd_Map_7ba94ddd;
let mut t_5: Tstrata_types_Timestamp;
let mut t_6: Tstrata_types_Principal;
let mut t_7: Tstd_Set_a4e5261e;
let mut t_8: Tstd_Option_af2ab5ca;
let mut t_9: Tstrata_kernel_expr_Env;
let mut t_10: Tstrata_types_Result_f9bc265d;
let mut r_13: u8;
v_0 = __f0;
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1.clone())) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1.clone())) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1)) };
t_4 = k_std_map_empty_a5915e25();
t_5 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_6 = k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a();
t_7 = k_std_set_empty_1c7e9b02();
t_8 = k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5();
t_9 = Tstrata_kernel_expr_Env { f_0: t_1, f_1: t_2, f_2: t_3, f_3: t_4, f_4: t_5, f_5: t_6, f_6: t_7, f_7: t_8 };
t_10 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_0, t_9);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_11: u8;
v_11 = __f0;
r_13 = v_11;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
r_13 = 0u8;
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

fn k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a__nm_init() -> Tstrata_types_Principal {
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
}

pub fn k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a() -> Tstrata_types_Principal { __nm_konst(13641059266990649953u64, "k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a", k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a__nm_init) }

fn k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5() -> Tstd_Option_af2ab5ca { __nm_konst(14329778248157898027u64, "k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5", k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5__nm_init) }

pub fn k_strata_kernel_summary_to_groups_9e5814fd(mut a0: Tstd_Map_70813393) -> Arc<Vec<Tstrata_types_SummaryGroup>> {
let mut t_2: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> u8>;
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_4: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_6: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Tstrata_types_SummaryGroup>;
let mut t_7: Arc<Vec<Tstrata_types_SummaryGroup>>;
let mut t_8: u64;
let mut t_9: u64;
t_2 = { (Arc::new(move |_a0: Tstd_Tuple2_5136176b| -> u8 { k_strata_kernel_summary_to_groups_9e5814fd_l_0(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> u8>) };
t_3 = k_std_map_entries_3d74ce94(a0);
t_4 = k_std_array_filter_778c3f36_u(t_2, t_3);
t_6 = { (Arc::new(move |_a0: Tstd_Tuple2_5136176b| -> Tstrata_types_SummaryGroup { k_strata_kernel_summary_to_groups_9e5814fd_l_5(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Tstrata_types_SummaryGroup>) };
t_7 = Arc::new(Vec::<Tstrata_types_SummaryGroup>::new());
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.summary.to_groups");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
{ let __v = (&*(t_6.clone()))(t_4[__nm_ix(t_8)].clone()); __nm_push("strata.kernel.summary.to_groups", &mut t_7, __v); }
t_8 = (t_8).wrapping_add(1u64);
}
return t_7;
}

pub fn k_strata_kernel_summary_to_groups_9e5814fd_l_0(mut a0: Tstd_Tuple2_5136176b) -> u8 {
let mut t_1: u8;
t_1 = k_strata_kernel_summary_Acc_is_zero_08d3e92c(a0.f_1);
return ((t_1) ^ (1u8));
}

pub fn k_strata_kernel_summary_to_groups_9e5814fd_l_5(mut a0: Tstd_Tuple2_5136176b) -> Tstrata_types_SummaryGroup {
return k_strata_kernel_summary_Acc_group_c45bc7f4_u(a0.f_1, a0.f_0);
}

pub fn k_strata_kernel_summary_types_of_0fb3112a_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_AggregateDef) -> Tstd_Map_a09e0c29 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_1: Tstd_Option_c840c1c2;
let mut r_20: Tstd_Map_a09e0c29;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1.f_1);
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_20 = k_std_map_empty_7d07b3a5();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_2: Tstrata_types_ObjectTypeDef;
let mut t_3: Arc<Vec<Tstd_Option_e67dac91>>;
let mut t_4: Arc<Vec<Tstd_Option_e67dac91>>;
let mut t_5: Arc<Vec<Tstd_Option_e67dac91>>;
let mut x_6: Arc<Vec<Tstd_Option_e67dac91>>;
let mut t_7: Tstd_Map_a09e0c29;
let mut t_8: Tstd_Map_a09e0c29;
let mut t_10: u64;
let mut t_11: u64;
v_2 = __f0;
t_3 = k_strata_kernel_summary_types_of_0fb3112a_u_kb293908f();
t_4 = { let mut __t = t_3; let __v = a2.f_2; __nm_push("strata.kernel.summary.types_of", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = a2.f_3; __nm_push("strata.kernel.summary.types_of", &mut __t, __v); __t };
x_6 = { let mut __t = t_5; let __v = a2.f_4; __nm_push("strata.kernel.summary.types_of", &mut __t, __v); __t };
t_7 = k_std_map_empty_7d07b3a5();
t_8 = t_7;
t_10 = 0u64;
t_11 = (x_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.summary.types_of");
let mut t_9: Tstd_Option_e67dac91;
let mut r_19: Tstd_Map_a09e0c29;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = x_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_19 = t_8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_13: Tstrata_types_FieldId;
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_15: Tstd_Option_0e9265c3;
let mut r_18: Tstd_Map_a09e0c29;
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_57f6cd71_u(t_14, v_2.f_2.clone(), v_13.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_18 = t_8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_16: Tstrata_types_FieldDef;
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
v_16 = __f0;
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_18 = k_std_map_insert_2ccd6ed1_u(t_17, t_8, v_13, v_16.f_2);
}
_ => {
__nm_trap();
}
}
}
r_19 = r_18;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_19;
t_10 = (t_10).wrapping_add(1u64);
}
r_20 = t_8;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

fn k_strata_kernel_summary_types_of_0fb3112a_u_kb293908f__nm_init() -> Arc<Vec<Tstd_Option_e67dac91>> {
return Arc::new(Vec::<Tstd_Option_e67dac91>::new());
}

pub fn k_strata_kernel_summary_types_of_0fb3112a_u_kb293908f() -> Arc<Vec<Tstd_Option_e67dac91>> { __nm_konst(2266029699386878871u64, "k_strata_kernel_summary_types_of_0fb3112a_u_kb293908f", k_strata_kernel_summary_types_of_0fb3112a_u_kb293908f__nm_init) }

pub fn k_strata_kernel_summary_unready_e9dcae5c_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_StateNeed;
let mut t_1: u8;
let mut r_8: u8;
t_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(a2.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_2, t_0);
if (t_1) != 0 {
let mut r_7: u8;
{ let __nm_s = a1.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac97cff9::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
let mut v_2: Tstd_Map_e0bd5aa4;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Tstd_Option_987ee14d;
let mut r_6: u8;
v_2 = __f0;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_38819e79_u(t_3, v_2, a2);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_987ee14d::C0 => {
r_6 = 0u8;
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
let mut v_5: Tstrata_types_SummaryState;
v_5 = __f0;
r_6 = ((v_5.f_1) ^ (1u8));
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
r_8 = r_7;
} else {
r_8 = 0u8;
}
return r_8;
}

pub fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22(mut a0: u8) -> Arc<String> {
return k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a();
}

fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a__nm_init() -> Arc<String> {
return Arc::new(String::from("team:"));
}

pub fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a() -> Arc<String> { __nm_konst(5474739828599386169u64, "k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a", k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a__nm_init) }

pub fn k_strata_kernel_transition_decide_intent_e70eb5f4_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_0: Tstrata_types_Result_0c0a3f10;
let mut r_12: Tstrata_types_Result_0c0a3f10;
t_0 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u(a0.clone(), a1.clone(), a2, a3, a4);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
let mut v_1: Tstd_Tuple2_4c634254;
let mut t_2: Tstrata_types_Result_bf6b37d9;
let mut r_10: Tstrata_types_Result_0c0a3f10;
v_1 = __f0;
t_2 = k_strata_kernel_append_only_guard_35a2ce08_u(a0.clone(), a1, v_1.f_0.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_4: Tstd_Tuple2_e69f42ba;
let mut r_8: Tstrata_types_Result_0c0a3f10;
t_4 = k_strata_kernel_summary_maintain_32b32b98_u(a0, v_1.f_0);
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_6: Tstd_Tuple2_4c634254;
t_6 = Tstd_Tuple2_4c634254 { f_0: t_4.f_1, f_1: v_1.f_1 };
r_8 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_6)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_7: Tstrata_types_DomainError;
v_7 = __f0;
r_8 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_7)) };
}
_ => {
__nm_trap();
}
}
}
r_10 = r_8;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_9: Tstrata_types_DomainError;
v_9 = __f0;
r_10 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_9)) };
}
_ => {
__nm_trap();
}
}
}
r_12 = r_10;
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
let mut v_11: Tstrata_types_DomainError;
v_11 = __f0;
r_12 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_11)) };
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_0: u8;
let mut t_1: u8;
let mut r_516: Tstrata_types_Result_0c0a3f10;
t_0 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0.clone(), a2.f_0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
let mut t_2: Tstrata_types_ErrorKind;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_DomainError;
t_2 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0a9b27af();
t_3 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k697ef80c();
t_4 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k82e6bbfa();
t_5 = a0.f_0.f_0;
t_6 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k6dacb3dd();
t_7 = a2.f_0.f_0;
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_5, &*{t_8});
t_10 = __nm_cat(t_4, &*{t_9});
t_11 = k_strata_kernel_transition_refuse_021db25a_u(t_2, t_3, t_10);
r_516 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_11)) };
} else {
r_516 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o0(a1, a2, a0, a3, a4);
}
return r_516;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o0(mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_12: Tstrata_types_Result_bf6b37d9;
let mut r_515: Tstrata_types_Result_0c0a3f10;
let mut r_516: Tstrata_types_Result_0c0a3f10;
t_12 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u(a1.clone(), a2.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_515 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o1(a1, a0, a2, a3, a4);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_514: Tstrata_types_DomainError;
v_514 = __f0;
r_515 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_514)) };
}
_ => {
__nm_trap();
}
}
}
r_516 = r_515;
return r_516;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o1(mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut r_83: Tstd_Option_5aae9829;
let mut x_84: Tstd_Option_5aae9829;
let mut r_89: Tstd_Option_1e1b3699;
let mut r_513: Tstrata_types_Result_0c0a3f10;
let mut r_515: Tstrata_types_Result_0c0a3f10;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
let mut v_14: Arc<String>;
let mut v_15: Tstrata_types_PrincipalId;
let mut t_16: Tstd_Tuple2_5c9deaf4;
v_14 = __f0.clone();
v_15 = __f1.clone();
t_16 = Tstd_Tuple2_5c9deaf4 { f_0: v_14, f_1: v_15 };
r_83 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C1(t_16)) };
}
_ => {
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
}
}
x_84 = r_83;
{ let __nm_s = x_84.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5aae9829::C0 => {
r_89 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
let mut v_85: Tstd_Tuple2_5c9deaf4;
let mut t_86: Tstd_Option_ac72a09a;
let mut r_88: Tstd_Option_1e1b3699;
v_85 = __f0.clone();
t_86 = k_strata_kernel_agents_agent_named_60dd6bb0(v_85.f_1.clone());
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_88 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_88 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_85.f_1)) };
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
{ let __nm_s = r_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_513 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o2(a0, x_84, a2, a3, a4, a1);
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_505: Tstrata_types_PrincipalId;
let mut t_506: Tstrata_types_ErrorKind;
let mut t_507: Arc<String>;
let mut t_508: Arc<String>;
let mut t_509: Arc<String>;
let mut t_510: Arc<String>;
let mut t_511: Arc<String>;
let mut t_512: Tstrata_types_DomainError;
v_505 = __f0;
t_506 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke1d7f392();
t_507 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k937f09b2();
t_508 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb2b872a9();
t_509 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kadfc43c2();
t_510 = __nm_cat(v_505.f_0, &*{t_509});
t_511 = __nm_cat(t_508, &*{t_510});
t_512 = k_strata_kernel_transition_refuse_021db25a_u(t_506, t_507, t_511);
r_513 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_512)) };
}
_ => {
__nm_trap();
}
}
}
r_515 = r_513;
return r_515;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o10(mut v_101: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a1: Tstrata_types_Intent, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut x_145: Tstrata_kernel_rules_Lookup;
let mut x_146: Tstrata_kernel_transition_Draft;
let mut r_492: Tstrata_types_Result_0c0a3f10;
let mut r_494: Tstrata_types_Result_0c0a3f10;
x_145 = Tstrata_kernel_rules_Lookup { f_0: v_101.clone(), f_1: a0.f_2.clone() };
x_146 = k_strata_kernel_transition_Draft_new_92826f61_u(v_101.clone(), a2.clone(), x_145.clone());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
let mut r_149: Tstrata_types_Result_0c0a3f10;
__nm_fail("strata.kernel.transition.decide_unguarded", &*{Arc::new(String::from("handled above"))});
r_492 = r_149;
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
let mut v_150: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut v_151: Tstd_Option_5fb31810;
let mut v_152: Tstrata_types_ExistingData;
v_150 = __f0;
v_151 = __f1;
v_152 = __f2;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o11(x_146, x_145, v_150, v_151, v_152, a3, a2);
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
let mut v_163: Tstrata_types_PrincipalId;
let mut v_164: Tstrata_types_RoleId;
v_163 = __f0;
v_164 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o12(x_146, v_163, v_164, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
let mut v_175: Tstrata_types_PrincipalId;
let mut v_176: Tstrata_types_RoleId;
let mut v_177: Tstrata_types_ObjectTypeId;
let mut v_178: Tstrata_types_Expr;
v_175 = __f0;
v_176 = __f1;
v_177 = __f2;
v_178 = __f3;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o13(x_146, v_175, v_176, v_177, v_178, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
let mut v_189: Tstrata_types_PrincipalId;
let mut v_190: Tstrata_types_RoleId;
v_189 = __f0;
v_190 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o14(x_146, v_189, v_190, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
let mut v_201: Tstrata_types_TeamId;
let mut v_202: Arc<String>;
v_201 = __f0;
v_202 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o15(x_146, v_201, v_202, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
let mut v_213: Tstrata_types_TeamId;
let mut v_214: Tstrata_types_RoleId;
v_213 = __f0;
v_214 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o16(x_146, v_213, v_214, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
let mut v_225: Tstrata_types_TeamId;
let mut v_226: Tstrata_types_RoleId;
v_225 = __f0;
v_226 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o17(x_146, v_225, v_226, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
let mut v_237: Tstrata_types_TeamId;
let mut v_238: Tstrata_types_PrincipalId;
v_237 = __f0;
v_238 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o18(x_146, v_237, v_238, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
let mut v_249: Tstrata_types_TeamId;
let mut v_250: Tstrata_types_PrincipalId;
v_249 = __f0;
v_250 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o19(x_146, v_249, v_250, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
let mut v_261: Tstrata_types_InvitationId;
let mut v_262: Arc<String>;
let mut v_263: Tstd_Set_a4e5261e;
v_261 = __f0;
v_262 = __f1;
v_263 = __f2;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o20(x_146, v_261, v_262, v_263, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C11(__f0) => {
let mut v_274: Tstrata_types_InvitationId;
v_274 = __f0;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o21(x_146, v_274, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C12(__f0) => {
let mut v_285: Tstrata_types_InvitationId;
v_285 = __f0;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o22(x_146, v_285, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
let mut v_296: Tstrata_types_ObjectTypeId;
let mut v_297: Tstd_Map_53439446;
v_296 = __f0;
v_297 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o23(x_146, x_145, v_296, v_297, a2, a3);
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
let mut v_308: Tstrata_types_ObjectTypeId;
let mut v_309: Tstrata_types_RecordId;
let mut v_310: Tstd_Map_53439446;
let mut v_311: Tstd_Option_dc91a3d8;
v_308 = __f0;
v_309 = __f1;
v_310 = __f2;
v_311 = __f3;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o24(x_146, x_145, v_308, v_309, v_310, v_311, a2, a3);
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
let mut v_322: Tstrata_types_ObjectTypeId;
let mut v_323: Tstrata_types_RecordId;
let mut v_324: Tstd_Option_dc91a3d8;
v_322 = __f0;
v_323 = __f1;
v_324 = __f2;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o25(x_146, x_145, v_322, v_323, v_324, a2, a3);
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
let mut v_335: Tstrata_types_PrincipalId;
let mut v_336: Tstd_Option_e247e6e2;
let mut v_337: Tstd_Option_9c2dd50d;
let mut v_338: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut v_339: Arc<Vec<Tstrata_types_InvitationId>>;
v_335 = __f0;
v_336 = __f1;
v_337 = __f2;
v_338 = __f3;
v_339 = __f4;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o26(x_146, x_145, v_335, v_336, v_337, v_338, v_339, a2, a3);
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
let mut v_350: Tstrata_types_SettingId;
let mut v_351: Tstrata_types_SettingLevel;
let mut v_352: Tstd_Option_55a4d743;
let mut v_353: Tstd_Option_c822ccc5;
let mut v_354: u64;
v_350 = __f0;
v_351 = __f1;
v_352 = __f2;
v_353 = __f3;
v_354 = __f4;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o27(v_101, a2, v_350, v_351, v_352, v_353, v_354, x_146, x_145, a3);
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
let mut v_369: Tstrata_types_TenantOperationId;
let mut v_370: Tstd_Map_7ba94ddd;
let mut v_371: Arc<String>;
let mut x_372: Tstrata_types_Result_738e0f60;
let mut r_375: Tstrata_types_Result_738e0f60;
let mut r_379: Tstrata_types_Result_0c0a3f10;
v_369 = __f0;
v_370 = __f1;
v_371 = __f2;
x_372 = k_strata_kernel_operations_invoke_e24596bf_u(v_101, a0.f_2, a2.clone(), v_369, v_370, v_371);
{ let __nm_s = x_372;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_373: Tstrata_types_TransitionResult;
v_373 = __f0;
r_375 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, v_373);
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_374: Tstrata_types_DomainError;
v_374 = __f0;
r_375 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_374)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_375;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_376: Tstrata_types_TransitionResult;
let mut t_377: Tstd_Tuple2_4c634254;
v_376 = __f0;
t_377 = Tstd_Tuple2_4c634254 { f_0: v_376, f_1: a3 };
r_379 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_377)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_378: Tstrata_types_DomainError;
v_378 = __f0;
r_379 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_378)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_379;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
let mut v_380: Arc<Vec<Tstrata_types_LedgerPostingRequest>>;
v_380 = __f0;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o28(a0, v_380, a2, x_146, x_145, a3);
}
__nm_Tstrata_types_Intent::C20(__f0) => {
let mut v_395: Tstrata_types_LedgerTransaction;
v_395 = __f0;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o29(a0, v_395, a2, x_146, x_145, a3);
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
let mut v_410: Tstrata_types_LedgerUnit;
let mut v_411: Tstrata_types_Timestamp;
v_410 = __f0;
v_411 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o30(a0, v_410, v_411, a2, x_146, x_145, a3);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
let mut v_426: Tstrata_types_ObjectTypeId;
let mut v_427: Arc<Vec<Tstrata_types_RecordId>>;
v_426 = __f0;
v_427 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o31(x_145, a2, v_426, v_427, x_146, a3);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
let mut v_442: Tstrata_types_ObjectTypeId;
let mut v_443: Tstd_Option_9c2dd50d;
v_442 = __f0;
v_443 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o32(x_145, v_101, a2, v_442, v_443, x_146, a3);
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
let mut v_461: Tstrata_types_HeldChange;
let mut v_462: Tstrata_types_CapabilityName;
let mut v_463: Tstd_Option_1e1b3699;
let mut t_464: Tstd_Option_f944c8a9;
let mut t_465: Tstrata_types_Result_738e0f60;
let mut r_469: Tstrata_types_Result_0c0a3f10;
v_461 = __f0;
v_462 = __f1;
v_463 = __f2;
t_464 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02();
t_465 = k_strata_kernel_holds_file_a8909d19_u(a0, v_101, a2, a3.clone(), v_461, v_462, t_464, v_463);
{ let __nm_s = t_465;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_466: Tstrata_types_TransitionResult;
let mut t_467: Tstd_Tuple2_4c634254;
v_466 = __f0;
t_467 = Tstd_Tuple2_4c634254 { f_0: v_466, f_1: a3 };
r_469 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_467)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_468: Tstrata_types_DomainError;
v_468 = __f0;
r_469 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_468)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_469;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
let mut v_470: Tstrata_types_HeldOperationId;
let mut v_471: Tstrata_types_HoldDecision;
let mut v_472: u64;
let mut v_473: Tstd_Option_ac72a09a;
let mut t_474: Tstrata_types_Result_738e0f60;
let mut r_478: Tstrata_types_Result_0c0a3f10;
v_470 = __f0;
v_471 = __f1;
v_472 = __f2;
v_473 = __f3;
t_474 = k_strata_kernel_holds_decide_2123c8c5_u(a0, v_101, a2, a3.clone(), v_470, v_471, v_472, v_473);
{ let __nm_s = t_474;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_475: Tstrata_types_TransitionResult;
let mut t_476: Tstd_Tuple2_4c634254;
v_475 = __f0;
t_476 = Tstd_Tuple2_4c634254 { f_0: v_475, f_1: a3 };
r_478 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_476)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_477: Tstrata_types_DomainError;
v_477 = __f0;
r_478 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_477)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_478;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
let mut v_479: Tstrata_types_PrincipalId;
let mut v_480: Tstrata_types_RoleId;
let mut v_481: Tstrata_types_ObjectTypeId;
v_479 = __f0;
v_480 = __f1;
v_481 = __f2;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o33(x_146, v_479, v_480, v_481, x_145, a2, a3);
}
_ => {
__nm_trap();
}
}
}
r_494 = r_492;
return r_494;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o2(mut a0: Tstrata_types_State, mut x_84: Tstd_Option_5aae9829, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8, mut a1: Tstrata_types_Intent) -> Tstrata_types_Result_0c0a3f10 {
let mut r_504: Tstrata_types_Result_0c0a3f10;
let mut r_513: Tstrata_types_Result_0c0a3f10;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_504 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o3(x_84, a2, a3);
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_101: Tstrata_types_TenantState;
v_101 = __f0.clone();
r_504 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o4(x_84, v_101, a2, a4, a1, a0, a3);
}
_ => {
__nm_trap();
}
}
}
r_513 = r_504;
return r_513;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o4(mut x_84: Tstd_Option_5aae9829, mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a4: u8, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut r_503: Tstrata_types_Result_0c0a3f10;
let mut r_504: Tstrata_types_Result_0c0a3f10;
{ let __nm_s = x_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5aae9829::C0 => {
r_503 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o5(v_101, a2, a4, a1, a0, a3);
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
let mut t_499: Tstrata_types_ErrorKind;
let mut t_500: Arc<String>;
let mut t_501: Arc<String>;
let mut t_502: Tstrata_types_DomainError;
t_499 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7d67a22f();
t_500 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k591bfde1();
t_501 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke03e263b();
t_502 = k_strata_kernel_transition_refuse_021db25a_u(t_499, t_500, t_501);
r_503 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_502)) };
}
_ => {
__nm_trap();
}
}
}
r_504 = r_503;
return r_504;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o5(mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a4: u8, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_102: u8;
let mut t_103: u8;
let mut r_497: Tstrata_types_Result_0c0a3f10;
let mut r_503: Tstrata_types_Result_0c0a3f10;
t_102 = k_strata_types_TenantId_eq_dc38ce95_u(v_101.f_0.clone(), a2.f_0.clone());
t_103 = ((t_102) ^ (1u8));
if (t_103) != 0 {
let mut t_104: Tstrata_types_ErrorKind;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Tstrata_types_DomainError;
t_104 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0a9b27af();
t_105 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k697ef80c();
t_106 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb39595ce();
t_107 = k_strata_kernel_transition_refuse_021db25a_u(t_104, t_105, t_106);
r_497 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_107)) };
} else {
r_497 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o6(a4, a2, v_101, a1, a0, a3);
}
r_503 = r_497;
return r_503;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o6(mut a4: u8, mut a2: Tstrata_types_Context, mut v_101: Tstrata_types_TenantState, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut r_130: Tstd_Option_db2de815;
let mut r_496: Tstrata_types_Result_0c0a3f10;
let mut r_497: Tstrata_types_Result_0c0a3f10;
if (a4) != 0 {
r_130 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o7(a2.clone(), v_101.clone(), a1.clone(), a0.clone(), a3.clone());
} else {
r_130 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
{ let __nm_s = r_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_db2de815::C0 => {
r_496 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o8(a4, a1, v_101, a2, a0, a3);
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
let mut v_495: Tstrata_types_Result_0c0a3f10;
v_495 = __f0;
r_496 = v_495;
}
_ => {
__nm_trap();
}
}
}
r_497 = r_496;
return r_497;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o7(mut a2: Tstrata_types_Context, mut v_101: Tstrata_types_TenantState, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstd_Option_db2de815 {
let mut r_129: Tstd_Option_db2de815;
let mut r_130: Tstd_Option_db2de815;
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_129 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
let mut v_108: Tstrata_types_AgentCall;
let mut t_109: Tstrata_types_Result_43d5a869;
let mut r_128: Tstd_Option_db2de815;
v_108 = __f0.clone();
t_109 = k_strata_kernel_agents_gate_3956e953_u(v_101.clone(), a2.clone(), v_108, a1.clone());
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_43d5a869::C0(__f0) => {
let mut v_110: Tstrata_kernel_agents_Gate;
let mut r_125: Tstd_Option_db2de815;
v_110 = __f0;
{ let __nm_s = v_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_agents_Gate::C0 => {
r_125 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstrata_kernel_agents_Gate::C1(__f0) => {
let mut v_111: Tstrata_types_CapabilityName;
let mut t_112: Tstd_Option_78041ebc;
let mut r_124: Tstrata_types_Result_0c0a3f10;
v_111 = __f0;
t_112 = k_strata_kernel_holds_change_of_433a459d(a1);
{ let __nm_s = t_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
let mut r_113: Tstrata_types_Result_0c0a3f10;
__nm_fail("strata.kernel.transition.decide_unguarded", &*{Arc::new(String::from("the gate holds a holdable change"))});
r_124 = r_113;
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
let mut v_114: Tstrata_types_HeldChange;
let mut t_115: Tstd_Option_e1c79640;
let mut r_117: Tstd_Option_f944c8a9;
let mut t_118: Tstd_Option_1e1b3699;
let mut t_119: Tstrata_types_Result_738e0f60;
let mut r_123: Tstrata_types_Result_0c0a3f10;
v_114 = __f0;
t_115 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_101.clone(), a2.clone(), v_114.clone());
{ let __nm_s = t_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
r_117 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02();
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
let mut v_116: Tstrata_types_HoldRule;
v_116 = __f0;
r_117 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(v_116.f_0)) };
}
_ => {
__nm_trap();
}
}
}
t_118 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
t_119 = k_strata_kernel_holds_file_a8909d19_u(a0, v_101, a2, a3.clone(), v_114, v_111, r_117, t_118);
{ let __nm_s = t_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_120: Tstrata_types_TransitionResult;
let mut t_121: Tstd_Tuple2_4c634254;
v_120 = __f0;
t_121 = Tstd_Tuple2_4c634254 { f_0: v_120, f_1: a3 };
r_123 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_121)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_122: Tstrata_types_DomainError;
v_122 = __f0;
r_123 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_122)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_123;
}
_ => {
__nm_trap();
}
}
}
r_125 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(r_124)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_125;
}
__nm_Tstrata_types_Result_43d5a869::C1(__f0) => {
let mut v_126: Tstrata_types_DomainError;
let mut t_127: Tstrata_types_Result_0c0a3f10;
v_126 = __f0;
t_127 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_126)) };
r_128 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(t_127)) };
}
_ => {
__nm_trap();
}
}
}
r_129 = r_128;
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
return r_130;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o8(mut a4: u8, mut a1: Tstrata_types_Intent, mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut r_144: Tstd_Option_db2de815;
let mut r_494: Tstrata_types_Result_0c0a3f10;
let mut r_496: Tstrata_types_Result_0c0a3f10;
if (a4) != 0 {
r_144 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o9(a1.clone(), v_101.clone(), a2.clone(), a0.clone(), a3.clone());
} else {
r_144 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
{ let __nm_s = r_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_db2de815::C0 => {
r_494 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o10(v_101, a0, a2, a1, a3);
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
let mut v_493: Tstrata_types_Result_0c0a3f10;
v_493 = __f0;
r_494 = v_493;
}
_ => {
__nm_trap();
}
}
}
r_496 = r_494;
return r_496;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o9(mut a1: Tstrata_types_Intent, mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstd_Option_db2de815 {
let mut t_131: Tstd_Option_78041ebc;
let mut r_143: Tstd_Option_db2de815;
let mut r_144: Tstd_Option_db2de815;
t_131 = k_strata_kernel_holds_change_of_433a459d(a1);
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
r_143 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
let mut v_132: Tstrata_types_HeldChange;
let mut t_133: Tstd_Option_e1c79640;
let mut r_142: Tstd_Option_db2de815;
v_132 = __f0;
t_133 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_101.clone(), a2.clone(), v_132.clone());
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
r_142 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
let mut v_134: Tstrata_types_HoldRule;
let mut t_135: Tstd_Option_f944c8a9;
let mut t_136: Tstd_Option_1e1b3699;
let mut t_137: Tstrata_types_Result_738e0f60;
let mut r_141: Tstrata_types_Result_0c0a3f10;
v_134 = __f0;
t_135 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(v_134.f_0)) };
t_136 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
t_137 = k_strata_kernel_holds_file_a8909d19_u(a0, v_101, a2, a3.clone(), v_132, v_134.f_4, t_135, t_136);
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_138: Tstrata_types_TransitionResult;
let mut t_139: Tstd_Tuple2_4c634254;
v_138 = __f0;
t_139 = Tstd_Tuple2_4c634254 { f_0: v_138, f_1: a3 };
r_141 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_139)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_140: Tstrata_types_DomainError;
v_140 = __f0;
r_141 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_140)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(r_141)) };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_142;
}
_ => {
__nm_trap();
}
}
}
r_144 = r_143;
return r_144;
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u(mut a0: Tstrata_types_Intent, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9 {
let mut r_68: Tstd_Option_1e1b3699;
let mut x_69: Tstd_Option_1e1b3699;
let mut r_71: Tstd_Option_1e1b3699;
let mut x_72: Tstd_Option_1e1b3699;
let mut r_75: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut r_78: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_79: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_80: Tstd_Option_1e1b3699;
let mut t_81: Tstd_Option_1e1b3699;
let mut t_83: u64;
let mut t_84: u64;
let mut r_109: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
let mut v_1: Tstrata_types_PrincipalId;
v_1 = __f1;
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_1)) };
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
let mut v_5: Tstrata_types_PrincipalId;
v_5 = __f0;
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_5)) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
let mut v_7: Tstrata_types_PrincipalId;
v_7 = __f0;
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_7)) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
let mut v_20: Tstrata_types_PrincipalId;
v_20 = __f1;
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_20)) };
}
_ => {
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
}
}
x_69 = r_68;
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_70: Tstrata_types_PrincipalId;
v_70 = __f0.clone();
r_71 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_70)) };
}
_ => {
r_71 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
}
}
x_72 = r_71;
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_75 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_73: Tstrata_types_PrincipalId;
let mut t_74: Arc<Vec<Tstrata_types_PrincipalId>>;
v_73 = __f0.clone();
t_74 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a();
r_75 = { let mut __t = t_74; let __v = v_73; __nm_push("strata.kernel.transition.refuse_reserved_principals", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_78 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_76: Tstrata_types_PrincipalId;
let mut t_77: Arc<Vec<Tstrata_types_PrincipalId>>;
v_76 = __f0;
t_77 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a();
r_78 = { let mut __t = t_77; let __v = v_76; __nm_push("strata.kernel.transition.refuse_reserved_principals", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_79 = k_std_array_concat_14a561e9_u(r_75, r_78);
t_80 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
t_81 = t_80;
t_83 = 0u64;
t_84 = (t_79.len() as u64);
'l_L_85: loop {
__nm_tick("strata.kernel.transition.refuse_reserved_principals");
let mut t_82: Tstrata_types_PrincipalId;
let mut r_90: Tstd_Option_1e1b3699;
if ((((t_83) >= (t_84)) as u8)) != 0 {
break 'l_L_85;
} else {
}
t_82 = t_79[__nm_ix(t_83)].clone();
{ let __nm_s = t_81.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
let mut t_86: Arc<String>;
let mut t_87: u8;
let mut r_88: Tstd_Option_1e1b3699;
t_86 = k_strata_kernel_transition_TEAM_PREFIX_5c459d22(0u8);
t_87 = k_std_str_starts_with_27c40306_u(t_82.f_0.clone(), t_86);
if (t_87) != 0 {
r_88 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_82)) };
} else {
r_88 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
r_90 = r_88;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_90 = t_81;
}
_ => {
__nm_trap();
}
}
}
t_81 = r_90;
t_83 = (t_83).wrapping_add(1u64);
}
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
let mut r_92: u8;
let mut t_93: Tstd_Option_ac72a09a;
let mut r_98: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1cfebd0::C0 => {
r_92 = 0u8;
}
__nm_Tstd_Option_a1cfebd0::C1(__f0) => {
r_92 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_93 = k_strata_kernel_automation_reserved_proble_c2a92e75_u(x_69, a1.f_1, r_92);
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_98 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k12c176eb();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_94: Arc<String>;
let mut t_95: Tstrata_types_ErrorKind;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_types_DomainError;
v_94 = __f0;
t_95 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k775d71e8();
t_96 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k3b511d12();
t_97 = k_strata_kernel_transition_refuse_021db25a_u(t_95, t_96, v_94);
r_98 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_109 = r_98;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_99: Tstrata_types_PrincipalId;
let mut t_100: Tstrata_types_ErrorKind;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Tstrata_types_DomainError;
v_99 = __f0;
t_100 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k775d71e8();
t_101 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k3b511d12();
t_102 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_kd379dfb3();
t_103 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k1d88581f();
t_104 = k_strata_kernel_transition_TEAM_PREFIX_5c459d22(0u8);
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = __nm_cat(v_99.f_0, &*{t_105});
t_107 = __nm_cat(t_102, &*{t_106});
t_108 = k_strata_kernel_transition_refuse_021db25a_u(t_100, t_101, t_107);
r_109 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_108)) };
}
_ => {
__nm_trap();
}
}
}
return r_109;
}

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d() -> Tstd_Option_1e1b3699 { __nm_konst(14829639638088447571u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d__nm_init) }

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k12c176eb__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k12c176eb() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(9559220322044167484u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k12c176eb", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k12c176eb__nm_init) }

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k1d88581f__nm_init() -> Arc<String> {
return Arc::new(String::from(" starts with the reserved prefix "));
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k1d88581f() -> Arc<String> { __nm_konst(7528492098394556875u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k1d88581f", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k1d88581f__nm_init) }

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k3b511d12__nm_init() -> Arc<String> {
return Arc::new(String::from("principal:id_is_not_reserved"));
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k3b511d12() -> Arc<String> { __nm_konst(11284934763431189243u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k3b511d12", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k3b511d12__nm_init) }

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a() -> Arc<Vec<Tstrata_types_PrincipalId>> { __nm_konst(10080159567734362312u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a__nm_init) }

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k775d71e8__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k775d71e8() -> Tstrata_types_ErrorKind { __nm_konst(16729861290648660035u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k775d71e8", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k775d71e8__nm_init) }

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_kd379dfb3__nm_init() -> Arc<String> {
return Arc::new(String::from("the principal id "));
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_kd379dfb3() -> Arc<String> { __nm_konst(160917057919080972u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_kd379dfb3", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_kd379dfb3__nm_init) }

pub fn k_strata_kernel_transition_transition_3bc2a4c6_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Map_59c400e5;
let mut t_1: Tstd_Map_3fb0a56e;
let mut t_2: Tstd_Map_f6f6da5f;
let mut t_3: Tstrata_kernel_evolution_PinBook;
let mut t_4: Tstrata_types_Result_0c0a3f10;
let mut r_7: Tstrata_types_Result_738e0f60;
t_0 = k_std_map_empty_8547e1e9();
t_1 = k_std_map_empty_1508a53d();
t_2 = k_std_map_empty_4822490b();
t_3 = Tstrata_kernel_evolution_PinBook { f_0: t_0, f_1: t_1, f_2: t_2 };
t_4 = k_strata_kernel_transition_transition_pinn_cb4d19b3_u(a0, a1, a2, t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
let mut v_5: Tstd_Tuple2_4c634254;
v_5 = __f0;
r_7 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(v_5.f_0)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
let mut v_6: Tstrata_types_DomainError;
v_6 = __f0;
r_7 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_transition_transition_pinn_cb4d19b3_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
return k_strata_kernel_transition_decide_intent_e70eb5f4_u(a0, a1, a2, a3, 1u8);
}

pub fn k_strata_kernel_transition_transition_unhe_f2afef14_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstrata_types_Result_0c0a3f10;
let mut r_3: Tstrata_types_Result_738e0f60;
t_0 = k_strata_kernel_transition_decide_intent_e70eb5f4_u(a0, a1, a2, a3, 0u8);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
let mut v_1: Tstd_Tuple2_4c634254;
v_1 = __f0;
r_3 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(v_1.f_0)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
let mut v_2: Tstrata_types_DomainError;
v_2 = __f0;
r_3 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

