#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_f64::*;
use nmk_std_int::*;
use nmk_std_json::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub struct Tstd_Map_36675cd5 {
pub f_0: Arc<Vec<Tstd_Tuple2_3e7f2940>>,
}

impl Tstd_Map_36675cd5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_19c89ba9 {
C0,
C1(Tstrata_kernel_blocks_ValueType),
}
#[derive(Clone)]
pub struct Tstd_Option_19c89ba9 { pub v: Arc<__nm_Tstd_Option_19c89ba9> }

impl Tstd_Option_19c89ba9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_0828bfdf {
pub f_0: Tstrata_kernel_blocks_Walk,
pub f_1: Big,
}

impl Tstd_Tuple2_0828bfdf {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_0828bfdf { f_0: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 }, f_1: Big::default() } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_3e7f2940 {
pub f_0: Arc<String>,
pub f_1: Tstrata_kernel_blocks_ValueType,
}

impl Tstd_Tuple2_3e7f2940 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3e7f2940 { f_0: Arc::new(String::new()), f_1: Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_44eaf6ca {
pub f_0: Tstd_Option_dd0b56c6,
pub f_1: Tstrata_kernel_blocks_Walk,
}

impl Tstd_Tuple2_44eaf6ca {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_44eaf6ca { f_0: Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) }, f_1: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_4ed55efb {
pub f_0: Tstd_Option_ac72a09a,
pub f_1: Tstrata_kernel_blocks_Walk,
}

impl Tstd_Tuple2_4ed55efb {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_4ed55efb { f_0: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_1: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9e2e33cb {
pub f_0: Tstd_Option_19c89ba9,
pub f_1: Tstrata_kernel_blocks_Walk,
}

impl Tstd_Tuple2_9e2e33cb {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9e2e33cb { f_0: Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) }, f_1: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_aaaa6434 {
pub f_0: u8,
pub f_1: Tstrata_kernel_blocks_Walk,
}

impl Tstd_Tuple2_aaaa6434 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_aaaa6434 { f_0: 0u8, f_1: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_blocks_Analysis {
pub f_0: Arc<Vec<Arc<String>>>,
pub f_1: Tstd_Set_284063f7,
pub f_2: Tstd_Map_36675cd5,
}

impl Tstrata_kernel_blocks_Analysis {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_blocks_ValueType {
C0,
C1,
C2,
C3,
}
#[derive(Clone)]
pub struct Tstrata_kernel_blocks_ValueType { pub v: Arc<__nm_Tstrata_kernel_blocks_ValueType> }

impl Tstrata_kernel_blocks_ValueType {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_blocks_Walk {
pub f_0: Tstrata_kernel_blocks_Analysis,
pub f_1: Big,
pub f_2: u8,
}

impl Tstrata_kernel_blocks_Walk {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } }
}

pub fn k_std_array_bsearch_a997ae0b_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a3: Arc<String>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_293c04c9_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_293c04c9_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a3: Arc<String>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_3e7f2940 = Tstd_Tuple2_3e7f2940::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<String>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_3e7f2940| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<String> = Arc::new(String::new());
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

pub fn k_std_array_concat_fe5d5ab2_u(mut a0: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a1: Arc<Vec<Tstd_Tuple2_3e7f2940>>) -> Arc<Vec<Tstd_Tuple2_3e7f2940>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_3e7f2940 = Tstd_Tuple2_3e7f2940::__nm_zero();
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

pub fn k_std_array_insert_at_06363829_u(mut a0: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a1: Big, mut a2: Tstd_Tuple2_3e7f2940) -> Arc<Vec<Tstd_Tuple2_3e7f2940>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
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
return k_std_array_concat_fe5d5ab2_u(t_3, t_7);
}

pub fn k_std_fst_fe97520d(mut a0: Tstd_Tuple2_3e7f2940) -> Arc<String> {
return a0.f_0;
}

fn k_std_map_empty_11ab1106__nm_init() -> Tstd_Map_36675cd5 {
return k_std_map_empty_11ab1106_k725186a2();
}

pub fn k_std_map_empty_11ab1106() -> Tstd_Map_36675cd5 { __nm_konst(12975350310337536749u64, "k_std_map_empty_11ab1106", k_std_map_empty_11ab1106__nm_init) }

fn k_std_map_empty_11ab1106_k725186a2__nm_init() -> Tstd_Map_36675cd5 {
let mut t_0: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_3e7f2940>::new());
return Tstd_Map_36675cd5 { f_0: t_0 };
}

pub fn k_std_map_empty_11ab1106_k725186a2() -> Tstd_Map_36675cd5 { __nm_konst(14269124628936465186u64, "k_std_map_empty_11ab1106_k725186a2", k_std_map_empty_11ab1106_k725186a2__nm_init) }

pub fn k_std_map_entries_4d45aaab(mut a0: Tstd_Map_36675cd5) -> Arc<Vec<Tstd_Tuple2_3e7f2940>> {
return a0.f_0;
}

pub fn k_std_map_get_16f2f139_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<String>) -> Tstd_Option_19c89ba9 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_3e7f2940 = Tstd_Tuple2_3e7f2940::__nm_zero();
let mut r_6: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
x_0 = k_std_map_search_14818761_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_4d45aaab(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_16f2f139_u_kc9341074();
}
return r_6;
}

fn k_std_map_get_16f2f139_u_kc9341074__nm_init() -> Tstd_Option_19c89ba9 {
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) };
}

pub fn k_std_map_get_16f2f139_u_kc9341074() -> Tstd_Option_19c89ba9 { __nm_konst(12367834148741804668u64, "k_std_map_get_16f2f139_u_kc9341074", k_std_map_get_16f2f139_u_kc9341074__nm_init) }

pub fn k_std_map_insert_04ec931b_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<String>, mut a3: Tstrata_kernel_blocks_ValueType) -> Tstd_Map_36675cd5 {
let mut x_0: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_3e7f2940 = Tstd_Tuple2_3e7f2940::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_3e7f2940 = Tstd_Tuple2_3e7f2940::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_4d45aaab(a1.clone());
x_1 = k_std_map_search_14818761_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_3e7f2940 { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_3e7f2940 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_06363829_u(x_0, t_8, t_9);
}
return Tstd_Map_36675cd5 { f_0: r_10 };
}

pub fn k_std_map_search_14818761_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<String>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_3e7f2940| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_3e7f2940| -> Arc<String> { k_std_fst_fe97520d(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>>) };
t_1 = k_std_map_entries_4d45aaab(a1);
return k_std_array_bsearch_a997ae0b_u(a0, t_0, t_1, a2);
}

pub fn k_strata_kernel_blocks_MAX_INLINE_DEPTH_b9715c84(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_blocks_MAX_NODES_e499c4f3(mut a0: u8) -> Big {
return Big::S(5000i64);
}

pub fn k_strata_kernel_blocks_MAX_PROBLEMS_8095407d(mut a0: u8) -> Big {
return Big::S(20i64);
}

pub fn k_strata_kernel_blocks_MAX_QUOTE_DEPTH_10f00a7f(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_blocks_ValueType_as_str_72618c32(mut a0: Tstrata_kernel_blocks_ValueType) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_blocks_ValueType::C0 => {
r_0 = k_strata_kernel_blocks_ValueType_as_str_72618c32_k9d17cd77();
}
__nm_Tstrata_kernel_blocks_ValueType::C1 => {
r_0 = k_strata_kernel_blocks_ValueType_as_str_72618c32_k41aeccfc();
}
__nm_Tstrata_kernel_blocks_ValueType::C2 => {
r_0 = k_strata_kernel_blocks_ValueType_as_str_72618c32_k1ff8a079();
}
__nm_Tstrata_kernel_blocks_ValueType::C3 => {
r_0 = k_strata_kernel_blocks_ValueType_as_str_72618c32_kf032d6e2();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_blocks_ValueType_as_str_72618c32_k1ff8a079__nm_init() -> Arc<String> {
return Arc::new(String::from("bool"));
}

pub fn k_strata_kernel_blocks_ValueType_as_str_72618c32_k1ff8a079() -> Arc<String> { __nm_konst(10544180100323175545u64, "k_strata_kernel_blocks_ValueType_as_str_72618c32_k1ff8a079", k_strata_kernel_blocks_ValueType_as_str_72618c32_k1ff8a079__nm_init) }

fn k_strata_kernel_blocks_ValueType_as_str_72618c32_k41aeccfc__nm_init() -> Arc<String> {
return Arc::new(String::from("int"));
}

pub fn k_strata_kernel_blocks_ValueType_as_str_72618c32_k41aeccfc() -> Arc<String> { __nm_konst(3050746152202891434u64, "k_strata_kernel_blocks_ValueType_as_str_72618c32_k41aeccfc", k_strata_kernel_blocks_ValueType_as_str_72618c32_k41aeccfc__nm_init) }

fn k_strata_kernel_blocks_ValueType_as_str_72618c32_k9d17cd77__nm_init() -> Arc<String> {
return Arc::new(String::from("str"));
}

pub fn k_strata_kernel_blocks_ValueType_as_str_72618c32_k9d17cd77() -> Arc<String> { __nm_konst(15933004268824096916u64, "k_strata_kernel_blocks_ValueType_as_str_72618c32_k9d17cd77", k_strata_kernel_blocks_ValueType_as_str_72618c32_k9d17cd77__nm_init) }

fn k_strata_kernel_blocks_ValueType_as_str_72618c32_kf032d6e2__nm_init() -> Arc<String> {
return Arc::new(String::from("time"));
}

pub fn k_strata_kernel_blocks_ValueType_as_str_72618c32_kf032d6e2() -> Arc<String> { __nm_konst(8559406671217214921u64, "k_strata_kernel_blocks_ValueType_as_str_72618c32_kf032d6e2", k_strata_kernel_blocks_ValueType_as_str_72618c32_kf032d6e2__nm_init) }

pub fn k_strata_kernel_blocks_ValueType_eq_96df0bed_u(mut a0: Tstrata_kernel_blocks_ValueType, mut a1: Tstrata_kernel_blocks_ValueType) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_blocks_ValueType::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C2 => {
r_0 = Big::S(2i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C3 => {
r_0 = Big::S(3i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_blocks_ValueType::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C2 => {
r_2 = Big::S(2i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C3 => {
r_2 = Big::S(3i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = __nm_beq(x_1, x_3);
if (t_4) != 0 {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_blocks_ValueType::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_kernel_blocks_ValueType::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_kernel_blocks_ValueType::C2 => {
r_5 = 1u8;
}
__nm_Tstrata_kernel_blocks_ValueType::C3 => {
r_5 = 1u8;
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

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138(mut a0: Arc<String>) -> Tstd_Option_19c89ba9 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut r_8: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut r_9: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut r_10: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut r_11: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
t_0 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_k83d09077();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
r_11 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1();
} else {
t_2 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_k1d3a33f4();
t_3 = __nm_seq(&*{a0.clone()}, &*{t_2});
if (t_3) != 0 {
r_10 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0();
} else {
t_4 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kdafdc654();
t_5 = __nm_seq(&*{a0.clone()}, &*{t_4});
if (t_5) != 0 {
r_9 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459();
} else {
t_6 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc2ce1bed();
t_7 = __nm_seq(&*{a0}, &*{t_6});
if (t_7) != 0 {
r_8 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8();
} else {
r_8 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kf39f6663();
}
r_9 = r_8;
}
r_10 = r_9;
}
r_11 = r_10;
}
return r_11;
}

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k1d3a33f4__nm_init() -> Arc<String> {
return Arc::new(String::from("int"));
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k1d3a33f4() -> Arc<String> { __nm_konst(10300757491093627350u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_k1d3a33f4", k_strata_kernel_blocks_ValueType_parse_8ea9a138_k1d3a33f4__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k83d09077__nm_init() -> Arc<String> {
return Arc::new(String::from("str"));
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k83d09077() -> Arc<String> { __nm_konst(5955091105775968987u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_k83d09077", k_strata_kernel_blocks_ValueType_parse_8ea9a138_k83d09077__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459__nm_init() -> Tstd_Option_19c89ba9 {
let mut t_0: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
t_0 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C2) };
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_0)) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459() -> Tstd_Option_19c89ba9 { __nm_konst(13273086941838168458u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459", k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc2ce1bed__nm_init() -> Arc<String> {
return Arc::new(String::from("time"));
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc2ce1bed() -> Arc<String> { __nm_konst(15921882697975675031u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc2ce1bed", k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc2ce1bed__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8__nm_init() -> Tstd_Option_19c89ba9 {
let mut t_0: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
t_0 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C3) };
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_0)) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8() -> Tstd_Option_19c89ba9 { __nm_konst(12105684771876318863u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8", k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1__nm_init() -> Tstd_Option_19c89ba9 {
let mut t_0: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
t_0 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C0) };
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_0)) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1() -> Tstd_Option_19c89ba9 { __nm_konst(17781993540660953903u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1", k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kdafdc654__nm_init() -> Arc<String> {
return Arc::new(String::from("bool"));
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kdafdc654() -> Arc<String> { __nm_konst(5448131976862799728u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_kdafdc654", k_strata_kernel_blocks_ValueType_parse_8ea9a138_kdafdc654__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kf39f6663__nm_init() -> Tstd_Option_19c89ba9 {
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kf39f6663() -> Tstd_Option_19c89ba9 { __nm_konst(17373709319743387912u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_kf39f6663", k_strata_kernel_blocks_ValueType_parse_8ea9a138_kf39f6663__nm_init) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0__nm_init() -> Tstd_Option_19c89ba9 {
let mut t_0: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
t_0 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C1) };
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_0)) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0() -> Tstd_Option_19c89ba9 { __nm_konst(14231441424340835336u64, "k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0", k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0__nm_init) }

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstrata_types_Json, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut v_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut v_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut v_7: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut v_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut v_16: u8 = 0u8;
let mut t_17: Arc<String> = Arc::new(String::new());
let mut v_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut v_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: u8 = 0u8;
let mut t_23: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_24: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_29: u8 = 0u8;
let mut v_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: u8 = 0u8;
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: u8 = 0u8;
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut v_38: Arc<String> = Arc::new(String::new());
let mut v_39: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
let mut t_43: Arc<String> = Arc::new(String::new());
let mut r_44: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_45: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut v_48: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Big = Big::default();
let mut r_52: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: u8 = 0u8;
let mut t_55: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_56: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut v_59: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Big = Big::default();
let mut r_63: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: u8 = 0u8;
let mut t_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_67: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_68: Big = Big::default();
let mut t_69: u8 = 0u8;
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Big = Big::default();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut v_78: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut r_83: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_84: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: u8 = 0u8;
let mut t_87: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_88: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_89: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_92: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_93: u8 = 0u8;
let mut v_94: Arc<String> = Arc::new(String::new());
let mut v_95: Arc<String> = Arc::new(String::new());
let mut v_96: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_97: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_98: u8 = 0u8;
let mut r_99: u8 = 0u8;
let mut t_100: Arc<String> = Arc::new(String::new());
let mut r_101: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_102: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut v_105: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_106: Big = Big::default();
let mut t_107: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_108: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_109: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_110: u64 = 0u64;
let mut t_111: u64 = 0u64;
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut x_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut v_120: u8 = 0u8;
let mut t_121: Arc<String> = Arc::new(String::new());
let mut v_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut v_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut v_126: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_127: Big = Big::default();
let mut v_128: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_129: Arc<String> = Arc::new(String::new());
let mut r_130: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_131: Big = Big::default();
let mut t_132: Big = Big::default();
let mut r_133: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: u8 = 0u8;
let mut t_136: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_137: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut v_140: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_143: u8 = 0u8;
let mut t_144: Arc<String> = Arc::new(String::new());
let mut r_145: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_146: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_147: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: u8 = 0u8;
let mut t_152: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_153: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut v_156: Arc<String> = Arc::new(String::new());
let mut t_157: u8 = 0u8;
let mut t_158: Arc<String> = Arc::new(String::new());
let mut r_159: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_160: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_161: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: u8 = 0u8;
let mut t_168: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Arc<String> = Arc::new(String::new());
let mut r_172: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_173: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_174: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_175: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_176: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_177: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_178: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_179: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut v_181: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_182: Arc<String> = Arc::new(String::new());
let mut r_183: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_184: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_185: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
t_0 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c();
r_185 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_0);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c();
r_185 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_2);
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c();
r_185 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_4);
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c();
r_185 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_6);
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_7 = __f0;
t_8 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c();
r_185 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_8);
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k72f4892c();
t_12 = k_std_map_get_a108ffd7_u(t_10, v_9.clone(), t_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
t_13 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541();
r_184 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_13);
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_14 = __f0;
{ let __nm_s = v_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
t_15 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541();
r_183 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_15);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_16 = __f0;
t_17 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541();
r_183 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_17);
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_18 = __f0;
t_19 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541();
r_183 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_19);
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_20 = __f0;
t_21 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfcb60d41();
t_22 = __nm_seq(&*{v_20.clone()}, &*{t_21});
if (t_22) != 0 {
t_23 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89();
x_24 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_23, a2.clone());
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c21cefd();
t_27 = k_std_map_get_a108ffd7_u(t_25, v_9.clone(), t_26);
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_42 = 0u8;
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_28 = __f0;
{ let __nm_s = v_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_41 = 0u8;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_29 = __f0;
r_41 = 0u8;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_30 = __f0;
t_31 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k35bffb36();
t_32 = __nm_seq(&*{v_30.clone()}, &*{t_31});
t_33 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kec3385bd();
t_34 = __nm_seq(&*{v_30.clone()}, &*{t_33});
t_35 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kca140fca();
t_36 = __nm_seq(&*{v_30}, &*{t_35});
t_37 = ((t_34) | (t_36));
r_41 = ((t_32) | (t_37));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_38 = __f0;
r_41 = 0u8;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_39 = __f0;
r_41 = 0u8;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_40 = __f0;
r_41 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
if (r_42) != 0 {
r_44 = x_24;
} else {
t_43 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb40ae3eb();
r_44 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_24, a2.clone(), t_43);
}
x_45 = r_44;
t_46 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k592a5ff0();
t_47 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_45, v_9, t_46, a2.clone());
{ let __nm_s = t_47.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_52 = t_47.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_48 = __f0;
t_49 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfd64d58f();
t_50 = __nm_cat(a2, &*{t_49});
t_51 = Big::S(0i64);
r_52 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_47.f_1, v_48, t_50, t_51);
}
_ => {
__nm_trap();
}
}
}
r_178 = r_52;
} else {
t_53 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k27ff5303();
t_54 = __nm_seq(&*{v_20.clone()}, &*{t_53});
if (t_54) != 0 {
t_55 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e();
x_56 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_55, a2.clone());
t_57 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k592a5ff0();
t_58 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_56, v_9, t_57, a2.clone());
{ let __nm_s = t_58.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_63 = t_58.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_59 = __f0;
t_60 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfd64d58f();
t_61 = __nm_cat(a2, &*{t_60});
t_62 = Big::S(0i64);
r_63 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_58.f_1, v_59, t_61, t_62);
}
_ => {
__nm_trap();
}
}
}
r_177 = r_63;
} else {
t_64 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kab53a34f();
t_65 = __nm_seq(&*{v_20.clone()}, &*{t_64});
if (t_65) != 0 {
t_66 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb();
x_67 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_66, a2.clone());
t_68 = k_strata_kernel_blocks_MAX_QUOTE_DEPTH_10f00a7f(0u8);
t_69 = __nm_ble(t_68, a3.clone());
if (t_69) != 0 {
t_70 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kbb020851();
t_71 = k_strata_kernel_blocks_MAX_QUOTE_DEPTH_10f00a7f(0u8);
t_72 = __nm_bdec(t_71);
t_73 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k673fddb4();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = __nm_cat(t_70, &*{t_74});
r_84 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_67, a2, t_75);
} else {
t_76 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb3c4d3ba();
t_77 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_67, v_9, t_76, a2.clone());
{ let __nm_s = t_77.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_83 = t_77.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_78 = __f0;
t_79 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k18b8c7d7();
t_80 = __nm_cat(a2, &*{t_79});
t_81 = Big::S(1i64);
t_82 = __nm_badd(a3, t_81);
r_83 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u(t_77.f_1, v_78, t_80, t_82);
}
_ => {
__nm_trap();
}
}
}
r_84 = r_83;
}
r_176 = r_84;
} else {
t_85 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k3e975056();
t_86 = __nm_seq(&*{v_20.clone()}, &*{t_85});
if (t_86) != 0 {
t_87 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27();
x_88 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_87, a2.clone());
t_89 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_90 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f5b194d();
t_91 = k_std_map_get_a108ffd7_u(t_89, v_9.clone(), t_90);
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_99 = 0u8;
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_92 = __f0;
{ let __nm_s = v_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_98 = 0u8;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_93 = __f0;
r_98 = 1u8;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_94 = __f0;
r_98 = 0u8;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_95 = __f0;
r_98 = 0u8;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_96 = __f0;
r_98 = 0u8;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_97 = __f0;
r_98 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_99 = r_98;
}
_ => {
__nm_trap();
}
}
}
if (r_99) != 0 {
r_101 = x_88;
} else {
t_100 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke02bd1ca();
r_101 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_88, a2.clone(), t_100);
}
x_102 = r_101;
t_103 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kef2ce339();
t_104 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_102, v_9, t_103, a2.clone());
{ let __nm_s = t_104.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_133 = t_104.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_105 = __f0;
t_106 = Big::S(0i64);
t_107 = Tstd_Tuple2_0828bfdf { f_0: t_104.f_1, f_1: t_106 };
t_108 = t_107;
t_110 = 0u64;
t_111 = (v_105.len() as u64);
'l_L_112: loop {
__nm_tick("strata.kernel.blocks.Walk.block");
if ((((t_110) >= (t_111)) as u8)) != 0 {
break 'l_L_112;
} else {
}
t_109 = v_105[__nm_ix(t_110)].clone();
t_113 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k630f2575();
t_114 = __nm_bdec(t_108.f_1.clone());
t_115 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k074dd6e3();
t_116 = __nm_cat(t_114, &*{t_115});
t_117 = __nm_cat(t_113, &*{t_116});
x_118 = __nm_cat(a2.clone(), &*{t_117});
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
t_119 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d();
r_130 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_108.f_0, x_118, t_119);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_120 = __f0;
t_121 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d();
r_130 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_108.f_0, x_118, t_121);
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_122 = __f0;
t_123 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d();
r_130 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_108.f_0, x_118, t_123);
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_124 = __f0;
t_125 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d();
r_130 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_108.f_0, x_118, t_125);
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_126 = __f0;
t_127 = Big::S(0i64);
r_130 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_108.f_0, v_126, x_118, t_127);
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_128 = __f0;
t_129 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d();
r_130 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_108.f_0, x_118, t_129);
}
_ => {
__nm_trap();
}
}
}
t_131 = Big::S(1i64);
t_132 = __nm_badd(t_108.f_1, t_131);
t_108 = Tstd_Tuple2_0828bfdf { f_0: r_130, f_1: t_132 };
t_110 = (t_110).wrapping_add(1u64);
}
r_133 = t_108.f_0;
}
_ => {
__nm_trap();
}
}
}
r_175 = r_133;
} else {
t_134 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0064a324();
t_135 = __nm_seq(&*{v_20.clone()}, &*{t_134});
if (t_135) != 0 {
t_136 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c();
x_137 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_136, a2.clone());
t_138 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k88f9e37e();
t_139 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_137, v_9.clone(), t_138, a2.clone());
{ let __nm_s = t_139.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_146 = t_139.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_140 = __f0;
t_142 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_Walk_block_bdf8931a_u_l_141(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_143 = k_std_str_all_chars_2cab6ee1_u(v_140, t_142);
if (t_143) != 0 {
r_145 = t_139.f_1;
} else {
t_144 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k25591b3e();
r_145 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_139.f_1, a2.clone(), t_144);
}
r_146 = r_145;
}
_ => {
__nm_trap();
}
}
}
x_147 = r_146;
t_148 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k74c60141();
t_149 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_147, v_9, t_148, a2);
r_174 = t_149.f_1;
} else {
t_150 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k91fb3726();
t_151 = __nm_seq(&*{v_20.clone()}, &*{t_150});
if (t_151) != 0 {
t_152 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd();
x_153 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_152, a2.clone());
t_154 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke329aa87();
t_155 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_153, v_9.clone(), t_154, a2.clone());
{ let __nm_s = t_155.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_160 = t_155.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_156 = __f0;
t_157 = k_strata_kernel_blocks_allowed_media_path_b879fa41(v_156);
if (t_157) != 0 {
r_159 = t_155.f_1;
} else {
t_158 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_kae8bb7a0();
r_159 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_155.f_1, a2.clone(), t_158);
}
r_160 = r_159;
}
_ => {
__nm_trap();
}
}
}
x_161 = r_160;
t_162 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2b4b7a23();
t_163 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_161, v_9.clone(), t_162, a2.clone());
t_164 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6b72d4a3();
t_165 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(t_163.f_1, v_9, t_164, a2);
r_173 = t_165.f_1;
} else {
t_166 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k1d0d852e();
t_167 = __nm_seq(&*{v_20.clone()}, &*{t_166});
if (t_167) != 0 {
t_168 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5();
r_172 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9, t_168, a2);
} else {
t_169 = k_strata_kernel_debug_str_366768f8(v_20);
t_170 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0c6d786a();
t_171 = __nm_cat(t_169, &*{t_170});
r_172 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_171);
}
r_173 = r_172;
}
r_174 = r_173;
}
r_175 = r_174;
}
r_176 = r_175;
}
r_177 = r_176;
}
r_178 = r_177;
}
r_183 = r_178;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_179 = __f0;
t_180 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541();
r_183 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_180);
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_181 = __f0;
t_182 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541();
r_183 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_182);
}
_ => {
__nm_trap();
}
}
}
r_184 = r_183;
}
_ => {
__nm_trap();
}
}
}
r_185 = r_184;
}
_ => {
__nm_trap();
}
}
}
return r_185;
}

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0064a324__nm_init() -> Arc<String> {
return Arc::new(String::from("code"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0064a324() -> Arc<String> { __nm_konst(12907782511305456905u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0064a324", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0064a324__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("inlines")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e() -> Arc<Vec<Arc<String>>> { __nm_konst(8807567298110512239u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k074dd6e3__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k074dd6e3() -> Arc<String> { __nm_konst(8978386988304395549u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k074dd6e3", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k074dd6e3__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0c6d786a__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a block type"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0c6d786a() -> Arc<String> { __nm_konst(4375168044149772626u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0c6d786a", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0c6d786a__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c__nm_init() -> Arc<String> {
return Arc::new(String::from("is not an object"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c() -> Arc<String> { __nm_konst(14831160072015528309u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k0e534e7c__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k18b8c7d7__nm_init() -> Arc<String> {
return Arc::new(String::from(".blocks"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k18b8c7d7() -> Arc<String> { __nm_konst(7693580452642822196u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k18b8c7d7", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k18b8c7d7__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k1d0d852e__nm_init() -> Arc<String> {
return Arc::new(String::from("rule"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k1d0d852e() -> Arc<String> { __nm_konst(6827404279894817548u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k1d0d852e", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k1d0d852e__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k25591b3e__nm_init() -> Arc<String> {
return Arc::new(String::from("lang has a character that is not a letter or a digit"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k25591b3e() -> Arc<String> { __nm_konst(3349121409654419677u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k25591b3e", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k25591b3e__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k27ff5303__nm_init() -> Arc<String> {
return Arc::new(String::from("paragraph"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k27ff5303() -> Arc<String> { __nm_konst(6599571302140117563u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k27ff5303", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k27ff5303__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("ordered")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("items")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27() -> Arc<Vec<Arc<String>>> { __nm_konst(13577666166532748617u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2b4b7a23__nm_init() -> Arc<String> {
return Arc::new(String::from("alt"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2b4b7a23() -> Arc<String> { __nm_konst(13715030317205066978u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2b4b7a23", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2b4b7a23__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("blocks")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb() -> Arc<Vec<Arc<String>>> { __nm_konst(14594972777453175625u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f5b194d__nm_init() -> Arc<String> {
return Arc::new(String::from("ordered"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f5b194d() -> Arc<String> { __nm_konst(9328433750298059277u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f5b194d", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f5b194d__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k35bffb36__nm_init() -> Arc<String> {
return Arc::new(String::from("2"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k35bffb36() -> Arc<String> { __nm_konst(10685077514934337141u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k35bffb36", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k35bffb36__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541__nm_init() -> Arc<String> {
return Arc::new(String::from("has no type"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541() -> Arc<String> { __nm_konst(7840001174910246713u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k39343541__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k3e975056__nm_init() -> Arc<String> {
return Arc::new(String::from("list"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k3e975056() -> Arc<String> { __nm_konst(15401820825148273147u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k3e975056", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k3e975056__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k592a5ff0__nm_init() -> Arc<String> {
return Arc::new(String::from("inlines"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k592a5ff0() -> Arc<String> { __nm_konst(9801297292722696346u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k592a5ff0", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k592a5ff0__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("lang")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("text")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c() -> Arc<Vec<Arc<String>>> { __nm_konst(7650992951749650918u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k630f2575__nm_init() -> Arc<String> {
return Arc::new(String::from(".items["));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k630f2575() -> Arc<String> { __nm_konst(12852407389042237171u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k630f2575", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k630f2575__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("src")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("alt")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_3; let __v = Arc::new(String::from("caption")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd() -> Arc<Vec<Arc<String>>> { __nm_konst(15217547790937676860u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k673fddb4__nm_init() -> Arc<String> {
return Arc::new(String::from(" deep"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k673fddb4() -> Arc<String> { __nm_konst(17792035019996033225u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k673fddb4", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k673fddb4__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6b72d4a3__nm_init() -> Arc<String> {
return Arc::new(String::from("caption"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6b72d4a3() -> Arc<String> { __nm_konst(13449514266131045110u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6b72d4a3", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6b72d4a3__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c21cefd__nm_init() -> Arc<String> {
return Arc::new(String::from("level"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c21cefd() -> Arc<String> { __nm_konst(14875891260999156644u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c21cefd", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c21cefd__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("level")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("inlines")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89() -> Arc<Vec<Arc<String>>> { __nm_konst(8890430893731872558u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k72f4892c__nm_init() -> Arc<String> {
return Arc::new(String::from("type"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k72f4892c() -> Arc<String> { __nm_konst(16149355417662430423u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k72f4892c", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k72f4892c__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k74c60141__nm_init() -> Arc<String> {
return Arc::new(String::from("text"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k74c60141() -> Arc<String> { __nm_konst(14238298464510567354u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k74c60141", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k74c60141__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k88f9e37e__nm_init() -> Arc<String> {
return Arc::new(String::from("lang"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k88f9e37e() -> Arc<String> { __nm_konst(845004603570599618u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k88f9e37e", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k88f9e37e__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k91fb3726__nm_init() -> Arc<String> {
return Arc::new(String::from("figure"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k91fb3726() -> Arc<String> { __nm_konst(15767894981067140486u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k91fb3726", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k91fb3726__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d__nm_init() -> Arc<String> {
return Arc::new(String::from("an item is not a list of inlines"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d() -> Arc<String> { __nm_konst(7075420617337517699u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d", k_strata_kernel_blocks_Walk_block_bdf8931a_u_k98b0f82d__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kab53a34f__nm_init() -> Arc<String> {
return Arc::new(String::from("quote"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kab53a34f() -> Arc<String> { __nm_konst(7522667005843555250u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kab53a34f", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kab53a34f__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kae8bb7a0__nm_init() -> Arc<String> {
return Arc::new(String::from("src is not a path under /media/"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kae8bb7a0() -> Arc<String> { __nm_konst(5155237637521316347u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kae8bb7a0", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kae8bb7a0__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb3c4d3ba__nm_init() -> Arc<String> {
return Arc::new(String::from("blocks"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb3c4d3ba() -> Arc<String> { __nm_konst(17659127259611279295u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb3c4d3ba", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb3c4d3ba__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb40ae3eb__nm_init() -> Arc<String> {
return Arc::new(String::from("the level of a heading is 2, 3 or 4"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb40ae3eb() -> Arc<String> { __nm_konst(12267756765967910062u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb40ae3eb", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kb40ae3eb__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kbb020851__nm_init() -> Arc<String> {
return Arc::new(String::from("quotes nest more than "));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kbb020851() -> Arc<String> { __nm_konst(1877737558270759513u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kbb020851", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kbb020851__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kca140fca__nm_init() -> Arc<String> {
return Arc::new(String::from("4"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kca140fca() -> Arc<String> { __nm_konst(6253562652000519074u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kca140fca", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kca140fca__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke02bd1ca__nm_init() -> Arc<String> {
return Arc::new(String::from("ordered is not true or false"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke02bd1ca() -> Arc<String> { __nm_konst(285497188913907835u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke02bd1ca", k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke02bd1ca__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke329aa87__nm_init() -> Arc<String> {
return Arc::new(String::from("src"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke329aa87() -> Arc<String> { __nm_konst(7241123982739003559u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke329aa87", k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke329aa87__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5() -> Arc<Vec<Arc<String>>> { __nm_konst(2180189774405626220u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5", k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kec3385bd__nm_init() -> Arc<String> {
return Arc::new(String::from("3"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kec3385bd() -> Arc<String> { __nm_konst(6140645441740553764u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kec3385bd", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kec3385bd__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kef2ce339__nm_init() -> Arc<String> {
return Arc::new(String::from("items"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kef2ce339() -> Arc<String> { __nm_konst(18426943017090263589u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kef2ce339", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kef2ce339__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfcb60d41__nm_init() -> Arc<String> {
return Arc::new(String::from("heading"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfcb60d41() -> Arc<String> { __nm_konst(11467309867809010780u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfcb60d41", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfcb60d41__nm_init) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfd64d58f__nm_init() -> Arc<String> {
return Arc::new(String::from(".inlines"));
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfd64d58f() -> Arc<String> { __nm_konst(9999260224431560917u64, "k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfd64d58f", k_strata_kernel_blocks_Walk_block_bdf8931a_u_kfd64d58f__nm_init) }

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_l_141(mut a0: u32) -> u8 {
return k_std_char_is_ascii_alnum_1395ebdd(a0);
}

pub fn k_strata_kernel_blocks_Walk_blocks_df8edcae_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<Vec<Tstrata_types_Json>>, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Big = Big::default();
let mut t_1: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_2: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: Tstd_Tuple2_aaaa6434 = Tstd_Tuple2_aaaa6434::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_16: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = Tstd_Tuple2_0828bfdf { f_0: a0, f_1: t_0 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.blocks.Walk.blocks");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
t_7 = t_2.f_0.f_2.clone();
if (t_7) != 0 {
r_16 = t_2.f_0;
} else {
t_8 = k_strata_kernel_blocks_Walk_count_522e591e_u(t_2.f_0, a2.clone());
if (t_8.f_0) != 0 {
t_9 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k2fedeed9();
t_10 = __nm_bdec(t_2.f_1.clone());
t_11 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k12af6dfa();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = __nm_cat(t_9, &*{t_12});
t_14 = __nm_cat(a2.clone(), &*{t_13});
r_15 = k_strata_kernel_blocks_Walk_block_bdf8931a_u(t_8.f_1, t_3, t_14, a3.clone());
} else {
r_15 = t_8.f_1;
}
r_16 = r_15;
}
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_2.f_1, t_17);
t_2 = Tstd_Tuple2_0828bfdf { f_0: r_16, f_1: t_18 };
t_4 = (t_4).wrapping_add(1u64);
}
return t_2.f_0;
}

fn k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k12af6dfa__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k12af6dfa() -> Arc<String> { __nm_konst(14607774776917109705u64, "k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k12af6dfa", k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k12af6dfa__nm_init) }

fn k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k2fedeed9__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k2fedeed9() -> Arc<String> { __nm_konst(2858373380796181893u64, "k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k2fedeed9", k_strata_kernel_blocks_Walk_blocks_df8edcae_u_k2fedeed9__nm_init) }

pub fn k_strata_kernel_blocks_Walk_count_522e591e_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<String>) -> Tstd_Tuple2_aaaa6434 {
let mut t_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_5: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Big = Big::default();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_13: Tstd_Tuple2_aaaa6434 = Tstd_Tuple2_aaaa6434::__nm_zero();
let mut t_14: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_15: Tstd_Tuple2_aaaa6434 = Tstd_Tuple2_aaaa6434::__nm_zero();
t_0 = Big::S(1i64);
x_1 = __nm_badd(a0.f_1, t_0);
t_2 = k_strata_kernel_blocks_MAX_NODES_e499c4f3(0u8);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
if (a0.f_2.clone()) != 0 {
t_4 = Tstrata_kernel_blocks_Walk { f_0: a0.f_0, f_1: x_1, f_2: a0.f_2 };
r_13 = Tstd_Tuple2_aaaa6434 { f_0: 0u8, f_1: t_4 };
} else {
t_5 = Tstrata_kernel_blocks_Walk { f_0: a0.f_0, f_1: x_1, f_2: 1u8 };
t_6 = k_strata_kernel_blocks_Walk_count_522e591e_u_k284bcab1();
t_7 = k_strata_kernel_blocks_MAX_NODES_e499c4f3(0u8);
t_8 = __nm_bdec(t_7);
t_9 = k_strata_kernel_blocks_Walk_count_522e591e_u_k450ff704();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = __nm_cat(t_6, &*{t_10});
t_12 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_5, a1, t_11);
r_13 = Tstd_Tuple2_aaaa6434 { f_0: 0u8, f_1: t_12 };
}
r_15 = r_13;
} else {
t_14 = Tstrata_kernel_blocks_Walk { f_0: a0.f_0, f_1: x_1, f_2: a0.f_2 };
r_15 = Tstd_Tuple2_aaaa6434 { f_0: 1u8, f_1: t_14 };
}
return r_15;
}

fn k_strata_kernel_blocks_Walk_count_522e591e_u_k284bcab1__nm_init() -> Arc<String> {
return Arc::new(String::from("the body holds more than "));
}

pub fn k_strata_kernel_blocks_Walk_count_522e591e_u_k284bcab1() -> Arc<String> { __nm_konst(4833725800894020615u64, "k_strata_kernel_blocks_Walk_count_522e591e_u_k284bcab1", k_strata_kernel_blocks_Walk_count_522e591e_u_k284bcab1__nm_init) }

fn k_strata_kernel_blocks_Walk_count_522e591e_u_k450ff704__nm_init() -> Arc<String> {
return Arc::new(String::from(" nodes"));
}

pub fn k_strata_kernel_blocks_Walk_count_522e591e_u_k450ff704() -> Arc<String> { __nm_konst(3860983774794214692u64, "k_strata_kernel_blocks_Walk_count_522e591e_u_k450ff704", k_strata_kernel_blocks_Walk_count_522e591e_u_k450ff704__nm_init) }

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstrata_types_Json, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut v_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut v_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut v_7: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut v_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut v_16: u8 = 0u8;
let mut t_17: Arc<String> = Arc::new(String::new());
let mut v_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut v_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: u8 = 0u8;
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_27: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: u8 = 0u8;
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: u8 = 0u8;
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: u8 = 0u8;
let mut t_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_42: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_43: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: u8 = 0u8;
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut v_48: Arc<String> = Arc::new(String::new());
let mut t_49: u8 = 0u8;
let mut t_50: Arc<String> = Arc::new(String::new());
let mut r_51: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_52: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_53: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_54: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_55: Big = Big::default();
let mut t_56: u8 = 0u8;
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Big = Big::default();
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut v_65: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut r_70: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_71: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: u8 = 0u8;
let mut t_74: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_75: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut v_78: Arc<String> = Arc::new(String::new());
let mut t_79: u8 = 0u8;
let mut t_80: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_81: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_82: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_83: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_84: Big = Big::default();
let mut t_85: u8 = 0u8;
let mut t_86: Arc<String> = Arc::new(String::new());
let mut r_87: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_88: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: u8 = 0u8;
let mut t_91: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_92: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_97: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut v_98: Arc<String> = Arc::new(String::new());
let mut x_99: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut t_100: Arc<String> = Arc::new(String::new());
let mut v_101: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut r_102: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_103: Tstd_Tuple2_9e2e33cb = Tstd_Tuple2_9e2e33cb::__nm_zero();
let mut v_104: Arc<String> = Arc::new(String::new());
let mut t_105: u8 = 0u8;
let mut v_106: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut t_107: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_108: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_109: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut t_110: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_111: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut t_112: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_113: Big = Big::default();
let mut t_114: u8 = 0u8;
let mut x_115: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_116: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut t_117: u8 = 0u8;
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut r_130: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_131: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_132: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_133: Arc<String> = Arc::new(String::new());
let mut r_134: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_135: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut r_139: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_140: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_141: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_142: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_143: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut v_145: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_146: Arc<String> = Arc::new(String::new());
let mut r_147: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_148: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_149: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
t_0 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516();
r_149 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_0);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516();
r_149 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_2);
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516();
r_149 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_4);
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516();
r_149 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_6);
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_7 = __f0;
t_8 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516();
r_149 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_8);
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_blocks_Walk_inline_803234a3_u_ka06c90e9();
t_12 = k_std_map_get_a108ffd7_u(t_10, v_9.clone(), t_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
t_13 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79();
r_148 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_13);
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_14 = __f0;
{ let __nm_s = v_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
t_15 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79();
r_147 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_15);
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_16 = __f0;
t_17 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79();
r_147 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_17);
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_18 = __f0;
t_19 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79();
r_147 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_19);
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_20 = __f0;
t_21 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k73fdc859();
t_22 = __nm_seq(&*{v_20.clone()}, &*{t_21});
t_23 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k260084a2();
t_24 = __nm_seq(&*{v_20.clone()}, &*{t_23});
t_25 = ((t_22) | (t_24));
if (t_25) != 0 {
t_26 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b();
x_27 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_26, a2.clone());
t_28 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k73fdc859();
t_29 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_27, v_9, t_28, a2);
r_142 = t_29.f_1;
} else {
t_30 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8f7cf309();
t_31 = __nm_seq(&*{v_20.clone()}, &*{t_30});
t_32 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k33250cc8();
t_33 = __nm_seq(&*{v_20.clone()}, &*{t_32});
t_34 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a();
t_35 = __nm_seq(&*{v_20.clone()}, &*{t_34});
t_36 = ((t_33) | (t_35));
t_37 = ((t_31) | (t_36));
if (t_37) != 0 {
t_38 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a();
t_39 = __nm_seq(&*{v_20.clone()}, &*{t_38});
if (t_39) != 0 {
t_40 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047();
r_42 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_40, a2.clone());
} else {
t_41 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824();
r_42 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_41, a2.clone());
}
x_43 = r_42;
t_44 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a();
t_45 = __nm_seq(&*{v_20}, &*{t_44});
if (t_45) != 0 {
t_46 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8985e3e8();
t_47 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_43, v_9.clone(), t_46, a2.clone());
{ let __nm_s = t_47.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_52 = t_47.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_48 = __f0;
t_49 = k_strata_kernel_blocks_allowed_href_4ab67ea3(v_48);
if (t_49) != 0 {
r_51 = t_47.f_1;
} else {
t_50 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kff6817a4();
r_51 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_47.f_1, a2.clone(), t_50);
}
r_52 = r_51;
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
} else {
r_53 = x_43;
}
x_54 = r_53;
t_55 = k_strata_kernel_blocks_MAX_INLINE_DEPTH_b9715c84(0u8);
t_56 = __nm_ble(t_55, a3.clone());
if (t_56) != 0 {
t_57 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k81b06abd();
t_58 = k_strata_kernel_blocks_MAX_INLINE_DEPTH_b9715c84(0u8);
t_59 = __nm_bdec(t_58);
t_60 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kfa94a6c5();
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = __nm_cat(t_57, &*{t_61});
r_71 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_54, a2, t_62);
} else {
t_63 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kc1ebed7b();
t_64 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_54, v_9, t_63, a2.clone());
{ let __nm_s = t_64.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_70 = t_64.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_65 = __f0;
t_66 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kf95d92cb();
t_67 = __nm_cat(a2, &*{t_66});
t_68 = Big::S(1i64);
t_69 = __nm_badd(a3, t_68);
r_70 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_64.f_1, v_65, t_67, t_69);
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
r_141 = r_71;
} else {
t_72 = k_strata_kernel_blocks_Walk_inline_803234a3_u_ke815383b();
t_73 = __nm_seq(&*{v_20.clone()}, &*{t_72});
if (t_73) != 0 {
t_74 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1();
x_75 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_74, a2.clone());
t_76 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kd9a8a022();
t_77 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_75, v_9, t_76, a2.clone());
{ let __nm_s = t_77.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_88 = t_77.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_78 = __f0;
t_79 = k_strata_kernel_blocks_is_name_8ec86330(v_78.clone());
if (t_79) != 0 {
t_80 = t_77.f_1.f_0.clone();
t_81 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_82 = k_std_set_insert_9d1a40e7_u(t_81, t_80.f_1, v_78);
t_83 = Tstrata_kernel_blocks_Analysis { f_0: t_80.f_0, f_1: t_82, f_2: t_80.f_2 };
t_84 = t_77.f_1.f_1.clone();
t_85 = t_77.f_1.f_2;
r_87 = Tstrata_kernel_blocks_Walk { f_0: t_83, f_1: t_84, f_2: t_85 };
} else {
t_86 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k858b672e();
r_87 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_77.f_1, a2, t_86);
}
r_88 = r_87;
}
_ => {
__nm_trap();
}
}
}
r_140 = r_88;
} else {
t_89 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k12812002();
t_90 = __nm_seq(&*{v_20.clone()}, &*{t_89});
if (t_90) != 0 {
t_91 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b();
x_92 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_9.clone(), t_91, a2.clone());
t_93 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kd9a8a022();
t_94 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_92, v_9.clone(), t_93, a2.clone());
t_95 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k1aa2a9d4();
t_96 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(t_94.f_1, v_9, t_95, a2.clone());
{ let __nm_s = t_96.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_97 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kc5a00387();
r_103 = Tstd_Tuple2_9e2e33cb { f_0: t_97, f_1: t_96.f_1 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_98 = __f0;
x_99 = k_strata_kernel_blocks_ValueType_parse_8ea9a138(v_98);
{ let __nm_s = x_99.clone();
match &*__nm_s.v {
__nm_Tstd_Option_19c89ba9::C0 => {
t_100 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kdd580a5b();
r_102 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_96.f_1, a2.clone(), t_100);
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
v_101 = __f0.clone();
r_102 = t_96.f_1;
}
_ => {
__nm_trap();
}
}
}
r_103 = Tstd_Tuple2_9e2e33cb { f_0: x_99, f_1: r_102 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = t_94.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_135 = r_103.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_104 = __f0;
t_105 = k_strata_kernel_blocks_is_name_8ec86330(v_104.clone());
if (t_105) != 0 {
{ let __nm_s = r_103.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19c89ba9::C0 => {
r_132 = r_103.f_1;
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
v_106 = __f0;
t_107 = r_103.f_1.f_0.clone();
t_108 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_109 = k_std_map_get_16f2f139_u(t_108, t_107.f_2.clone(), v_104.clone());
t_110 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_111 = k_std_map_insert_04ec931b_u(t_110, t_107.f_2, v_104.clone(), v_106.clone());
t_112 = Tstrata_kernel_blocks_Analysis { f_0: t_107.f_0, f_1: t_107.f_1, f_2: x_111 };
t_113 = r_103.f_1.f_1.clone();
t_114 = r_103.f_1.f_2;
x_115 = Tstrata_kernel_blocks_Walk { f_0: t_112, f_1: t_113, f_2: t_114 };
{ let __nm_s = x_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19c89ba9::C0 => {
r_131 = x_115;
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
v_116 = __f0;
t_117 = k_strata_kernel_blocks_ValueType_eq_96df0bed_u(v_116.clone(), v_106.clone());
if (t_117) != 0 {
r_130 = x_115;
} else {
t_118 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k0016e5da();
t_119 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k31199608();
t_120 = k_strata_kernel_blocks_ValueType_as_str_72618c32(v_106);
t_121 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8eee6ff2();
t_122 = k_strata_kernel_blocks_ValueType_as_str_72618c32(v_116);
t_123 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k9775fb78();
t_124 = __nm_cat(t_122, &*{t_123});
t_125 = __nm_cat(t_121, &*{t_124});
t_126 = __nm_cat(t_120, &*{t_125});
t_127 = __nm_cat(t_119, &*{t_126});
t_128 = __nm_cat(v_104, &*{t_127});
t_129 = __nm_cat(t_118, &*{t_128});
r_130 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_115, a2, t_129);
}
r_131 = r_130;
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
r_134 = r_132;
} else {
t_133 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k260ffaf8();
r_134 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(r_103.f_1, a2, t_133);
}
r_135 = r_134;
}
_ => {
__nm_trap();
}
}
}
r_139 = r_135;
} else {
t_136 = k_strata_kernel_debug_str_366768f8(v_20);
t_137 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kef6e696d();
t_138 = __nm_cat(t_136, &*{t_137});
r_139 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_138);
}
r_140 = r_139;
}
r_141 = r_140;
}
r_142 = r_141;
}
r_147 = r_142;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_143 = __f0;
t_144 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79();
r_147 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_144);
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_145 = __f0;
t_146 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79();
r_147 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_146);
}
_ => {
__nm_trap();
}
}
}
r_148 = r_147;
}
_ => {
__nm_trap();
}
}
}
r_149 = r_148;
}
_ => {
__nm_trap();
}
}
}
return r_149;
}

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k0016e5da__nm_init() -> Arc<String> {
return Arc::new(String::from("the value "));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k0016e5da() -> Arc<String> { __nm_konst(443992606647949290u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k0016e5da", k_strata_kernel_blocks_Walk_inline_803234a3_u_k0016e5da__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516__nm_init() -> Arc<String> {
return Arc::new(String::from("is not an object"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516() -> Arc<String> { __nm_konst(9122454274369487410u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516", k_strata_kernel_blocks_Walk_inline_803234a3_u_k047fb516__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("text")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b() -> Arc<Vec<Arc<String>>> { __nm_konst(9956284173064190678u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b", k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k12812002__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k12812002() -> Arc<String> { __nm_konst(14646150565657293766u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k12812002", k_strata_kernel_blocks_Walk_inline_803234a3_u_k12812002__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("children")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824() -> Arc<Vec<Arc<String>>> { __nm_konst(5481478892936197784u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824", k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k1aa2a9d4__nm_init() -> Arc<String> {
return Arc::new(String::from("value_type"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k1aa2a9d4() -> Arc<String> { __nm_konst(1759862964937149686u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k1aa2a9d4", k_strata_kernel_blocks_Walk_inline_803234a3_u_k1aa2a9d4__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k260084a2__nm_init() -> Arc<String> {
return Arc::new(String::from("code"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k260084a2() -> Arc<String> { __nm_konst(13135772024091573246u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k260084a2", k_strata_kernel_blocks_Walk_inline_803234a3_u_k260084a2__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k260ffaf8__nm_init() -> Arc<String> {
return Arc::new(String::from("the name of a value is lower-case letters, digits and underscores, beginning with a letter"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k260ffaf8() -> Arc<String> { __nm_konst(3839390378663654335u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k260ffaf8", k_strata_kernel_blocks_Walk_inline_803234a3_u_k260ffaf8__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k31199608__nm_init() -> Arc<String> {
return Arc::new(String::from(" is placed as "));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k31199608() -> Arc<String> { __nm_konst(11878483727341436143u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k31199608", k_strata_kernel_blocks_Walk_inline_803234a3_u_k31199608__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k33250cc8__nm_init() -> Arc<String> {
return Arc::new(String::from("strong"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k33250cc8() -> Arc<String> { __nm_konst(7411779776333296267u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k33250cc8", k_strata_kernel_blocks_Walk_inline_803234a3_u_k33250cc8__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("href")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("children")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047() -> Arc<Vec<Arc<String>>> { __nm_konst(14952285224284770810u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047", k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("name")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("value_type")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b() -> Arc<Vec<Arc<String>>> { __nm_konst(8137741322516312375u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b", k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a__nm_init() -> Arc<String> {
return Arc::new(String::from("link"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a() -> Arc<String> { __nm_konst(4294381418252095769u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a", k_strata_kernel_blocks_Walk_inline_803234a3_u_k45a51a9a__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k73fdc859__nm_init() -> Arc<String> {
return Arc::new(String::from("text"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k73fdc859() -> Arc<String> { __nm_konst(9872892335217357548u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k73fdc859", k_strata_kernel_blocks_Walk_inline_803234a3_u_k73fdc859__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k81b06abd__nm_init() -> Arc<String> {
return Arc::new(String::from("inline elements nest more than "));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k81b06abd() -> Arc<String> { __nm_konst(12217847007957560146u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k81b06abd", k_strata_kernel_blocks_Walk_inline_803234a3_u_k81b06abd__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k858b672e__nm_init() -> Arc<String> {
return Arc::new(String::from("the name of a token is lower-case letters, digits and underscores, beginning with a letter"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k858b672e() -> Arc<String> { __nm_konst(18341706533313638625u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k858b672e", k_strata_kernel_blocks_Walk_inline_803234a3_u_k858b672e__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8985e3e8__nm_init() -> Arc<String> {
return Arc::new(String::from("href"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8985e3e8() -> Arc<String> { __nm_konst(15812316226862091604u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k8985e3e8", k_strata_kernel_blocks_Walk_inline_803234a3_u_k8985e3e8__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79__nm_init() -> Arc<String> {
return Arc::new(String::from("has no type"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79() -> Arc<String> { __nm_konst(12216108084437926489u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79", k_strata_kernel_blocks_Walk_inline_803234a3_u_k8a0c3f79__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8eee6ff2__nm_init() -> Arc<String> {
return Arc::new(String::from(" here and as "));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8eee6ff2() -> Arc<String> { __nm_konst(14638226231716469547u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k8eee6ff2", k_strata_kernel_blocks_Walk_inline_803234a3_u_k8eee6ff2__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8f7cf309__nm_init() -> Arc<String> {
return Arc::new(String::from("em"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k8f7cf309() -> Arc<String> { __nm_konst(15938741810581185923u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k8f7cf309", k_strata_kernel_blocks_Walk_inline_803234a3_u_k8f7cf309__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k9775fb78__nm_init() -> Arc<String> {
return Arc::new(String::from(" before"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k9775fb78() -> Arc<String> { __nm_konst(7347067996831337861u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_k9775fb78", k_strata_kernel_blocks_Walk_inline_803234a3_u_k9775fb78__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_ka06c90e9__nm_init() -> Arc<String> {
return Arc::new(String::from("type"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_ka06c90e9() -> Arc<String> { __nm_konst(14856807383613815141u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_ka06c90e9", k_strata_kernel_blocks_Walk_inline_803234a3_u_ka06c90e9__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("type")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("name")); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1() -> Arc<Vec<Arc<String>>> { __nm_konst(1952968245926358537u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1", k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kc1ebed7b__nm_init() -> Arc<String> {
return Arc::new(String::from("children"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kc1ebed7b() -> Arc<String> { __nm_konst(3781404254506061926u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kc1ebed7b", k_strata_kernel_blocks_Walk_inline_803234a3_u_kc1ebed7b__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kc5a00387__nm_init() -> Tstd_Option_19c89ba9 {
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kc5a00387() -> Tstd_Option_19c89ba9 { __nm_konst(15626296802620860609u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kc5a00387", k_strata_kernel_blocks_Walk_inline_803234a3_u_kc5a00387__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kd9a8a022__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kd9a8a022() -> Arc<String> { __nm_konst(14254331472318555217u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kd9a8a022", k_strata_kernel_blocks_Walk_inline_803234a3_u_kd9a8a022__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kdd580a5b__nm_init() -> Arc<String> {
return Arc::new(String::from("value_type is str, int, bool or time"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kdd580a5b() -> Arc<String> { __nm_konst(5897438109008810225u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kdd580a5b", k_strata_kernel_blocks_Walk_inline_803234a3_u_kdd580a5b__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_ke815383b__nm_init() -> Arc<String> {
return Arc::new(String::from("token"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_ke815383b() -> Arc<String> { __nm_konst(9351050367095999914u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_ke815383b", k_strata_kernel_blocks_Walk_inline_803234a3_u_ke815383b__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kef6e696d__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an inline type"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kef6e696d() -> Arc<String> { __nm_konst(3941868157278270058u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kef6e696d", k_strata_kernel_blocks_Walk_inline_803234a3_u_kef6e696d__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kf95d92cb__nm_init() -> Arc<String> {
return Arc::new(String::from(".children"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kf95d92cb() -> Arc<String> { __nm_konst(9909833317287973922u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kf95d92cb", k_strata_kernel_blocks_Walk_inline_803234a3_u_kf95d92cb__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kfa94a6c5__nm_init() -> Arc<String> {
return Arc::new(String::from(" deep"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kfa94a6c5() -> Arc<String> { __nm_konst(11620252885364539563u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kfa94a6c5", k_strata_kernel_blocks_Walk_inline_803234a3_u_kfa94a6c5__nm_init) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kff6817a4__nm_init() -> Arc<String> {
return Arc::new(String::from("a link carries a web (http, https) or mail (mailto) address, a path of the site or a fragment"));
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kff6817a4() -> Arc<String> { __nm_konst(6962626492525989968u64, "k_strata_kernel_blocks_Walk_inline_803234a3_u_kff6817a4", k_strata_kernel_blocks_Walk_inline_803234a3_u_kff6817a4__nm_init) }

pub fn k_strata_kernel_blocks_Walk_inlines_ea71072e_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<Vec<Tstrata_types_Json>>, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Big = Big::default();
let mut t_1: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_2: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: Tstd_Tuple2_aaaa6434 = Tstd_Tuple2_aaaa6434::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_16: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = Tstd_Tuple2_0828bfdf { f_0: a0, f_1: t_0 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.blocks.Walk.inlines");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
t_7 = t_2.f_0.f_2.clone();
if (t_7) != 0 {
r_16 = t_2.f_0;
} else {
t_8 = k_strata_kernel_blocks_Walk_count_522e591e_u(t_2.f_0, a2.clone());
if (t_8.f_0) != 0 {
t_9 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u_kee96b62c();
t_10 = __nm_bdec(t_2.f_1.clone());
t_11 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u_ke14f6914();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = __nm_cat(t_9, &*{t_12});
t_14 = __nm_cat(a2.clone(), &*{t_13});
r_15 = k_strata_kernel_blocks_Walk_inline_803234a3_u(t_8.f_1, t_3, t_14, a3.clone());
} else {
r_15 = t_8.f_1;
}
r_16 = r_15;
}
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_2.f_1, t_17);
t_2 = Tstd_Tuple2_0828bfdf { f_0: r_16, f_1: t_18 };
t_4 = (t_4).wrapping_add(1u64);
}
return t_2.f_0;
}

fn k_strata_kernel_blocks_Walk_inlines_ea71072e_u_ke14f6914__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_blocks_Walk_inlines_ea71072e_u_ke14f6914() -> Arc<String> { __nm_konst(14515835042720162051u64, "k_strata_kernel_blocks_Walk_inlines_ea71072e_u_ke14f6914", k_strata_kernel_blocks_Walk_inlines_ea71072e_u_ke14f6914__nm_init) }

fn k_strata_kernel_blocks_Walk_inlines_ea71072e_u_kee96b62c__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_kernel_blocks_Walk_inlines_ea71072e_u_kee96b62c() -> Arc<String> { __nm_konst(9142491416629479753u64, "k_strata_kernel_blocks_Walk_inlines_ea71072e_u_kee96b62c", k_strata_kernel_blocks_Walk_inlines_ea71072e_u_kee96b62c__nm_init) }

pub fn k_strata_kernel_blocks_Walk_list_1063085f_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstd_Tuple2_44eaf6ca {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut t_2: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_7: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_26: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_27: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut v_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_33: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut r_34: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_a108ffd7_u(t_0, a1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
t_2 = k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87();
t_3 = k_strata_kernel_blocks_Walk_list_1063085f_u_k686cfba2();
t_4 = __nm_cat(t_3, &*{a2});
t_5 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_4);
r_34 = Tstd_Tuple2_44eaf6ca { f_0: t_2, f_1: t_5 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_6 = __f0;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
t_7 = k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87();
t_8 = k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4();
t_9 = __nm_cat(a2, &*{t_8});
t_10 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_9);
r_33 = Tstd_Tuple2_44eaf6ca { f_0: t_7, f_1: t_10 };
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_11 = __f0;
t_12 = k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87();
t_13 = k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4();
t_14 = __nm_cat(a2, &*{t_13});
t_15 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_14);
r_33 = Tstd_Tuple2_44eaf6ca { f_0: t_12, f_1: t_15 };
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_16 = __f0;
t_17 = k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87();
t_18 = k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4();
t_19 = __nm_cat(a2, &*{t_18});
t_20 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_19);
r_33 = Tstd_Tuple2_44eaf6ca { f_0: t_17, f_1: t_20 };
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_21 = __f0;
t_22 = k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87();
t_23 = k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4();
t_24 = __nm_cat(a2, &*{t_23});
t_25 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_24);
r_33 = Tstd_Tuple2_44eaf6ca { f_0: t_22, f_1: t_25 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_26 = __f0;
t_27 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C1(v_26)) };
r_33 = Tstd_Tuple2_44eaf6ca { f_0: t_27, f_1: a0 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_28 = __f0;
t_29 = k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87();
t_30 = k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4();
t_31 = __nm_cat(a2, &*{t_30});
t_32 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_31);
r_33 = Tstd_Tuple2_44eaf6ca { f_0: t_29, f_1: t_32 };
}
_ => {
__nm_trap();
}
}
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

fn k_strata_kernel_blocks_Walk_list_1063085f_u_k686cfba2__nm_init() -> Arc<String> {
return Arc::new(String::from("has no "));
}

pub fn k_strata_kernel_blocks_Walk_list_1063085f_u_k686cfba2() -> Arc<String> { __nm_konst(14230290864621002751u64, "k_strata_kernel_blocks_Walk_list_1063085f_u_k686cfba2", k_strata_kernel_blocks_Walk_list_1063085f_u_k686cfba2__nm_init) }

fn k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a list"));
}

pub fn k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4() -> Arc<String> { __nm_konst(8725848898098685025u64, "k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4", k_strata_kernel_blocks_Walk_list_1063085f_u_ka2d2eed4__nm_init) }

fn k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87__nm_init() -> Tstd_Option_dd0b56c6 {
return Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
}

pub fn k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87() -> Tstd_Option_dd0b56c6 { __nm_konst(10948413805861064957u64, "k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87", k_strata_kernel_blocks_Walk_list_1063085f_u_kc360fc87__nm_init) }

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<Vec<Arc<String>>>, mut a3: Arc<String>) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_9: u8 = 0u8;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
t_0 = k_std_map_keys_8a6066dc(a1);
t_1 = a0;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.blocks.Walk.only");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_8 = { let __c0 = t_2.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_blocks_Walk_only_4e8a9c27_u_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_9 = k_std_array_any_2cbde623_u(t_8, a2.clone());
if (t_9) != 0 {
r_15 = t_1;
} else {
t_10 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u_k4cda0542();
t_11 = k_strata_kernel_debug_str_366768f8(t_2);
t_12 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u_kcc3c20f4();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_10, &*{t_13});
r_15 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_1, a3.clone(), t_14);
}
t_1 = r_15;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u_k4cda0542__nm_init() -> Arc<String> {
return Arc::new(String::from("has the member "));
}

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u_k4cda0542() -> Arc<String> { __nm_konst(1104812287001237158u64, "k_strata_kernel_blocks_Walk_only_4e8a9c27_u_k4cda0542", k_strata_kernel_blocks_Walk_only_4e8a9c27_u_k4cda0542__nm_init) }

fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u_kcc3c20f4__nm_init() -> Arc<String> {
return Arc::new(String::from(", which its type does not"));
}

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u_kcc3c20f4() -> Arc<String> { __nm_konst(9181070830317154136u64, "k_strata_kernel_blocks_Walk_only_4e8a9c27_u_kcc3c20f4", k_strata_kernel_blocks_Walk_only_4e8a9c27_u_kcc3c20f4__nm_init) }

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u_l_6(mut cp_7: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_7});
}

pub fn k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_12: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut t_13: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut r_14: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
t_0 = a0.f_0.f_0.clone();
t_1 = __nm_bofu(((({t_0}.len() as u64)) as u128));
t_2 = k_strata_kernel_blocks_MAX_PROBLEMS_8095407d(0u8);
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
t_4 = a0.f_0.f_0.clone();
t_5 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_kdb343a12();
t_6 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_k3d6ae5b4();
t_7 = __nm_cat(t_6, &*{a2});
t_8 = __nm_cat(a1, &*{t_7});
t_9 = __nm_cat(t_5, &*{t_8});
t_10 = { let mut __t = t_4; let __v = t_9; __nm_push("strata.kernel.blocks.Walk.problem", &mut __t, __v); __t };
t_11 = a0.f_0.f_1.clone();
t_12 = a0.f_0.f_2;
t_13 = Tstrata_kernel_blocks_Analysis { f_0: t_10, f_1: t_11, f_2: t_12 };
r_14 = Tstrata_kernel_blocks_Walk { f_0: t_13, f_1: a0.f_1, f_2: a0.f_2 };
} else {
r_14 = a0;
}
return r_14;
}

fn k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_k3d6ae5b4__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_k3d6ae5b4() -> Arc<String> { __nm_konst(11695377356761409525u64, "k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_k3d6ae5b4", k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_k3d6ae5b4__nm_init) }

fn k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_kdb343a12__nm_init() -> Arc<String> {
return Arc::new(String::from("at "));
}

pub fn k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_kdb343a12() -> Arc<String> { __nm_konst(166288410910129728u64, "k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_kdb343a12", k_strata_kernel_blocks_Walk_problem_c09ad4a7_u_kdb343a12__nm_init) }

pub fn k_strata_kernel_blocks_Walk_string_0ec854f2_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstd_Tuple2_4ed55efb {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_33: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut r_34: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_a108ffd7_u(t_0, a1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
t_2 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16();
t_3 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_kd665eecc();
t_4 = __nm_cat(t_3, &*{a2});
t_5 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_4);
r_34 = Tstd_Tuple2_4ed55efb { f_0: t_2, f_1: t_5 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_6 = __f0;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
t_7 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16();
t_8 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a();
t_9 = __nm_cat(a2, &*{t_8});
t_10 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_9);
r_33 = Tstd_Tuple2_4ed55efb { f_0: t_7, f_1: t_10 };
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_11 = __f0;
t_12 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16();
t_13 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a();
t_14 = __nm_cat(a2, &*{t_13});
t_15 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_14);
r_33 = Tstd_Tuple2_4ed55efb { f_0: t_12, f_1: t_15 };
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_16 = __f0;
t_17 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16();
t_18 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a();
t_19 = __nm_cat(a2, &*{t_18});
t_20 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_19);
r_33 = Tstd_Tuple2_4ed55efb { f_0: t_17, f_1: t_20 };
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_21 = __f0;
t_22 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_21)) };
r_33 = Tstd_Tuple2_4ed55efb { f_0: t_22, f_1: a0 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_23 = __f0;
t_24 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16();
t_25 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a();
t_26 = __nm_cat(a2, &*{t_25});
t_27 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_26);
r_33 = Tstd_Tuple2_4ed55efb { f_0: t_24, f_1: t_27 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_28 = __f0;
t_29 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16();
t_30 = k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a();
t_31 = __nm_cat(a2, &*{t_30});
t_32 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_31);
r_33 = Tstd_Tuple2_4ed55efb { f_0: t_29, f_1: t_32 };
}
_ => {
__nm_trap();
}
}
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

fn k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not text"));
}

pub fn k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a() -> Arc<String> { __nm_konst(173431532535227521u64, "k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a", k_strata_kernel_blocks_Walk_string_0ec854f2_u_k89c76c8a__nm_init) }

fn k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16() -> Tstd_Option_ac72a09a { __nm_konst(9152418426292083559u64, "k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16", k_strata_kernel_blocks_Walk_string_0ec854f2_u_k92efcd16__nm_init) }

fn k_strata_kernel_blocks_Walk_string_0ec854f2_u_kd665eecc__nm_init() -> Arc<String> {
return Arc::new(String::from("has no "));
}

pub fn k_strata_kernel_blocks_Walk_string_0ec854f2_u_kd665eecc() -> Arc<String> { __nm_konst(12383928561799377192u64, "k_strata_kernel_blocks_Walk_string_0ec854f2_u_kd665eecc", k_strata_kernel_blocks_Walk_string_0ec854f2_u_kd665eecc__nm_init) }

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3(mut a0: Arc<String>) -> u8 {
let mut x_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: u8 = 0u8;
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: u8 = 0u8;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: u8 = 0u8;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: u8 = 0u8;
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_22: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
x_0 = k_std_str_lower_ascii_e68674d5(a0.clone());
t_1 = k_strata_kernel_blocks_allowed_href_4ab67ea3_k8b1a5734();
t_2 = k_std_str_starts_with_27c40306_u(a0.clone(), t_1);
t_3 = k_strata_kernel_blocks_allowed_href_4ab67ea3_ke5c1b93a();
t_4 = k_std_str_starts_with_27c40306_u(a0.clone(), t_3);
t_5 = ((t_4) ^ (1u8));
t_6 = ((t_2) & (t_5));
t_7 = k_strata_kernel_blocks_allowed_href_4ab67ea3_k93e0ba4f();
t_8 = k_std_str_starts_with_27c40306_u(a0.clone(), t_7);
t_9 = k_strata_kernel_blocks_allowed_href_4ab67ea3_k86c43a3d();
t_10 = k_std_str_starts_with_27c40306_u(x_0.clone(), t_9);
t_11 = k_strata_kernel_blocks_allowed_href_4ab67ea3_k3a26938a();
t_12 = k_std_str_starts_with_27c40306_u(x_0.clone(), t_11);
t_13 = k_strata_kernel_blocks_allowed_href_4ab67ea3_k9d62714d();
t_14 = k_std_str_starts_with_27c40306_u(x_0, t_13);
t_15 = ((t_12) | (t_14));
t_16 = ((t_10) | (t_15));
t_17 = ((t_8) | (t_16));
t_18 = ((t_6) | (t_17));
t_22 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_allowed_href_4ab67ea3_l_19(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_23 = k_std_str_any_chars_0109a723_u(a0, t_22);
t_24 = ((t_23) ^ (1u8));
return ((t_18) & (t_24));
}

fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k3a26938a__nm_init() -> Arc<String> {
return Arc::new(String::from("http://"));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k3a26938a() -> Arc<String> { __nm_konst(6335148728426769220u64, "k_strata_kernel_blocks_allowed_href_4ab67ea3_k3a26938a", k_strata_kernel_blocks_allowed_href_4ab67ea3_k3a26938a__nm_init) }

fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k86c43a3d__nm_init() -> Arc<String> {
return Arc::new(String::from("https://"));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k86c43a3d() -> Arc<String> { __nm_konst(17034288005716884010u64, "k_strata_kernel_blocks_allowed_href_4ab67ea3_k86c43a3d", k_strata_kernel_blocks_allowed_href_4ab67ea3_k86c43a3d__nm_init) }

fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k8b1a5734__nm_init() -> Arc<String> {
return Arc::new(String::from("/"));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k8b1a5734() -> Arc<String> { __nm_konst(11068906231320601406u64, "k_strata_kernel_blocks_allowed_href_4ab67ea3_k8b1a5734", k_strata_kernel_blocks_allowed_href_4ab67ea3_k8b1a5734__nm_init) }

fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k93e0ba4f__nm_init() -> Arc<String> {
return Arc::new(String::from("#"));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k93e0ba4f() -> Arc<String> { __nm_konst(11262211497779956339u64, "k_strata_kernel_blocks_allowed_href_4ab67ea3_k93e0ba4f", k_strata_kernel_blocks_allowed_href_4ab67ea3_k93e0ba4f__nm_init) }

fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k9d62714d__nm_init() -> Arc<String> {
return Arc::new(String::from("mailto:"));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_k9d62714d() -> Arc<String> { __nm_konst(13060596573692465462u64, "k_strata_kernel_blocks_allowed_href_4ab67ea3_k9d62714d", k_strata_kernel_blocks_allowed_href_4ab67ea3_k9d62714d__nm_init) }

fn k_strata_kernel_blocks_allowed_href_4ab67ea3_ke5c1b93a__nm_init() -> Arc<String> {
return Arc::new(String::from("//"));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_ke5c1b93a() -> Arc<String> { __nm_konst(15788596310855251905u64, "k_strata_kernel_blocks_allowed_href_4ab67ea3_ke5c1b93a", k_strata_kernel_blocks_allowed_href_4ab67ea3_ke5c1b93a__nm_init) }

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_l_19(mut a0: u32) -> u8 {
let mut t_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
t_20 = k_std_char_is_control_b4631d9b(a0);
if (t_20) != 0 {
r_21 = 1u8;
} else {
r_21 = k_std_char_is_whitespace_b1bb973e(a0);
}
return r_21;
}

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_22: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
t_0 = k_strata_kernel_blocks_allowed_media_path_b879fa41_k10688200();
t_1 = k_std_str_starts_with_27c40306_u(a0.clone(), t_0);
t_2 = k_strata_kernel_blocks_allowed_media_path_b879fa41_kb2012f80();
t_3 = k_std_str_contains_d3ca5232_u(a0.clone(), t_2);
t_4 = ((t_3) ^ (1u8));
t_22 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_allowed_media_path_b879fa41_l_5(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_23 = k_std_str_all_chars_2cab6ee1_u(a0, t_22);
t_24 = ((t_4) & (t_23));
return ((t_1) & (t_24));
}

fn k_strata_kernel_blocks_allowed_media_path_b879fa41_k10688200__nm_init() -> Arc<String> {
return Arc::new(String::from("/media/"));
}

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41_k10688200() -> Arc<String> { __nm_konst(18291552935928743u64, "k_strata_kernel_blocks_allowed_media_path_b879fa41_k10688200", k_strata_kernel_blocks_allowed_media_path_b879fa41_k10688200__nm_init) }

fn k_strata_kernel_blocks_allowed_media_path_b879fa41_kb2012f80__nm_init() -> Arc<String> {
return Arc::new(String::from(".."));
}

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41_kb2012f80() -> Arc<String> { __nm_konst(18402982331312382600u64, "k_strata_kernel_blocks_allowed_media_path_b879fa41_kb2012f80", k_strata_kernel_blocks_allowed_media_path_b879fa41_kb2012f80__nm_init) }

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41_l_5(mut a0: u32) -> u8 {
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
t_6 = k_std_char_is_ascii_alnum_1395ebdd(a0);
if (t_6) != 0 {
r_21 = 1u8;
} else {
t_7 = k_std_char_code_b1b749bb(a0);
t_8 = Big::S(47i64);
t_9 = __nm_beq(t_7, t_8);
if (t_9) != 0 {
r_20 = 1u8;
} else {
t_10 = k_std_char_code_b1b749bb(a0);
t_11 = Big::S(45i64);
t_12 = __nm_beq(t_10, t_11);
if (t_12) != 0 {
r_19 = 1u8;
} else {
t_13 = k_std_char_code_b1b749bb(a0);
t_14 = Big::S(95i64);
t_15 = __nm_beq(t_13, t_14);
if (t_15) != 0 {
r_18 = 1u8;
} else {
t_16 = k_std_char_code_b1b749bb(a0);
t_17 = Big::S(46i64);
r_18 = __nm_beq(t_16, t_17);
}
r_19 = r_18;
}
r_20 = r_19;
}
r_21 = r_20;
}
return r_21;
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1(mut a0: Arc<String>) -> Tstrata_kernel_blocks_Analysis {
let mut x_0: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_1: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut x_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_5: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_6: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_7: Big = Big::default();
let mut x_8: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Big = Big::default();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_Result_9fb7268b = Tstrata_types_Result_9fb7268b::__nm_zero();
let mut v_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_21: u8 = 0u8;
let mut v_22: Arc<String> = Arc::new(String::new());
let mut v_23: Arc<String> = Arc::new(String::new());
let mut v_24: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Big = Big::default();
let mut t_27: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_29: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut v_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_34: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut r_35: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
x_0 = k_std_set_empty_f00da84b();
x_1 = k_std_map_empty_11ab1106();
x_2 = k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160();
t_3 = k_strata_kernel_blocks_analyse_7967b7b1_k413dcd0a();
t_4 = { let mut __t = x_2.clone(); let __v = t_3; __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
x_5 = Tstrata_kernel_blocks_Analysis { f_0: t_4, f_1: x_0.clone(), f_2: x_1.clone() };
t_6 = Tstrata_kernel_blocks_Analysis { f_0: x_2.clone(), f_1: x_0.clone(), f_2: x_1.clone() };
t_7 = Big::S(0i64);
x_8 = Tstrata_kernel_blocks_Walk { f_0: t_6, f_1: t_7, f_2: 0u8 };
t_9 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
t_12 = k_strata_kernel_blocks_analyse_7967b7b1_k3ac45242();
t_13 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_14 = __nm_bdec(t_13);
t_15 = k_strata_kernel_blocks_analyse_7967b7b1_k9ad975dc();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(t_12, &*{t_16});
t_18 = { let mut __t = x_2; let __v = t_17; __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
r_35 = Tstrata_kernel_blocks_Analysis { f_0: t_18, f_1: x_0, f_2: x_1 };
} else {
t_19 = k_strata_kernel_json_from_str_23ac16b2(a0);
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fb7268b::C0(__f0) => {
v_20 = __f0;
{ let __nm_s = v_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_29 = x_5;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_21 = __f0;
r_29 = x_5;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_22 = __f0;
r_29 = x_5;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_23 = __f0;
r_29 = x_5;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_24 = __f0;
t_25 = k_strata_kernel_blocks_analyse_7967b7b1_kbb554519();
t_26 = Big::S(0i64);
t_27 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u(x_8, v_24, t_25, t_26);
r_29 = t_27.f_0;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_28 = __f0;
r_29 = x_5;
}
_ => {
__nm_trap();
}
}
}
r_34 = r_29;
}
__nm_Tstrata_types_Result_9fb7268b::C1(__f0) => {
v_30 = __f0;
t_31 = k_strata_kernel_blocks_analyse_7967b7b1_kbe4ab03b();
t_32 = __nm_cat(t_31, &*{v_30});
t_33 = { let mut __t = x_2; let __v = t_32; __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
r_34 = Tstrata_kernel_blocks_Analysis { f_0: t_33, f_1: x_0, f_2: x_1 };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_34;
}
return r_35;
}

fn k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160() -> Arc<Vec<Arc<String>>> { __nm_konst(17351151278728356932u64, "k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160", k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160__nm_init) }

fn k_strata_kernel_blocks_analyse_7967b7b1_k3ac45242__nm_init() -> Arc<String> {
return Arc::new(String::from("is longer than "));
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1_k3ac45242() -> Arc<String> { __nm_konst(1828383753105310099u64, "k_strata_kernel_blocks_analyse_7967b7b1_k3ac45242", k_strata_kernel_blocks_analyse_7967b7b1_k3ac45242__nm_init) }

fn k_strata_kernel_blocks_analyse_7967b7b1_k413dcd0a__nm_init() -> Arc<String> {
return Arc::new(String::from("is not a list of blocks"));
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1_k413dcd0a() -> Arc<String> { __nm_konst(1027514104753035732u64, "k_strata_kernel_blocks_analyse_7967b7b1_k413dcd0a", k_strata_kernel_blocks_analyse_7967b7b1_k413dcd0a__nm_init) }

fn k_strata_kernel_blocks_analyse_7967b7b1_k9ad975dc__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes"));
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1_k9ad975dc() -> Arc<String> { __nm_konst(7039518135583995230u64, "k_strata_kernel_blocks_analyse_7967b7b1_k9ad975dc", k_strata_kernel_blocks_analyse_7967b7b1_k9ad975dc__nm_init) }

fn k_strata_kernel_blocks_analyse_7967b7b1_kbb554519__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1_kbb554519() -> Arc<String> { __nm_konst(2616969577596214252u64, "k_strata_kernel_blocks_analyse_7967b7b1_kbb554519", k_strata_kernel_blocks_analyse_7967b7b1_kbb554519__nm_init) }

fn k_strata_kernel_blocks_analyse_7967b7b1_kbe4ab03b__nm_init() -> Arc<String> {
return Arc::new(String::from("is not JSON text: "));
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1_kbe4ab03b() -> Arc<String> { __nm_konst(982309603020145616u64, "k_strata_kernel_blocks_analyse_7967b7b1_kbe4ab03b", k_strata_kernel_blocks_analyse_7967b7b1_kbe4ab03b__nm_init) }

pub fn k_strata_kernel_blocks_is_name_8ec86330(mut a0: Arc<String>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: u32 = 0u32;
let mut t_8: u8 = 0u8;
let mut t_16: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(64i64);
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = k_std_str_char_len_96e96389(a0.clone());
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
if (t_8) != 0 {
t_16 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_is_name_8ec86330_l_9(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_17 = k_std_str_all_chars_2cab6ee1_u(a0, t_16);
} else {
r_17 = 0u8;
}
r_18 = r_17;
} else {
r_18 = 0u8;
}
r_19 = r_18;
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_strata_kernel_blocks_is_name_8ec86330_l_9(mut a0: u32) -> u8 {
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_10) != 0 {
r_15 = 1u8;
} else {
t_11 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_11) != 0 {
r_14 = 1u8;
} else {
t_12 = k_std_char_code_b1b749bb(a0);
t_13 = Big::S(95i64);
r_14 = __nm_beq(t_12, t_13);
}
r_15 = r_14;
}
return r_15;
}

