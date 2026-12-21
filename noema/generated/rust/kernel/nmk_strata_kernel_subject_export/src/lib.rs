#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_f64::*;
use nmk_std_int::*;
use nmk_std_json::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_activation::*;
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_agents_cyc_3::*;
use nmk_strata_kernel_agents_cyc_4::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;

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
pub fn __nm_zero() -> Self { __nm_c0a7c9e3f0218038d() }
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
pub fn __nm_zero() -> Self { __nm_cf8430c06ca4df3fd() }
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
let mut t_0: Big;
let mut t_1: i64;
let mut t_2: i64;
t_0 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_0.clone())))) != 0 {
__nm_fail("std.array.bsearch", &*{"i64 out of range"});
} else {
}
t_1 = ((__nm_btos(t_0)) as i64);
t_2 = k_std_array_bsearch_go_356dac1d_u(a0, a1, a2, a3, (0u64 as i64), t_1);
return __nm_bofs(((t_2) as i128));
}

pub fn k_std_array_bsearch_go_356dac1d_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstd_Tuple2_da862ef4>, mut a2: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>, mut a3: Tstd_Tuple2_da862ef4, mut a4: i64, mut a5: i64) -> i64 {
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
let mut t_4: Tstd_Tuple2_7d0e3ea6;
let mut t_5: Tstd_Tuple2_da862ef4;
let mut t_6: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>;
let mut t_7: Tstd_Ordering;
let mut r_9: i64;
let mut tcp_a0: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstd_Tuple2_da862ef4>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>;
let mut tcp_a3: Tstd_Tuple2_da862ef4;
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

pub fn k_std_array_concat_8c3bb006_u(mut a0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>, mut a1: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>) -> Arc<Vec<Tstd_Tuple2_7d0e3ea6>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_7d0e3ea6;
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
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{"array: out of bounds"});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{"array: out of bounds"});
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

pub fn k_std_map_empty_b6f428c6() -> Tstd_Map_ede541c9 { __NM_KS.with(|k| __nm_kget(&k.k_std_map_empty_b6f428c6, k_std_map_empty_b6f428c6__nm_init)) }

fn k_std_map_empty_b6f428c6_k5b156749__nm_init() -> Tstd_Map_ede541c9 {
let mut t_0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_7d0e3ea6>::new());
return Tstd_Map_ede541c9 { f_0: t_0 };
}

pub fn k_std_map_empty_b6f428c6_k5b156749() -> Tstd_Map_ede541c9 { __NM_KS.with(|k| __nm_kget(&k.k_std_map_empty_b6f428c6_k5b156749, k_std_map_empty_b6f428c6_k5b156749__nm_init)) }

pub fn k_std_map_entries_d123af0a(mut a0: Tstd_Map_ede541c9) -> Arc<Vec<Tstd_Tuple2_7d0e3ea6>> {
return a0.f_0;
}

pub fn k_std_map_has_7e87bdb6_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>, mut a1: Tstd_Map_ede541c9, mut a2: Tstd_Tuple2_da862ef4) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = k_std_map_search_d541492d_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_415ae81b_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>, mut a1: Tstd_Map_ede541c9, mut a2: Tstd_Tuple2_da862ef4, mut a3: Tstrata_kernel_subject_export_ExportedRecord) -> Tstd_Map_ede541c9 {
let mut x_0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>;
x_0 = k_std_map_entries_d123af0a(a1.clone());
x_1 = k_std_map_search_d541492d_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_7d0e3ea6;
let mut t_5: Big;
t_4 = Tstd_Tuple2_7d0e3ea6 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*{"array: out of bounds"});
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstd_Tuple2_7d0e3ea6;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_7d0e3ea6 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_77a93cbe_u(x_0, t_8, t_9);
}
return Tstd_Map_ede541c9 { f_0: r_10 };
}

pub fn k_std_map_search_d541492d_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>, mut a1: Tstd_Map_ede541c9, mut a2: Tstd_Tuple2_da862ef4) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstd_Tuple2_da862ef4>;
let mut t_1: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_7d0e3ea6| -> Tstd_Tuple2_da862ef4 { k_std_fst_4f33c6cf(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstd_Tuple2_da862ef4>) };
t_1 = k_std_map_entries_d123af0a(a1);
return k_std_array_bsearch_6ef1a420_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_size_998ba4bc(mut a0: Tstd_Map_ede541c9) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>;
t_0 = k_std_map_entries_d123af0a(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_map_values_4e15ba1a(mut a0: Tstd_Map_ede541c9) -> Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>>;
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_7d0e3ea6) -> Tstrata_kernel_subject_export_ExportedRecord>;
let mut t_2: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>>;
let mut t_3: u64;
let mut t_4: u64;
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
let mut r_16: Tstd_Set_129b97bf;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_2: Arc<String>;
let mut t_3: Tstrata_types_Result_a974e693;
let mut r_7: Tstd_Set_129b97bf;
v_2 = __f0;
t_3 = k_strata_kernel_model_PrincipalId_new_005520f9(v_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
let mut v_4: Tstrata_types_PrincipalId;
let mut t_5: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_7 = k_std_set_insert_76d61f50_u(t_5, a1, v_4);
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
r_7 = a1;
}
_ => {
__nm_trap();
}
}
}
r_16 = r_7;
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_Value>>;
let mut t_11: Tstd_Set_129b97bf;
let mut t_13: u64;
let mut t_14: u64;
v_10 = __f0;
t_11 = a1;
t_13 = 0u64;
t_14 = (v_10.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.subject_export.collect");
let mut t_12: Tstrata_types_Value;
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
r_16 = a1;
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
return k_strata_kernel_subject_export_export_arch_4729cf75_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_subject_export_export_arch_4729cf75_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId) -> Tstd_Option_37938cd1 {
return k_strata_kernel_subject_export_exported_5b51e428_u(a0, a1, a2);
}

pub fn k_strata_kernel_subject_export_export_need_76df212f(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_subject_export_export_need_76df212f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_subject_export_export_need_76df212f_l_0(mut cp_4: Tstrata_types_TenantSchema, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_subject_export_ExportCursor| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_subject_export_export_need_76df212f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_subject_export_export_need_76df212f_l_1(mut cp_2: Tstrata_types_TenantSchema, mut cp_3: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>> {
return k_strata_kernel_subject_export_export_need_76df212f_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_subject_export_export_need_76df212f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: u64;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_33: Arc<Vec<Tstrata_types_StateNeed>>;
t_0 = ((a2.f_0) as u64);
t_1 = __nm_bofu(((t_0) as u128));
t_2 = Big::S(1i64);
t_3 = __nm_ble(t_1, t_2);
if (t_3) != 0 {
let mut t_4: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_5: Arc<Vec<Tstrata_kernel_erasure_Declared>>;
let mut t_6: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_7: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_9: u64;
let mut t_10: u64;
let mut t_21: Tstd_Set_434a496e;
t_4 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_erasure_declared_c3d6dc98(a0);
t_6 = k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.subject_export.export_needs");
let mut t_8: Tstrata_kernel_erasure_Declared;
let mut t_12: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_13: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_15: u64;
let mut t_16: u64;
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
let mut t_14: Tstrata_types_FieldId;
let mut t_18: Tstrata_types_ObjectTypeId;
let mut t_19: Tstrata_types_Value;
let mut t_20: Tstrata_types_StateNeed;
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
let mut t_22: Arc<Vec<Tstrata_kernel_erasure_Declared>>;
let mut t_23: Tstd_Option_98a2e51a;
let mut r_32: Arc<Vec<Tstrata_types_StateNeed>>;
t_22 = k_strata_kernel_erasure_declared_c3d6dc98(a0);
t_23 = k_strata_kernel_erasure_scan_from_40f6aad5_u(t_22, a2.f_1.clone());
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
r_32 = k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c();
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
let mut v_24: Tstrata_kernel_erasure_Declared;
let mut t_25: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_26: Tstrata_types_ObjectTypeId;
let mut r_29: u8;
let mut r_30: Tstd_Option_9c2dd50d;
let mut t_31: Tstrata_types_StateNeed;
v_24 = __f0;
t_25 = k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c();
t_26 = v_24.f_0.f_0.clone();
{ let __nm_s = a2.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_29 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_27: Tstrata_types_ObjectTypeId;
let mut t_28: Tstrata_types_ObjectTypeId;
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
r_30 = __nm_c0dea5eb309ec0d97();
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

pub fn k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c() -> Arc<Vec<Tstrata_types_StateNeed>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c, k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c__nm_init)) }

pub fn k_strata_kernel_subject_export_export_page_43a1184d(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3> { k_strata_kernel_subject_export_export_page_43a1184d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3>>) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_l_0(mut cp_4: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_subject_export_ExportCursor| -> Tstrata_types_Result_73c5e9c3 { k_strata_kernel_subject_export_export_page_43a1184d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3>) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_l_1(mut cp_2: Tstrata_kernel_rules_Lookup, mut cp_3: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3 {
return k_strata_kernel_subject_export_export_page_43a1184d_u(cp_2, cp_3, a0);
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3 {
let mut x_0: u8;
let mut x_1: Tstd_Option_e247e6e2;
let mut x_2: Tstd_Option_9c2dd50d;
let mut x_3: Tstrata_types_TenantSchema;
let mut x_4: Arc<Vec<Tstrata_kernel_erasure_Declared>>;
let mut t_5: u64;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut r_162: Tstrata_types_Result_73c5e9c3;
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
r_162 = k_strata_kernel_subject_export_export_page_43a1184d_u_o0(x_4, a1, a0, x_1, x_2);
} else {
r_162 = k_strata_kernel_subject_export_export_page_43a1184d_u_o3(x_4, x_1, x_2, a0, a1);
}
return r_162;
}

fn k_strata_kernel_subject_export_export_page_43a1184d_u_ka3eec1ac__nm_init() -> Tstd_Option_4ab41dc1 {
let mut t_0: Tstd_Option_e247e6e2;
let mut t_1: Tstd_Option_9c2dd50d;
let mut t_2: Tstrata_kernel_subject_export_ExportCursor;
t_0 = __nm_c6a9e8e51cbb18f01();
t_1 = __nm_c0dea5eb309ec0d97();
t_2 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_0, f_2: t_1 };
return Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_2)) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_ka3eec1ac() -> Tstd_Option_4ab41dc1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_subject_export_export_page_43a1184d_u_ka3eec1ac, k_strata_kernel_subject_export_export_page_43a1184d_u_ka3eec1ac__nm_init)) }

fn k_strata_kernel_subject_export_export_page_43a1184d_u_ka6c4c7c4__nm_init() -> Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> {
return Arc::new(Vec::<Tstrata_kernel_subject_export_ExportedRecord>::new());
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_ka6c4c7c4() -> Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_subject_export_export_page_43a1184d_u_ka6c4c7c4, k_strata_kernel_subject_export_export_page_43a1184d_u_ka6c4c7c4__nm_init)) }

fn k_strata_kernel_subject_export_export_page_43a1184d_u_kb8a668f0__nm_init() -> Tstrata_types_Result_73c5e9c3 {
let mut t_0: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>>;
let mut t_1: Tstd_Option_4ab41dc1;
let mut t_2: Tstrata_kernel_subject_export_ExportPage;
t_0 = Arc::new(Vec::<Tstrata_kernel_subject_export_ExportedRecord>::new());
t_1 = __nm_cf8430c06ca4df3fd();
t_2 = Tstrata_kernel_subject_export_ExportPage { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(t_2)) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_kb8a668f0() -> Tstrata_types_Result_73c5e9c3 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_subject_export_export_page_43a1184d_u_kb8a668f0, k_strata_kernel_subject_export_export_page_43a1184d_u_kb8a668f0__nm_init)) }

fn k_strata_kernel_subject_export_export_page_43a1184d_u_kea21f55b__nm_init() -> Tstrata_types_Result_1294b4c5 {
let mut t_0: Tstd_Map_ede541c9;
t_0 = k_std_map_empty_b6f428c6();
return Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(t_0)) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_kea21f55b() -> Tstrata_types_Result_1294b4c5 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_subject_export_export_page_43a1184d_u_kea21f55b, k_strata_kernel_subject_export_export_page_43a1184d_u_kea21f55b__nm_init)) }

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_o0(mut x_4: Arc<Vec<Tstrata_kernel_erasure_Declared>>, mut a1: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_rules_Lookup, mut x_1: Tstd_Option_e247e6e2, mut x_2: Tstd_Option_9c2dd50d) -> Tstrata_types_Result_73c5e9c3 {
let mut t_9: Tstrata_types_Result_1294b4c5;
let mut t_10: Tstrata_types_Result_1294b4c5;
let mut t_12: u64;
let mut t_13: u64;
let mut r_99: Tstrata_types_Result_73c5e9c3;
let mut r_162: Tstrata_types_Result_73c5e9c3;
t_9 = k_strata_kernel_subject_export_export_page_43a1184d_u_kea21f55b();
t_10 = t_9;
t_12 = 0u64;
t_13 = (x_4.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.subject_export.export_page");
let mut t_11: Tstrata_kernel_erasure_Declared;
let mut r_70: Tstrata_types_Result_1294b4c5;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = x_4[__nm_ix(t_12)].clone();
{ let __nm_s = t_10.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
let mut v_15: Tstd_Map_ede541c9;
v_15 = __f0.clone();
r_70 = k_strata_kernel_subject_export_export_page_43a1184d_u_o1(t_11, v_15, a1.clone(), a0.clone(), x_1.clone(), x_2.clone());
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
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
let mut v_71: Tstd_Map_ede541c9;
v_71 = __f0;
r_99 = k_strata_kernel_subject_export_export_page_43a1184d_u_o2(v_71, x_4);
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
let mut v_98: Tstrata_types_DomainError;
v_98 = __f0;
r_99 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_99;
return r_162;
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_o1(mut t_11: Tstrata_kernel_erasure_Declared, mut v_15: Tstd_Map_ede541c9, mut a1: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_rules_Lookup, mut x_1: Tstd_Option_e247e6e2, mut x_2: Tstd_Option_9c2dd50d) -> Tstrata_types_Result_1294b4c5 {
let mut x_16: Tstrata_types_ObjectTypeDef;
let mut x_17: Tstd_Set_9f8c6afd;
let mut x_18: Tstrata_types_ObjectTypeId;
let mut t_19: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_20: Tstrata_types_Result_1294b4c5;
let mut t_21: Tstrata_types_Result_1294b4c5;
let mut t_23: u64;
let mut t_24: u64;
let mut r_70: Tstrata_types_Result_1294b4c5;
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
let mut t_22: Tstrata_types_FieldId;
let mut r_68: Tstrata_types_Result_1294b4c5;
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_19[__nm_ix(t_23)].clone();
{ let __nm_s = t_21.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
let mut v_26: Tstd_Map_ede541c9;
let mut t_27: Tstrata_types_Value;
let mut t_28: Tstrata_types_Result_ead41353;
let mut r_66: Tstrata_types_Result_1294b4c5;
v_26 = __f0.clone();
t_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a1.f_0.clone())) };
t_28 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a0.clone(), x_18.clone(), t_22, t_27);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_29: Arc<Vec<Tstrata_types_Record>>;
let mut t_30: Tstrata_types_Result_1294b4c5;
let mut t_31: Tstrata_types_Result_1294b4c5;
let mut t_33: u64;
let mut t_34: u64;
v_29 = __f0;
t_30 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_26)) };
t_31 = t_30;
t_33 = 0u64;
t_34 = (v_29.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.subject_export.export_page");
let mut t_32: Tstrata_types_Record;
let mut r_64: Tstrata_types_Result_1294b4c5;
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = v_29[__nm_ix(t_33)].clone();
{ let __nm_s = t_31.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
let mut v_36: Tstd_Map_ede541c9;
let mut x_37: Tstd_Tuple2_da862ef4;
let mut r_46: u8;
let mut x_47: u8;
let mut t_48: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_49: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_50: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_51: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_52: u8;
let mut x_53: u8;
let mut r_62: Tstrata_types_Result_1294b4c5;
v_36 = __f0.clone();
x_37 = Tstd_Tuple2_da862ef4 { f_0: x_18.clone(), f_1: t_32.f_0.clone() };
{ let __nm_s = x_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_46 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_38: Tstrata_types_ObjectTypeId;
let mut t_39: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_40: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut r_42: Tstrata_types_RecordId;
let mut t_43: Tstd_Tuple2_da862ef4;
let mut t_44: Tstd_Ordering;
let mut r_45: u8;
v_38 = __f0.clone();
t_39 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_40 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_42 = Tstrata_types_RecordId { f_0: 0u64 };
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
let mut v_41: Tstrata_types_RecordId;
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
__nm_Tstd_Ordering::C2 => {
r_45 = 0u8;
}
_ => {
r_45 = 1u8;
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
let mut t_54: Tstd_Option_37938cd1;
let mut r_61: Tstrata_types_Result_1294b4c5;
t_54 = k_strata_kernel_subject_export_exported_5b51e428_u(x_16.clone(), t_32, a1.clone());
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_37938cd1::C0 => {
r_61 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_36)) };
}
__nm_Tstd_Option_37938cd1::C1(__f0) => {
let mut v_55: Tstrata_kernel_subject_export_ExportedRecord;
let mut t_56: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_57: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_58: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_59: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_60: Tstd_Map_ede541c9;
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
let mut v_65: Tstrata_types_DomainError;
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
return r_70;
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_o2(mut v_71: Tstd_Map_ede541c9, mut x_4: Arc<Vec<Tstrata_kernel_erasure_Declared>>) -> Tstrata_types_Result_73c5e9c3 {
let mut x_72: Big;
let mut t_73: Big;
let mut x_74: Big;
let mut x_75: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>>;
let mut t_76: Big;
let mut t_77: Big;
let mut x_78: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>>;
let mut x_79: Big;
let mut t_80: Big;
let mut t_81: u8;
let mut r_96: Tstd_Option_4ab41dc1;
let mut t_97: Tstrata_kernel_subject_export_ExportPage;
let mut r_99: Tstrata_types_Result_73c5e9c3;
x_72 = k_std_map_size_998ba4bc(v_71.clone());
t_73 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
x_74 = k_std_int_min_dc475d91_u(t_73, x_72.clone());
x_75 = k_std_map_values_4e15ba1a(v_71);
t_76 = Big::S(0i64);
t_77 = __nm_bofu((((x_75.len() as u64)) as u128));
if (((__nm_blt(t_76.clone(), Big::S(0i64))) | (((__nm_blt(x_74.clone(), Big::S(0i64))) | (((__nm_blt(t_77.clone(), t_76.clone())) | (__nm_blt(__nm_bsub(t_77.clone(), t_76.clone()), x_74.clone())))))))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*{"array: out of bounds"});
} else {
}
x_78 = __nm_arr_slice("strata.kernel.subject_export.export_page", x_75, ((__nm_btos(t_76)) as u64), ((__nm_btos(x_74)) as u64));
x_79 = __nm_bofu((((x_78.len() as u64)) as u128));
t_80 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_81 = __nm_blt(t_80, x_72);
if (t_81) != 0 {
let mut t_82: Big;
let mut t_83: u8;
let mut r_91: Tstd_Option_4ab41dc1;
t_82 = Big::S(0i64);
t_83 = __nm_beq(x_79.clone(), t_82);
if (t_83) != 0 {
r_91 = __nm_cf8430c06ca4df3fd();
} else {
let mut t_84: Big;
let mut t_85: Big;
let mut t_86: Big;
let mut x_87: Tstrata_kernel_subject_export_ExportedRecord;
let mut t_88: Tstd_Option_e247e6e2;
let mut t_89: Tstd_Option_9c2dd50d;
let mut t_90: Tstrata_kernel_subject_export_ExportCursor;
t_84 = Big::S(1i64);
t_85 = __nm_bsub(x_79, t_84);
t_86 = __nm_bofu((((x_78.len() as u64)) as u128));
if (((__nm_blt(t_85.clone(), Big::S(0i64))) | (__nm_ble(t_86, t_85.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*{"array: out of bounds"});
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
let mut t_92: Tstd_Option_e247e6e2;
let mut t_93: Tstd_Option_98a2e51a;
let mut r_95: Tstd_Option_4ab41dc1;
t_92 = __nm_c6a9e8e51cbb18f01();
t_93 = k_strata_kernel_erasure_scan_from_40f6aad5_u(x_4, t_92);
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
r_95 = __nm_cf8430c06ca4df3fd();
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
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
return r_99;
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u_o3(mut x_4: Arc<Vec<Tstrata_kernel_erasure_Declared>>, mut x_1: Tstd_Option_e247e6e2, mut x_2: Tstd_Option_9c2dd50d, mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_PrincipalId) -> Tstrata_types_Result_73c5e9c3 {
let mut t_100: Tstd_Option_98a2e51a;
let mut r_161: Tstrata_types_Result_73c5e9c3;
let mut r_162: Tstrata_types_Result_73c5e9c3;
t_100 = k_strata_kernel_erasure_scan_from_40f6aad5_u(x_4.clone(), x_1.clone());
{ let __nm_s = t_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
r_161 = k_strata_kernel_subject_export_export_page_43a1184d_u_kb8a668f0();
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
let mut v_101: Tstrata_kernel_erasure_Declared;
let mut x_102: Tstrata_types_ObjectTypeDef;
let mut x_103: Tstrata_types_ObjectTypeId;
let mut r_105: u8;
let mut x_106: u8;
let mut r_107: Tstd_Option_9c2dd50d;
let mut x_108: Tstd_Option_9c2dd50d;
let mut t_109: Big;
let mut t_110: u32;
let mut t_111: Tstrata_types_Result_ead41353;
let mut r_160: Tstrata_types_Result_73c5e9c3;
v_101 = __f0;
x_102 = v_101.f_0;
x_103 = x_102.f_0.clone();
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_105 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_104: Tstrata_types_ObjectTypeId;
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
r_107 = __nm_c0dea5eb309ec0d97();
}
x_108 = r_107;
t_109 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_109.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_109.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*{"u32 out of range"});
} else {
}
t_110 = ((__nm_btos(t_109)) as u32);
t_111 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(a0, x_103.clone(), x_108, t_110);
{ let __nm_s = t_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_112: Arc<Vec<Tstrata_types_Record>>;
let mut x_113: Big;
let mut t_114: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>>;
let mut t_115: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>>;
let mut t_117: u64;
let mut t_118: u64;
let mut t_127: Big;
let mut t_128: u8;
let mut r_157: Tstd_Option_4ab41dc1;
let mut t_158: Tstrata_kernel_subject_export_ExportPage;
v_112 = __f0;
x_113 = __nm_bofu((((v_112.len() as u64)) as u128));
t_114 = k_strata_kernel_subject_export_export_page_43a1184d_u_ka6c4c7c4();
t_115 = t_114;
t_117 = 0u64;
t_118 = (v_112.len() as u64);
'l_L_119: loop {
__nm_tick("strata.kernel.subject_export.export_page");
let mut t_116: Tstrata_types_Record;
let mut r_126: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>>;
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
let mut v_120: Tstrata_types_PrincipalId;
let mut t_121: u8;
let mut r_125: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>>;
v_120 = __f0.clone();
t_121 = k_strata_types_PrincipalId_eq_f32e258b_u(v_120, a1.clone());
if (t_121) != 0 {
let mut t_122: Tstd_Option_37938cd1;
let mut r_124: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>>;
t_122 = k_strata_kernel_subject_export_exported_5b51e428_u(x_102.clone(), t_116, a1.clone());
{ let __nm_s = t_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_37938cd1::C0 => {
r_124 = t_115;
}
__nm_Tstd_Option_37938cd1::C1(__f0) => {
let mut v_123: Tstrata_kernel_subject_export_ExportedRecord;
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
let mut t_129: Tstd_Option_e247e6e2;
let mut t_130: Big;
let mut t_131: u8;
let mut r_136: Tstd_Option_9c2dd50d;
let mut t_137: Tstrata_kernel_subject_export_ExportCursor;
t_129 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(x_103)) };
t_130 = Big::S(0i64);
t_131 = __nm_beq(x_113.clone(), t_130);
if (t_131) != 0 {
r_136 = __nm_c0dea5eb309ec0d97();
} else {
let mut t_132: Big;
let mut t_133: Big;
let mut t_134: Big;
let mut t_135: Tstrata_types_Record;
t_132 = Big::S(1i64);
t_133 = __nm_bsub(x_113, t_132);
t_134 = __nm_bofu((((v_112.len() as u64)) as u128));
if (((__nm_blt(t_133.clone(), Big::S(0i64))) | (__nm_ble(t_134, t_133.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*{"array: out of bounds"});
} else {
}
t_135 = {v_112}[__nm_ix(((__nm_btos(t_133)) as u64))].clone();
r_136 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_135.f_0)) };
}
t_137 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_129, f_2: r_136 };
r_157 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_137)) };
} else {
let mut t_138: Tstd_Option_98a2e51a;
let mut t_139: Tstd_Option_98a2e51a;
let mut t_141: u64;
let mut t_142: u64;
let mut r_156: Tstd_Option_4ab41dc1;
t_138 = __nm_c7b49347586685484();
t_139 = t_138;
t_141 = 0u64;
t_142 = (x_4.len() as u64);
'l_L_143: loop {
__nm_tick("strata.kernel.subject_export.export_page");
let mut t_140: Tstrata_kernel_erasure_Declared;
let mut r_150: Tstd_Option_98a2e51a;
if ((((t_141) >= (t_142)) as u8)) != 0 {
break 'l_L_143;
} else {
}
t_140 = x_4[__nm_ix(t_141)].clone();
{ let __nm_s = t_139.clone();
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
let mut t_144: Tstrata_types_ObjectTypeId;
let mut t_145: Tstd_Ordering;
let mut r_146: u8;
let mut t_147: u8;
let mut r_148: Tstd_Option_98a2e51a;
t_144 = t_140.f_0.f_0.clone();
t_145 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_144, x_103.clone());
{ let __nm_s = t_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_146 = 1u8;
}
_ => {
r_146 = 0u8;
}
}
}
t_147 = ((t_140.f_3.clone()) & (r_146));
if (t_147) != 0 {
r_148 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C1(t_140)) };
} else {
r_148 = __nm_c7b49347586685484();
}
r_150 = r_148;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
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
r_156 = __nm_cf8430c06ca4df3fd();
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
let mut v_151: Tstrata_kernel_erasure_Declared;
let mut t_152: Tstrata_types_ObjectTypeId;
let mut t_153: Tstd_Option_e247e6e2;
let mut t_154: Tstd_Option_9c2dd50d;
let mut t_155: Tstrata_kernel_subject_export_ExportCursor;
v_151 = __f0;
t_152 = v_151.f_0.f_0;
t_153 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_152)) };
t_154 = __nm_c0dea5eb309ec0d97();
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
let mut v_159: Tstrata_types_DomainError;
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
return r_162;
}

pub fn k_strata_kernel_subject_export_exported_5b51e428_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId) -> Tstd_Option_37938cd1 {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_1: Tstd_Map_53439446;
let mut t_2: Tstd_Tuple2_d5b17545;
let mut t_3: Tstd_Tuple2_d5b17545;
let mut t_5: u64;
let mut t_6: u64;
let mut r_21: Tstd_Option_1e1b3699;
let mut x_22: Tstd_Option_1e1b3699;
let mut t_23: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: u8;
let mut r_28: u8;
let mut t_29: u8;
let mut r_31: Tstd_Option_37938cd1;
t_0 = k_std_map_entries_c5154c12(a0.f_2);
t_1 = k_std_map_empty_4af37d18();
t_2 = Tstd_Tuple2_d5b17545 { f_0: t_1, f_1: 0u8 };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.subject_export.exported");
let mut t_4: Tstd_Tuple2_0a298ea2;
let mut t_8: u8;
let mut r_20: Tstd_Tuple2_d5b17545;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_0[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_erasure_is_subject_of_b461e7b8_u(t_4.f_1.clone(), a1.clone(), a2.clone());
if (t_8) != 0 {
let mut x_9: Tstrata_types_Value;
let mut t_10: u8;
let mut t_11: u8;
let mut r_13: Tstd_Map_53439446;
let mut t_14: Tstd_Option_d492c3dc;
let mut r_18: u8;
let mut t_19: u8;
x_9 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), t_4.f_0.clone());
t_10 = k_strata_kernel_types_Value_is_null_1f043704(x_9.clone());
t_11 = ((t_10) ^ (1u8));
if (t_11) != 0 {
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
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
let mut v_15: Tstrata_types_PersonalDeclaration;
let mut r_17: u8;
v_15 = __f0;
{ let __nm_s = v_15.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_17 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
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
r_21 = __nm_c641457c101064e06();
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
r_28 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_29 = ((t_26) & (r_28));
if (t_29) != 0 {
r_31 = __nm_c0a7c9e3f0218038d();
} else {
let mut t_30: Tstrata_kernel_subject_export_ExportedRecord;
t_30 = Tstrata_kernel_subject_export_ExportedRecord { f_0: a0.f_0, f_1: a1.f_0, f_2: a1.f_2, f_3: a1.f_4, f_4: a1.f_5, f_5: x_22, f_6: t_3.f_0 };
r_31 = Tstd_Option_37938cd1 { v: Arc::new(__nm_Tstd_Option_37938cd1::C1(t_30)) };
}
return r_31;
}

pub fn k_strata_kernel_subject_export_subjects_of_37b8fdaf(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Set_129b97bf> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Set_129b97bf { k_strata_kernel_subject_export_subjects_of_37b8fdaf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Set_129b97bf>) };
}

pub fn k_strata_kernel_subject_export_subjects_of_37b8fdaf_l_0(mut cp_1: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Record) -> Tstd_Set_129b97bf {
return k_strata_kernel_subject_export_subjects_of_37b8fdaf_u(cp_1, a0);
}

pub fn k_strata_kernel_subject_export_subjects_of_37b8fdaf_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record) -> Tstd_Set_129b97bf {
let mut t_0: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_1: Tstd_Set_129b97bf;
let mut t_2: Tstd_Set_129b97bf;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_values_e3472a93(a0.f_2);
t_1 = k_std_set_empty_f826041f();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.subject_export.subjects_of");
let mut t_3: Tstrata_types_FieldDef;
let mut r_14: Tstd_Set_129b97bf;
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
let mut v_7: Tstrata_types_PersonalDeclaration;
let mut r_13: Tstd_Set_129b97bf;
v_7 = __f0;
{ let __nm_s = v_7.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
let mut r_10: Tstd_Set_129b97bf;
{ let __nm_s = a1.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_10 = t_2;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_8: Tstrata_types_PrincipalId;
let mut t_9: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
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
let mut v_11: Tstrata_types_FieldId;
let mut t_12: Tstrata_types_Value;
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

struct __nm_Ks {
__nm_c0a7c9e3f0218038d: std::cell::RefCell<Option<Tstd_Option_37938cd1>>,
__nm_c0dea5eb309ec0d97: std::cell::RefCell<Option<Tstd_Option_9c2dd50d>>,
__nm_c641457c101064e06: std::cell::RefCell<Option<Tstd_Option_1e1b3699>>,
__nm_c6a9e8e51cbb18f01: std::cell::RefCell<Option<Tstd_Option_e247e6e2>>,
__nm_c7b49347586685484: std::cell::RefCell<Option<Tstd_Option_98a2e51a>>,
__nm_cf8430c06ca4df3fd: std::cell::RefCell<Option<Tstd_Option_4ab41dc1>>,
k_std_map_empty_b6f428c6: std::cell::RefCell<Option<Tstd_Map_ede541c9>>,
k_std_map_empty_b6f428c6_k5b156749: std::cell::RefCell<Option<Tstd_Map_ede541c9>>,
k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_StateNeed>>>>,
k_strata_kernel_subject_export_export_page_43a1184d_u_ka3eec1ac: std::cell::RefCell<Option<Tstd_Option_4ab41dc1>>,
k_strata_kernel_subject_export_export_page_43a1184d_u_ka6c4c7c4: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>>>>,
k_strata_kernel_subject_export_export_page_43a1184d_u_kb8a668f0: std::cell::RefCell<Option<Tstrata_types_Result_73c5e9c3>>,
k_strata_kernel_subject_export_export_page_43a1184d_u_kea21f55b: std::cell::RefCell<Option<Tstrata_types_Result_1294b4c5>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c0a7c9e3f0218038d: std::cell::RefCell::new(None), __nm_c0dea5eb309ec0d97: std::cell::RefCell::new(None), __nm_c641457c101064e06: std::cell::RefCell::new(None), __nm_c6a9e8e51cbb18f01: std::cell::RefCell::new(None), __nm_c7b49347586685484: std::cell::RefCell::new(None), __nm_cf8430c06ca4df3fd: std::cell::RefCell::new(None), k_std_map_empty_b6f428c6: std::cell::RefCell::new(None), k_std_map_empty_b6f428c6_k5b156749: std::cell::RefCell::new(None), k_strata_kernel_subject_export_export_need_76df212f_u_kdad4e49c: std::cell::RefCell::new(None), k_strata_kernel_subject_export_export_page_43a1184d_u_ka3eec1ac: std::cell::RefCell::new(None), k_strata_kernel_subject_export_export_page_43a1184d_u_ka6c4c7c4: std::cell::RefCell::new(None), k_strata_kernel_subject_export_export_page_43a1184d_u_kb8a668f0: std::cell::RefCell::new(None), k_strata_kernel_subject_export_export_page_43a1184d_u_kea21f55b: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c0a7c9e3f0218038d() -> Tstd_Option_37938cd1 { __NM_KS.with(|k| __nm_kget(&k.__nm_c0a7c9e3f0218038d, || Tstd_Option_37938cd1 { v: Arc::new(__nm_Tstd_Option_37938cd1::C0) })) }
#[inline]
fn __nm_c0dea5eb309ec0d97() -> Tstd_Option_9c2dd50d { __NM_KS.with(|k| __nm_kget(&k.__nm_c0dea5eb309ec0d97, || Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) })) }
#[inline]
fn __nm_c641457c101064e06() -> Tstd_Option_1e1b3699 { __NM_KS.with(|k| __nm_kget(&k.__nm_c641457c101064e06, || Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) })) }
#[inline]
fn __nm_c6a9e8e51cbb18f01() -> Tstd_Option_e247e6e2 { __NM_KS.with(|k| __nm_kget(&k.__nm_c6a9e8e51cbb18f01, || Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) })) }
#[inline]
fn __nm_c7b49347586685484() -> Tstd_Option_98a2e51a { __NM_KS.with(|k| __nm_kget(&k.__nm_c7b49347586685484, || Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) })) }
#[inline]
fn __nm_cf8430c06ca4df3fd() -> Tstd_Option_4ab41dc1 { __NM_KS.with(|k| __nm_kget(&k.__nm_cf8430c06ca4df3fd, || Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) })) }

