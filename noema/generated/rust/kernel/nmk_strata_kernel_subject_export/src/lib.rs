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
use nmk_std_char_cyc_5::*;
use nmk_std_char_cyc_6::*;
use nmk_std_char_cyc_7::*;
use nmk_std_char_cyc_8::*;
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
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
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
pub fn __nm_zero() -> Self { Tstd_Tuple2_7d0e3ea6 { f_0: Tstd_Tuple2_da862ef4 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_RecordId { f_0: 0u64 } }, f_1: Tstrata_kernel_subject_export_ExportedRecord { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_RecordId { f_0: 0u64 }, f_2: 0u64, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_subject_export_ExportedRecord { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_RecordId { f_0: 0u64 }, f_2: 0u64, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } }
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
return k_std_array_concat_8c3bb006_u(t_3, t_7);
}

pub fn k_std_fst_4f33c6cf(mut a0: Tstd_Tuple2_7d0e3ea6) -> Tstd_Tuple2_da862ef4 {
return a0.f_0.clone();
}

fn k_std_map_empty_b6f428c6__nm_init() -> Tstd_Map_ede541c9 {
let mut t_0: Arc<Vec<Tstd_Tuple2_7d0e3ea6>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_7d0e3ea6>::new());
return Tstd_Map_ede541c9 { f_0: t_0 };
}

pub fn k_std_map_empty_b6f428c6() -> Tstd_Map_ede541c9 {
thread_local! { static __NM_C: Tstd_Map_ede541c9 = k_std_map_empty_b6f428c6__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_map_entries_d123af0a(mut a0: Tstd_Map_ede541c9) -> Arc<Vec<Tstd_Tuple2_7d0e3ea6>> {
return a0.f_0.clone();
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
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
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
return __nm_bofu((((t_0.len() as u64)) as u128));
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
return a0.f_1.clone();
}

pub fn k_strata_kernel_subject_export_collect_dc10e9d5_u(mut a0: Tstrata_types_Value, mut a1: Tstd_Set_129b97bf) -> Tstd_Set_129b97bf {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_16 = a1;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_16 = a1;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_16 = a1;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
t_3 = k_strata_kernel_model_PrincipalId_new_005520f9(v_2);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
v_4 = __f0.clone();
t_5 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_7 = k_std_set_insert_76d61f50_u(t_5, a1, v_4);
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
v_6 = __f0.clone();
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
v_8 = __f0.clone();
r_16 = a1;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_9 = __f0.clone();
r_16 = a1;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_10 = __f0.clone();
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

pub fn k_strata_kernel_subject_export_export_need_76df212f_l_0(mut cp_46: Tstrata_types_TenantSchema, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_46; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_subject_export_ExportCursor| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_subject_export_export_need_76df212f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_subject_export_export_need_76df212f_l_1(mut cp_8: Tstrata_types_TenantSchema, mut cp_25: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_9: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_12: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_23: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_28: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_29: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_31: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_32: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_33: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_35: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_37: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_39: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_41: u8 = 0u8;
let mut r_42: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_43: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_44: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_45: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_2 = a0.f_0.clone();
t_3 = ((t_2) as u64);
t_4 = __nm_bofu(((t_3) as u128));
t_5 = Big::S(1i64);
t_6 = __nm_ble(t_4, t_5);
if (t_6) != 0 {
t_7 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_erasure_declared_c3d6dc98(cp_8);
t_10 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.subject_export.export_needs");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
t_16 = t_12.f_1.clone();
t_17 = k_std_set_elements_78e553b6(t_16);
t_18 = t_11;
t_20 = 0u64;
t_21 = (t_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.subject_export.export_needs");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_17[__nm_ix(t_20)].clone();
t_23 = t_12.f_0.clone();
t_24 = t_23.f_0.clone();
t_26 = cp_25.f_0.clone();
t_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_26)) };
t_28 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_24, t_19, t_27)) };
{ let __v = t_28; __nm_push("strata.kernel.subject_export.export_needs", &mut t_18, __v); }
t_20 = (t_20).wrapping_add(1u64);
}
t_11 = t_18;
t_13 = (t_13).wrapping_add(1u64);
}
t_29 = k_std_set_of_array_e6506419_u(t_7, t_11);
r_45 = k_std_set_elements_51b64cf8(t_29);
} else {
t_30 = k_strata_kernel_erasure_declared_c3d6dc98(cp_8);
t_31 = a0.f_1.clone();
t_32 = k_strata_kernel_erasure_scan_from_40f6aad5_u(t_30, t_31);
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
r_44 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_33 = __f0.clone();
t_34 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_35 = v_33.f_0.clone();
t_36 = t_35.f_0.clone();
t_37 = a0.f_1.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_41 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_38 = __f0.clone();
t_39 = v_33.f_0.clone();
t_40 = t_39.f_0.clone();
r_41 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_38, t_40);
}
_ => {
__nm_trap();
}
}
}
if (r_41) != 0 {
r_42 = a0.f_2.clone();
} else {
r_42 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
t_43 = k_strata_kernel_erasure_page_need_035fb04c_u(t_36, r_42);
r_44 = { let mut __t = t_34; let __v = t_43; __nm_push("strata.kernel.subject_export.export_needs", &mut __t, __v); __t };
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

pub fn k_strata_kernel_subject_export_export_need_76df212f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_kernel_subject_export_ExportCursor) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: u8 = 0u8;
let mut t_1: u64 = 0u64;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_6: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_9: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_24: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_25: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_27: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_28: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_29: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_33: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_35: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_37: u8 = 0u8;
let mut r_38: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_39: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_40: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_41: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_0 = a2.f_0.clone();
t_1 = ((t_0) as u64);
t_2 = __nm_bofu(((t_1) as u128));
t_3 = Big::S(1i64);
t_4 = __nm_ble(t_2, t_3);
if (t_4) != 0 {
t_5 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_erasure_declared_c3d6dc98(a0);
t_7 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.subject_export.export_needs");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
t_13 = t_9.f_1.clone();
t_14 = k_std_set_elements_78e553b6(t_13);
t_15 = t_8;
t_17 = 0u64;
t_18 = (t_14.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.subject_export.export_needs");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_14[__nm_ix(t_17)].clone();
t_20 = t_9.f_0.clone();
t_21 = t_20.f_0.clone();
t_22 = a1.f_0.clone();
t_23 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_22)) };
t_24 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_21, t_16, t_23)) };
{ let __v = t_24; __nm_push("strata.kernel.subject_export.export_needs", &mut t_15, __v); }
t_17 = (t_17).wrapping_add(1u64);
}
t_8 = t_15;
t_10 = (t_10).wrapping_add(1u64);
}
t_25 = k_std_set_of_array_e6506419_u(t_5, t_8);
r_41 = k_std_set_elements_51b64cf8(t_25);
} else {
t_26 = k_strata_kernel_erasure_declared_c3d6dc98(a0);
t_27 = a2.f_1.clone();
t_28 = k_strata_kernel_erasure_scan_from_40f6aad5_u(t_26, t_27);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
r_40 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_29 = __f0.clone();
t_30 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_31 = v_29.f_0.clone();
t_32 = t_31.f_0.clone();
t_33 = a2.f_1.clone();
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_37 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_34 = __f0.clone();
t_35 = v_29.f_0.clone();
t_36 = t_35.f_0.clone();
r_37 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_34, t_36);
}
_ => {
__nm_trap();
}
}
}
if (r_37) != 0 {
r_38 = a2.f_2.clone();
} else {
r_38 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
t_39 = k_strata_kernel_erasure_page_need_035fb04c_u(t_32, r_38);
r_40 = { let mut __t = t_30; let __v = t_39; __nm_push("strata.kernel.subject_export.export_needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_40;
}
return r_41;
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3> { k_strata_kernel_subject_export_export_page_43a1184d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3>>) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_l_0(mut cp_184: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3> {
return { let __c0 = cp_184; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_subject_export_ExportCursor| -> Tstrata_types_Result_73c5e9c3 { k_strata_kernel_subject_export_export_page_43a1184d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3>) };
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_l_1(mut cp_5: Tstrata_kernel_rules_Lookup, mut cp_32: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3 {
let mut x_2: u8 = 0u8;
let mut x_3: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_4: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_6: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_7: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_8: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut t_14: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_15: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_16: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut v_20: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut x_21: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_22: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_26: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_27: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut v_31: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_35: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_36: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_37: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_38: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_40: u64 = 0u64;
let mut t_41: u64 = 0u64;
let mut v_43: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut t_44: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_45: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_47: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_48: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut v_49: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_50: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_51: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_52: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_53: u8 = 0u8;
let mut r_54: u8 = 0u8;
let mut x_55: u8 = 0u8;
let mut t_56: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_57: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_58: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_59: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_60: u8 = 0u8;
let mut x_61: u8 = 0u8;
let mut t_62: Tstd_Option_37938cd1 = Tstd_Option_37938cd1::__nm_zero();
let mut v_63: Tstrata_kernel_subject_export_ExportedRecord = Tstrata_kernel_subject_export_ExportedRecord::__nm_zero();
let mut t_64: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_65: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_66: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_67: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_68: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut r_69: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut r_70: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_71: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_72: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_74: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_75: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_76: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_77: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_78: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut v_79: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut x_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut x_82: Big = Big::default();
let mut x_83: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut x_86: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut x_87: Big = Big::default();
let mut t_88: Big = Big::default();
let mut t_89: u8 = 0u8;
let mut t_90: Big = Big::default();
let mut t_91: u8 = 0u8;
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut x_95: Tstrata_kernel_subject_export_ExportedRecord = Tstrata_kernel_subject_export_ExportedRecord::__nm_zero();
let mut t_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_97: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_98: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_99: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_100: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut r_101: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_102: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_103: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_104: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_105: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_106: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_107: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut r_108: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut r_109: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_110: Tstrata_kernel_subject_export_ExportPage = Tstrata_kernel_subject_export_ExportPage::__nm_zero();
let mut v_111: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_112: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
let mut t_113: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_114: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_115: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_116: Tstrata_kernel_subject_export_ExportPage = Tstrata_kernel_subject_export_ExportPage::__nm_zero();
let mut v_117: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut x_118: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_121: u8 = 0u8;
let mut x_122: u8 = 0u8;
let mut r_123: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut x_124: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_125: Big = Big::default();
let mut t_126: u32 = 0u32;
let mut t_127: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_128: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_129: Big = Big::default();
let mut t_130: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_131: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_132: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_133: u64 = 0u64;
let mut t_134: u64 = 0u64;
let mut t_136: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_137: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_138: u8 = 0u8;
let mut t_139: Tstd_Option_37938cd1 = Tstd_Option_37938cd1::__nm_zero();
let mut v_140: Tstrata_kernel_subject_export_ExportedRecord = Tstrata_kernel_subject_export_ExportedRecord::__nm_zero();
let mut r_141: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut r_142: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut r_143: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_144: Big = Big::default();
let mut t_145: u8 = 0u8;
let mut t_146: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_147: Big = Big::default();
let mut t_148: u8 = 0u8;
let mut t_149: Big = Big::default();
let mut t_150: Big = Big::default();
let mut t_151: Big = Big::default();
let mut t_152: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_153: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_154: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_155: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut t_156: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_157: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_158: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_159: u64 = 0u64;
let mut t_160: u64 = 0u64;
let mut t_162: u8 = 0u8;
let mut t_163: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_164: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_165: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_166: u8 = 0u8;
let mut t_167: u8 = 0u8;
let mut r_168: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_169: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut r_170: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_171: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_172: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_173: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_174: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_175: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_176: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut r_177: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut r_178: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_179: Tstrata_kernel_subject_export_ExportPage = Tstrata_kernel_subject_export_ExportPage::__nm_zero();
let mut v_180: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_181: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
let mut r_182: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
let mut r_183: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
x_2 = a0.f_0.clone();
x_3 = a0.f_1.clone();
x_4 = a0.f_2.clone();
t_6 = cp_5.f_0.clone();
x_7 = t_6.f_5.clone();
x_8 = k_strata_kernel_erasure_declared_c3d6dc98(x_7);
t_9 = ((x_2) as u64);
t_10 = __nm_bofu(((t_9) as u128));
t_11 = Big::S(1i64);
t_12 = __nm_ble(t_10, t_11);
if (t_12) != 0 {
t_13 = k_std_map_empty_b6f428c6();
t_14 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(t_13)) };
t_15 = t_14;
t_17 = 0u64;
t_18 = (x_8.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = x_8[__nm_ix(t_17)].clone();
{ let __nm_s = t_15.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_20 = __f0.clone();
x_21 = t_16.f_0.clone();
x_22 = t_16.f_1.clone();
x_23 = x_21.f_0.clone();
t_24 = k_std_set_elements_78e553b6(x_22);
t_25 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_20)) };
t_26 = t_25;
t_28 = 0u64;
t_29 = (t_24.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_24[__nm_ix(t_28)].clone();
{ let __nm_s = t_26.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_31 = __f0.clone();
t_33 = cp_32.f_0.clone();
t_34 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_33)) };
t_35 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(cp_5.clone(), x_23.clone(), t_27, t_34);
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_36 = __f0.clone();
t_37 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_31)) };
t_38 = t_37;
t_40 = 0u64;
t_41 = (v_36.len() as u64);
'l_L_42: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_40) >= (t_41)) as u8)) != 0 {
break 'l_L_42;
} else {
}
t_39 = v_36[__nm_ix(t_40)].clone();
{ let __nm_s = t_38.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_43 = __f0.clone();
t_44 = t_39.f_0.clone();
x_45 = Tstd_Tuple2_da862ef4 { f_0: x_23.clone(), f_1: t_44 };
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_54 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_46 = __f0.clone();
t_47 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_48 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_50 = Tstrata_types_RecordId { f_0: 0u64 };
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_49 = __f0.clone();
r_50 = v_49;
}
_ => {
__nm_trap();
}
}
}
t_51 = Tstd_Tuple2_da862ef4 { f_0: v_46, f_1: r_50 };
t_52 = k_std_Tuple2_cmp_5f72b2af_u(t_47, t_48, x_45.clone(), t_51);
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_53 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_53 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_53 = 0u8;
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
x_55 = r_54;
t_56 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_57 = k_std_Tuple2_cmp_5f72b2af(t_56);
t_58 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_59 = (&*(t_57))(t_58);
t_60 = k_std_map_has_7e87bdb6_u(t_59, v_43.clone(), x_45.clone());
x_61 = ((x_55) | (t_60));
if (x_61) != 0 {
r_70 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_43)) };
} else {
t_62 = k_strata_kernel_subject_export_exported_5b51e428_u(x_21.clone(), t_39, cp_32.clone());
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstd_Option_37938cd1::C0 => {
r_69 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_43)) };
}
__nm_Tstd_Option_37938cd1::C1(__f0) => {
v_63 = __f0.clone();
t_64 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_65 = k_std_Tuple2_cmp_5f72b2af(t_64);
t_66 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_67 = (&*(t_65))(t_66);
t_68 = k_std_map_insert_415ae81b_u(t_67, v_43, x_45, v_63);
r_69 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(t_68)) };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_69;
}
r_72 = r_70;
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_71 = __f0.clone();
r_72 = t_38;
}
_ => {
__nm_trap();
}
}
}
t_38 = r_72;
t_40 = (t_40).wrapping_add(1u64);
}
r_74 = t_38;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_73 = __f0.clone();
r_74 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C1(v_73)) };
}
_ => {
__nm_trap();
}
}
}
r_76 = r_74;
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_75 = __f0.clone();
r_76 = t_26;
}
_ => {
__nm_trap();
}
}
}
t_26 = r_76;
t_28 = (t_28).wrapping_add(1u64);
}
r_78 = t_26;
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_77 = __f0.clone();
r_78 = t_15;
}
_ => {
__nm_trap();
}
}
}
t_15 = r_78;
t_17 = (t_17).wrapping_add(1u64);
}
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_79 = __f0.clone();
x_80 = k_std_map_size_998ba4bc(v_79.clone());
t_81 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
x_82 = k_std_int_min_dc475d91_u(t_81, x_80.clone());
x_83 = k_std_map_values_4e15ba1a(v_79);
t_84 = Big::S(0i64);
t_85 = __nm_bofu((((x_83.len() as u64)) as u128));
if (((__nm_blt(t_84.clone(), Big::S(0i64))) | (((__nm_blt(x_82.clone(), Big::S(0i64))) | (((__nm_blt(t_85.clone(), t_84.clone())) | (__nm_blt(__nm_bsub(t_85.clone(), t_84.clone()), x_82.clone())))))))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_86 = __nm_arr_slice("strata.kernel.subject_export.export_page", x_83, ((__nm_btos(t_84)) as u64), ((__nm_btos(x_82)) as u64));
x_87 = __nm_bofu((((x_86.len() as u64)) as u128));
t_88 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_89 = __nm_blt(t_88, x_80);
if (t_89) != 0 {
t_90 = Big::S(0i64);
t_91 = __nm_beq(x_87.clone(), t_90);
if (t_91) != 0 {
r_101 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) };
} else {
t_92 = Big::S(1i64);
t_93 = __nm_bsub(x_87, t_92);
t_94 = __nm_bofu((((x_86.len() as u64)) as u128));
if (((__nm_blt(t_93.clone(), Big::S(0i64))) | (__nm_ble(t_94, t_93.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_95 = x_86[__nm_ix(((__nm_btos(t_93)) as u64))].clone();
t_96 = x_95.f_0.clone();
t_97 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_96)) };
t_98 = x_95.f_1.clone();
t_99 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_98)) };
t_100 = Tstrata_kernel_subject_export_ExportCursor { f_0: 1u8, f_1: t_97, f_2: t_99 };
r_101 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_100)) };
}
r_109 = r_101;
} else {
t_102 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_103 = k_strata_kernel_erasure_scan_from_40f6aad5_u(x_8, t_102);
{ let __nm_s = t_103;
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
r_108 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) };
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_104 = __f0.clone();
t_105 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_106 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_107 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_105, f_2: t_106 };
r_108 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_107)) };
}
_ => {
__nm_trap();
}
}
}
r_109 = r_108;
}
t_110 = Tstrata_kernel_subject_export_ExportPage { f_0: x_86, f_1: r_109 };
r_112 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(t_110)) };
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_111 = __f0.clone();
r_112 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C1(v_111)) };
}
_ => {
__nm_trap();
}
}
}
r_183 = r_112;
} else {
t_113 = k_strata_kernel_erasure_scan_from_40f6aad5_u(x_8.clone(), x_3.clone());
{ let __nm_s = t_113;
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
t_114 = Arc::new(Vec::<Tstrata_kernel_subject_export_ExportedRecord>::new());
t_115 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) };
t_116 = Tstrata_kernel_subject_export_ExportPage { f_0: t_114, f_1: t_115 };
r_182 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(t_116)) };
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_117 = __f0.clone();
x_118 = v_117.f_0.clone();
x_119 = x_118.f_0.clone();
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_121 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_120 = __f0.clone();
r_121 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_120, x_119.clone());
}
_ => {
__nm_trap();
}
}
}
x_122 = r_121;
if (x_122) != 0 {
r_123 = x_4;
} else {
r_123 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
x_124 = r_123;
t_125 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_125.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_125.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_126 = ((__nm_btos(t_125)) as u32);
t_127 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(cp_5, x_119.clone(), x_124, t_126);
{ let __nm_s = t_127;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_128 = __f0.clone();
x_129 = __nm_bofu((((v_128.len() as u64)) as u128));
t_130 = Arc::new(Vec::<Tstrata_kernel_subject_export_ExportedRecord>::new());
t_131 = t_130;
t_133 = 0u64;
t_134 = (v_128.len() as u64);
'l_L_135: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_133) >= (t_134)) as u8)) != 0 {
break 'l_L_135;
} else {
}
t_132 = v_128[__nm_ix(t_133)].clone();
t_136 = t_132.f_3.clone();
{ let __nm_s = t_136;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_143 = t_131;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_137 = __f0.clone();
t_138 = k_strata_types_PrincipalId_eq_f32e258b_u(v_137, cp_32.clone());
if (t_138) != 0 {
t_139 = k_strata_kernel_subject_export_exported_5b51e428_u(x_118.clone(), t_132, cp_32.clone());
{ let __nm_s = t_139;
match &*__nm_s.v {
__nm_Tstd_Option_37938cd1::C0 => {
r_141 = t_131;
}
__nm_Tstd_Option_37938cd1::C1(__f0) => {
v_140 = __f0.clone();
r_141 = { let mut __t = t_131; let __v = v_140; __nm_push("strata.kernel.subject_export.export_page", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_141;
} else {
r_142 = t_131;
}
r_143 = r_142;
}
_ => {
__nm_trap();
}
}
}
t_131 = r_143;
t_133 = (t_133).wrapping_add(1u64);
}
t_144 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_145 = __nm_beq(x_129.clone(), t_144);
if (t_145) != 0 {
t_146 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(x_119)) };
t_147 = Big::S(0i64);
t_148 = __nm_beq(x_129.clone(), t_147);
if (t_148) != 0 {
r_154 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
} else {
t_149 = Big::S(1i64);
t_150 = __nm_bsub(x_129, t_149);
t_151 = __nm_bofu((((v_128.len() as u64)) as u128));
if (((__nm_blt(t_150.clone(), Big::S(0i64))) | (__nm_ble(t_151, t_150.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_152 = v_128[__nm_ix(((__nm_btos(t_150)) as u64))].clone();
t_153 = t_152.f_0.clone();
r_154 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_153)) };
}
t_155 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_146, f_2: r_154 };
r_178 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_155)) };
} else {
t_156 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
t_157 = t_156;
t_159 = 0u64;
t_160 = (x_8.len() as u64);
'l_L_161: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_159) >= (t_160)) as u8)) != 0 {
break 'l_L_161;
} else {
}
t_158 = x_8[__nm_ix(t_159)].clone();
{ let __nm_s = t_157.clone();
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
t_162 = t_158.f_3.clone();
t_163 = t_158.f_0.clone();
t_164 = t_163.f_0.clone();
t_165 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_164, x_119.clone());
{ let __nm_s = t_165;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_166 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_166 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_166 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_167 = ((t_162) & (r_166));
if (t_167) != 0 {
r_168 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C1(t_158)) };
} else {
r_168 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
}
r_170 = r_168;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_169 = __f0.clone();
r_170 = t_157;
}
_ => {
__nm_trap();
}
}
}
t_157 = r_170;
t_159 = (t_159).wrapping_add(1u64);
}
{ let __nm_s = t_157;
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
r_177 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) };
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_171 = __f0.clone();
t_172 = v_171.f_0.clone();
t_173 = t_172.f_0.clone();
t_174 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_173)) };
t_175 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_176 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_174, f_2: t_175 };
r_177 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_176)) };
}
_ => {
__nm_trap();
}
}
}
r_178 = r_177;
}
t_179 = Tstrata_kernel_subject_export_ExportPage { f_0: t_131, f_1: r_178 };
r_181 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(t_179)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_180 = __f0.clone();
r_181 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C1(v_180)) };
}
_ => {
__nm_trap();
}
}
}
r_182 = r_181;
}
_ => {
__nm_trap();
}
}
}
r_183 = r_182;
}
return r_183;
}

pub fn k_strata_kernel_subject_export_export_page_43a1184d_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_kernel_subject_export_ExportCursor) -> Tstrata_types_Result_73c5e9c3 {
let mut x_0: u8 = 0u8;
let mut x_1: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_2: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_5: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_6: u64 = 0u64;
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut t_11: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_12: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_13: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut v_17: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut x_18: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_19: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_23: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut v_28: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_31: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_32: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_33: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_34: Tstrata_types_Result_1294b4c5 = Tstrata_types_Result_1294b4c5::__nm_zero();
let mut t_35: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_36: u64 = 0u64;
let mut t_37: u64 = 0u64;
let mut v_39: Tstd_Map_ede541c9 = Tstd_Map_ede541c9::__nm_zero();
let mut t_40: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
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
let mut t_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_93: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_94: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_95: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_96: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut r_97: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_98: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_99: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_100: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_101: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_102: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_103: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut r_104: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut r_105: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_106: Tstrata_kernel_subject_export_ExportPage = Tstrata_kernel_subject_export_ExportPage::__nm_zero();
let mut v_107: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_108: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
let mut t_109: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_110: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_111: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_112: Tstrata_kernel_subject_export_ExportPage = Tstrata_kernel_subject_export_ExportPage::__nm_zero();
let mut v_113: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut x_114: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_115: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_116: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_117: u8 = 0u8;
let mut x_118: u8 = 0u8;
let mut r_119: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut x_120: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_121: Big = Big::default();
let mut t_122: u32 = 0u32;
let mut t_123: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_124: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_125: Big = Big::default();
let mut t_126: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_127: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_128: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_129: u64 = 0u64;
let mut t_130: u64 = 0u64;
let mut t_132: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_133: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_134: u8 = 0u8;
let mut t_135: Tstd_Option_37938cd1 = Tstd_Option_37938cd1::__nm_zero();
let mut v_136: Tstrata_kernel_subject_export_ExportedRecord = Tstrata_kernel_subject_export_ExportedRecord::__nm_zero();
let mut r_137: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut r_138: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut r_139: Arc<Vec<Tstrata_kernel_subject_export_ExportedRecord>> = Arc::new(Vec::new());
let mut t_140: Big = Big::default();
let mut t_141: u8 = 0u8;
let mut t_142: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_143: Big = Big::default();
let mut t_144: u8 = 0u8;
let mut t_145: Big = Big::default();
let mut t_146: Big = Big::default();
let mut t_147: Big = Big::default();
let mut t_148: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_149: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_150: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_151: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut t_152: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_153: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_154: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_155: u64 = 0u64;
let mut t_156: u64 = 0u64;
let mut t_158: u8 = 0u8;
let mut t_159: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_160: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_161: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_162: u8 = 0u8;
let mut t_163: u8 = 0u8;
let mut r_164: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_165: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut r_166: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_167: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_168: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_169: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_170: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_171: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_172: Tstrata_kernel_subject_export_ExportCursor = Tstrata_kernel_subject_export_ExportCursor::__nm_zero();
let mut r_173: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut r_174: Tstd_Option_4ab41dc1 = Tstd_Option_4ab41dc1::__nm_zero();
let mut t_175: Tstrata_kernel_subject_export_ExportPage = Tstrata_kernel_subject_export_ExportPage::__nm_zero();
let mut v_176: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_177: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
let mut r_178: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
let mut r_179: Tstrata_types_Result_73c5e9c3 = Tstrata_types_Result_73c5e9c3::__nm_zero();
x_0 = a2.f_0.clone();
x_1 = a2.f_1.clone();
x_2 = a2.f_2.clone();
t_3 = a0.f_0.clone();
x_4 = t_3.f_5.clone();
x_5 = k_strata_kernel_erasure_declared_c3d6dc98(x_4);
t_6 = ((x_0) as u64);
t_7 = __nm_bofu(((t_6) as u128));
t_8 = Big::S(1i64);
t_9 = __nm_ble(t_7, t_8);
if (t_9) != 0 {
t_10 = k_std_map_empty_b6f428c6();
t_11 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(t_10)) };
t_12 = t_11;
t_14 = 0u64;
t_15 = (x_5.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = x_5[__nm_ix(t_14)].clone();
{ let __nm_s = t_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_17 = __f0.clone();
x_18 = t_13.f_0.clone();
x_19 = t_13.f_1.clone();
x_20 = x_18.f_0.clone();
t_21 = k_std_set_elements_78e553b6(x_19);
t_22 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_17)) };
t_23 = t_22;
t_25 = 0u64;
t_26 = (t_21.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = t_21[__nm_ix(t_25)].clone();
{ let __nm_s = t_23.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_28 = __f0.clone();
t_29 = a1.f_0.clone();
t_30 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_29)) };
t_31 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a0.clone(), x_20.clone(), t_24, t_30);
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_32 = __f0.clone();
t_33 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_28)) };
t_34 = t_33;
t_36 = 0u64;
t_37 = (v_32.len() as u64);
'l_L_38: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = v_32[__nm_ix(t_36)].clone();
{ let __nm_s = t_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_39 = __f0.clone();
t_40 = t_35.f_0.clone();
x_41 = Tstd_Tuple2_da862ef4 { f_0: x_20.clone(), f_1: t_40 };
{ let __nm_s = x_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_50 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_44 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
{ let __nm_s = x_2.clone();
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
match &*__nm_s.v {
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
t_56 = k_std_map_has_7e87bdb6_u(t_55, v_39.clone(), x_41.clone());
x_57 = ((x_51) | (t_56));
if (x_57) != 0 {
r_66 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_39)) };
} else {
t_58 = k_strata_kernel_subject_export_exported_5b51e428_u(x_18.clone(), t_35, a1.clone());
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstd_Option_37938cd1::C0 => {
r_65 = Tstrata_types_Result_1294b4c5 { v: Arc::new(__nm_Tstrata_types_Result_1294b4c5::C0(v_39)) };
}
__nm_Tstd_Option_37938cd1::C1(__f0) => {
v_59 = __f0.clone();
t_60 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_61 = k_std_Tuple2_cmp_5f72b2af(t_60);
t_62 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_63 = (&*(t_61))(t_62);
t_64 = k_std_map_insert_415ae81b_u(t_63, v_39, x_41, v_59);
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
r_68 = t_34;
}
_ => {
__nm_trap();
}
}
}
t_34 = r_68;
t_36 = (t_36).wrapping_add(1u64);
}
r_70 = t_34;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_69 = __f0.clone();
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
r_72 = t_23;
}
_ => {
__nm_trap();
}
}
}
t_23 = r_72;
t_25 = (t_25).wrapping_add(1u64);
}
r_74 = t_23;
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_73 = __f0.clone();
r_74 = t_12;
}
_ => {
__nm_trap();
}
}
}
t_12 = r_74;
t_14 = (t_14).wrapping_add(1u64);
}
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_1294b4c5::C0(__f0) => {
v_75 = __f0.clone();
x_76 = k_std_map_size_998ba4bc(v_75.clone());
t_77 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
x_78 = k_std_int_min_dc475d91_u(t_77, x_76.clone());
x_79 = k_std_map_values_4e15ba1a(v_75);
t_80 = Big::S(0i64);
t_81 = __nm_bofu((((x_79.len() as u64)) as u128));
if (((__nm_blt(t_80.clone(), Big::S(0i64))) | (((__nm_blt(x_78.clone(), Big::S(0i64))) | (((__nm_blt(t_81.clone(), t_80.clone())) | (__nm_blt(__nm_bsub(t_81.clone(), t_80.clone()), x_78.clone())))))))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*(Arc::<str>::from("array: out of bounds")));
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
r_97 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) };
} else {
t_88 = Big::S(1i64);
t_89 = __nm_bsub(x_83, t_88);
t_90 = __nm_bofu((((x_82.len() as u64)) as u128));
if (((__nm_blt(t_89.clone(), Big::S(0i64))) | (__nm_ble(t_90, t_89.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_91 = x_82[__nm_ix(((__nm_btos(t_89)) as u64))].clone();
t_92 = x_91.f_0.clone();
t_93 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_92)) };
t_94 = x_91.f_1.clone();
t_95 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_94)) };
t_96 = Tstrata_kernel_subject_export_ExportCursor { f_0: 1u8, f_1: t_93, f_2: t_95 };
r_97 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_96)) };
}
r_105 = r_97;
} else {
t_98 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_99 = k_strata_kernel_erasure_scan_from_40f6aad5_u(x_5, t_98);
{ let __nm_s = t_99;
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
r_104 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) };
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_100 = __f0.clone();
t_101 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_102 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_103 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_101, f_2: t_102 };
r_104 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_104;
}
t_106 = Tstrata_kernel_subject_export_ExportPage { f_0: x_82, f_1: r_105 };
r_108 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(t_106)) };
}
__nm_Tstrata_types_Result_1294b4c5::C1(__f0) => {
v_107 = __f0.clone();
r_108 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C1(v_107)) };
}
_ => {
__nm_trap();
}
}
}
r_179 = r_108;
} else {
t_109 = k_strata_kernel_erasure_scan_from_40f6aad5_u(x_5.clone(), x_1.clone());
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
t_110 = Arc::new(Vec::<Tstrata_kernel_subject_export_ExportedRecord>::new());
t_111 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) };
t_112 = Tstrata_kernel_subject_export_ExportPage { f_0: t_110, f_1: t_111 };
r_178 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(t_112)) };
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_113 = __f0.clone();
x_114 = v_113.f_0.clone();
x_115 = x_114.f_0.clone();
{ let __nm_s = x_1;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_117 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_116 = __f0.clone();
r_117 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_116, x_115.clone());
}
_ => {
__nm_trap();
}
}
}
x_118 = r_117;
if (x_118) != 0 {
r_119 = x_2;
} else {
r_119 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
x_120 = r_119;
t_121 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_121.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_121.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_122 = ((__nm_btos(t_121)) as u32);
t_123 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(a0, x_115.clone(), x_120, t_122);
{ let __nm_s = t_123;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_124 = __f0.clone();
x_125 = __nm_bofu((((v_124.len() as u64)) as u128));
t_126 = Arc::new(Vec::<Tstrata_kernel_subject_export_ExportedRecord>::new());
t_127 = t_126;
t_129 = 0u64;
t_130 = (v_124.len() as u64);
'l_L_131: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_129) >= (t_130)) as u8)) != 0 {
break 'l_L_131;
} else {
}
t_128 = v_124[__nm_ix(t_129)].clone();
t_132 = t_128.f_3.clone();
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_139 = t_127;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_133 = __f0.clone();
t_134 = k_strata_types_PrincipalId_eq_f32e258b_u(v_133, a1.clone());
if (t_134) != 0 {
t_135 = k_strata_kernel_subject_export_exported_5b51e428_u(x_114.clone(), t_128, a1.clone());
{ let __nm_s = t_135;
match &*__nm_s.v {
__nm_Tstd_Option_37938cd1::C0 => {
r_137 = t_127;
}
__nm_Tstd_Option_37938cd1::C1(__f0) => {
v_136 = __f0.clone();
r_137 = { let mut __t = t_127; let __v = v_136; __nm_push("strata.kernel.subject_export.export_page", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_138 = r_137;
} else {
r_138 = t_127;
}
r_139 = r_138;
}
_ => {
__nm_trap();
}
}
}
t_127 = r_139;
t_129 = (t_129).wrapping_add(1u64);
}
t_140 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_141 = __nm_beq(x_125.clone(), t_140);
if (t_141) != 0 {
t_142 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(x_115)) };
t_143 = Big::S(0i64);
t_144 = __nm_beq(x_125.clone(), t_143);
if (t_144) != 0 {
r_150 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
} else {
t_145 = Big::S(1i64);
t_146 = __nm_bsub(x_125, t_145);
t_147 = __nm_bofu((((v_124.len() as u64)) as u128));
if (((__nm_blt(t_146.clone(), Big::S(0i64))) | (__nm_ble(t_147, t_146.clone())))) != 0 {
__nm_fail("strata.kernel.subject_export.export_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_148 = v_124[__nm_ix(((__nm_btos(t_146)) as u64))].clone();
t_149 = t_148.f_0.clone();
r_150 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_149)) };
}
t_151 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_142, f_2: r_150 };
r_174 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_151)) };
} else {
t_152 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
t_153 = t_152;
t_155 = 0u64;
t_156 = (x_5.len() as u64);
'l_L_157: loop {
__nm_tick("strata.kernel.subject_export.export_page");
if ((((t_155) >= (t_156)) as u8)) != 0 {
break 'l_L_157;
} else {
}
t_154 = x_5[__nm_ix(t_155)].clone();
{ let __nm_s = t_153.clone();
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
t_158 = t_154.f_3.clone();
t_159 = t_154.f_0.clone();
t_160 = t_159.f_0.clone();
t_161 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_160, x_115.clone());
{ let __nm_s = t_161;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_162 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_162 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_162 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_163 = ((t_158) & (r_162));
if (t_163) != 0 {
r_164 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C1(t_154)) };
} else {
r_164 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
}
r_166 = r_164;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_165 = __f0.clone();
r_166 = t_153;
}
_ => {
__nm_trap();
}
}
}
t_153 = r_166;
t_155 = (t_155).wrapping_add(1u64);
}
{ let __nm_s = t_153;
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
r_173 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C0) };
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_167 = __f0.clone();
t_168 = v_167.f_0.clone();
t_169 = t_168.f_0.clone();
t_170 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_169)) };
t_171 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_172 = Tstrata_kernel_subject_export_ExportCursor { f_0: 2u8, f_1: t_170, f_2: t_171 };
r_173 = Tstd_Option_4ab41dc1 { v: Arc::new(__nm_Tstd_Option_4ab41dc1::C1(t_172)) };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_173;
}
t_175 = Tstrata_kernel_subject_export_ExportPage { f_0: t_127, f_1: r_174 };
r_177 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C0(t_175)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_176 = __f0.clone();
r_177 = Tstrata_types_Result_73c5e9c3 { v: Arc::new(__nm_Tstrata_types_Result_73c5e9c3::C1(v_176)) };
}
_ => {
__nm_trap();
}
}
}
r_178 = r_177;
}
_ => {
__nm_trap();
}
}
}
r_179 = r_178;
}
return r_179;
}

pub fn k_strata_kernel_subject_export_exported_5b51e428_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId) -> Tstd_Option_37938cd1 {
let mut t_0: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_2: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_3: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut t_4: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut t_5: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_17: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_19: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_22: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_23: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_29: u8 = 0u8;
let mut r_30: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut t_31: u8 = 0u8;
let mut r_32: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_33: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_34: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_35: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut v_39: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut t_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_43: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_44: u64 = 0u64;
let mut t_45: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_46: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_47: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_48: Tstrata_kernel_subject_export_ExportedRecord = Tstrata_kernel_subject_export_ExportedRecord::__nm_zero();
let mut r_49: Tstd_Option_37938cd1 = Tstd_Option_37938cd1::__nm_zero();
t_0 = a0.f_2.clone();
t_1 = k_std_map_entries_c5154c12(t_0);
t_2 = k_std_map_empty_4af37d18();
t_3 = Tstd_Tuple2_d5b17545 { f_0: t_2, f_1: 0u8 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.subject_export.exported");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_1[__nm_ix(t_6)].clone();
t_9 = t_5.f_1.clone();
t_10 = t_5.f_1.clone();
t_11 = k_strata_kernel_erasure_is_subject_of_b461e7b8_u(t_10, a1.clone(), a2.clone());
if (t_11) != 0 {
t_12 = t_5.f_0.clone();
x_13 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), t_12);
t_14 = k_strata_kernel_types_Value_is_null_1f043704(x_13.clone());
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
t_16 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_17 = t_4.f_0.clone();
t_18 = t_5.f_0.clone();
r_19 = k_std_map_insert_a112722b_u(t_16, t_17, t_18, x_13);
} else {
r_19 = t_4.f_0.clone();
}
t_20 = t_4.f_1.clone();
t_21 = t_9.f_7.clone();
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_26 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_22 = __f0.clone();
t_23 = v_22.f_1.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_25 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_24 = __f0.clone();
r_25 = 0u8;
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
t_27 = ((t_20) | (r_26));
r_30 = Tstd_Tuple2_d5b17545 { f_0: r_19, f_1: t_27 };
} else {
t_28 = t_4.f_0.clone();
t_29 = t_4.f_1.clone();
r_30 = Tstd_Tuple2_d5b17545 { f_0: t_28, f_1: t_29 };
}
t_4 = r_30;
t_6 = (t_6).wrapping_add(1u64);
}
t_31 = t_4.f_1.clone();
if (t_31) != 0 {
r_32 = a1.f_3.clone();
} else {
r_32 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
x_33 = r_32;
t_34 = t_4.f_0.clone();
t_35 = k_std_map_entries_53c3aff2(t_34);
t_36 = __nm_bofu((((t_35.len() as u64)) as u128));
t_37 = Big::S(0i64);
t_38 = __nm_beq(t_36, t_37);
{ let __nm_s = x_33.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_40 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_39 = __f0.clone();
r_40 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_41 = ((t_38) & (r_40));
if (t_41) != 0 {
r_49 = Tstd_Option_37938cd1 { v: Arc::new(__nm_Tstd_Option_37938cd1::C0) };
} else {
t_42 = a0.f_0.clone();
t_43 = a1.f_0.clone();
t_44 = a1.f_2.clone();
t_45 = a1.f_4.clone();
t_46 = a1.f_5.clone();
t_47 = t_4.f_0.clone();
t_48 = Tstrata_kernel_subject_export_ExportedRecord { f_0: t_42, f_1: t_43, f_2: t_44, f_3: t_45, f_4: t_46, f_5: x_33, f_6: t_47 };
r_49 = Tstd_Option_37938cd1 { v: Arc::new(__nm_Tstd_Option_37938cd1::C1(t_48)) };
}
return r_49;
}

pub fn k_strata_kernel_subject_export_subjects_of_37b8fdaf(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Set_129b97bf> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Set_129b97bf { k_strata_kernel_subject_export_subjects_of_37b8fdaf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Set_129b97bf>) };
}

pub fn k_strata_kernel_subject_export_subjects_of_37b8fdaf_l_0(mut cp_1: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_Record) -> Tstd_Set_129b97bf {
let mut t_2: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_4: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_5: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_6: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_11: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_12: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut t_13: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut r_16: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_19: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut r_20: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
t_2 = cp_1.f_2.clone();
t_3 = k_std_map_values_e3472a93(t_2);
t_4 = k_std_set_empty_f826041f();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.subject_export.subjects_of");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = t_6.f_7.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_20 = t_5;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_11 = __f0.clone();
t_12 = v_11.f_1.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
t_13 = a0.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_16 = t_5;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_16 = k_std_set_insert_76d61f50_u(t_15, t_5, v_14);
}
_ => {
__nm_trap();
}
}
}
r_19 = r_16;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.clone(), v_17);
r_19 = k_strata_kernel_subject_export_collect_dc10e9d5_u(t_18, t_5);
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
t_5 = r_20;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_subject_export_subjects_of_37b8fdaf_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record) -> Tstd_Set_129b97bf {
let mut t_0: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_3: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_9: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_10: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut t_11: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_13: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut r_14: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_17: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut r_18: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
t_0 = a0.f_2.clone();
t_1 = k_std_map_values_e3472a93(t_0);
t_2 = k_std_set_empty_f826041f();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.subject_export.subjects_of");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_7.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_18 = t_3;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_1.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
t_11 = a1.f_3.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_14 = t_3;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_14 = k_std_set_insert_76d61f50_u(t_13, t_3, v_12);
}
_ => {
__nm_trap();
}
}
}
r_17 = r_14;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_15 = __f0.clone();
t_16 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), v_15);
r_17 = k_strata_kernel_subject_export_collect_dc10e9d5_u(t_16, t_3);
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
t_3 = r_18;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

