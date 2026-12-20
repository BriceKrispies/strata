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
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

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
pub f_0: Arc<str>,
pub f_1: Tstrata_kernel_blocks_ValueType,
}

impl Tstd_Tuple2_3e7f2940 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3e7f2940 { f_0: Arc::<str>::from(""), f_1: Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C0) } } }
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
pub f_0: Arc<Vec<Arc<str>>>,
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

pub fn k_std_array_bsearch_a997ae0b_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a3: Arc<str>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_293c04c9_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_293c04c9_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a3: Arc<str>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_3e7f2940 = Tstd_Tuple2_3e7f2940::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<str>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_3e7f2940| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<str> = Arc::<str>::from("");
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
return k_std_array_concat_fe5d5ab2_u(t_3, t_7);
}

pub fn k_std_fst_fe97520d(mut a0: Tstd_Tuple2_3e7f2940) -> Arc<str> {
return a0.f_0.clone();
}

fn k_std_map_empty_11ab1106__nm_init() -> Tstd_Map_36675cd5 {
let mut t_0: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_3e7f2940>::new());
return Tstd_Map_36675cd5 { f_0: t_0 };
}

pub fn k_std_map_empty_11ab1106() -> Tstd_Map_36675cd5 {
thread_local! { static __NM_C: Tstd_Map_36675cd5 = k_std_map_empty_11ab1106__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_map_entries_4d45aaab(mut a0: Tstd_Map_36675cd5) -> Arc<Vec<Tstd_Tuple2_3e7f2940>> {
return a0.f_0.clone();
}

pub fn k_std_map_get_16f2f139_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<str>) -> Tstd_Option_19c89ba9 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_3e7f2940 = Tstd_Tuple2_3e7f2940::__nm_zero();
let mut t_6: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut r_7: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
x_0 = k_std_map_search_14818761_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_4d45aaab(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_6)) };
} else {
r_7 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) };
}
return r_7;
}

pub fn k_std_map_insert_04ec931b_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<str>, mut a3: Tstrata_kernel_blocks_ValueType) -> Tstd_Map_36675cd5 {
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
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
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

pub fn k_std_map_search_14818761_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<str>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_3e7f2940| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_3e7f2940| -> Arc<str> { k_std_fst_fe97520d(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>>) };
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

pub fn k_strata_kernel_blocks_ValueType_as_str_72618c32(mut a0: Tstrata_kernel_blocks_ValueType) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_blocks_ValueType::C0 => {
r_0 = Arc::<str>::from("str");
}
__nm_Tstrata_kernel_blocks_ValueType::C1 => {
r_0 = Arc::<str>::from("int");
}
__nm_Tstrata_kernel_blocks_ValueType::C2 => {
r_0 = Arc::<str>::from("bool");
}
__nm_Tstrata_kernel_blocks_ValueType::C3 => {
r_0 = Arc::<str>::from("time");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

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
match &*__nm_s.v {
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
match &*__nm_s.v {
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

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138(mut a0: Arc<str>) -> Tstd_Option_19c89ba9 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut r_8: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut r_9: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut r_10: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut r_11: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
t_0 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("str")));
if (t_0) != 0 {
t_1 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C0) };
r_11 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_1)) };
} else {
t_2 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("int")));
if (t_2) != 0 {
t_3 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C1) };
r_10 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_3)) };
} else {
t_4 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("bool")));
if (t_4) != 0 {
t_5 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C2) };
r_9 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_5)) };
} else {
t_6 = __nm_seq(&*(a0), &*(Arc::<str>::from("time")));
if (t_6) != 0 {
t_7 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C3) };
r_8 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_7)) };
} else {
r_8 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) };
}
r_9 = r_8;
}
r_10 = r_9;
}
r_11 = r_10;
}
return r_11;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstrata_types_Json, mut a2: Arc<str>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_8: u8 = 0u8;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u8 = 0u8;
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_16: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_20: u8 = 0u8;
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_29: u8 = 0u8;
let mut r_30: u8 = 0u8;
let mut r_31: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_32: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_33: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut t_34: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut v_35: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_36: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Big = Big::default();
let mut r_39: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_44: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_45: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut t_46: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut v_47: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_48: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Big = Big::default();
let mut r_51: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_52: u8 = 0u8;
let mut t_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_56: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_57: Big = Big::default();
let mut t_58: u8 = 0u8;
let mut t_59: Big = Big::default();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut t_64: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut v_65: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_66: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut r_70: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_71: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_72: u8 = 0u8;
let mut t_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_74: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_75: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_76: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_77: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_78: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_79: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_80: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_81: u8 = 0u8;
let mut v_82: Arc<str> = Arc::<str>::from("");
let mut v_83: Arc<str> = Arc::<str>::from("");
let mut v_84: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_85: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_86: u8 = 0u8;
let mut r_87: u8 = 0u8;
let mut r_88: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_89: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_90: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut t_91: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut v_92: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_93: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_94: Big = Big::default();
let mut t_95: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_96: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_97: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_98: u64 = 0u64;
let mut t_99: u64 = 0u64;
let mut t_101: Big = Big::default();
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut x_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_107: u8 = 0u8;
let mut t_108: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_113: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_114: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_115: Big = Big::default();
let mut v_116: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_117: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_118: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_119: Big = Big::default();
let mut t_120: Big = Big::default();
let mut t_121: Big = Big::default();
let mut r_122: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_123: u8 = 0u8;
let mut t_124: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_125: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_126: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_127: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_128: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_129: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_130: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_131: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_134: u8 = 0u8;
let mut t_135: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_136: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_137: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_138: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_139: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_140: u8 = 0u8;
let mut t_141: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_144: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_145: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_146: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_147: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_148: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_149: Arc<str> = Arc::<str>::from("");
let mut t_150: u8 = 0u8;
let mut t_151: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_152: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_153: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_154: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_155: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_156: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_157: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_158: u8 = 0u8;
let mut t_159: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_160: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut r_163: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_164: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_165: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_166: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_167: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_168: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_169: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_170: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_171: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_172: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_173: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_174: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_174 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
r_174 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0.clone();
r_174 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_2 = __f0.clone();
r_174 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_3 = __f0.clone();
r_174 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_4 = __f0.clone();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_a108ffd7_u(t_5, v_4.clone(), Arc::<str>::from("type"));
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_173 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = v_7;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_172 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_8 = __f0.clone();
r_172 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_9 = __f0.clone();
r_172 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_10 = __f0.clone();
t_11 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("heading")));
if (t_11) != 0 {
t_12 = Arc::new(Vec::<Arc<str>>::new());
t_13 = { let mut __t = t_12; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = Arc::<str>::from("level"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = Arc::<str>::from("inlines"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
x_16 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_15, a2.clone());
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = k_std_map_get_a108ffd7_u(t_17, v_4.clone(), Arc::<str>::from("level"));
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_30 = 0u8;
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_19 = __f0.clone();
{ let __nm_s = v_19;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_29 = 0u8;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_20 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_21 = __f0.clone();
t_22 = __nm_seq(&*(v_21.clone()), &*(Arc::<str>::from("2")));
t_23 = __nm_seq(&*(v_21.clone()), &*(Arc::<str>::from("3")));
t_24 = __nm_seq(&*(v_21), &*(Arc::<str>::from("4")));
t_25 = ((t_23) | (t_24));
r_29 = ((t_22) | (t_25));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_26 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_27 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_28 = __f0.clone();
r_29 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
if (r_30) != 0 {
r_31 = x_16;
} else {
r_31 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_16, a2.clone(), Arc::<str>::from("the level of a heading is 2, 3 or 4"));
}
x_32 = r_31;
t_33 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_32, v_4, Arc::<str>::from("inlines"), a2.clone());
t_34 = t_33.f_0.clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_39 = t_33.f_1.clone();
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_35 = __f0.clone();
t_36 = t_33.f_1.clone();
t_37 = __nm_cat(&*(a2), &*(Arc::<str>::from(".inlines")));
t_38 = Big::S(0i64);
r_39 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_36, v_35, t_37, t_38);
}
_ => {
__nm_trap();
}
}
}
r_169 = r_39;
} else {
t_40 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("paragraph")));
if (t_40) != 0 {
t_41 = Arc::new(Vec::<Arc<str>>::new());
t_42 = { let mut __t = t_41; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_43 = { let mut __t = t_42; let __v = Arc::<str>::from("inlines"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
x_44 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_43, a2.clone());
t_45 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_44, v_4, Arc::<str>::from("inlines"), a2.clone());
t_46 = t_45.f_0.clone();
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_51 = t_45.f_1.clone();
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_47 = __f0.clone();
t_48 = t_45.f_1.clone();
t_49 = __nm_cat(&*(a2), &*(Arc::<str>::from(".inlines")));
t_50 = Big::S(0i64);
r_51 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_48, v_47, t_49, t_50);
}
_ => {
__nm_trap();
}
}
}
r_168 = r_51;
} else {
t_52 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("quote")));
if (t_52) != 0 {
t_53 = Arc::new(Vec::<Arc<str>>::new());
t_54 = { let mut __t = t_53; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_55 = { let mut __t = t_54; let __v = Arc::<str>::from("blocks"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
x_56 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_55, a2.clone());
t_57 = k_strata_kernel_blocks_MAX_QUOTE_DEPTH_10f00a7f(0u8);
t_58 = __nm_ble(t_57, a3.clone());
if (t_58) != 0 {
t_59 = k_strata_kernel_blocks_MAX_QUOTE_DEPTH_10f00a7f(0u8);
t_60 = __nm_bdec(t_59);
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(" deep")));
t_62 = __nm_cat(&*(Arc::<str>::from("quotes nest more than ")), &*(t_61));
r_71 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_56, a2, t_62);
} else {
t_63 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_56, v_4, Arc::<str>::from("blocks"), a2.clone());
t_64 = t_63.f_0.clone();
{ let __nm_s = t_64;
match &*__nm_s.v {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_70 = t_63.f_1.clone();
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_65 = __f0.clone();
t_66 = t_63.f_1.clone();
t_67 = __nm_cat(&*(a2), &*(Arc::<str>::from(".blocks")));
t_68 = Big::S(1i64);
t_69 = __nm_badd(a3, t_68);
r_70 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u(t_66, v_65, t_67, t_69);
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
r_167 = r_71;
} else {
t_72 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("list")));
if (t_72) != 0 {
t_73 = Arc::new(Vec::<Arc<str>>::new());
t_74 = { let mut __t = t_73; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_75 = { let mut __t = t_74; let __v = Arc::<str>::from("ordered"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_76 = { let mut __t = t_75; let __v = Arc::<str>::from("items"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
x_77 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_76, a2.clone());
t_78 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_79 = k_std_map_get_a108ffd7_u(t_78, v_4.clone(), Arc::<str>::from("ordered"));
{ let __nm_s = t_79;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_87 = 0u8;
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_80 = __f0.clone();
{ let __nm_s = v_80;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_86 = 0u8;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_81 = __f0.clone();
r_86 = 1u8;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_82 = __f0.clone();
r_86 = 0u8;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_83 = __f0.clone();
r_86 = 0u8;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_84 = __f0.clone();
r_86 = 0u8;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_85 = __f0.clone();
r_86 = 0u8;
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
if (r_87) != 0 {
r_88 = x_77;
} else {
r_88 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_77, a2.clone(), Arc::<str>::from("ordered is not true or false"));
}
x_89 = r_88;
t_90 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_89, v_4, Arc::<str>::from("items"), a2.clone());
t_91 = t_90.f_0.clone();
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_122 = t_90.f_1.clone();
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_92 = __f0.clone();
t_93 = t_90.f_1.clone();
t_94 = Big::S(0i64);
t_95 = Tstd_Tuple2_0828bfdf { f_0: t_93, f_1: t_94 };
t_96 = t_95;
t_98 = 0u64;
t_99 = (v_92.len() as u64);
'l_L_100: loop {
__nm_tick("strata.kernel.blocks.Walk.block");
if ((((t_98) >= (t_99)) as u8)) != 0 {
break 'l_L_100;
} else {
}
t_97 = v_92[__nm_ix(t_98)].clone();
t_101 = t_96.f_1.clone();
t_102 = __nm_bdec(t_101);
t_103 = __nm_cat(&*(t_102), &*(Arc::<str>::from("]")));
t_104 = __nm_cat(&*(Arc::<str>::from(".items[")), &*(t_103));
x_105 = __nm_cat(&*(a2.clone()), &*(t_104));
{ let __nm_s = t_97;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
t_106 = t_96.f_0.clone();
r_118 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_106, x_105, Arc::<str>::from("an item is not a list of inlines"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_107 = __f0.clone();
t_108 = t_96.f_0.clone();
r_118 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_108, x_105, Arc::<str>::from("an item is not a list of inlines"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_109 = __f0.clone();
t_110 = t_96.f_0.clone();
r_118 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_110, x_105, Arc::<str>::from("an item is not a list of inlines"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_111 = __f0.clone();
t_112 = t_96.f_0.clone();
r_118 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_112, x_105, Arc::<str>::from("an item is not a list of inlines"));
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_113 = __f0.clone();
t_114 = t_96.f_0.clone();
t_115 = Big::S(0i64);
r_118 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_114, v_113, x_105, t_115);
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_116 = __f0.clone();
t_117 = t_96.f_0.clone();
r_118 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_117, x_105, Arc::<str>::from("an item is not a list of inlines"));
}
_ => {
__nm_trap();
}
}
}
t_119 = t_96.f_1.clone();
t_120 = Big::S(1i64);
t_121 = __nm_badd(t_119, t_120);
t_96 = Tstd_Tuple2_0828bfdf { f_0: r_118, f_1: t_121 };
t_98 = (t_98).wrapping_add(1u64);
}
r_122 = t_96.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
r_166 = r_122;
} else {
t_123 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("code")));
if (t_123) != 0 {
t_124 = Arc::new(Vec::<Arc<str>>::new());
t_125 = { let mut __t = t_124; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_126 = { let mut __t = t_125; let __v = Arc::<str>::from("lang"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_127 = { let mut __t = t_126; let __v = Arc::<str>::from("text"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
x_128 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_127, a2.clone());
t_129 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_128, v_4.clone(), Arc::<str>::from("lang"), a2.clone());
t_130 = t_129.f_0.clone();
{ let __nm_s = t_130;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_137 = t_129.f_1.clone();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_131 = __f0.clone();
t_133 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_Walk_block_bdf8931a_u_l_132(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_134 = k_std_str_all_chars_2cab6ee1_u(v_131, t_133);
if (t_134) != 0 {
r_136 = t_129.f_1.clone();
} else {
t_135 = t_129.f_1.clone();
r_136 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_135, a2.clone(), Arc::<str>::from("lang has a character that is not a letter or a digit"));
}
r_137 = r_136;
}
_ => {
__nm_trap();
}
}
}
x_138 = r_137;
t_139 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_138, v_4, Arc::<str>::from("text"), a2);
r_165 = t_139.f_1.clone();
} else {
t_140 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("figure")));
if (t_140) != 0 {
t_141 = Arc::new(Vec::<Arc<str>>::new());
t_142 = { let mut __t = t_141; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_143 = { let mut __t = t_142; let __v = Arc::<str>::from("src"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_144 = { let mut __t = t_143; let __v = Arc::<str>::from("alt"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_145 = { let mut __t = t_144; let __v = Arc::<str>::from("caption"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
x_146 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_145, a2.clone());
t_147 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_146, v_4.clone(), Arc::<str>::from("src"), a2.clone());
t_148 = t_147.f_0.clone();
{ let __nm_s = t_148;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_153 = t_147.f_1.clone();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_149 = __f0.clone();
t_150 = k_strata_kernel_blocks_allowed_media_path_b879fa41(v_149);
if (t_150) != 0 {
r_152 = t_147.f_1.clone();
} else {
t_151 = t_147.f_1.clone();
r_152 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_151, a2.clone(), Arc::<str>::from("src is not a path under /media/"));
}
r_153 = r_152;
}
_ => {
__nm_trap();
}
}
}
x_154 = r_153;
t_155 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_154, v_4.clone(), Arc::<str>::from("alt"), a2.clone());
t_156 = t_155.f_1.clone();
t_157 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(t_156, v_4, Arc::<str>::from("caption"), a2);
r_164 = t_157.f_1.clone();
} else {
t_158 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("rule")));
if (t_158) != 0 {
t_159 = Arc::new(Vec::<Arc<str>>::new());
t_160 = { let mut __t = t_159; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
r_163 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4, t_160, a2);
} else {
t_161 = k_strata_kernel_debug_str_366768f8(v_10);
t_162 = __nm_cat(&*(t_161), &*(Arc::<str>::from(" is not a block type")));
r_163 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_162);
}
r_164 = r_163;
}
r_165 = r_164;
}
r_166 = r_165;
}
r_167 = r_166;
}
r_168 = r_167;
}
r_169 = r_168;
}
r_172 = r_169;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_170 = __f0.clone();
r_172 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_171 = __f0.clone();
r_172 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
_ => {
__nm_trap();
}
}
}
r_173 = r_172;
}
_ => {
__nm_trap();
}
}
}
r_174 = r_173;
}
_ => {
__nm_trap();
}
}
}
return r_174;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_l_132(mut a0: u32) -> u8 {
return k_std_char_is_ascii_alnum_1395ebdd(a0);
}

pub fn k_strata_kernel_blocks_Walk_blocks_df8edcae_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<Vec<Tstrata_types_Json>>, mut a2: Arc<str>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Big = Big::default();
let mut t_1: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_2: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_10: Tstd_Tuple2_aaaa6434 = Tstd_Tuple2_aaaa6434::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_19: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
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
t_7 = t_2.f_0.clone();
t_8 = t_7.f_2.clone();
if (t_8) != 0 {
r_19 = t_2.f_0.clone();
} else {
t_9 = t_2.f_0.clone();
t_10 = k_strata_kernel_blocks_Walk_count_522e591e_u(t_9, a2.clone());
t_11 = t_10.f_0.clone();
if (t_11) != 0 {
t_12 = t_10.f_1.clone();
t_13 = t_2.f_1.clone();
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from("]")));
t_16 = __nm_cat(&*(Arc::<str>::from("[")), &*(t_15));
t_17 = __nm_cat(&*(a2.clone()), &*(t_16));
r_18 = k_strata_kernel_blocks_Walk_block_bdf8931a_u(t_12, t_3, t_17, a3.clone());
} else {
r_18 = t_10.f_1.clone();
}
r_19 = r_18;
}
t_20 = t_2.f_1.clone();
t_21 = Big::S(1i64);
t_22 = __nm_badd(t_20, t_21);
t_2 = Tstd_Tuple2_0828bfdf { f_0: r_19, f_1: t_22 };
t_4 = (t_4).wrapping_add(1u64);
}
return t_2.f_0.clone();
}

pub fn k_strata_kernel_blocks_Walk_count_522e591e_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<str>) -> Tstd_Tuple2_aaaa6434 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_9: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_10: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_16: Tstd_Tuple2_aaaa6434 = Tstd_Tuple2_aaaa6434::__nm_zero();
let mut t_17: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_20: Tstd_Tuple2_aaaa6434 = Tstd_Tuple2_aaaa6434::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = Big::S(1i64);
x_2 = __nm_badd(t_0, t_1);
t_3 = k_strata_kernel_blocks_MAX_NODES_e499c4f3(0u8);
t_4 = __nm_blt(t_3, x_2.clone());
if (t_4) != 0 {
t_5 = a0.f_2.clone();
if (t_5) != 0 {
t_6 = a0.f_0.clone();
t_7 = a0.f_2.clone();
t_8 = Tstrata_kernel_blocks_Walk { f_0: t_6, f_1: x_2, f_2: t_7 };
r_16 = Tstd_Tuple2_aaaa6434 { f_0: 0u8, f_1: t_8 };
} else {
t_9 = a0.f_0.clone();
t_10 = Tstrata_kernel_blocks_Walk { f_0: t_9, f_1: x_2, f_2: 1u8 };
t_11 = k_strata_kernel_blocks_MAX_NODES_e499c4f3(0u8);
t_12 = __nm_bdec(t_11);
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" nodes")));
t_14 = __nm_cat(&*(Arc::<str>::from("the body holds more than ")), &*(t_13));
t_15 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_10, a1, t_14);
r_16 = Tstd_Tuple2_aaaa6434 { f_0: 0u8, f_1: t_15 };
}
r_20 = r_16;
} else {
t_17 = a0.f_0.clone();
t_18 = a0.f_2.clone();
t_19 = Tstrata_kernel_blocks_Walk { f_0: t_17, f_1: x_2, f_2: t_18 };
r_20 = Tstd_Tuple2_aaaa6434 { f_0: 1u8, f_1: t_19 };
}
return r_20;
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstrata_types_Json, mut a2: Arc<str>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_8: u8 = 0u8;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_17: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_18: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_32: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_33: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_34: u8 = 0u8;
let mut t_35: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_36: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_40: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_41: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_42: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_43: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Big = Big::default();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut t_51: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut v_52: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_53: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut r_57: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_58: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_59: u8 = 0u8;
let mut t_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_63: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_64: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_65: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_66: Arc<str> = Arc::<str>::from("");
let mut t_67: u8 = 0u8;
let mut t_68: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_69: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_72: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_73: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_74: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut t_75: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_76: Big = Big::default();
let mut t_77: u8 = 0u8;
let mut t_78: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_79: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_80: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_81: u8 = 0u8;
let mut t_82: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_83: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_84: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_85: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_86: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_87: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_88: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_89: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_90: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_91: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut t_92: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_93: Arc<str> = Arc::<str>::from("");
let mut x_94: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut t_95: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_96: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut r_97: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_98: Tstd_Tuple2_9e2e33cb = Tstd_Tuple2_9e2e33cb::__nm_zero();
let mut t_99: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_100: Arc<str> = Arc::<str>::from("");
let mut t_101: u8 = 0u8;
let mut t_102: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut v_103: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut t_104: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_105: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_106: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_107: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut x_108: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut t_109: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_110: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut x_111: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut t_112: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_113: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_114: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_115: Big = Big::default();
let mut t_116: u8 = 0u8;
let mut x_117: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_118: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut t_119: u8 = 0u8;
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut r_128: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_129: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_130: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_131: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_132: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_133: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut r_136: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_137: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_138: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_139: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_140: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_141: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_142: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_143: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_144: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_144 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
r_144 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0.clone();
r_144 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_2 = __f0.clone();
r_144 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_3 = __f0.clone();
r_144 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_4 = __f0.clone();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_a108ffd7_u(t_5, v_4.clone(), Arc::<str>::from("type"));
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_143 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = v_7;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_142 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_8 = __f0.clone();
r_142 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_9 = __f0.clone();
r_142 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_10 = __f0.clone();
t_11 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("text")));
t_12 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("code")));
t_13 = ((t_11) | (t_12));
if (t_13) != 0 {
t_14 = Arc::new(Vec::<Arc<str>>::new());
t_15 = { let mut __t = t_14; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_16 = { let mut __t = t_15; let __v = Arc::<str>::from("text"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
x_17 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_16, a2.clone());
t_18 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_17, v_4, Arc::<str>::from("text"), a2);
r_139 = t_18.f_1.clone();
} else {
t_19 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("em")));
t_20 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("strong")));
t_21 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("link")));
t_22 = ((t_20) | (t_21));
t_23 = ((t_19) | (t_22));
if (t_23) != 0 {
t_24 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("link")));
if (t_24) != 0 {
t_25 = Arc::new(Vec::<Arc<str>>::new());
t_26 = { let mut __t = t_25; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_27 = { let mut __t = t_26; let __v = Arc::<str>::from("href"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_28 = { let mut __t = t_27; let __v = Arc::<str>::from("children"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
r_32 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_28, a2.clone());
} else {
t_29 = Arc::new(Vec::<Arc<str>>::new());
t_30 = { let mut __t = t_29; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_31 = { let mut __t = t_30; let __v = Arc::<str>::from("children"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
r_32 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_31, a2.clone());
}
x_33 = r_32;
t_34 = __nm_seq(&*(v_10), &*(Arc::<str>::from("link")));
if (t_34) != 0 {
t_35 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_33, v_4.clone(), Arc::<str>::from("href"), a2.clone());
t_36 = t_35.f_0.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_41 = t_35.f_1.clone();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_37 = __f0.clone();
t_38 = k_strata_kernel_blocks_allowed_href_4ab67ea3(v_37);
if (t_38) != 0 {
r_40 = t_35.f_1.clone();
} else {
t_39 = t_35.f_1.clone();
r_40 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_39, a2.clone(), Arc::<str>::from("a link carries a web (http, https) or mail (mailto) address, a path of the site or a fragment"));
}
r_41 = r_40;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
} else {
r_42 = x_33;
}
x_43 = r_42;
t_44 = k_strata_kernel_blocks_MAX_INLINE_DEPTH_b9715c84(0u8);
t_45 = __nm_ble(t_44, a3.clone());
if (t_45) != 0 {
t_46 = k_strata_kernel_blocks_MAX_INLINE_DEPTH_b9715c84(0u8);
t_47 = __nm_bdec(t_46);
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(" deep")));
t_49 = __nm_cat(&*(Arc::<str>::from("inline elements nest more than ")), &*(t_48));
r_58 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_43, a2, t_49);
} else {
t_50 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_43, v_4, Arc::<str>::from("children"), a2.clone());
t_51 = t_50.f_0.clone();
{ let __nm_s = t_51;
match &*__nm_s.v {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_57 = t_50.f_1.clone();
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_52 = __f0.clone();
t_53 = t_50.f_1.clone();
t_54 = __nm_cat(&*(a2), &*(Arc::<str>::from(".children")));
t_55 = Big::S(1i64);
t_56 = __nm_badd(a3, t_55);
r_57 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_53, v_52, t_54, t_56);
}
_ => {
__nm_trap();
}
}
}
r_58 = r_57;
}
r_138 = r_58;
} else {
t_59 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("token")));
if (t_59) != 0 {
t_60 = Arc::new(Vec::<Arc<str>>::new());
t_61 = { let mut __t = t_60; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_62 = { let mut __t = t_61; let __v = Arc::<str>::from("name"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
x_63 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_62, a2.clone());
t_64 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_63, v_4, Arc::<str>::from("name"), a2.clone());
t_65 = t_64.f_0.clone();
{ let __nm_s = t_65;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_80 = t_64.f_1.clone();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_66 = __f0.clone();
t_67 = k_strata_kernel_blocks_is_name_8ec86330(v_66.clone());
if (t_67) != 0 {
t_68 = t_64.f_1.clone();
t_69 = t_68.f_0.clone();
t_70 = t_69.f_0.clone();
t_71 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_72 = t_69.f_1.clone();
t_73 = k_std_set_insert_9d1a40e7_u(t_71, t_72, v_66);
t_74 = t_69.f_2.clone();
t_75 = Tstrata_kernel_blocks_Analysis { f_0: t_70, f_1: t_73, f_2: t_74 };
t_76 = t_68.f_1.clone();
t_77 = t_68.f_2.clone();
r_79 = Tstrata_kernel_blocks_Walk { f_0: t_75, f_1: t_76, f_2: t_77 };
} else {
t_78 = t_64.f_1.clone();
r_79 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_78, a2, Arc::<str>::from("the name of a token is lower-case letters, digits and underscores, beginning with a letter"));
}
r_80 = r_79;
}
_ => {
__nm_trap();
}
}
}
r_137 = r_80;
} else {
t_81 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("value")));
if (t_81) != 0 {
t_82 = Arc::new(Vec::<Arc<str>>::new());
t_83 = { let mut __t = t_82; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_84 = { let mut __t = t_83; let __v = Arc::<str>::from("name"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_85 = { let mut __t = t_84; let __v = Arc::<str>::from("value_type"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
x_86 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_85, a2.clone());
t_87 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_86, v_4.clone(), Arc::<str>::from("name"), a2.clone());
t_88 = t_87.f_1.clone();
t_89 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(t_88, v_4, Arc::<str>::from("value_type"), a2.clone());
t_90 = t_89.f_0.clone();
{ let __nm_s = t_90;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_91 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) };
t_92 = t_89.f_1.clone();
r_98 = Tstd_Tuple2_9e2e33cb { f_0: t_91, f_1: t_92 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_93 = __f0.clone();
x_94 = k_strata_kernel_blocks_ValueType_parse_8ea9a138(v_93);
{ let __nm_s = x_94.clone();
match &*__nm_s.v {
__nm_Tstd_Option_19c89ba9::C0 => {
t_95 = t_89.f_1.clone();
r_97 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_95, a2.clone(), Arc::<str>::from("value_type is str, int, bool or time"));
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
v_96 = __f0.clone();
r_97 = t_89.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
r_98 = Tstd_Tuple2_9e2e33cb { f_0: x_94, f_1: r_97 };
}
_ => {
__nm_trap();
}
}
}
t_99 = t_87.f_0.clone();
{ let __nm_s = t_99;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_133 = r_98.f_1.clone();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_100 = __f0.clone();
t_101 = k_strata_kernel_blocks_is_name_8ec86330(v_100.clone());
if (t_101) != 0 {
t_102 = r_98.f_0.clone();
{ let __nm_s = t_102;
match &*__nm_s.v {
__nm_Tstd_Option_19c89ba9::C0 => {
r_130 = r_98.f_1.clone();
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
v_103 = __f0.clone();
t_104 = r_98.f_1.clone();
t_105 = t_104.f_0.clone();
t_106 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_107 = t_105.f_2.clone();
x_108 = k_std_map_get_16f2f139_u(t_106, t_107, v_100.clone());
t_109 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_110 = t_105.f_2.clone();
x_111 = k_std_map_insert_04ec931b_u(t_109, t_110, v_100.clone(), v_103.clone());
t_112 = t_105.f_0.clone();
t_113 = t_105.f_1.clone();
t_114 = Tstrata_kernel_blocks_Analysis { f_0: t_112, f_1: t_113, f_2: x_111 };
t_115 = t_104.f_1.clone();
t_116 = t_104.f_2.clone();
x_117 = Tstrata_kernel_blocks_Walk { f_0: t_114, f_1: t_115, f_2: t_116 };
{ let __nm_s = x_108;
match &*__nm_s.v {
__nm_Tstd_Option_19c89ba9::C0 => {
r_129 = x_117;
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
v_118 = __f0.clone();
t_119 = k_strata_kernel_blocks_ValueType_eq_96df0bed_u(v_118.clone(), v_103.clone());
if (t_119) != 0 {
r_128 = x_117;
} else {
t_120 = k_strata_kernel_blocks_ValueType_as_str_72618c32(v_103);
t_121 = k_strata_kernel_blocks_ValueType_as_str_72618c32(v_118);
t_122 = __nm_cat(&*(t_121), &*(Arc::<str>::from(" before")));
t_123 = __nm_cat(&*(Arc::<str>::from(" here and as ")), &*(t_122));
t_124 = __nm_cat(&*(t_120), &*(t_123));
t_125 = __nm_cat(&*(Arc::<str>::from(" is placed as ")), &*(t_124));
t_126 = __nm_cat(&*(v_100), &*(t_125));
t_127 = __nm_cat(&*(Arc::<str>::from("the value ")), &*(t_126));
r_128 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_117, a2, t_127);
}
r_129 = r_128;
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
r_132 = r_130;
} else {
t_131 = r_98.f_1.clone();
r_132 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_131, a2, Arc::<str>::from("the name of a value is lower-case letters, digits and underscores, beginning with a letter"));
}
r_133 = r_132;
}
_ => {
__nm_trap();
}
}
}
r_136 = r_133;
} else {
t_134 = k_strata_kernel_debug_str_366768f8(v_10);
t_135 = __nm_cat(&*(t_134), &*(Arc::<str>::from(" is not an inline type")));
r_136 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_135);
}
r_137 = r_136;
}
r_138 = r_137;
}
r_139 = r_138;
}
r_142 = r_139;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_140 = __f0.clone();
r_142 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_141 = __f0.clone();
r_142 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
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
}
_ => {
__nm_trap();
}
}
}
return r_144;
}

pub fn k_strata_kernel_blocks_Walk_inlines_ea71072e_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<Vec<Tstrata_types_Json>>, mut a2: Arc<str>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Big = Big::default();
let mut t_1: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_2: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_10: Tstd_Tuple2_aaaa6434 = Tstd_Tuple2_aaaa6434::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_19: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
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
t_7 = t_2.f_0.clone();
t_8 = t_7.f_2.clone();
if (t_8) != 0 {
r_19 = t_2.f_0.clone();
} else {
t_9 = t_2.f_0.clone();
t_10 = k_strata_kernel_blocks_Walk_count_522e591e_u(t_9, a2.clone());
t_11 = t_10.f_0.clone();
if (t_11) != 0 {
t_12 = t_10.f_1.clone();
t_13 = t_2.f_1.clone();
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from("]")));
t_16 = __nm_cat(&*(Arc::<str>::from("[")), &*(t_15));
t_17 = __nm_cat(&*(a2.clone()), &*(t_16));
r_18 = k_strata_kernel_blocks_Walk_inline_803234a3_u(t_12, t_3, t_17, a3.clone());
} else {
r_18 = t_10.f_1.clone();
}
r_19 = r_18;
}
t_20 = t_2.f_1.clone();
t_21 = Big::S(1i64);
t_22 = __nm_badd(t_20, t_21);
t_2 = Tstd_Tuple2_0828bfdf { f_0: r_19, f_1: t_22 };
t_4 = (t_4).wrapping_add(1u64);
}
return t_2.f_0.clone();
}

pub fn k_strata_kernel_blocks_Walk_list_1063085f_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstd_Tuple2_44eaf6ca {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut t_2: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_6: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_9: u8 = 0u8;
let mut t_10: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut v_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_27: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut r_28: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_a108ffd7_u(t_0, a1, a2.clone());
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
t_2 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
t_3 = __nm_cat(&*(Arc::<str>::from("has no ")), &*(a2));
t_4 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_3);
r_28 = Tstd_Tuple2_44eaf6ca { f_0: t_2, f_1: t_4 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_5 = __f0.clone();
{ let __nm_s = v_5;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
t_6 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
t_7 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not a list")));
t_8 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_7);
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_6, f_1: t_8 };
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
t_11 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not a list")));
t_12 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_11);
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_10, f_1: t_12 };
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_13 = __f0.clone();
t_14 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
t_15 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not a list")));
t_16 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_15);
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_14, f_1: t_16 };
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_17 = __f0.clone();
t_18 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
t_19 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not a list")));
t_20 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_19);
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_18, f_1: t_20 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_21 = __f0.clone();
t_22 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C1(v_21)) };
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_22, f_1: a0 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_23 = __f0.clone();
t_24 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
t_25 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not a list")));
t_26 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_25);
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_24, f_1: t_26 };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_27;
}
_ => {
__nm_trap();
}
}
}
return r_28;
}

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<Vec<Arc<str>>>, mut a3: Arc<str>) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_9: u8 = 0u8;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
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
t_8 = { let __c0 = t_2.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_blocks_Walk_only_4e8a9c27_u_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_9 = k_std_array_any_2cbde623_u(t_8, a2.clone());
if (t_9) != 0 {
r_13 = t_1;
} else {
t_10 = k_strata_kernel_debug_str_366768f8(t_2);
t_11 = __nm_cat(&*(t_10), &*(Arc::<str>::from(", which its type does not")));
t_12 = __nm_cat(&*(Arc::<str>::from("has the member ")), &*(t_11));
r_13 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_1, a3.clone(), t_12);
}
t_1 = r_13;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u_l_6(mut cp_7: Arc<str>, mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(cp_7));
}

pub fn k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<str>, mut a2: Arc<str>) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_11: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut t_12: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut r_15: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_0.clone();
t_2 = __nm_bofu((((t_1.len() as u64)) as u128));
t_3 = k_strata_kernel_blocks_MAX_PROBLEMS_8095407d(0u8);
t_4 = __nm_blt(t_2, t_3);
if (t_4) != 0 {
t_5 = t_0.f_0.clone();
t_6 = __nm_cat(&*(Arc::<str>::from(": ")), &*(a2));
t_7 = __nm_cat(&*(a1), &*(t_6));
t_8 = __nm_cat(&*(Arc::<str>::from("at ")), &*(t_7));
t_9 = { let mut __t = t_5; let __v = t_8; __nm_push("strata.kernel.blocks.Walk.problem", &mut __t, __v); __t };
t_10 = t_0.f_1.clone();
t_11 = t_0.f_2.clone();
t_12 = Tstrata_kernel_blocks_Analysis { f_0: t_9, f_1: t_10, f_2: t_11 };
t_13 = a0.f_1.clone();
t_14 = a0.f_2.clone();
r_15 = Tstrata_kernel_blocks_Walk { f_0: t_12, f_1: t_13, f_2: t_14 };
} else {
r_15 = a0;
}
return r_15;
}

pub fn k_strata_kernel_blocks_Walk_string_0ec854f2_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstd_Tuple2_4ed55efb {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_9: u8 = 0u8;
let mut t_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_19: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_27: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut r_28: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_a108ffd7_u(t_0, a1, a2.clone());
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
t_2 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_3 = __nm_cat(&*(Arc::<str>::from("has no ")), &*(a2));
t_4 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_3);
r_28 = Tstd_Tuple2_4ed55efb { f_0: t_2, f_1: t_4 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_5 = __f0.clone();
{ let __nm_s = v_5;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
t_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_7 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not text")));
t_8 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_7);
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_6, f_1: t_8 };
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_11 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not text")));
t_12 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_11);
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_10, f_1: t_12 };
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_13 = __f0.clone();
t_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_15 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not text")));
t_16 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_15);
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_14, f_1: t_16 };
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_17 = __f0.clone();
t_18 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_17)) };
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_18, f_1: a0 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_19 = __f0.clone();
t_20 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_21 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not text")));
t_22 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_21);
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_20, f_1: t_22 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_23 = __f0.clone();
t_24 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_25 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not text")));
t_26 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_25);
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_24, f_1: t_26 };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_27;
}
_ => {
__nm_trap();
}
}
}
return r_28;
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3(mut a0: Arc<str>) -> u8 {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_16: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
x_0 = k_std_str_lower_ascii_e68674d5(a0.clone());
t_1 = k_std_str_starts_with_27c40306_u(a0.clone(), Arc::<str>::from("/"));
t_2 = k_std_str_starts_with_27c40306_u(a0.clone(), Arc::<str>::from("//"));
t_3 = ((t_2) ^ (1u8));
t_4 = ((t_1) & (t_3));
t_5 = k_std_str_starts_with_27c40306_u(a0.clone(), Arc::<str>::from("#"));
t_6 = k_std_str_starts_with_27c40306_u(x_0.clone(), Arc::<str>::from("https://"));
t_7 = k_std_str_starts_with_27c40306_u(x_0.clone(), Arc::<str>::from("http://"));
t_8 = k_std_str_starts_with_27c40306_u(x_0, Arc::<str>::from("mailto:"));
t_9 = ((t_7) | (t_8));
t_10 = ((t_6) | (t_9));
t_11 = ((t_5) | (t_10));
t_12 = ((t_4) | (t_11));
t_16 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_allowed_href_4ab67ea3_l_13(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_17 = k_std_str_any_chars_0109a723_u(a0, t_16);
t_18 = ((t_17) ^ (1u8));
return ((t_12) & (t_18));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_l_13(mut a0: u32) -> u8 {
let mut t_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
t_14 = k_std_char_is_control_b4631d9b(a0);
if (t_14) != 0 {
r_15 = 1u8;
} else {
r_15 = k_std_char_is_whitespace_b1bb973e(a0);
}
return r_15;
}

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_20: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
t_0 = k_std_str_starts_with_27c40306_u(a0.clone(), Arc::<str>::from("/media/"));
t_1 = k_std_str_contains_d3ca5232_u(a0.clone(), Arc::<str>::from(".."));
t_2 = ((t_1) ^ (1u8));
t_20 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_allowed_media_path_b879fa41_l_3(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_21 = k_std_str_all_chars_2cab6ee1_u(a0, t_20);
t_22 = ((t_2) & (t_21));
return ((t_0) & (t_22));
}

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41_l_3(mut a0: u32) -> u8 {
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
t_4 = k_std_char_is_ascii_alnum_1395ebdd(a0);
if (t_4) != 0 {
r_19 = 1u8;
} else {
t_5 = k_std_char_code_b1b749bb(a0);
t_6 = Big::S(47i64);
t_7 = __nm_beq(t_5, t_6);
if (t_7) != 0 {
r_18 = 1u8;
} else {
t_8 = k_std_char_code_b1b749bb(a0);
t_9 = Big::S(45i64);
t_10 = __nm_beq(t_8, t_9);
if (t_10) != 0 {
r_17 = 1u8;
} else {
t_11 = k_std_char_code_b1b749bb(a0);
t_12 = Big::S(95i64);
t_13 = __nm_beq(t_11, t_12);
if (t_13) != 0 {
r_16 = 1u8;
} else {
t_14 = k_std_char_code_b1b749bb(a0);
t_15 = Big::S(46i64);
r_16 = __nm_beq(t_14, t_15);
}
r_17 = r_16;
}
r_18 = r_17;
}
r_19 = r_18;
}
return r_19;
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1(mut a0: Arc<str>) -> Tstrata_kernel_blocks_Analysis {
let mut x_0: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_1: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut x_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_4: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_5: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_6: Big = Big::default();
let mut x_7: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_Result_9fb7268b = Tstrata_types_Result_9fb7268b::__nm_zero();
let mut v_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_18: u8 = 0u8;
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_22: Big = Big::default();
let mut t_23: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_25: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_29: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut r_30: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
x_0 = k_std_set_empty_f00da84b();
x_1 = k_std_map_empty_11ab1106();
x_2 = Arc::new(Vec::<Arc<str>>::new());
t_3 = { let mut __t = x_2.clone(); let __v = Arc::<str>::from("is not a list of blocks"); __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
x_4 = Tstrata_kernel_blocks_Analysis { f_0: t_3, f_1: x_0.clone(), f_2: x_1.clone() };
t_5 = Tstrata_kernel_blocks_Analysis { f_0: x_2.clone(), f_1: x_0.clone(), f_2: x_1.clone() };
t_6 = Big::S(0i64);
x_7 = Tstrata_kernel_blocks_Walk { f_0: t_5, f_1: t_6, f_2: 0u8 };
t_8 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_9 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_10 = __nm_blt(t_8, t_9);
if (t_10) != 0 {
t_11 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_12 = __nm_bdec(t_11);
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" bytes")));
t_14 = __nm_cat(&*(Arc::<str>::from("is longer than ")), &*(t_13));
t_15 = { let mut __t = x_2; let __v = t_14; __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
r_30 = Tstrata_kernel_blocks_Analysis { f_0: t_15, f_1: x_0, f_2: x_1 };
} else {
t_16 = k_strata_kernel_json_from_str_23ac16b2(a0);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9fb7268b::C0(__f0) => {
v_17 = __f0.clone();
{ let __nm_s = v_17;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_25 = x_4;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_18 = __f0.clone();
r_25 = x_4;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_19 = __f0.clone();
r_25 = x_4;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_20 = __f0.clone();
r_25 = x_4;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_21 = __f0.clone();
t_22 = Big::S(0i64);
t_23 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u(x_7, v_21, Arc::<str>::from(""), t_22);
r_25 = t_23.f_0.clone();
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_24 = __f0.clone();
r_25 = x_4;
}
_ => {
__nm_trap();
}
}
}
r_29 = r_25;
}
__nm_Tstrata_types_Result_9fb7268b::C1(__f0) => {
v_26 = __f0.clone();
t_27 = __nm_cat(&*(Arc::<str>::from("is not JSON text: ")), &*(v_26));
t_28 = { let mut __t = x_2; let __v = t_27; __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
r_29 = Tstrata_kernel_blocks_Analysis { f_0: t_28, f_1: x_0, f_2: x_1 };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_29;
}
return r_30;
}

pub fn k_strata_kernel_blocks_is_name_8ec86330(mut a0: Arc<str>) -> u8 {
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
t_0 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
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

