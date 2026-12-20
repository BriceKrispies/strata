#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_f64::*;
use nmk_std_int::*;
use nmk_std_json::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_fn::*;
use nmk_strata_kernel_activation::*;
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_agents_cyc_3::*;
use nmk_strata_kernel_agents_cyc_4::*;
use nmk_strata_kernel_agents_cyc_5::*;
use nmk_strata_kernel_agents_cyc_6::*;
use nmk_strata_kernel_agents_cyc_7::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_blocks::*;
use nmk_strata_kernel_canon::*;
use nmk_strata_kernel_capabilities::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_declared_types::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_de::*;
use nmk_strata_kernel_json_decodes::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_ledger_chain::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_query_plan::*;
use nmk_strata_kernel_search::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_templates::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub struct Tstd_Map_ede541c9 {
pub f_0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>,
}

impl Tstd_Map_ede541c9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_ede541c9 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_37938cd1 {
C0,
C1(Tstrata_kernel_subject_export_ExportedRecord),
}
#[derive(Clone)]
pub struct Tstd_Option_37938cd1 { pub v: Arc<__nm_Tstd_Option_37938cd1> }

impl Tstd_Option_37938cd1 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_37938cd1 { v: Arc::new(__nm_Tstd_Option_37938cd1::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_4ab41dc1 {
C0,
C1(Tstrata_kernel_subject_export_ExportCursor),
}
#[derive(Clone)]
pub struct Tstd_Option_4ab41dc1 { pub v: Arc<__nm_Tstd_Option_4ab41dc1> }

impl Tstd_Option_4ab41dc1 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_7d0e3ea6 {
pub f_0: Tstd_Tuple2_da862ef4,
pub f_1: Tstrata_kernel_subject_export_ExportedRecord,
}

impl Tstd_Tuple2_7d0e3ea6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_7d0e3ea6 { f_0: Tstd_Tuple2_da862ef4 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_RecordId { f_0: 0u64 } }, f_1: Tstrata_kernel_subject_export_ExportedRecord { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_RecordId { f_0: 0u64 }, f_2: 0u64, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_subject_export_ExportCursor {
pub f_0: u8,
pub f_1: Tstd_Option_e247e6e2,
pub f_2: Tstd_Option_9c2dd50d,
}

impl Tstrata_kernel_subject_export_ExportCursor {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_subject_export_ExportCursor { f_0: 0u8, f_1: Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) }, f_2: Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_subject_export_ExportPage {
pub f_0: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>>,
pub f_1: Tstd_Option_4ab41dc1,
}

impl Tstrata_kernel_subject_export_ExportPage {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_subject_export_ExportPage { f_0: Arc::new(Vec::new()), f_1: Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_subject_export_ExportedRecord {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_types_RecordId,
pub f_2: u64,
pub f_3: Tstrata_types_Timestamp,
pub f_4: Tstrata_types_Timestamp,
pub f_5: Tstd_Option_1e1b3699,
pub f_6: Tstd_Map_53439446,
}

impl Tstrata_kernel_subject_export_ExportedRecord {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_subject_export_ExportedRecord { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_RecordId { f_0: 0u64 }, f_2: 0u64, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_1294b4c5 {
C0(Tstd_Map_ede541c9),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_1294b4c5 { pub v: Arc<__nm_Tstrata_types_Result_1294b4c5> }

impl Tstrata_types_Result_1294b4c5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(Tstd_Map_ede541c9 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_73c5e9c3 {
C0(Tstrata_kernel_subject_export_ExportPage),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_73c5e9c3 { pub v: Arc<__nm_Tstrata_types_Result_73c5e9c3> }

impl Tstrata_types_Result_73c5e9c3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(Tstrata_kernel_subject_export_ExportPage { f_0: Arc::new(Vec::new()), f_1: Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) } })) } }
}

pub fn k_std_array_bsearch_6ef1a420_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstd_Tuple2_da862ef4>, mut a2: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>, mut a3: Tstd_Tuple2_da862ef4) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_356dac1d_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_356dac1d_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstd_Tuple2_da862ef4>, mut a2: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>, mut a3: Tstd_Tuple2_da862ef4, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_7d0e3ea6 = Tstd_Tuple2_7d0e3ea6::__nm_zero();
let mut t_8: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstd_Tuple2_da862ef4> = (Arc::new(|_p0: Tstd_Tuple2_7d0e3ea6| -> Tstd_Tuple2_da862ef4 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstd_Tuple2_da862ef4>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_7d0e3ea6>> = Arc::new(Vec::new());
let mut tcp_a3: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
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

pub fn k_std_array_concat_8c3bb006_u(mut a0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>, mut a1: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>) -> Arc<Vec<Tstd_Tuple2_7d0e3ea6>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_7d0e3ea6 = Tstd_Tuple2_7d0e3ea6::__nm_zero();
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

pub fn k_std_array_insert_at_77a93cbe_u(mut a0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>, mut a1: Big, mut a2: Tstd_Tuple2_7d0e3ea6) -> Arc<Vec<Tstd_Tuple2_7d0e3ea6>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_7d0e3ea6>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_7d0e3ea6>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_7d0e3ea6>> = Arc::new(Vec::new());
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
return k_std_array_concat_8c3bb006_u(t_3, t_7);
}

pub fn k_std_fst_4f33c6cf(mut a0: Tstd_Tuple2_7d0e3ea6) -> Tstd_Tuple2_da862ef4 {
return a0.f_0;
}

fn k_std_map_empty_b6f428c6__nm_init() -> Tstd_Map_ede541c9 {
return k_std_map_empty_b6f428c6_k5b156749();
}

pub fn k_std_map_empty_b6f428c6() -> Tstd_Map_ede541c9 { __nm_konst(2324645352248608838u64, "k_std_map_empty_b6f428c6", k_std_map_empty_b6f428c6__nm_init) }

fn k_std_map_empty_b6f428c6_k5b156749__nm_init() -> Tstd_Map_ede541c9 {
let mut t_0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_7d0e3ea6>::new());
return Tstd_Map_ede541c9 { f_0: t_0 };
}

pub fn k_std_map_empty_b6f428c6_k5b156749() -> Tstd_Map_ede541c9 { __nm_konst(12550832116505645431u64, "k_std_map_empty_b6f428c6_k5b156749", k_std_map_empty_b6f428c6_k5b156749__nm_init) }

pub fn k_std_map_entries_d123af0a(mut a0: Tstd_Map_ede541c9) -> Arc<Vec<Tstd_Tuple2_7d0e3ea6>> {
return a0.f_0;
}

pub fn k_std_map_has_7e87bdb6_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>, mut a1: Tstd_Map_ede541c9, mut a2: Tstd_Tuple2_da862ef4) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_d541492d_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_415ae81b_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>, mut a1: Tstd_Map_ede541c9, mut a2: Tstd_Tuple2_da862ef4, mut a3: Tstrata_kernel_subject_export_ExportedRecord) -> Tstd_Map_ede541c9 {
let mut x_0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_7d0e3ea6 = Tstd_Tuple2_7d0e3ea6::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_7d0e3ea6 = Tstd_Tuple2_7d0e3ea6::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_7d0e3ea6>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_d123af0a(a1.clone());
x_1 = k_std_map_search_d541492d_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_7d0e3ea6 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_7d0e3ea6 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_77a93cbe_u(x_0, t_8, t_9);
}
return Tstd_Map_ede541c9 { f_0: r_10 };
}

pub fn k_std_map_search_d541492d_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>, mut a1: Tstd_Map_ede541c9, mut a2: Tstd_Tuple2_da862ef4) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstd_Tuple2_da862ef4> = (Arc::new(|_p0: Tstd_Tuple2_7d0e3ea6| -> Tstd_Tuple2_da862ef4 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstd_Tuple2_da862ef4>);
let mut t_1: Arc<Vec<Tstd_Tuple2_7d0e3ea6>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_7d0e3ea6| -> Tstd_Tuple2_da862ef4 { k_std_fst_4f33c6cf(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstd_Tuple2_da862ef4>) };
t_1 = k_std_map_entries_d123af0a(a1);
return k_std_array_bsearch_6ef1a420_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_size_998ba4bc(mut a0: Tstd_Map_ede541c9) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_d123af0a(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_values_4e15ba1a(mut a0: Tstd_Map_ede541c9) -> Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstrata_kernel_subject_export_ExportedRecord> = (Arc::new(|_p0: Tstd_Tuple2_7d0e3ea6| -> Tstrata_kernel_subject_export_ExportedRecord { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstrata_kernel_subject_export_ExportedRecord>);
let mut t_2: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_d123af0a(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_7d0e3ea6| -> Tstrata_kernel_subject_export_ExportedRecord { k_std_snd_36bbf206(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstrata_kernel_subject_export_ExportedRecord>) };
t_2 = Arc::new(Vec::<Tstrata_kernel_subject_export_ExportedRecord>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_snd_36bbf206(mut a0: Tstd_Tuple2_7d0e3ea6) -> Tstrata_kernel_subject_export_ExportedRecord {
return a0.f_1;
}

pub fn k_strata_kernel_subject_export_collect_dc10e9d5_u(mut a0: Tstrata_types_Value, mut a1: Tstd_Set_129b97bf) -> Tstd_Set_129b97bf {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Result_a974e693 = Tstrata_types_Result_a974e693::__nm_zero();
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut v_6: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_7: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut v_8: i64 = 0i64;
let mut v_9: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_10: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_11: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut r_16: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_16 = a1;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_16 = a1;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_16 = a1;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_model_PrincipalId_new_005520f9(v_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_7 = k_std_set_insert_76d61f50_u(t_5, a1, v_4);
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
v_6 = __f0;
r_7 = a1;
}
_ => {
__nm_trap();
}
}
}
r_16 = r_7;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_8 = __f0;
r_16 = a1;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_9 = __f0;
r_16 = a1;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_10 = __f0;
t_11 = a1;
t_13 = 0u64;
t_14 = (v_10.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.subject_export.collect");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = v_10[__nm_ix(t_13)].clone();
t_11 = k_strata_kernel_subject_export_collect_dc10e9d5_u(t_12, t_11);
t_13 = (t_13).wrapping_add(1u64);
}
r_16 = t_11;
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_subject_export_export_arch_4729cf75(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Option_37938cd1>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Option_37938cd1> { k_strata_kernel_subject_export_export_arch_4729cf75_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Option_37938cd1>>) };
}

pub fn k_strata_kernel_subject_export_export_arch_4729cf75_l_0(mut cp_4: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Option_37938cd1> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstd_Option_37938cd1 { k_strata_kernel_subject_export_export_arch_4729cf75_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Option_37938cd1>) };
}

pub fn k_strata_kernel_subject_export_export_arch_4729cf75_l_1(mut cp_2: Tstrata_types_ObjectTypeDef, mut cp_3: Tstrata_types_Record, mut a0: Tstrata_types_PrincipalId) -> Tstd_Option_37938cd1 {
return k_strata_kernel_subject_export_exported_5b51e428_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_subject_export_export_arch_4729cf75_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId) -> Tstd_Option_37938cd1 {
return k_strata_kernel_subject_export_exported_5b51e428_u(a0, a1, a2);
}

pub fn k_strata_kernel_subject_export_export_need_76df212f(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_subject_export_export_need_76df212f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

fn k_strata_kernel_subject_export_export_need_76df212f_kb7720d41__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_subject_export_export_need_76df212f_kb7720d41() -> Tstd_Option_9c2dd50d { __nm_konst(3700409430987875724u64, "k_strata_kernel_subject_export_export_need_76df212f_kb7720d41", k_strata_kernel_subject_export_export_need_76df212f_kb7720d41__nm_init) }

fn k_strata_kernel_subject_export_export_need_76df212f_kfa41658c__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_subject_export_export_need_76df212f_kfa41658c() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(13908472562989187519u64, "k_strata_kernel_subject_export_export_need_76df212f_kfa41658c", k_strata_kernel_subject_export_export_need_76df212f_kfa41658c__nm_init) }

pub fn k_strata_kernel_subject_export_export_need_76df212f_l_0(mut cp_38: Tstrata_types_TenantSchema, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_38; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_subject_export_ExportCursor| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_subject_export_export_need_76df212f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_subject_export_export_need_76df212f_l_1(mut cp_7: Tstrata_types_TenantSchema, mut cp_22: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: u64 = 0u64;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_8: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_11: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_23: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_24: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_25: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_27: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_28: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_33: u8 = 0u8;
let mut r_34: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_35: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_36: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_37: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_2 = ((a0.f_0) as u64);
t_3 = __nm_bofu(((t_2) as u128));
t_4 = Big::S(1i64);
t_5 = __nm_ble(t_3, t_4);
if (t_5) != 0 {
t_6 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_erasure_declared_c3d6dc98(cp_7);
t_9 = k_strata_kernel_subject_export_export_need_76df212f_kfa41658c();
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.subject_export.export_needs");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
t_15 = k_std_set_elements_78e553b6(t_11.f_1);
t_16 = t_10;
t_18 = 0u64;
t_19 = (t_15.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.subject_export.export_needs");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_15[__nm_ix(t_18)].clone();
t_21 = t_11.f_0.f_0.clone();
t_23 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(cp_22.f_0.clone())) };
t_24 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_21, t_17, t_23)) };
{ let __v = t_24; __nm_push("strata.kernel.subject_export.export_needs", &mut t_16, __v); }
t_18 = (t_18).wrapping_add(1u64);
}
t_10 = t_16;
t_12 = (t_12).wrapping_add(1u64);
}
t_25 = k_std_set_of_array_e6506419_u(t_6, t_10);
r_37 = k_std_set_elements_51b64cf8(t_25);
} else {
t_26 = k_strata_kernel_erasure_declared_c3d6dc98(cp_7);
t_27 = k_strata_kernel_erasure_scan_from_40f6aad5_u(t_26, a0.f_1.clone());
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
r_36 = k_strata_kernel_subject_export_export_need_76df212f_kfa41658c();
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_28 = __f0;
t_29 = k_strata_kernel_subject_export_export_need_76df212f_kfa41658c();
t_30 = v_28.f_0.f_0.clone();
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_33 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_31 = __f0;
t_32 = v_28.f_0.f_0;
r_33 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_31, t_32);
}
_ => {
__nm_trap();
}
}
}
if (r_33) != 0 {
r_34 = a0.f_2;
} else {
r_34 = k_strata_kernel_subject_export_export_need_76df212f_kb7720d41();
}
t_35 = k_strata_kernel_erasure_page_need_035fb04c_u(t_30, r_34);
r_36 = { let mut __t = t_29; let __v = t_35; __nm_push("strata.kernel.subject_export.export_needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
}
return r_37;
}

pub fn k_strata_kernel_subject_export_export_need_76df212f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: u64 = 0u64;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_5: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_8: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_20: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_21: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_23: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_24: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_25: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_29: u8 = 0u8;
let mut r_30: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_31: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_32: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_33: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_0 = ((a2.f_0) as u64);
t_1 = __nm_bofu(((t_0) as u128));
t_2 = Big::S(1i64);
t_3 = __nm_ble(t_1, t_2);
if (t_3) != 0 {
t_4 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_erasure_declared_c3d6dc98(a0);
t_6 = k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.subject_export.export_needs");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
t_12 = k_std_set_elements_78e553b6(t_8.f_1);
t_13 = t_7;
t_15 = 0u64;
t_16 = (t_12.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.subject_export.export_needs");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_12[__nm_ix(t_15)].clone();
t_18 = t_8.f_0.f_0.clone();
t_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a1.f_0.clone())) };
t_20 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_18, t_14, t_19)) };
{ let __v = t_20; __nm_push("strata.kernel.subject_export.export_needs", &mut t_13, __v); }
t_15 = (t_15).wrapping_add(1u64);
}
t_7 = t_13;
t_9 = (t_9).wrapping_add(1u64);
}
t_21 = k_std_set_of_array_e6506419_u(t_4, t_7);
r_33 = k_std_set_elements_51b64cf8(t_21);
} else {
t_22 = k_strata_kernel_erasure_declared_c3d6dc98(a0);
t_23 = k_strata_kernel_erasure_scan_from_40f6aad5_u(t_22, a2.f_1.clone());
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
r_32 = k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c();
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_24 = __f0;
t_25 = k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c();
t_26 = v_24.f_0.f_0.clone();
{ let __nm_s = a2.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_29 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_27 = __f0;
t_28 = v_24.f_0.f_0;
r_29 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_27, t_28);
}
_ => {
__nm_trap();
}
}
}
if (r_29) != 0 {
r_30 = a2.f_2;
} else {
r_30 = k_strata_kernel_subject_export_export_need_76df212f_u_ke5a36fae();
}
t_31 = k_strata_kernel_erasure_page_need_035fb04c_u(t_26, r_30);
r_32 = { let mut __t = t_25; let __v = t_31; __nm_push("strata.kernel.subject_export.export_needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
}
return r_33;
}

fn k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(10820167815706335249u64, "k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c", k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c__nm_init) }

fn k_strata_kernel_subject_export_export_need_76df212f_u_ke5a36fae__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_subject_export_export_need_76df212f_u_ke5a36fae() -> Tstd_Option_9c2dd50d { __nm_konst(7010201799513256154u64, "k_strata_kernel_subject_export_export_need_76df212f_u_ke5a36fae", k_strata_kernel_subject_export_export_need_76df212f_u_ke5a36fae__nm_init) }

pub fn k_strata_kernel_subject_export_export_page_43a1184d(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3> { k_strata_kernel_subject_export_export_page_43a1184d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3>>) };
}

fn k_strata_kernel_subject_export_export_page_43a1184d_k1df83bc2__nm_init() -> Tstd_Option_98a2e51a {
return Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_k1df83bc2() -> Tstd_Option_98a2e51a { __nm_konst(6801400649441286558u64, "k_strata_kernel_subject_export_export_page_43a1184d_k1df83bc2", k_strata_kernel_subject_export_export_page_43a1184d_k1df83bc2__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_k2e3fbec5__nm_init() -> Tstd_Option_4ab41dc1 {
let mut t_0: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_1: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_2: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
t_0 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_1 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_2 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_0, f_2: t_1 };
return Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_2)) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_k2e3fbec5() -> Tstd_Option_4ab41dc1 { __nm_konst(3983437941721853557u64, "k_strata_kernel_subject_export_export_page_43a1184d_k2e3fbec5", k_strata_kernel_subject_export_export_page_43a1184d_k2e3fbec5__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_k48ad56c2__nm_init() -> Tstd_Option_4ab41dc1 {
return Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_k48ad56c2() -> Tstd_Option_4ab41dc1 { __nm_konst(17509072805992499803u64, "k_strata_kernel_subject_export_export_page_43a1184d_k48ad56c2", k_strata_kernel_subject_export_export_page_43a1184d_k48ad56c2__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_k55b41b47__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_k55b41b47() -> Tstd_Option_e247e6e2 { __nm_konst(866204560255397737u64, "k_strata_kernel_subject_export_export_page_43a1184d_k55b41b47", k_strata_kernel_subject_export_export_page_43a1184d_k55b41b47__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_k641fe92d__nm_init() -> Tstrata_types_Result_73c5e9c3 {
let mut t_0: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_2: Tstrata_kernel_subject_export_ExportPage = Tstrata_kernel_subject_export_ExportPage::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_kernel_subject_export_ExportedRecord>::new());
t_1 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) };
t_2 = Tstrata_kernel_subject_export_ExportPage { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(t_2)) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_k641fe92d() -> Tstrata_types_Result_73c5e9c3 { __nm_konst(11676472048461442443u64, "k_strata_kernel_subject_export_export_page_43a1184d_k641fe92d", k_strata_kernel_subject_export_export_page_43a1184d_k641fe92d__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_k8286c6a6__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_k8286c6a6() -> Tstd_Option_9c2dd50d { __nm_konst(12554616723071147376u64, "k_strata_kernel_subject_export_export_page_43a1184d_k8286c6a6", k_strata_kernel_subject_export_export_page_43a1184d_k8286c6a6__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_ke50f31ac__nm_init() -> Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> {
return Arc::new(Vec::<Tstrata_kernel_subject_export_ExportedRecord>::new());
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_ke50f31ac() -> Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> { __nm_konst(10963982279363202508u64, "k_strata_kernel_subject_export_export_page_43a1184d_ke50f31ac", k_strata_kernel_subject_export_export_page_43a1184d_ke50f31ac__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_kfeece19e__nm_init() -> Tstrata_types_Result_1294b4c5 {
let mut t_0: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
t_0 = k_std_map_empty_b6f428c6();
return Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(t_0)) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_kfeece19e() -> Tstrata_types_Result_1294b4c5 { __nm_konst(10973823319302994600u64, "k_strata_kernel_subject_export_export_page_43a1184d_kfeece19e", k_strata_kernel_subject_export_export_page_43a1184d_kfeece19e__nm_init) }

pub fn k_strata_kernel_subject_export_export_page_43a1184d_l_0(mut cp_167: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3> {
return { let __c0 = cp_167; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_subject_export_ExportCursor| -> Tstrata_types_Result_73c5e9c3 { k_strata_kernel_subject_export_export_page_43a1184d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3>) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_l_1(mut cp_5: Tstrata_kernel_rules_Lookup, mut cp_30: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3 {
let mut x_2: u8 = 0u8;
let mut x_3: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_4: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut x_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_7: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_8: u64 = 0u64;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_13: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_14: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut v_18: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut x_19: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_20: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_24: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_25: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut v_29: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut t_31: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_32: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_33: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_34: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_35: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_36: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut v_40: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut x_41: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_43: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_44: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut v_45: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_46: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_47: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_48: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_49: u8 = 0u8;
let mut r_50: u8 = 0u8;
let mut x_51: u8 = 0u8;
let mut t_52: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_53: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_54: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_55: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_56: u8 = 0u8;
let mut x_57: u8 = 0u8;
let mut t_58: Tstd_Option_37938cd1 = Tstd_Option_37938cd1::__nm_zero();
let mut v_59: Tstrata_kernel_subject_export_ExportedRecord = Tstrata_kernel_subject_export_ExportedRecord::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_61: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_62: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_63: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_64: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut r_65: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut r_66: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_67: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_68: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_69: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_70: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_71: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_72: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_74: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_75: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut x_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut x_78: Big = Big::default();
let mut x_79: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut x_82: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut x_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: u8 = 0u8;
let mut t_86: Big = Big::default();
let mut t_87: u8 = 0u8;
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut x_91: Tstrata_kernel_subject_export_ExportedRecord = Tstrata_kernel_subject_export_ExportedRecord::__nm_zero();
let mut t_92: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_93: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_94: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut r_95: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_96: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_97: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_98: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut r_99: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut r_100: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_101: Tstrata_kernel_subject_export_ExportPage = Tstrata_kernel_subject_export_ExportPage::__nm_zero();
let mut v_102: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_103: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
let mut t_104: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_105: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut x_106: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_108: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_109: u8 = 0u8;
let mut x_110: u8 = 0u8;
let mut r_111: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut x_112: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_113: Big = Big::default();
let mut t_114: u32 = 0u32;
let mut t_115: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_116: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_117: Big = Big::default();
let mut t_118: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_119: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_120: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_121: u64 = 0u64;
let mut t_122: u64 = 0u64;
let mut v_124: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_125: u8 = 0u8;
let mut t_126: Tstd_Option_37938cd1 = Tstd_Option_37938cd1::__nm_zero();
let mut v_127: Tstrata_kernel_subject_export_ExportedRecord = Tstrata_kernel_subject_export_ExportedRecord::__nm_zero();
let mut r_128: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut r_129: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut r_130: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_131: Big = Big::default();
let mut t_132: u8 = 0u8;
let mut t_133: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_134: Big = Big::default();
let mut t_135: u8 = 0u8;
let mut t_136: Big = Big::default();
let mut t_137: Big = Big::default();
let mut t_138: Big = Big::default();
let mut t_139: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_140: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_141: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut t_142: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_143: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_144: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_145: u64 = 0u64;
let mut t_146: u64 = 0u64;
let mut t_148: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_149: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_150: u8 = 0u8;
let mut t_151: u8 = 0u8;
let mut r_152: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_153: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut r_154: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_155: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_156: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_157: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_158: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_159: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut r_160: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut r_161: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_162: Tstrata_kernel_subject_export_ExportPage = Tstrata_kernel_subject_export_ExportPage::__nm_zero();
let mut v_163: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_164: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
let mut r_165: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
let mut r_166: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
x_2 = a0.f_0;
x_3 = a0.f_1;
x_4 = a0.f_2;
x_6 = cp_5.f_0.f_5.clone();
x_7 = k_strata_kernel_erasure_declared_c3d6dc98(x_6);
t_8 = ((x_2) as u64);
t_9 = __nm_bofu(((t_8) as u128));
t_10 = Big::S(1i64);
t_11 = __nm_ble(t_9, t_10);
if (t_11) != 0 {
t_12 = k_strata_kernel_subject_export_export_page_43a1184d_kfeece19e();
t_13 = t_12;
t_15 = 0u64;
t_16 = (x_7.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = x_7[__nm_ix(t_15)].clone();
{ let __nm_s = t_13.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_18 = __f0.clone();
x_19 = t_14.f_0;
x_20 = t_14.f_1;
x_21 = x_19.f_0.clone();
t_22 = k_std_set_elements_78e553b6(x_20);
t_23 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_18)) };
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_22[__nm_ix(t_26)].clone();
{ let __nm_s = t_24.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_29 = __f0.clone();
t_31 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(cp_30.f_0.clone())) };
t_32 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(cp_5.clone(), x_21.clone(), t_25, t_31);
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_33 = __f0;
t_34 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_29)) };
t_35 = t_34;
t_37 = 0u64;
t_38 = (v_33.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
t_36 = v_33[__nm_ix(t_37)].clone();
{ let __nm_s = t_35.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_40 = __f0.clone();
x_41 = Tstd_Tuple2_da862ef4 { f_0: x_21.clone(), f_1: t_36.f_0.clone() };
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_50 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_44 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_46 = Tstrata_types_RecordId { f_0: 0u64 };
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_45 = __f0.clone();
r_46 = v_45;
}
_ => {
__nm_trap();
}
}
}
t_47 = Tstd_Tuple2_da862ef4 { f_0: v_42, f_1: r_46 };
t_48 = k_std_Tuple2_cmp_5f72b2af_u(t_43, t_44, x_41.clone(), t_47);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_49 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_49 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_49 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_50 = r_49;
}
_ => {
__nm_trap();
}
}
}
x_51 = r_50;
t_52 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_53 = k_std_Tuple2_cmp_5f72b2af(t_52);
t_54 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_55 = (&*(t_53))(t_54);
t_56 = k_std_map_has_7e87bdb6_u(t_55, v_40.clone(), x_41.clone());
x_57 = ((x_51) | (t_56));
if (x_57) != 0 {
r_66 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_40)) };
} else {
t_58 = k_strata_kernel_subject_export_exported_5b51e428_u(x_19.clone(), t_36, cp_30.clone());
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_37938cd1::C0 => {
r_65 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_40)) };
}
__nm_Tstd_Option_37938cd1::C1(__f0) => {
v_59 = __f0;
t_60 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_61 = k_std_Tuple2_cmp_5f72b2af(t_60);
t_62 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_63 = (&*(t_61))(t_62);
t_64 = k_std_map_insert_415ae81b_u(t_63, v_40, x_41, v_59);
r_65 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(t_64)) };
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
}
r_68 = r_66;
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_67 = __f0.clone();
r_68 = t_35;
}
_ => {
__nm_trap();
}
}
}
t_35 = r_68;
t_37 = (t_37).wrapping_add(1u64);
}
r_70 = t_35;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_69 = __f0;
r_70 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C1(v_69)) };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_70;
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_71 = __f0.clone();
r_72 = t_24;
}
_ => {
__nm_trap();
}
}
}
t_24 = r_72;
t_26 = (t_26).wrapping_add(1u64);
}
r_74 = t_24;
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_73 = __f0.clone();
r_74 = t_13;
}
_ => {
__nm_trap();
}
}
}
t_13 = r_74;
t_15 = (t_15).wrapping_add(1u64);
}
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_75 = __f0;
x_76 = k_std_map_size_998ba4bc(v_75.clone());
t_77 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
x_78 = k_std_int_min_dc475d91_u(t_77, x_76.clone());
x_79 = k_std_map_values_4e15ba1a(v_75);
t_80 = Big::S(0i64);
t_81 = __nm_bofu((((x_79.len() as u64)) as u128));
if (((__nm_blt(t_80.clone(), Big::S(0i64))) | (((__nm_blt(x_78.clone(), Big::S(0i64))) | (((__nm_blt(t_81.clone(), t_80.clone())) | (__nm_blt(__nm_bsub(t_81.clone(), t_80.clone()), x_78.clone())))))))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_82 = __nm_arr_slice("strata.kernel.subject_export.export_page", x_79, ((__nm_btos(t_80)) as u64), ((__nm_btos(x_78)) as u64));
x_83 = __nm_bofu((((x_82.len() as u64)) as u128));
t_84 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_85 = __nm_blt(t_84, x_76);
if (t_85) != 0 {
t_86 = Big::S(0i64);
t_87 = __nm_beq(x_83.clone(), t_86);
if (t_87) != 0 {
r_95 = k_strata_kernel_subject_export_export_page_43a1184d_k48ad56c2();
} else {
t_88 = Big::S(1i64);
t_89 = __nm_bsub(x_83, t_88);
t_90 = __nm_bofu((((x_82.len() as u64)) as u128));
if (((__nm_blt(t_89.clone(), Big::S(0i64))) | (__nm_ble(t_90, t_89.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_91 = x_82[__nm_ix(((__nm_btos(t_89)) as u64))].clone();
t_92 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(x_91.f_0)) };
t_93 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(x_91.f_1)) };
t_94 = Tstrata_kernel_subject_export_ExportCursor { f_0: 1u8, f_1: t_92, f_2: t_93 };
r_95 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_94)) };
}
r_100 = r_95;
} else {
t_96 = k_strata_kernel_subject_export_export_page_43a1184d_k55b41b47();
t_97 = k_strata_kernel_erasure_scan_from_40f6aad5_u(x_7, t_96);
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
r_99 = k_strata_kernel_subject_export_export_page_43a1184d_k48ad56c2();
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_98 = __f0;
r_99 = k_strata_kernel_subject_export_export_page_43a1184d_k2e3fbec5();
}
_ => {
__nm_trap();
}
}
}
r_100 = r_99;
}
t_101 = Tstrata_kernel_subject_export_ExportPage { f_0: x_82, f_1: r_100 };
r_103 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(t_101)) };
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_102 = __f0;
r_103 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C1(v_102)) };
}
_ => {
__nm_trap();
}
}
}
r_166 = r_103;
} else {
t_104 = k_strata_kernel_erasure_scan_from_40f6aad5_u(x_7.clone(), x_3.clone());
{ let __nm_s = t_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
r_165 = k_strata_kernel_subject_export_export_page_43a1184d_k641fe92d();
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_105 = __f0;
x_106 = v_105.f_0;
x_107 = x_106.f_0.clone();
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_108 = __f0;
r_109 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_108, x_107.clone());
}
_ => {
__nm_trap();
}
}
}
x_110 = r_109;
if (x_110) != 0 {
r_111 = x_4;
} else {
r_111 = k_strata_kernel_subject_export_export_page_43a1184d_k8286c6a6();
}
x_112 = r_111;
t_113 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_113.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_113.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_114 = ((__nm_btos(t_113)) as u32);
t_115 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(cp_5, x_107.clone(), x_112, t_114);
{ let __nm_s = t_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_116 = __f0;
x_117 = __nm_bofu((((v_116.len() as u64)) as u128));
t_118 = k_strata_kernel_subject_export_export_page_43a1184d_ke50f31ac();
t_119 = t_118;
t_121 = 0u64;
t_122 = (v_116.len() as u64);
'l_L_123: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_121) >= (t_122)) as u8)) != 0 {
break 'l_L_123;
} else {
}
t_120 = v_116[__nm_ix(t_121)].clone();
{ let __nm_s = t_120.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_130 = t_119;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_124 = __f0.clone();
t_125 = k_strata_types_PrincipalId_eq_f32e258b_u(v_124, cp_30.clone());
if (t_125) != 0 {
t_126 = k_strata_kernel_subject_export_exported_5b51e428_u(x_106.clone(), t_120, cp_30.clone());
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_37938cd1::C0 => {
r_128 = t_119;
}
__nm_Tstd_Option_37938cd1::C1(__f0) => {
v_127 = __f0;
r_128 = { let mut __t = t_119; let __v = v_127; __nm_push("strata.kernel.subject_export.export_page", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_129 = r_128;
} else {
r_129 = t_119;
}
r_130 = r_129;
}
_ => {
__nm_trap();
}
}
}
t_119 = r_130;
t_121 = (t_121).wrapping_add(1u64);
}
t_131 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_132 = __nm_beq(x_117.clone(), t_131);
if (t_132) != 0 {
t_133 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(x_107)) };
t_134 = Big::S(0i64);
t_135 = __nm_beq(x_117.clone(), t_134);
if (t_135) != 0 {
r_140 = k_strata_kernel_subject_export_export_page_43a1184d_k8286c6a6();
} else {
t_136 = Big::S(1i64);
t_137 = __nm_bsub(x_117, t_136);
t_138 = __nm_bofu((((v_116.len() as u64)) as u128));
if (((__nm_blt(t_137.clone(), Big::S(0i64))) | (__nm_ble(t_138, t_137.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_139 = {v_116}[__nm_ix(((__nm_btos(t_137)) as u64))].clone();
r_140 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_139.f_0)) };
}
t_141 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_133, f_2: r_140 };
r_161 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_141)) };
} else {
t_142 = k_strata_kernel_subject_export_export_page_43a1184d_k1df83bc2();
t_143 = t_142;
t_145 = 0u64;
t_146 = (x_7.len() as u64);
'l_L_147: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_145) >= (t_146)) as u8)) != 0 {
break 'l_L_147;
} else {
}
t_144 = x_7[__nm_ix(t_145)].clone();
{ let __nm_s = t_143.clone();
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
t_148 = t_144.f_0.f_0.clone();
t_149 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_148, x_107.clone());
{ let __nm_s = t_149;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_150 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_150 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_150 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_151 = ((t_144.f_3.clone()) & (r_150));
if (t_151) != 0 {
r_152 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C1(t_144)) };
} else {
r_152 = k_strata_kernel_subject_export_export_page_43a1184d_k1df83bc2();
}
r_154 = r_152;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_153 = __f0.clone();
r_154 = t_143;
}
_ => {
__nm_trap();
}
}
}
t_143 = r_154;
t_145 = (t_145).wrapping_add(1u64);
}
{ let __nm_s = t_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
r_160 = k_strata_kernel_subject_export_export_page_43a1184d_k48ad56c2();
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_155 = __f0;
t_156 = v_155.f_0.f_0;
t_157 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_156)) };
t_158 = k_strata_kernel_subject_export_export_page_43a1184d_k8286c6a6();
t_159 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_157, f_2: t_158 };
r_160 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_159)) };
}
_ => {
__nm_trap();
}
}
}
r_161 = r_160;
}
t_162 = Tstrata_kernel_subject_export_ExportPage { f_0: t_119, f_1: r_161 };
r_164 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(t_162)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_163 = __f0;
r_164 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C1(v_163)) };
}
_ => {
__nm_trap();
}
}
}
r_165 = r_164;
}
_ => {
__nm_trap();
}
}
}
r_166 = r_165;
}
return r_166;
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3 {
let mut x_0: u8 = 0u8;
let mut x_1: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_2: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut x_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_4: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_5: u64 = 0u64;
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_10: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_11: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut v_15: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut x_16: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_17: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_21: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_22: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut v_26: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut t_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_28: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_29: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_31: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_32: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut v_36: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut x_37: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_39: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_40: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut v_41: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_42: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_43: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_44: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_45: u8 = 0u8;
let mut r_46: u8 = 0u8;
let mut x_47: u8 = 0u8;
let mut t_48: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_49: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_50: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_51: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_52: u8 = 0u8;
let mut x_53: u8 = 0u8;
let mut t_54: Tstd_Option_37938cd1 = Tstd_Option_37938cd1::__nm_zero();
let mut v_55: Tstrata_kernel_subject_export_ExportedRecord = Tstrata_kernel_subject_export_ExportedRecord::__nm_zero();
let mut t_56: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_57: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_58: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_59: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_60: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut r_61: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut r_62: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_63: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_64: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_66: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_67: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_68: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_69: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_70: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_71: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut x_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut x_74: Big = Big::default();
let mut x_75: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut x_78: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut x_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: u8 = 0u8;
let mut t_82: Big = Big::default();
let mut t_83: u8 = 0u8;
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut x_87: Tstrata_kernel_subject_export_ExportedRecord = Tstrata_kernel_subject_export_ExportedRecord::__nm_zero();
let mut t_88: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_89: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_90: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut r_91: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_92: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_93: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_94: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut r_95: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut r_96: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_97: Tstrata_kernel_subject_export_ExportPage = Tstrata_kernel_subject_export_ExportPage::__nm_zero();
let mut v_98: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_99: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
let mut t_100: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_101: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut x_102: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_105: u8 = 0u8;
let mut x_106: u8 = 0u8;
let mut r_107: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut x_108: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_109: Big = Big::default();
let mut t_110: u32 = 0u32;
let mut t_111: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_112: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_113: Big = Big::default();
let mut t_114: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_115: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_116: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_117: u64 = 0u64;
let mut t_118: u64 = 0u64;
let mut v_120: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_121: u8 = 0u8;
let mut t_122: Tstd_Option_37938cd1 = Tstd_Option_37938cd1::__nm_zero();
let mut v_123: Tstrata_kernel_subject_export_ExportedRecord = Tstrata_kernel_subject_export_ExportedRecord::__nm_zero();
let mut r_124: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut r_125: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut r_126: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_127: Big = Big::default();
let mut t_128: u8 = 0u8;
let mut t_129: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_130: Big = Big::default();
let mut t_131: u8 = 0u8;
let mut t_132: Big = Big::default();
let mut t_133: Big = Big::default();
let mut t_134: Big = Big::default();
let mut t_135: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_136: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_137: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut t_138: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_139: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_140: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_141: u64 = 0u64;
let mut t_142: u64 = 0u64;
let mut t_144: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_145: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_146: u8 = 0u8;
let mut t_147: u8 = 0u8;
let mut r_148: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_149: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut r_150: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_151: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_152: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_153: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_154: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_155: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut r_156: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut r_157: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_158: Tstrata_kernel_subject_export_ExportPage = Tstrata_kernel_subject_export_ExportPage::__nm_zero();
let mut v_159: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_160: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
let mut r_161: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
let mut r_162: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
x_0 = a2.f_0;
x_1 = a2.f_1;
x_2 = a2.f_2;
x_3 = a0.f_0.f_5.clone();
x_4 = k_strata_kernel_erasure_declared_c3d6dc98(x_3);
t_5 = ((x_0) as u64);
t_6 = __nm_bofu(((t_5) as u128));
t_7 = Big::S(1i64);
t_8 = __nm_ble(t_6, t_7);
if (t_8) != 0 {
t_9 = k_strata_kernel_subject_export_export_page_43a1184d_u_kea21f55b();
t_10 = t_9;
t_12 = 0u64;
t_13 = (x_4.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = x_4[__nm_ix(t_12)].clone();
{ let __nm_s = t_10.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_15 = __f0.clone();
x_16 = t_11.f_0;
x_17 = t_11.f_1;
x_18 = x_16.f_0.clone();
t_19 = k_std_set_elements_78e553b6(x_17);
t_20 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_15)) };
t_21 = t_20;
t_23 = 0u64;
t_24 = (t_19.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_19[__nm_ix(t_23)].clone();
{ let __nm_s = t_21.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_26 = __f0.clone();
t_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a1.f_0.clone())) };
t_28 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a0.clone(), x_18.clone(), t_22, t_27);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_29 = __f0;
t_30 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_26)) };
t_31 = t_30;
t_33 = 0u64;
t_34 = (v_29.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = v_29[__nm_ix(t_33)].clone();
{ let __nm_s = t_31.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_36 = __f0.clone();
x_37 = Tstd_Tuple2_da862ef4 { f_0: x_18.clone(), f_1: t_32.f_0.clone() };
{ let __nm_s = x_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_46 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_38 = __f0.clone();
t_39 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_40 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_42 = Tstrata_types_RecordId { f_0: 0u64 };
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_41 = __f0.clone();
r_42 = v_41;
}
_ => {
__nm_trap();
}
}
}
t_43 = Tstd_Tuple2_da862ef4 { f_0: v_38, f_1: r_42 };
t_44 = k_std_Tuple2_cmp_5f72b2af_u(t_39, t_40, x_37.clone(), t_43);
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_45 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_45 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_45 = 0u8;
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
t_48 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_49 = k_std_Tuple2_cmp_5f72b2af(t_48);
t_50 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_51 = (&*(t_49))(t_50);
t_52 = k_std_map_has_7e87bdb6_u(t_51, v_36.clone(), x_37.clone());
x_53 = ((x_47) | (t_52));
if (x_53) != 0 {
r_62 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_36)) };
} else {
t_54 = k_strata_kernel_subject_export_exported_5b51e428_u(x_16.clone(), t_32, a1.clone());
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_37938cd1::C0 => {
r_61 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_36)) };
}
__nm_Tstd_Option_37938cd1::C1(__f0) => {
v_55 = __f0;
t_56 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_57 = k_std_Tuple2_cmp_5f72b2af(t_56);
t_58 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_59 = (&*(t_57))(t_58);
t_60 = k_std_map_insert_415ae81b_u(t_59, v_36, x_37, v_55);
r_61 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(t_60)) };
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
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_63 = __f0.clone();
r_64 = t_31;
}
_ => {
__nm_trap();
}
}
}
t_31 = r_64;
t_33 = (t_33).wrapping_add(1u64);
}
r_66 = t_31;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_65 = __f0;
r_66 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C1(v_65)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_66;
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_67 = __f0.clone();
r_68 = t_21;
}
_ => {
__nm_trap();
}
}
}
t_21 = r_68;
t_23 = (t_23).wrapping_add(1u64);
}
r_70 = t_21;
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_69 = __f0.clone();
r_70 = t_10;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_70;
t_12 = (t_12).wrapping_add(1u64);
}
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_71 = __f0;
x_72 = k_std_map_size_998ba4bc(v_71.clone());
t_73 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
x_74 = k_std_int_min_dc475d91_u(t_73, x_72.clone());
x_75 = k_std_map_values_4e15ba1a(v_71);
t_76 = Big::S(0i64);
t_77 = __nm_bofu((((x_75.len() as u64)) as u128));
if (((__nm_blt(t_76.clone(), Big::S(0i64))) | (((__nm_blt(x_74.clone(), Big::S(0i64))) | (((__nm_blt(t_77.clone(), t_76.clone())) | (__nm_blt(__nm_bsub(t_77.clone(), t_76.clone()), x_74.clone())))))))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_78 = __nm_arr_slice("strata.kernel.subject_export.export_page", x_75, ((__nm_btos(t_76)) as u64), ((__nm_btos(x_74)) as u64));
x_79 = __nm_bofu((((x_78.len() as u64)) as u128));
t_80 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_81 = __nm_blt(t_80, x_72);
if (t_81) != 0 {
t_82 = Big::S(0i64);
t_83 = __nm_beq(x_79.clone(), t_82);
if (t_83) != 0 {
r_91 = k_strata_kernel_subject_export_export_page_43a1184d_u_k3f168afa();
} else {
t_84 = Big::S(1i64);
t_85 = __nm_bsub(x_79, t_84);
t_86 = __nm_bofu((((x_78.len() as u64)) as u128));
if (((__nm_blt(t_85.clone(), Big::S(0i64))) | (__nm_ble(t_86, t_85.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_87 = x_78[__nm_ix(((__nm_btos(t_85)) as u64))].clone();
t_88 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(x_87.f_0)) };
t_89 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(x_87.f_1)) };
t_90 = Tstrata_kernel_subject_export_ExportCursor { f_0: 1u8, f_1: t_88, f_2: t_89 };
r_91 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_90)) };
}
r_96 = r_91;
} else {
t_92 = k_strata_kernel_subject_export_export_page_43a1184d_u_k3402ab29();
t_93 = k_strata_kernel_erasure_scan_from_40f6aad5_u(x_4, t_92);
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
r_95 = k_strata_kernel_subject_export_export_page_43a1184d_u_k3f168afa();
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_94 = __f0;
r_95 = k_strata_kernel_subject_export_export_page_43a1184d_u_ka3eec1ac();
}
_ => {
__nm_trap();
}
}
}
r_96 = r_95;
}
t_97 = Tstrata_kernel_subject_export_ExportPage { f_0: x_78, f_1: r_96 };
r_99 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(t_97)) };
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_98 = __f0;
r_99 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_99;
} else {
t_100 = k_strata_kernel_erasure_scan_from_40f6aad5_u(x_4.clone(), x_1.clone());
{ let __nm_s = t_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
r_161 = k_strata_kernel_subject_export_export_page_43a1184d_u_kb8a668f0();
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_101 = __f0;
x_102 = v_101.f_0;
x_103 = x_102.f_0.clone();
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_105 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_104 = __f0;
r_105 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_104, x_103.clone());
}
_ => {
__nm_trap();
}
}
}
x_106 = r_105;
if (x_106) != 0 {
r_107 = x_2;
} else {
r_107 = k_strata_kernel_subject_export_export_page_43a1184d_u_kb57ae6ea();
}
x_108 = r_107;
t_109 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_109.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_109.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_110 = ((__nm_btos(t_109)) as u32);
t_111 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(a0, x_103.clone(), x_108, t_110);
{ let __nm_s = t_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_112 = __f0;
x_113 = __nm_bofu((((v_112.len() as u64)) as u128));
t_114 = k_strata_kernel_subject_export_export_page_43a1184d_u_ka6c4c7c4();
t_115 = t_114;
t_117 = 0u64;
t_118 = (v_112.len() as u64);
'l_L_119: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_117) >= (t_118)) as u8)) != 0 {
break 'l_L_119;
} else {
}
t_116 = v_112[__nm_ix(t_117)].clone();
{ let __nm_s = t_116.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_126 = t_115;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_120 = __f0.clone();
t_121 = k_strata_types_PrincipalId_eq_f32e258b_u(v_120, a1.clone());
if (t_121) != 0 {
t_122 = k_strata_kernel_subject_export_exported_5b51e428_u(x_102.clone(), t_116, a1.clone());
{ let __nm_s = t_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_37938cd1::C0 => {
r_124 = t_115;
}
__nm_Tstd_Option_37938cd1::C1(__f0) => {
v_123 = __f0;
r_124 = { let mut __t = t_115; let __v = v_123; __nm_push("strata.kernel.subject_export.export_page", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_124;
} else {
r_125 = t_115;
}
r_126 = r_125;
}
_ => {
__nm_trap();
}
}
}
t_115 = r_126;
t_117 = (t_117).wrapping_add(1u64);
}
t_127 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_128 = __nm_beq(x_113.clone(), t_127);
if (t_128) != 0 {
t_129 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(x_103)) };
t_130 = Big::S(0i64);
t_131 = __nm_beq(x_113.clone(), t_130);
if (t_131) != 0 {
r_136 = k_strata_kernel_subject_export_export_page_43a1184d_u_kb57ae6ea();
} else {
t_132 = Big::S(1i64);
t_133 = __nm_bsub(x_113, t_132);
t_134 = __nm_bofu((((v_112.len() as u64)) as u128));
if (((__nm_blt(t_133.clone(), Big::S(0i64))) | (__nm_ble(t_134, t_133.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_135 = {v_112}[__nm_ix(((__nm_btos(t_133)) as u64))].clone();
r_136 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_135.f_0)) };
}
t_137 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_129, f_2: r_136 };
r_157 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_137)) };
} else {
t_138 = k_strata_kernel_subject_export_export_page_43a1184d_u_k4b25bc63();
t_139 = t_138;
t_141 = 0u64;
t_142 = (x_4.len() as u64);
'l_L_143: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_141) >= (t_142)) as u8)) != 0 {
break 'l_L_143;
} else {
}
t_140 = x_4[__nm_ix(t_141)].clone();
{ let __nm_s = t_139.clone();
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
t_144 = t_140.f_0.f_0.clone();
t_145 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_144, x_103.clone());
{ let __nm_s = t_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_146 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_146 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_146 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_147 = ((t_140.f_3.clone()) & (r_146));
if (t_147) != 0 {
r_148 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C1(t_140)) };
} else {
r_148 = k_strata_kernel_subject_export_export_page_43a1184d_u_k4b25bc63();
}
r_150 = r_148;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_149 = __f0.clone();
r_150 = t_139;
}
_ => {
__nm_trap();
}
}
}
t_139 = r_150;
t_141 = (t_141).wrapping_add(1u64);
}
{ let __nm_s = t_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
r_156 = k_strata_kernel_subject_export_export_page_43a1184d_u_k3f168afa();
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_151 = __f0;
t_152 = v_151.f_0.f_0;
t_153 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_152)) };
t_154 = k_strata_kernel_subject_export_export_page_43a1184d_u_kb57ae6ea();
t_155 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_153, f_2: t_154 };
r_156 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_155)) };
}
_ => {
__nm_trap();
}
}
}
r_157 = r_156;
}
t_158 = Tstrata_kernel_subject_export_ExportPage { f_0: t_115, f_1: r_157 };
r_160 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(t_158)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_159 = __f0;
r_160 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C1(v_159)) };
}
_ => {
__nm_trap();
}
}
}
r_161 = r_160;
}
_ => {
__nm_trap();
}
}
}
r_162 = r_161;
}
return r_162;
}

fn k_strata_kernel_subject_export_export_page_43a1184d_u_k3402ab29__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_k3402ab29() -> Tstd_Option_e247e6e2 { __nm_konst(10060850175675232271u64, "k_strata_kernel_subject_export_export_page_43a1184d_u_k3402ab29", k_strata_kernel_subject_export_export_page_43a1184d_u_k3402ab29__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_u_k3f168afa__nm_init() -> Tstd_Option_4ab41dc1 {
return Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_k3f168afa() -> Tstd_Option_4ab41dc1 { __nm_konst(10717995374816652721u64, "k_strata_kernel_subject_export_export_page_43a1184d_u_k3f168afa", k_strata_kernel_subject_export_export_page_43a1184d_u_k3f168afa__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_u_k4b25bc63__nm_init() -> Tstd_Option_98a2e51a {
return Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_k4b25bc63() -> Tstd_Option_98a2e51a { __nm_konst(10204963337099246776u64, "k_strata_kernel_subject_export_export_page_43a1184d_u_k4b25bc63", k_strata_kernel_subject_export_export_page_43a1184d_u_k4b25bc63__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_u_ka3eec1ac__nm_init() -> Tstd_Option_4ab41dc1 {
let mut t_0: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_1: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_2: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
t_0 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_1 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_2 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_0, f_2: t_1 };
return Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_2)) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_ka3eec1ac() -> Tstd_Option_4ab41dc1 { __nm_konst(13655322532949131328u64, "k_strata_kernel_subject_export_export_page_43a1184d_u_ka3eec1ac", k_strata_kernel_subject_export_export_page_43a1184d_u_ka3eec1ac__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_u_ka6c4c7c4__nm_init() -> Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> {
return Arc::new(Vec::<Tstrata_kernel_subject_export_ExportedRecord>::new());
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_ka6c4c7c4() -> Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> { __nm_konst(15955138654795799815u64, "k_strata_kernel_subject_export_export_page_43a1184d_u_ka6c4c7c4", k_strata_kernel_subject_export_export_page_43a1184d_u_ka6c4c7c4__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_u_kb57ae6ea__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_kb57ae6ea() -> Tstd_Option_9c2dd50d { __nm_konst(8523097044683716444u64, "k_strata_kernel_subject_export_export_page_43a1184d_u_kb57ae6ea", k_strata_kernel_subject_export_export_page_43a1184d_u_kb57ae6ea__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_u_kb8a668f0__nm_init() -> Tstrata_types_Result_73c5e9c3 {
let mut t_0: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_2: Tstrata_kernel_subject_export_ExportPage = Tstrata_kernel_subject_export_ExportPage::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_kernel_subject_export_ExportedRecord>::new());
t_1 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) };
t_2 = Tstrata_kernel_subject_export_ExportPage { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(t_2)) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_kb8a668f0() -> Tstrata_types_Result_73c5e9c3 { __nm_konst(9041638080823821171u64, "k_strata_kernel_subject_export_export_page_43a1184d_u_kb8a668f0", k_strata_kernel_subject_export_export_page_43a1184d_u_kb8a668f0__nm_init) }

fn k_strata_kernel_subject_export_export_page_43a1184d_u_kea21f55b__nm_init() -> Tstrata_types_Result_1294b4c5 {
let mut t_0: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
t_0 = k_std_map_empty_b6f428c6();
return Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(t_0)) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_kea21f55b() -> Tstrata_types_Result_1294b4c5 { __nm_konst(529689894967041622u64, "k_strata_kernel_subject_export_export_page_43a1184d_u_kea21f55b", k_strata_kernel_subject_export_export_page_43a1184d_u_kea21f55b__nm_init) }

pub fn k_strata_kernel_subject_export_exported_5b51e428_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId) -> Tstd_Option_37938cd1 {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_2: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut t_3: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut t_4: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut x_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_13: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_14: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_15: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut v_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut r_20: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut r_21: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_22: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_23: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut v_27: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Tstrata_kernel_subject_export_ExportedRecord = Tstrata_kernel_subject_export_ExportedRecord::__nm_zero();
let mut r_31: Tstd_Option_37938cd1 = Tstd_Option_37938cd1::__nm_zero();
t_0 = k_std_map_entries_c5154c12(a0.f_2);
t_1 = k_std_map_empty_4af37d18();
t_2 = Tstd_Tuple2_d5b17545 { f_0: t_1, f_1: 0u8 };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.subject_export.exported");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_0[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_erasure_is_subject_of_b461e7b8_u(t_4.f_1.clone(), a1.clone(), a2.clone());
if (t_8) != 0 {
x_9 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), t_4.f_0.clone());
t_10 = k_strata_kernel_types_Value_is_null_1f043704(x_9.clone());
t_11 = ((t_10) ^ (1u8));
if (t_11) != 0 {
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_13 = k_std_map_insert_a112722b_u(t_12, t_3.f_0, t_4.f_0, x_9);
} else {
r_13 = t_3.f_0;
}
t_14 = t_4.f_1.f_7;
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_18 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_15 = __f0;
{ let __nm_s = v_15.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_17 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_16 = __f0;
r_17 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
}
_ => {
__nm_trap();
}
}
}
t_19 = ((t_3.f_1) | (r_18));
r_20 = Tstd_Tuple2_d5b17545 { f_0: r_13, f_1: t_19 };
} else {
r_20 = Tstd_Tuple2_d5b17545 { f_0: t_3.f_0, f_1: t_3.f_1 };
}
t_3 = r_20;
t_5 = (t_5).wrapping_add(1u64);
}
if (t_3.f_1) != 0 {
r_21 = a1.f_3;
} else {
r_21 = k_strata_kernel_subject_export_exported_5b51e428_u_k613ba262();
}
x_22 = r_21;
t_23 = k_std_map_entries_53c3aff2(t_3.f_0.clone());
t_24 = __nm_bofu(((({t_23}.len() as u64)) as u128));
t_25 = Big::S(0i64);
t_26 = __nm_beq(t_24, t_25);
{ let __nm_s = x_22.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_28 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_27 = __f0.clone();
r_28 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_29 = ((t_26) & (r_28));
if (t_29) != 0 {
r_31 = k_strata_kernel_subject_export_exported_5b51e428_u_kf0770e5a();
} else {
t_30 = Tstrata_kernel_subject_export_ExportedRecord { f_0: a0.f_0, f_1: a1.f_0, f_2: a1.f_2, f_3: a1.f_4, f_4: a1.f_5, f_5: x_22, f_6: t_3.f_0 };
r_31 = Tstd_Option_37938cd1 { v: Arc::new(__nm_Tstd_Option_37938cd1::C1(t_30)) };
}
return r_31;
}

fn k_strata_kernel_subject_export_exported_5b51e428_u_k613ba262__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_subject_export_exported_5b51e428_u_k613ba262() -> Tstd_Option_1e1b3699 { __nm_konst(12862476324531707450u64, "k_strata_kernel_subject_export_exported_5b51e428_u_k613ba262", k_strata_kernel_subject_export_exported_5b51e428_u_k613ba262__nm_init) }

fn k_strata_kernel_subject_export_exported_5b51e428_u_kf0770e5a__nm_init() -> Tstd_Option_37938cd1 {
return Tstd_Option_37938cd1 { v: Arc::new(__nm_Tstd_Option_37938cd1::C0) };
}

pub fn k_strata_kernel_subject_export_exported_5b51e428_u_kf0770e5a() -> Tstd_Option_37938cd1 { __nm_konst(6465554040028506038u64, "k_strata_kernel_subject_export_exported_5b51e428_u_kf0770e5a", k_strata_kernel_subject_export_exported_5b51e428_u_kf0770e5a__nm_init) }

pub fn k_strata_kernel_subject_export_subjects_of_37b8fdaf(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Set_129b97bf> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Set_129b97bf { k_strata_kernel_subject_export_subjects_of_37b8fdaf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Set_129b97bf>) };
}

pub fn k_strata_kernel_subject_export_subjects_of_37b8fdaf_l_0(mut cp_1: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Record) -> Tstd_Set_129b97bf {
let mut t_2: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_3: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_4: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_5: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut r_12: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_15: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut r_16: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
t_2 = k_std_map_values_e3472a93(cp_1.f_2);
t_3 = k_std_set_empty_f826041f();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.subject_export.subjects_of");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_5.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_16 = t_4;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_9 = __f0;
{ let __nm_s = v_9.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
{ let __nm_s = a0.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_12 = t_4;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_12 = k_std_set_insert_76d61f50_u(t_11, t_4, v_10);
}
_ => {
__nm_trap();
}
}
}
r_15 = r_12;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_13 = __f0;
t_14 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.clone(), v_13);
r_15 = k_strata_kernel_subject_export_collect_dc10e9d5_u(t_14, t_4);
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_16;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_subject_export_subjects_of_37b8fdaf_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record) -> Tstd_Set_129b97bf {
let mut t_0: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_1: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_2: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut r_10: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_13: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut r_14: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
t_0 = k_std_map_values_e3472a93(a0.f_2);
t_1 = k_std_set_empty_f826041f();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.subject_export.subjects_of");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_14 = t_2;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_7 = __f0;
{ let __nm_s = v_7.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
{ let __nm_s = a1.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_10 = t_2;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_8 = __f0.clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_10 = k_std_set_insert_76d61f50_u(t_9, t_2, v_8);
}
_ => {
__nm_trap();
}
}
}
r_13 = r_10;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_11 = __f0;
t_12 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), v_11);
r_13 = k_strata_kernel_subject_export_collect_dc10e9d5_u(t_12, t_2);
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
t_2 = r_14;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

