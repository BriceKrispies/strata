#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_2::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_debug_cyc::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;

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
pub fn __nm_zero() -> Self { __nm_c27e15a93c2c55271() }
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
pub fn __nm_zero() -> Self { __nm_cd5084462e5bf4812() }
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
let mut t_0: Big;
let mut t_1: i64;
let mut t_2: i64;
t_0 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_0.clone())))) != 0 {
__nm_fail("std.array.bsearch", &*{"i64 out of range"});
} else {
}
t_1 = ((__nm_btos(t_0)) as i64);
t_2 = k_std_array_bsearch_go_293c04c9_u(a0, a1, a2, a3, (0u64 as i64), t_1);
return __nm_bofs(((t_2) as i128));
}

pub fn k_std_array_bsearch_go_293c04c9_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a3: Arc<String>, mut a4: i64, mut a5: i64) -> i64 {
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
let mut t_4: Tstd_Tuple2_3e7f2940;
let mut t_5: Arc<String>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>;
let mut t_7: Tstd_Ordering;
let mut r_9: i64;
let mut tcp_a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
let mut tcp_a3: Arc<String>;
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

pub fn k_std_array_concat_fe5d5ab2_u(mut a0: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a1: Arc<Vec<Tstd_Tuple2_3e7f2940>>) -> Arc<Vec<Tstd_Tuple2_3e7f2940>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_3e7f2940;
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
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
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
return k_std_array_concat_fe5d5ab2_u(t_3, t_7);
}

pub fn k_std_fst_fe97520d(mut a0: Tstd_Tuple2_3e7f2940) -> Arc<String> {
return a0.f_0;
}

fn k_std_map_empty_11ab1106__nm_init() -> Tstd_Map_36675cd5 {
return k_std_map_empty_11ab1106_k725186a2();
}

pub fn k_std_map_empty_11ab1106() -> Tstd_Map_36675cd5 { __NM_KS.with(|k| __nm_kget(&k.k_std_map_empty_11ab1106, k_std_map_empty_11ab1106__nm_init)) }

fn k_std_map_empty_11ab1106_k725186a2__nm_init() -> Tstd_Map_36675cd5 {
let mut t_0: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_3e7f2940>::new());
return Tstd_Map_36675cd5 { f_0: t_0 };
}

pub fn k_std_map_empty_11ab1106_k725186a2() -> Tstd_Map_36675cd5 { __NM_KS.with(|k| __nm_kget(&k.k_std_map_empty_11ab1106_k725186a2, k_std_map_empty_11ab1106_k725186a2__nm_init)) }

pub fn k_std_map_entries_4d45aaab(mut a0: Tstd_Map_36675cd5) -> Arc<Vec<Tstd_Tuple2_3e7f2940>> {
return a0.f_0;
}

pub fn k_std_map_get_16f2f139_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<String>) -> Tstd_Option_19c89ba9 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_19c89ba9;
x_0 = k_std_map_search_14818761_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_3e7f2940;
t_3 = k_std_map_entries_4d45aaab(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{"array: out of bounds"});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_5.f_1)) };
} else {
r_6 = __nm_c27e15a93c2c55271();
}
return r_6;
}

pub fn k_std_map_insert_04ec931b_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<String>, mut a3: Tstrata_kernel_blocks_ValueType) -> Tstd_Map_36675cd5 {
let mut x_0: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
x_0 = k_std_map_entries_4d45aaab(a1.clone());
x_1 = k_std_map_search_14818761_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_3e7f2940;
let mut t_5: Big;
t_4 = Tstd_Tuple2_3e7f2940 { f_0: a2, f_1: a3 };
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
let mut t_9: Tstd_Tuple2_3e7f2940;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_3e7f2940 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_06363829_u(x_0, t_8, t_9);
}
return Tstd_Map_36675cd5 { f_0: r_10 };
}

pub fn k_std_map_search_14818761_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<String>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<String>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_3e7f2940>>;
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
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_blocks_ValueType::C0 => {
r_0 = __nm_t72e17821cf34695f();
}
__nm_Tstrata_kernel_blocks_ValueType::C1 => {
r_0 = __nm_t9dc9fd89e92834aa();
}
__nm_Tstrata_kernel_blocks_ValueType::C2 => {
r_0 = __nm_t370f94ec1a1f27dc();
}
__nm_Tstrata_kernel_blocks_ValueType::C3 => {
r_0 = __nm_t516a6579558651cb();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_blocks_ValueType_eq_96df0bed_u(mut a0: Tstrata_kernel_blocks_ValueType, mut a1: Tstrata_kernel_blocks_ValueType) -> u8 {
let mut r_0: Big;
let mut x_1: Big;
let mut r_2: Big;
let mut x_3: Big;
let mut t_4: u8;
let mut r_6: u8;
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
let mut r_5: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
_ => {
r_5 = 1u8;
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
let mut t_0: u8;
let mut r_7: Tstd_Option_19c89ba9;
t_0 = __nm_seq(&*{a0.as_str()}, &*{"str"});
if (t_0) != 0 {
r_7 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1();
} else {
let mut t_1: u8;
let mut r_6: Tstd_Option_19c89ba9;
t_1 = __nm_seq(&*{a0.as_str()}, &*{"int"});
if (t_1) != 0 {
r_6 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0();
} else {
let mut t_2: u8;
let mut r_5: Tstd_Option_19c89ba9;
t_2 = __nm_seq(&*{a0.as_str()}, &*{"bool"});
if (t_2) != 0 {
r_5 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459();
} else {
let mut t_3: u8;
let mut r_4: Tstd_Option_19c89ba9;
t_3 = __nm_seq(&*{a0}, &*{"time"});
if (t_3) != 0 {
r_4 = k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8();
} else {
r_4 = __nm_c27e15a93c2c55271();
}
r_5 = r_4;
}
r_6 = r_5;
}
r_7 = r_6;
}
return r_7;
}

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459__nm_init() -> Tstd_Option_19c89ba9 {
let mut t_0: Tstrata_kernel_blocks_ValueType;
t_0 = __nm_c6cacad460f8b5200();
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_0)) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459() -> Tstd_Option_19c89ba9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459, k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459__nm_init)) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8__nm_init() -> Tstd_Option_19c89ba9 {
let mut t_0: Tstrata_kernel_blocks_ValueType;
t_0 = __nm_cd43cf8430bff6bdd();
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_0)) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8() -> Tstd_Option_19c89ba9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8, k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8__nm_init)) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1__nm_init() -> Tstd_Option_19c89ba9 {
let mut t_0: Tstrata_kernel_blocks_ValueType;
t_0 = __nm_cd5084462e5bf4812();
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_0)) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1() -> Tstd_Option_19c89ba9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1, k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1__nm_init)) }

fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0__nm_init() -> Tstd_Option_19c89ba9 {
let mut t_0: Tstrata_kernel_blocks_ValueType;
t_0 = __nm_c8f058f5f03bf6eb3();
return Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_0)) };
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0() -> Tstd_Option_19c89ba9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0, k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0__nm_init)) }

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstrata_types_Json, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut r_135: Tstrata_kernel_blocks_Walk;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
v_4 = __f0;
r_135 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o0(v_4, a0, a2, a3);
}
_ => {
r_135 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, __nm_t23ed1a47e93b3aea());
}
}
}
return r_135;
}

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_tfd54bc21bfb4e0e1(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = __nm_t168dc6d1c9ee3012(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e, k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e__nm_init)) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_tfd54bc21bfb4e0e1(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = __nm_t8d5005861083fa66(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = __nm_t6b20bd1b76e34ff2(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27, k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27__nm_init)) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_tfd54bc21bfb4e0e1(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = __nm_tcfc205f09bd04b06(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb, k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb__nm_init)) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_tfd54bc21bfb4e0e1(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = __nm_tc4cd55b2173477e5(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = __nm_t147bb94a94d87089(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c, k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c__nm_init)) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_tfd54bc21bfb4e0e1(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = __nm_t52ffb4f9d7f4fa50(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = __nm_t3acd338f821874c4(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_3; let __v = __nm_t9242bc83823735b9(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd, k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd__nm_init)) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_tfd54bc21bfb4e0e1(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = __nm_t9c754a9078ba8bb2(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = __nm_t168dc6d1c9ee3012(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89, k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89__nm_init)) }

fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = __nm_tfd54bc21bfb4e0e1(); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5, k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5__nm_init)) }

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_l_102(mut a0: u32) -> u8 {
return k_std_char_is_ascii_alnum_1395ebdd(a0);
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o0(mut v_4: Tstd_Map_3e2222ea, mut a0: Tstrata_kernel_blocks_Walk, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Tstd_Option_3ee93bd4;
let mut r_134: Tstrata_kernel_blocks_Walk;
let mut r_135: Tstrata_kernel_blocks_Walk;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_a108ffd7_u(t_5, v_4.clone(), __nm_tfd54bc21bfb4e0e1());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_134 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, __nm_t1bfabb63a7757d81());
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_7: Tstrata_types_Json;
v_7 = __f0;
r_134 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o1(v_7, a0, v_4, a2, a3);
}
_ => {
__nm_trap();
}
}
}
r_135 = r_134;
return r_135;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o1(mut v_7: Tstrata_types_Json, mut a0: Tstrata_kernel_blocks_Walk, mut v_4: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut r_133: Tstrata_kernel_blocks_Walk;
let mut r_134: Tstrata_kernel_blocks_Walk;
{ let __nm_s = v_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_10: Arc<String>;
v_10 = __f0;
r_133 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o2(v_10, a0, v_4, a2, a3);
}
_ => {
r_133 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, __nm_t1bfabb63a7757d81());
}
}
}
r_134 = r_133;
return r_134;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o2(mut v_10: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_4: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_11: u8;
let mut r_130: Tstrata_kernel_blocks_Walk;
let mut r_133: Tstrata_kernel_blocks_Walk;
t_11 = __nm_seq(&*{v_10.as_str()}, &*{"heading"});
if (t_11) != 0 {
r_130 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o3(a0, v_4, a2);
} else {
r_130 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o4(v_10, a0, v_4, a2, a3);
}
r_133 = r_130;
return r_133;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o3(mut a0: Tstrata_kernel_blocks_Walk, mut v_4: Tstd_Map_3e2222ea, mut a2: Arc<String>) -> Tstrata_kernel_blocks_Walk {
let mut t_12: Arc<Vec<Arc<String>>>;
let mut x_13: Tstrata_kernel_blocks_Walk;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Tstd_Option_3ee93bd4;
let mut r_27: u8;
let mut r_28: Tstrata_kernel_blocks_Walk;
let mut x_29: Tstrata_kernel_blocks_Walk;
let mut t_30: Tstd_Tuple2_44eaf6ca;
let mut r_34: Tstrata_kernel_blocks_Walk;
let mut r_130: Tstrata_kernel_blocks_Walk;
t_12 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89();
x_13 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_12, a2.clone());
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_a108ffd7_u(t_14, v_4.clone(), __nm_t9c754a9078ba8bb2());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_27 = 0u8;
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_16: Tstrata_types_Json;
let mut r_26: u8;
v_16 = __f0;
{ let __nm_s = v_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_18: Arc<String>;
let mut t_19: u8;
let mut t_20: u8;
let mut t_21: u8;
let mut t_22: u8;
v_18 = __f0;
t_19 = __nm_seq(&*{v_18.as_str()}, &*{"2"});
t_20 = __nm_seq(&*{v_18.as_str()}, &*{"3"});
t_21 = __nm_seq(&*{v_18}, &*{"4"});
t_22 = ((t_20) | (t_21));
r_26 = ((t_19) | (t_22));
}
_ => {
r_26 = 0u8;
}
}
}
r_27 = r_26;
}
_ => {
__nm_trap();
}
}
}
if (r_27) != 0 {
r_28 = x_13;
} else {
r_28 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_13, a2.clone(), __nm_te9f3aa9c7eaa1505());
}
x_29 = r_28;
t_30 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_29, v_4, __nm_t168dc6d1c9ee3012(), a2.clone());
{ let __nm_s = t_30.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_34 = t_30.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
let mut v_31: Arc<Vec<Tstrata_types_Json>>;
let mut t_32: Arc<String>;
let mut t_33: Big;
v_31 = __f0;
t_32 = __nm_cat(a2, &*{".inlines"});
t_33 = Big::S(0i64);
r_34 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_30.f_1, v_31, t_32, t_33);
}
_ => {
__nm_trap();
}
}
}
r_130 = r_34;
return r_130;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o4(mut v_10: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_4: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_35: u8;
let mut r_129: Tstrata_kernel_blocks_Walk;
let mut r_130: Tstrata_kernel_blocks_Walk;
t_35 = __nm_seq(&*{v_10.as_str()}, &*{"paragraph"});
if (t_35) != 0 {
let mut t_36: Arc<Vec<Arc<String>>>;
let mut x_37: Tstrata_kernel_blocks_Walk;
let mut t_38: Tstd_Tuple2_44eaf6ca;
let mut r_42: Tstrata_kernel_blocks_Walk;
t_36 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e();
x_37 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_36, a2.clone());
t_38 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_37, v_4, __nm_t168dc6d1c9ee3012(), a2.clone());
{ let __nm_s = t_38.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_42 = t_38.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
let mut v_39: Arc<Vec<Tstrata_types_Json>>;
let mut t_40: Arc<String>;
let mut t_41: Big;
v_39 = __f0;
t_40 = __nm_cat(a2, &*{".inlines"});
t_41 = Big::S(0i64);
r_42 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_38.f_1, v_39, t_40, t_41);
}
_ => {
__nm_trap();
}
}
}
r_129 = r_42;
} else {
r_129 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_o5(v_10, a0, v_4, a2, a3);
}
r_130 = r_129;
return r_130;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_o5(mut v_10: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_4: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_43: u8;
let mut r_128: Tstrata_kernel_blocks_Walk;
let mut r_129: Tstrata_kernel_blocks_Walk;
t_43 = __nm_seq(&*{v_10.as_str()}, &*{"quote"});
if (t_43) != 0 {
let mut t_44: Arc<Vec<Arc<String>>>;
let mut x_45: Tstrata_kernel_blocks_Walk;
let mut t_46: Big;
let mut t_47: u8;
let mut r_58: Tstrata_kernel_blocks_Walk;
t_44 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb();
x_45 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_44, a2.clone());
t_46 = k_strata_kernel_blocks_MAX_QUOTE_DEPTH_10f00a7f(0u8);
t_47 = __nm_ble(t_46, a3.clone());
if (t_47) != 0 {
let mut t_48: Big;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
t_48 = k_strata_kernel_blocks_MAX_QUOTE_DEPTH_10f00a7f(0u8);
t_49 = __nm_bdec(t_48);
t_50 = __nm_cat(t_49, &*{" deep"});
t_51 = __nm_cat(__nm_td6990c913e6b9440(), &*{t_50});
r_58 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_45, a2, t_51);
} else {
let mut t_52: Tstd_Tuple2_44eaf6ca;
let mut r_57: Tstrata_kernel_blocks_Walk;
t_52 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_45, v_4, __nm_tcfc205f09bd04b06(), a2.clone());
{ let __nm_s = t_52.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_57 = t_52.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
let mut v_53: Arc<Vec<Tstrata_types_Json>>;
let mut t_54: Arc<String>;
let mut t_55: Big;
let mut t_56: Big;
v_53 = __f0;
t_54 = __nm_cat(a2, &*{".blocks"});
t_55 = Big::S(1i64);
t_56 = __nm_badd(a3, t_55);
r_57 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u(t_52.f_1, v_53, t_54, t_56);
}
_ => {
__nm_trap();
}
}
}
r_58 = r_57;
}
r_128 = r_58;
} else {
let mut t_59: u8;
let mut r_127: Tstrata_kernel_blocks_Walk;
t_59 = __nm_seq(&*{v_10.as_str()}, &*{"list"});
if (t_59) != 0 {
let mut t_60: Arc<Vec<Arc<String>>>;
let mut x_61: Tstrata_kernel_blocks_Walk;
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_63: Tstd_Option_3ee93bd4;
let mut r_71: u8;
let mut r_72: Tstrata_kernel_blocks_Walk;
let mut x_73: Tstrata_kernel_blocks_Walk;
let mut t_74: Tstd_Tuple2_44eaf6ca;
let mut r_96: Tstrata_kernel_blocks_Walk;
t_60 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27();
x_61 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_60, a2.clone());
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = k_std_map_get_a108ffd7_u(t_62, v_4.clone(), __nm_t8d5005861083fa66());
{ let __nm_s = t_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_71 = 0u8;
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_64: Tstrata_types_Json;
let mut r_70: u8;
v_64 = __f0;
{ let __nm_s = v_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C1(__f0) => {
r_70 = 1u8;
}
_ => {
r_70 = 0u8;
}
}
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
if (r_71) != 0 {
r_72 = x_61;
} else {
r_72 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_61, a2.clone(), __nm_tbb2bf3380f1b6dba());
}
x_73 = r_72;
t_74 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_73, v_4, __nm_t6b20bd1b76e34ff2(), a2.clone());
{ let __nm_s = t_74.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_96 = t_74.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
let mut v_75: Arc<Vec<Tstrata_types_Json>>;
let mut t_76: Big;
let mut t_77: Tstd_Tuple2_0828bfdf;
let mut t_78: Tstd_Tuple2_0828bfdf;
let mut t_80: u64;
let mut t_81: u64;
v_75 = __f0;
t_76 = Big::S(0i64);
t_77 = Tstd_Tuple2_0828bfdf { f_0: t_74.f_1, f_1: t_76 };
t_78 = t_77;
t_80 = 0u64;
t_81 = (v_75.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.blocks.Walk.block");
let mut t_79: Tstrata_types_Json;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut x_86: Arc<String>;
let mut r_93: Tstrata_kernel_blocks_Walk;
let mut t_94: Big;
let mut t_95: Big;
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = v_75[__nm_ix(t_80)].clone();
t_83 = __nm_bdec(t_78.f_1.clone());
t_84 = __nm_cat(t_83, &*{"]"});
t_85 = __nm_cat(__nm_td063f340f64eafc6(), &*{t_84});
x_86 = __nm_cat(a2.clone(), &*{t_85});
{ let __nm_s = t_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_90: Arc<Vec<Tstrata_types_Json>>;
let mut t_91: Big;
v_90 = __f0;
t_91 = Big::S(0i64);
r_93 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_78.f_0, v_90, x_86, t_91);
}
_ => {
r_93 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_78.f_0, x_86, __nm_t318883485668d40f());
}
}
}
t_94 = Big::S(1i64);
t_95 = __nm_badd(t_78.f_1, t_94);
t_78 = Tstd_Tuple2_0828bfdf { f_0: r_93, f_1: t_95 };
t_80 = (t_80).wrapping_add(1u64);
}
r_96 = t_78.f_0;
}
_ => {
__nm_trap();
}
}
}
r_127 = r_96;
} else {
let mut t_97: u8;
let mut r_126: Tstrata_kernel_blocks_Walk;
t_97 = __nm_seq(&*{v_10.as_str()}, &*{"code"});
if (t_97) != 0 {
let mut t_98: Arc<Vec<Arc<String>>>;
let mut x_99: Tstrata_kernel_blocks_Walk;
let mut t_100: Tstd_Tuple2_4ed55efb;
let mut r_106: Tstrata_kernel_blocks_Walk;
let mut x_107: Tstrata_kernel_blocks_Walk;
let mut t_108: Tstd_Tuple2_4ed55efb;
t_98 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c();
x_99 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_98, a2.clone());
t_100 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_99, v_4.clone(), __nm_tc4cd55b2173477e5(), a2.clone());
{ let __nm_s = t_100.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_106 = t_100.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_101: Arc<String>;
let mut t_103: Arc<dyn Fn(u32) -> u8>;
let mut t_104: u8;
let mut r_105: Tstrata_kernel_blocks_Walk;
v_101 = __f0;
t_103 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_Walk_block_bdf8931a_u_l_102(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_104 = k_std_str_all_chars_2cab6ee1_u(v_101, t_103);
if (t_104) != 0 {
r_105 = t_100.f_1;
} else {
r_105 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_100.f_1, a2.clone(), __nm_tbb18c4ab865316b5());
}
r_106 = r_105;
}
_ => {
__nm_trap();
}
}
}
x_107 = r_106;
t_108 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_107, v_4, __nm_t147bb94a94d87089(), a2);
r_126 = t_108.f_1;
} else {
let mut t_109: u8;
let mut r_125: Tstrata_kernel_blocks_Walk;
t_109 = __nm_seq(&*{v_10.as_str()}, &*{"figure"});
if (t_109) != 0 {
let mut t_110: Arc<Vec<Arc<String>>>;
let mut x_111: Tstrata_kernel_blocks_Walk;
let mut t_112: Tstd_Tuple2_4ed55efb;
let mut r_116: Tstrata_kernel_blocks_Walk;
let mut x_117: Tstrata_kernel_blocks_Walk;
let mut t_118: Tstd_Tuple2_4ed55efb;
let mut t_119: Tstd_Tuple2_4ed55efb;
t_110 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd();
x_111 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_110, a2.clone());
t_112 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_111, v_4.clone(), __nm_t52ffb4f9d7f4fa50(), a2.clone());
{ let __nm_s = t_112.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_116 = t_112.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_113: Arc<String>;
let mut t_114: u8;
let mut r_115: Tstrata_kernel_blocks_Walk;
v_113 = __f0;
t_114 = k_strata_kernel_blocks_allowed_media_path_b879fa41(v_113);
if (t_114) != 0 {
r_115 = t_112.f_1;
} else {
r_115 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_112.f_1, a2.clone(), __nm_tbee0c40b8cf09371());
}
r_116 = r_115;
}
_ => {
__nm_trap();
}
}
}
x_117 = r_116;
t_118 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_117, v_4.clone(), __nm_t3acd338f821874c4(), a2.clone());
t_119 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(t_118.f_1, v_4, __nm_t9242bc83823735b9(), a2);
r_125 = t_119.f_1;
} else {
let mut t_120: u8;
let mut r_124: Tstrata_kernel_blocks_Walk;
t_120 = __nm_seq(&*{v_10.as_str()}, &*{"rule"});
if (t_120) != 0 {
let mut t_121: Arc<Vec<Arc<String>>>;
t_121 = k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5();
r_124 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4, t_121, a2);
} else {
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
t_122 = k_strata_kernel_debug_str_366768f8(v_10);
t_123 = __nm_cat(t_122, &*{" is not a block type"});
r_124 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_123);
}
r_125 = r_124;
}
r_126 = r_125;
}
r_127 = r_126;
}
r_128 = r_127;
}
r_129 = r_128;
return r_129;
}

pub fn k_strata_kernel_blocks_Walk_blocks_df8edcae_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<Vec<Tstrata_types_Json>>, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Big;
let mut t_1: Tstd_Tuple2_0828bfdf;
let mut t_2: Tstd_Tuple2_0828bfdf;
let mut t_4: u64;
let mut t_5: u64;
t_0 = Big::S(0i64);
t_1 = Tstd_Tuple2_0828bfdf { f_0: a0, f_1: t_0 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.blocks.Walk.blocks");
let mut t_3: Tstrata_types_Json;
let mut t_7: u8;
let mut r_14: Tstrata_kernel_blocks_Walk;
let mut t_15: Big;
let mut t_16: Big;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
t_7 = t_2.f_0.f_2.clone();
if (t_7) != 0 {
r_14 = t_2.f_0;
} else {
let mut t_8: Tstd_Tuple2_aaaa6434;
let mut r_13: Tstrata_kernel_blocks_Walk;
t_8 = k_strata_kernel_blocks_Walk_count_522e591e_u(t_2.f_0, a2.clone());
if (t_8.f_0) != 0 {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_9 = __nm_bdec(t_2.f_1.clone());
t_10 = __nm_cat(t_9, &*{"]"});
t_11 = __nm_cat(__nm_t1cbe2c3134e0ac8e(), &*{t_10});
t_12 = __nm_cat(a2.clone(), &*{t_11});
r_13 = k_strata_kernel_blocks_Walk_block_bdf8931a_u(t_8.f_1, t_3, t_12, a3.clone());
} else {
r_13 = t_8.f_1;
}
r_14 = r_13;
}
t_15 = Big::S(1i64);
t_16 = __nm_badd(t_2.f_1, t_15);
t_2 = Tstd_Tuple2_0828bfdf { f_0: r_14, f_1: t_16 };
t_4 = (t_4).wrapping_add(1u64);
}
return t_2.f_0;
}

pub fn k_strata_kernel_blocks_Walk_count_522e591e_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<String>) -> Tstd_Tuple2_aaaa6434 {
let mut t_0: Big;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_13: Tstd_Tuple2_aaaa6434;
t_0 = Big::S(1i64);
x_1 = __nm_badd(a0.f_1, t_0);
t_2 = k_strata_kernel_blocks_MAX_NODES_e499c4f3(0u8);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
let mut r_11: Tstd_Tuple2_aaaa6434;
if (a0.f_2.clone()) != 0 {
let mut t_4: Tstrata_kernel_blocks_Walk;
t_4 = Tstrata_kernel_blocks_Walk { f_0: a0.f_0, f_1: x_1, f_2: a0.f_2 };
r_11 = Tstd_Tuple2_aaaa6434 { f_0: 0u8, f_1: t_4 };
} else {
let mut t_5: Tstrata_kernel_blocks_Walk;
let mut t_6: Big;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_kernel_blocks_Walk;
t_5 = Tstrata_kernel_blocks_Walk { f_0: a0.f_0, f_1: x_1, f_2: 1u8 };
t_6 = k_strata_kernel_blocks_MAX_NODES_e499c4f3(0u8);
t_7 = __nm_bdec(t_6);
t_8 = __nm_cat(t_7, &*{" nodes"});
t_9 = __nm_cat(__nm_t71e095ff66aad76d(), &*{t_8});
t_10 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_5, a1, t_9);
r_11 = Tstd_Tuple2_aaaa6434 { f_0: 0u8, f_1: t_10 };
}
r_13 = r_11;
} else {
let mut t_12: Tstrata_kernel_blocks_Walk;
t_12 = Tstrata_kernel_blocks_Walk { f_0: a0.f_0, f_1: x_1, f_2: a0.f_2 };
r_13 = Tstd_Tuple2_aaaa6434 { f_0: 1u8, f_1: t_12 };
}
return r_13;
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstrata_types_Json, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut r_110: Tstrata_kernel_blocks_Walk;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
v_4 = __f0;
r_110 = k_strata_kernel_blocks_Walk_inline_803234a3_u_o0(v_4, a0, a2, a3);
}
_ => {
r_110 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, __nm_t23ed1a47e93b3aea());
}
}
}
return r_110;
}

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_tfd54bc21bfb4e0e1(); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = __nm_t147bb94a94d87089(); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b, k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b__nm_init)) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_tfd54bc21bfb4e0e1(); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = __nm_t6963dc8661045ac2(); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824, k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824__nm_init)) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_tfd54bc21bfb4e0e1(); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = __nm_t8d1267e8e8f39ebf(); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = __nm_t6963dc8661045ac2(); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047, k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047__nm_init)) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_tfd54bc21bfb4e0e1(); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = __nm_tb3567205c278791d(); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = __nm_td51c43696dd2e823(); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b, k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b__nm_init)) }

fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_tfd54bc21bfb4e0e1(); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = __nm_tb3567205c278791d(); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1, k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1__nm_init)) }

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_o0(mut v_4: Tstd_Map_3e2222ea, mut a0: Tstrata_kernel_blocks_Walk, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Tstd_Option_3ee93bd4;
let mut r_109: Tstrata_kernel_blocks_Walk;
let mut r_110: Tstrata_kernel_blocks_Walk;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_a108ffd7_u(t_5, v_4.clone(), __nm_tfd54bc21bfb4e0e1());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_109 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, __nm_t1bfabb63a7757d81());
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_7: Tstrata_types_Json;
v_7 = __f0;
r_109 = k_strata_kernel_blocks_Walk_inline_803234a3_u_o1(v_7, a0, v_4, a2, a3);
}
_ => {
__nm_trap();
}
}
}
r_110 = r_109;
return r_110;
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_o1(mut v_7: Tstrata_types_Json, mut a0: Tstrata_kernel_blocks_Walk, mut v_4: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut r_108: Tstrata_kernel_blocks_Walk;
let mut r_109: Tstrata_kernel_blocks_Walk;
{ let __nm_s = v_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_10: Arc<String>;
v_10 = __f0;
r_108 = k_strata_kernel_blocks_Walk_inline_803234a3_u_o2(v_10, a0, v_4, a2, a3);
}
_ => {
r_108 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, __nm_t1bfabb63a7757d81());
}
}
}
r_109 = r_108;
return r_109;
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_o2(mut v_10: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_4: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_11: u8;
let mut t_12: u8;
let mut t_13: u8;
let mut r_105: Tstrata_kernel_blocks_Walk;
let mut r_108: Tstrata_kernel_blocks_Walk;
t_11 = __nm_seq(&*{v_10.as_str()}, &*{"text"});
t_12 = __nm_seq(&*{v_10.as_str()}, &*{"code"});
t_13 = ((t_11) | (t_12));
if (t_13) != 0 {
let mut t_14: Arc<Vec<Arc<String>>>;
let mut x_15: Tstrata_kernel_blocks_Walk;
let mut t_16: Tstd_Tuple2_4ed55efb;
t_14 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b();
x_15 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_14, a2.clone());
t_16 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_15, v_4, __nm_t147bb94a94d87089(), a2);
r_105 = t_16.f_1;
} else {
r_105 = k_strata_kernel_blocks_Walk_inline_803234a3_u_o3(v_10, a0, v_4, a2, a3);
}
r_108 = r_105;
return r_108;
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_o3(mut v_10: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_4: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_17: u8;
let mut t_18: u8;
let mut t_19: u8;
let mut t_20: u8;
let mut t_21: u8;
let mut r_104: Tstrata_kernel_blocks_Walk;
let mut r_105: Tstrata_kernel_blocks_Walk;
t_17 = __nm_seq(&*{v_10.as_str()}, &*{"em"});
t_18 = __nm_seq(&*{v_10.as_str()}, &*{"strong"});
t_19 = __nm_seq(&*{v_10.as_str()}, &*{"link"});
t_20 = ((t_18) | (t_19));
t_21 = ((t_17) | (t_20));
if (t_21) != 0 {
r_104 = k_strata_kernel_blocks_Walk_inline_803234a3_u_o4(v_10, a0, v_4, a2, a3);
} else {
r_104 = k_strata_kernel_blocks_Walk_inline_803234a3_u_o5(v_10, a0, v_4, a2);
}
r_105 = r_104;
return r_105;
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_o4(mut v_10: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_4: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_22: u8;
let mut r_25: Tstrata_kernel_blocks_Walk;
let mut x_26: Tstrata_kernel_blocks_Walk;
let mut t_27: u8;
let mut r_33: Tstrata_kernel_blocks_Walk;
let mut x_34: Tstrata_kernel_blocks_Walk;
let mut t_35: Big;
let mut t_36: u8;
let mut r_47: Tstrata_kernel_blocks_Walk;
let mut r_104: Tstrata_kernel_blocks_Walk;
t_22 = __nm_seq(&*{v_10.as_str()}, &*{"link"});
if (t_22) != 0 {
let mut t_23: Arc<Vec<Arc<String>>>;
t_23 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047();
r_25 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_23, a2.clone());
} else {
let mut t_24: Arc<Vec<Arc<String>>>;
t_24 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824();
r_25 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_24, a2.clone());
}
x_26 = r_25;
t_27 = __nm_seq(&*{v_10}, &*{"link"});
if (t_27) != 0 {
let mut t_28: Tstd_Tuple2_4ed55efb;
let mut r_32: Tstrata_kernel_blocks_Walk;
t_28 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_26, v_4.clone(), __nm_t8d1267e8e8f39ebf(), a2.clone());
{ let __nm_s = t_28.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_32 = t_28.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_29: Arc<String>;
let mut t_30: u8;
let mut r_31: Tstrata_kernel_blocks_Walk;
v_29 = __f0;
t_30 = k_strata_kernel_blocks_allowed_href_4ab67ea3(v_29);
if (t_30) != 0 {
r_31 = t_28.f_1;
} else {
r_31 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_28.f_1, a2.clone(), __nm_t07f085835daf6bc9());
}
r_32 = r_31;
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
} else {
r_33 = x_26;
}
x_34 = r_33;
t_35 = k_strata_kernel_blocks_MAX_INLINE_DEPTH_b9715c84(0u8);
t_36 = __nm_ble(t_35, a3.clone());
if (t_36) != 0 {
let mut t_37: Big;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
t_37 = k_strata_kernel_blocks_MAX_INLINE_DEPTH_b9715c84(0u8);
t_38 = __nm_bdec(t_37);
t_39 = __nm_cat(t_38, &*{" deep"});
t_40 = __nm_cat(__nm_t73a0c1fd18b07a91(), &*{t_39});
r_47 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_34, a2, t_40);
} else {
let mut t_41: Tstd_Tuple2_44eaf6ca;
let mut r_46: Tstrata_kernel_blocks_Walk;
t_41 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_34, v_4, __nm_t6963dc8661045ac2(), a2.clone());
{ let __nm_s = t_41.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_46 = t_41.f_1;
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
let mut v_42: Arc<Vec<Tstrata_types_Json>>;
let mut t_43: Arc<String>;
let mut t_44: Big;
let mut t_45: Big;
v_42 = __f0;
t_43 = __nm_cat(a2, &*{".children"});
t_44 = Big::S(1i64);
t_45 = __nm_badd(a3, t_44);
r_46 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_41.f_1, v_42, t_43, t_45);
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
}
r_104 = r_47;
return r_104;
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u_o5(mut v_10: Arc<String>, mut a0: Tstrata_kernel_blocks_Walk, mut v_4: Tstd_Map_3e2222ea, mut a2: Arc<String>) -> Tstrata_kernel_blocks_Walk {
let mut t_48: u8;
let mut r_103: Tstrata_kernel_blocks_Walk;
let mut r_104: Tstrata_kernel_blocks_Walk;
t_48 = __nm_seq(&*{v_10.as_str()}, &*{"token"});
if (t_48) != 0 {
let mut t_49: Arc<Vec<Arc<String>>>;
let mut x_50: Tstrata_kernel_blocks_Walk;
let mut t_51: Tstd_Tuple2_4ed55efb;
let mut r_61: Tstrata_kernel_blocks_Walk;
t_49 = k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1();
x_50 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_49, a2.clone());
t_51 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_50, v_4, __nm_tb3567205c278791d(), a2.clone());
{ let __nm_s = t_51.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_61 = t_51.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_52: Arc<String>;
let mut t_53: u8;
let mut r_60: Tstrata_kernel_blocks_Walk;
v_52 = __f0;
t_53 = k_strata_kernel_blocks_is_name_8ec86330(v_52.clone());
if (t_53) != 0 {
let mut t_54: Tstrata_kernel_blocks_Analysis;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Set_284063f7;
let mut t_57: Tstrata_kernel_blocks_Analysis;
let mut t_58: Big;
let mut t_59: u8;
t_54 = t_51.f_1.f_0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_set_insert_9d1a40e7_u(t_55, t_54.f_1, v_52);
t_57 = Tstrata_kernel_blocks_Analysis { f_0: t_54.f_0, f_1: t_56, f_2: t_54.f_2 };
t_58 = t_51.f_1.f_1.clone();
t_59 = t_51.f_1.f_2;
r_60 = Tstrata_kernel_blocks_Walk { f_0: t_57, f_1: t_58, f_2: t_59 };
} else {
r_60 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_51.f_1, a2, __nm_t37c9c71d75dc094a());
}
r_61 = r_60;
}
_ => {
__nm_trap();
}
}
}
r_103 = r_61;
} else {
let mut t_62: u8;
let mut r_102: Tstrata_kernel_blocks_Walk;
t_62 = __nm_seq(&*{v_10.as_str()}, &*{"value"});
if (t_62) != 0 {
let mut t_63: Arc<Vec<Arc<String>>>;
let mut x_64: Tstrata_kernel_blocks_Walk;
let mut t_65: Tstd_Tuple2_4ed55efb;
let mut t_66: Tstd_Tuple2_4ed55efb;
let mut r_72: Tstd_Tuple2_9e2e33cb;
let mut r_99: Tstrata_kernel_blocks_Walk;
t_63 = k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b();
x_64 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_63, a2.clone());
t_65 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_64, v_4.clone(), __nm_tb3567205c278791d(), a2.clone());
t_66 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(t_65.f_1, v_4, __nm_td51c43696dd2e823(), a2.clone());
{ let __nm_s = t_66.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_67: Tstd_Option_19c89ba9;
t_67 = __nm_c27e15a93c2c55271();
r_72 = Tstd_Tuple2_9e2e33cb { f_0: t_67, f_1: t_66.f_1 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_68: Arc<String>;
let mut x_69: Tstd_Option_19c89ba9;
let mut r_71: Tstrata_kernel_blocks_Walk;
v_68 = __f0;
x_69 = k_strata_kernel_blocks_ValueType_parse_8ea9a138(v_68);
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_19c89ba9::C0 => {
r_71 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_66.f_1, a2.clone(), __nm_te0f326f99ea77ff5());
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
r_71 = t_66.f_1;
}
_ => {
__nm_trap();
}
}
}
r_72 = Tstd_Tuple2_9e2e33cb { f_0: x_69, f_1: r_71 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_99 = r_72.f_1;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_73: Arc<String>;
let mut t_74: u8;
let mut r_98: Tstrata_kernel_blocks_Walk;
v_73 = __f0;
t_74 = k_strata_kernel_blocks_is_name_8ec86330(v_73.clone());
if (t_74) != 0 {
let mut r_97: Tstrata_kernel_blocks_Walk;
{ let __nm_s = r_72.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19c89ba9::C0 => {
r_97 = r_72.f_1;
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
let mut v_75: Tstrata_kernel_blocks_ValueType;
let mut t_76: Tstrata_kernel_blocks_Analysis;
let mut t_77: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_78: Tstd_Option_19c89ba9;
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_80: Tstd_Map_36675cd5;
let mut t_81: Tstrata_kernel_blocks_Analysis;
let mut t_82: Big;
let mut t_83: u8;
let mut x_84: Tstrata_kernel_blocks_Walk;
let mut r_96: Tstrata_kernel_blocks_Walk;
v_75 = __f0;
t_76 = r_72.f_1.f_0.clone();
t_77 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_78 = k_std_map_get_16f2f139_u(t_77, t_76.f_2.clone(), v_73.clone());
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_80 = k_std_map_insert_04ec931b_u(t_79, t_76.f_2, v_73.clone(), v_75.clone());
t_81 = Tstrata_kernel_blocks_Analysis { f_0: t_76.f_0, f_1: t_76.f_1, f_2: x_80 };
t_82 = r_72.f_1.f_1.clone();
t_83 = r_72.f_1.f_2;
x_84 = Tstrata_kernel_blocks_Walk { f_0: t_81, f_1: t_82, f_2: t_83 };
{ let __nm_s = x_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19c89ba9::C0 => {
r_96 = x_84;
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
let mut v_85: Tstrata_kernel_blocks_ValueType;
let mut t_86: u8;
let mut r_95: Tstrata_kernel_blocks_Walk;
v_85 = __f0;
t_86 = k_strata_kernel_blocks_ValueType_eq_96df0bed_u(v_85.clone(), v_75.clone());
if (t_86) != 0 {
r_95 = x_84;
} else {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
t_87 = k_strata_kernel_blocks_ValueType_as_str_72618c32(v_75);
t_88 = k_strata_kernel_blocks_ValueType_as_str_72618c32(v_85);
t_89 = __nm_cat(t_88, &*{" before"});
t_90 = __nm_cat(__nm_t05abde719ee658d4(), &*{t_89});
t_91 = __nm_cat(t_87, &*{t_90});
t_92 = __nm_cat(__nm_tb844b53cac621fd2(), &*{t_91});
t_93 = __nm_cat(v_73, &*{t_92});
t_94 = __nm_cat(__nm_t63dc456bc8e95170(), &*{t_93});
r_95 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_84, a2, t_94);
}
r_96 = r_95;
}
_ => {
__nm_trap();
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
r_98 = r_97;
} else {
r_98 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(r_72.f_1, a2, __nm_t383311c7850c016c());
}
r_99 = r_98;
}
_ => {
__nm_trap();
}
}
}
r_102 = r_99;
} else {
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
t_100 = k_strata_kernel_debug_str_366768f8(v_10);
t_101 = __nm_cat(t_100, &*{" is not an inline type"});
r_102 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_101);
}
r_103 = r_102;
}
r_104 = r_103;
return r_104;
}

pub fn k_strata_kernel_blocks_Walk_inlines_ea71072e_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<Vec<Tstrata_types_Json>>, mut a2: Arc<String>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Big;
let mut t_1: Tstd_Tuple2_0828bfdf;
let mut t_2: Tstd_Tuple2_0828bfdf;
let mut t_4: u64;
let mut t_5: u64;
t_0 = Big::S(0i64);
t_1 = Tstd_Tuple2_0828bfdf { f_0: a0, f_1: t_0 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.blocks.Walk.inlines");
let mut t_3: Tstrata_types_Json;
let mut t_7: u8;
let mut r_14: Tstrata_kernel_blocks_Walk;
let mut t_15: Big;
let mut t_16: Big;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
t_7 = t_2.f_0.f_2.clone();
if (t_7) != 0 {
r_14 = t_2.f_0;
} else {
let mut t_8: Tstd_Tuple2_aaaa6434;
let mut r_13: Tstrata_kernel_blocks_Walk;
t_8 = k_strata_kernel_blocks_Walk_count_522e591e_u(t_2.f_0, a2.clone());
if (t_8.f_0) != 0 {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_9 = __nm_bdec(t_2.f_1.clone());
t_10 = __nm_cat(t_9, &*{"]"});
t_11 = __nm_cat(__nm_t1cbe2c3134e0ac8e(), &*{t_10});
t_12 = __nm_cat(a2.clone(), &*{t_11});
r_13 = k_strata_kernel_blocks_Walk_inline_803234a3_u(t_8.f_1, t_3, t_12, a3.clone());
} else {
r_13 = t_8.f_1;
}
r_14 = r_13;
}
t_15 = Big::S(1i64);
t_16 = __nm_badd(t_2.f_1, t_15);
t_2 = Tstd_Tuple2_0828bfdf { f_0: r_14, f_1: t_16 };
t_4 = (t_4).wrapping_add(1u64);
}
return t_2.f_0;
}

pub fn k_strata_kernel_blocks_Walk_list_1063085f_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstd_Tuple2_44eaf6ca {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_3ee93bd4;
let mut r_28: Tstd_Tuple2_44eaf6ca;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_a108ffd7_u(t_0, a1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_2: Tstd_Option_dd0b56c6;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_kernel_blocks_Walk;
t_2 = __nm_caed646f57eb0376d();
t_3 = __nm_cat(__nm_tdace191f86c8461e(), &*{a2});
t_4 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_3);
r_28 = Tstd_Tuple2_44eaf6ca { f_0: t_2, f_1: t_4 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_5: Tstrata_types_Json;
let mut r_27: Tstd_Tuple2_44eaf6ca;
v_5 = __f0;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_21: Arc<Vec<Tstrata_types_Json>>;
let mut t_22: Tstd_Option_dd0b56c6;
v_21 = __f0;
t_22 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C1(v_21)) };
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_22, f_1: a0 };
}
_ => {
let mut t_6: Tstd_Option_dd0b56c6;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_kernel_blocks_Walk;
t_6 = __nm_caed646f57eb0376d();
t_7 = __nm_cat(a2, &*{" is not a list"});
t_8 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_7);
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_6, f_1: t_8 };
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

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<Vec<Arc<String>>>, mut a3: Arc<String>) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Tstrata_kernel_blocks_Walk;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_keys_8a6066dc(a1);
t_1 = a0;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.blocks.Walk.only");
let mut t_2: Arc<String>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_9: u8;
let mut r_13: Tstrata_kernel_blocks_Walk;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_8 = { let __c0 = t_2.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_blocks_Walk_only_4e8a9c27_u_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_9 = k_std_array_any_2cbde623_u(t_8, a2.clone());
if (t_9) != 0 {
r_13 = t_1;
} else {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_10 = k_strata_kernel_debug_str_366768f8(t_2);
t_11 = __nm_cat(t_10, &*{", which its type does not"});
t_12 = __nm_cat(__nm_t4153aa9ca6ed32a2(), &*{t_11});
r_13 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_1, a3.clone(), t_12);
}
t_1 = r_13;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u_l_6(mut cp_7: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_7});
}

pub fn k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_12: Tstrata_kernel_blocks_Walk;
t_0 = a0.f_0.f_0.clone();
t_1 = __nm_bofu(((({t_0}.len() as u64)) as u128));
t_2 = k_strata_kernel_blocks_MAX_PROBLEMS_8095407d(0u8);
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_9: Tstd_Set_284063f7;
let mut t_10: Tstd_Map_36675cd5;
let mut t_11: Tstrata_kernel_blocks_Analysis;
t_4 = a0.f_0.f_0.clone();
t_5 = __nm_cat(__nm_t845cbaf71d78daef(), &*{a2});
t_6 = __nm_cat(a1, &*{t_5});
t_7 = __nm_cat(__nm_tf9665622757f42fe(), &*{t_6});
t_8 = { let mut __t = t_4; let __v = t_7; __nm_push("strata.kernel.blocks.Walk.problem", &mut __t, __v); __t };
t_9 = a0.f_0.f_1.clone();
t_10 = a0.f_0.f_2;
t_11 = Tstrata_kernel_blocks_Analysis { f_0: t_8, f_1: t_9, f_2: t_10 };
r_12 = Tstrata_kernel_blocks_Walk { f_0: t_11, f_1: a0.f_1, f_2: a0.f_2 };
} else {
r_12 = a0;
}
return r_12;
}

pub fn k_strata_kernel_blocks_Walk_string_0ec854f2_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstd_Tuple2_4ed55efb {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_3ee93bd4;
let mut r_28: Tstd_Tuple2_4ed55efb;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_a108ffd7_u(t_0, a1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_kernel_blocks_Walk;
t_2 = __nm_ce976b50b3a22bcf2();
t_3 = __nm_cat(__nm_tdace191f86c8461e(), &*{a2});
t_4 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_3);
r_28 = Tstd_Tuple2_4ed55efb { f_0: t_2, f_1: t_4 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_5: Tstrata_types_Json;
let mut r_27: Tstd_Tuple2_4ed55efb;
v_5 = __f0;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_17: Arc<String>;
let mut t_18: Tstd_Option_ac72a09a;
v_17 = __f0;
t_18 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_17)) };
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_18, f_1: a0 };
}
_ => {
let mut t_6: Tstd_Option_ac72a09a;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_kernel_blocks_Walk;
t_6 = __nm_ce976b50b3a22bcf2();
t_7 = __nm_cat(a2, &*{" is not text"});
t_8 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_7);
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_6, f_1: t_8 };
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

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3(mut a0: Arc<String>) -> u8 {
let mut x_0: Arc<String>;
let mut t_1: u8;
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut t_7: u8;
let mut t_8: u8;
let mut t_9: u8;
let mut t_10: u8;
let mut t_11: u8;
let mut t_12: u8;
let mut t_16: Arc<dyn Fn(u32) -> u8>;
let mut t_17: u8;
let mut t_18: u8;
x_0 = k_std_str_lower_ascii_e68674d5(a0.clone());
t_1 = k_std_str_starts_with_27c40306_u(a0.clone(), __nm_t1e6a7ad1038bccc8());
t_2 = k_std_str_starts_with_27c40306_u(a0.clone(), __nm_tc22facc3875ddbe8());
t_3 = ((t_2) ^ (1u8));
t_4 = ((t_1) & (t_3));
t_5 = k_std_str_starts_with_27c40306_u(a0.clone(), __nm_t35a775124da7c412());
t_6 = k_std_str_starts_with_27c40306_u(x_0.clone(), __nm_t58e04f9486f6852f());
t_7 = k_std_str_starts_with_27c40306_u(x_0.clone(), __nm_t6f1b48f676662b38());
t_8 = k_std_str_starts_with_27c40306_u(x_0, __nm_tb60035a18ae29c13());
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
let mut t_14: u8;
let mut r_15: u8;
t_14 = k_std_char_is_control_b4631d9b(a0);
if (t_14) != 0 {
r_15 = 1u8;
} else {
r_15 = k_std_char_is_whitespace_b1bb973e(a0);
}
return r_15;
}

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut t_1: u8;
let mut t_2: u8;
let mut t_20: Arc<dyn Fn(u32) -> u8>;
let mut t_21: u8;
let mut t_22: u8;
t_0 = k_std_str_starts_with_27c40306_u(a0.clone(), __nm_t8c11e0bb4aa165bd());
t_1 = k_std_str_contains_d3ca5232_u(a0.clone(), __nm_t50209ed4d5fca3a6());
t_2 = ((t_1) ^ (1u8));
t_20 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_allowed_media_path_b879fa41_l_3(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_21 = k_std_str_all_chars_2cab6ee1_u(a0, t_20);
t_22 = ((t_2) & (t_21));
return ((t_0) & (t_22));
}

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41_l_3(mut a0: u32) -> u8 {
let mut t_4: u8;
let mut r_19: u8;
t_4 = k_std_char_is_ascii_alnum_1395ebdd(a0);
if (t_4) != 0 {
r_19 = 1u8;
} else {
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: u8;
let mut r_18: u8;
t_5 = k_std_char_code_b1b749bb(a0);
t_6 = Big::S(47i64);
t_7 = __nm_beq(t_5, t_6);
if (t_7) != 0 {
r_18 = 1u8;
} else {
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_17: u8;
t_8 = k_std_char_code_b1b749bb(a0);
t_9 = Big::S(45i64);
t_10 = __nm_beq(t_8, t_9);
if (t_10) != 0 {
r_17 = 1u8;
} else {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut r_16: u8;
t_11 = k_std_char_code_b1b749bb(a0);
t_12 = Big::S(95i64);
t_13 = __nm_beq(t_11, t_12);
if (t_13) != 0 {
r_16 = 1u8;
} else {
let mut t_14: Big;
let mut t_15: Big;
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

pub fn k_strata_kernel_blocks_analyse_7967b7b1(mut a0: Arc<String>) -> Tstrata_kernel_blocks_Analysis {
let mut x_0: Tstd_Set_284063f7;
let mut x_1: Tstd_Map_36675cd5;
let mut x_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut x_4: Tstrata_kernel_blocks_Analysis;
let mut t_5: Tstrata_kernel_blocks_Analysis;
let mut t_6: Big;
let mut x_7: Tstrata_kernel_blocks_Walk;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_30: Tstrata_kernel_blocks_Analysis;
x_0 = k_std_set_empty_f00da84b();
x_1 = k_std_map_empty_11ab1106();
x_2 = k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160();
t_3 = { let mut __t = x_2.clone(); let __v = __nm_t23313fdf39d50c95(); __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
x_4 = Tstrata_kernel_blocks_Analysis { f_0: t_3, f_1: x_0.clone(), f_2: x_1.clone() };
t_5 = Tstrata_kernel_blocks_Analysis { f_0: x_2.clone(), f_1: x_0.clone(), f_2: x_1.clone() };
t_6 = Big::S(0i64);
x_7 = Tstrata_kernel_blocks_Walk { f_0: t_5, f_1: t_6, f_2: 0u8 };
t_8 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_9 = __nm_bofu(((__nm_sblen(&*{a0.as_str()})) as u128));
t_10 = __nm_blt(t_8, t_9);
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<Vec<Arc<String>>>;
t_11 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_12 = __nm_bdec(t_11);
t_13 = __nm_cat(t_12, &*{" bytes"});
t_14 = __nm_cat(__nm_t6e30e22e27d52f8e(), &*{t_13});
t_15 = { let mut __t = x_2; let __v = t_14; __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
r_30 = Tstrata_kernel_blocks_Analysis { f_0: t_15, f_1: x_0, f_2: x_1 };
} else {
let mut t_16: Tstrata_types_Result_9fb7268b;
let mut r_29: Tstrata_kernel_blocks_Analysis;
t_16 = k_strata_kernel_json_from_str_23ac16b2(a0);
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fb7268b::C0(__f0) => {
let mut v_17: Tstrata_types_Json;
let mut r_25: Tstrata_kernel_blocks_Analysis;
v_17 = __f0;
{ let __nm_s = v_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_21: Arc<Vec<Tstrata_types_Json>>;
let mut t_22: Big;
let mut t_23: Tstrata_kernel_blocks_Walk;
v_21 = __f0;
t_22 = Big::S(0i64);
t_23 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u(x_7, v_21, __nm_t3776096e9733584b(), t_22);
r_25 = t_23.f_0;
}
_ => {
r_25 = x_4;
}
}
}
r_29 = r_25;
}
__nm_Tstrata_types_Result_9fb7268b::C1(__f0) => {
let mut v_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<Vec<Arc<String>>>;
v_26 = __f0;
t_27 = __nm_cat(__nm_t8b9828e266420305(), &*{v_26});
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

fn k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160, k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160__nm_init)) }

pub fn k_strata_kernel_blocks_is_name_8ec86330(mut a0: Arc<String>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_19: u8;
t_0 = __nm_bofu(((__nm_sblen(&*{a0.as_str()})) as u128));
t_1 = Big::S(64i64);
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_18: u8;
t_3 = Big::S(0i64);
t_4 = k_std_str_char_len_96e96389(a0.clone());
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
let mut t_6: Big;
let mut t_7: u32;
let mut t_8: u8;
let mut r_17: u8;
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
if (t_8) != 0 {
let mut t_16: Arc<dyn Fn(u32) -> u8>;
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
let mut t_10: u8;
let mut r_15: u8;
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_10) != 0 {
r_15 = 1u8;
} else {
let mut t_11: u8;
let mut r_14: u8;
t_11 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_11) != 0 {
r_14 = 1u8;
} else {
let mut t_12: Big;
let mut t_13: Big;
t_12 = k_std_char_code_b1b749bb(a0);
t_13 = Big::S(95i64);
r_14 = __nm_beq(t_12, t_13);
}
r_15 = r_14;
}
return r_15;
}

struct __nm_Ks {
__nm_c27e15a93c2c55271: std::cell::RefCell<Option<Tstd_Option_19c89ba9>>,
__nm_c6cacad460f8b5200: std::cell::RefCell<Option<Tstrata_kernel_blocks_ValueType>>,
__nm_c8f058f5f03bf6eb3: std::cell::RefCell<Option<Tstrata_kernel_blocks_ValueType>>,
__nm_caed646f57eb0376d: std::cell::RefCell<Option<Tstd_Option_dd0b56c6>>,
__nm_cd43cf8430bff6bdd: std::cell::RefCell<Option<Tstrata_kernel_blocks_ValueType>>,
__nm_cd5084462e5bf4812: std::cell::RefCell<Option<Tstrata_kernel_blocks_ValueType>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t05abde719ee658d4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t07f085835daf6bc9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t147bb94a94d87089: std::cell::RefCell<Option<Arc<String>>>,
__nm_t168dc6d1c9ee3012: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1bfabb63a7757d81: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1cbe2c3134e0ac8e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1e6a7ad1038bccc8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t23313fdf39d50c95: std::cell::RefCell<Option<Arc<String>>>,
__nm_t23ed1a47e93b3aea: std::cell::RefCell<Option<Arc<String>>>,
__nm_t318883485668d40f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t35a775124da7c412: std::cell::RefCell<Option<Arc<String>>>,
__nm_t370f94ec1a1f27dc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t37c9c71d75dc094a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t383311c7850c016c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3acd338f821874c4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4153aa9ca6ed32a2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t50209ed4d5fca3a6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t516a6579558651cb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t52ffb4f9d7f4fa50: std::cell::RefCell<Option<Arc<String>>>,
__nm_t58e04f9486f6852f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t63dc456bc8e95170: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6963dc8661045ac2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6b20bd1b76e34ff2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6e30e22e27d52f8e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6f1b48f676662b38: std::cell::RefCell<Option<Arc<String>>>,
__nm_t71e095ff66aad76d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t72e17821cf34695f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t73a0c1fd18b07a91: std::cell::RefCell<Option<Arc<String>>>,
__nm_t845cbaf71d78daef: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8b9828e266420305: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8c11e0bb4aa165bd: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8d1267e8e8f39ebf: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8d5005861083fa66: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9242bc83823735b9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9c754a9078ba8bb2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9dc9fd89e92834aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb3567205c278791d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb60035a18ae29c13: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb844b53cac621fd2: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbb18c4ab865316b5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbb2bf3380f1b6dba: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbee0c40b8cf09371: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc22facc3875ddbe8: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc4cd55b2173477e5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcfc205f09bd04b06: std::cell::RefCell<Option<Arc<String>>>,
__nm_td063f340f64eafc6: std::cell::RefCell<Option<Arc<String>>>,
__nm_td51c43696dd2e823: std::cell::RefCell<Option<Arc<String>>>,
__nm_td6990c913e6b9440: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdace191f86c8461e: std::cell::RefCell<Option<Arc<String>>>,
__nm_te0f326f99ea77ff5: std::cell::RefCell<Option<Arc<String>>>,
__nm_te9f3aa9c7eaa1505: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf9665622757f42fe: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfd54bc21bfb4e0e1: std::cell::RefCell<Option<Arc<String>>>,
k_std_map_empty_11ab1106: std::cell::RefCell<Option<Tstd_Map_36675cd5>>,
k_std_map_empty_11ab1106_k725186a2: std::cell::RefCell<Option<Tstd_Map_36675cd5>>,
k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459: std::cell::RefCell<Option<Tstd_Option_19c89ba9>>,
k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8: std::cell::RefCell<Option<Tstd_Option_19c89ba9>>,
k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1: std::cell::RefCell<Option<Tstd_Option_19c89ba9>>,
k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0: std::cell::RefCell<Option<Tstd_Option_19c89ba9>>,
k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c27e15a93c2c55271: std::cell::RefCell::new(None), __nm_c6cacad460f8b5200: std::cell::RefCell::new(None), __nm_c8f058f5f03bf6eb3: std::cell::RefCell::new(None), __nm_caed646f57eb0376d: std::cell::RefCell::new(None), __nm_cd43cf8430bff6bdd: std::cell::RefCell::new(None), __nm_cd5084462e5bf4812: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t05abde719ee658d4: std::cell::RefCell::new(None), __nm_t07f085835daf6bc9: std::cell::RefCell::new(None), __nm_t147bb94a94d87089: std::cell::RefCell::new(None), __nm_t168dc6d1c9ee3012: std::cell::RefCell::new(None), __nm_t1bfabb63a7757d81: std::cell::RefCell::new(None), __nm_t1cbe2c3134e0ac8e: std::cell::RefCell::new(None), __nm_t1e6a7ad1038bccc8: std::cell::RefCell::new(None), __nm_t23313fdf39d50c95: std::cell::RefCell::new(None), __nm_t23ed1a47e93b3aea: std::cell::RefCell::new(None), __nm_t318883485668d40f: std::cell::RefCell::new(None), __nm_t35a775124da7c412: std::cell::RefCell::new(None), __nm_t370f94ec1a1f27dc: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t37c9c71d75dc094a: std::cell::RefCell::new(None), __nm_t383311c7850c016c: std::cell::RefCell::new(None), __nm_t3acd338f821874c4: std::cell::RefCell::new(None), __nm_t4153aa9ca6ed32a2: std::cell::RefCell::new(None), __nm_t50209ed4d5fca3a6: std::cell::RefCell::new(None), __nm_t516a6579558651cb: std::cell::RefCell::new(None), __nm_t52ffb4f9d7f4fa50: std::cell::RefCell::new(None), __nm_t58e04f9486f6852f: std::cell::RefCell::new(None), __nm_t63dc456bc8e95170: std::cell::RefCell::new(None), __nm_t6963dc8661045ac2: std::cell::RefCell::new(None), __nm_t6b20bd1b76e34ff2: std::cell::RefCell::new(None), __nm_t6e30e22e27d52f8e: std::cell::RefCell::new(None), __nm_t6f1b48f676662b38: std::cell::RefCell::new(None), __nm_t71e095ff66aad76d: std::cell::RefCell::new(None), __nm_t72e17821cf34695f: std::cell::RefCell::new(None), __nm_t73a0c1fd18b07a91: std::cell::RefCell::new(None), __nm_t845cbaf71d78daef: std::cell::RefCell::new(None), __nm_t8b9828e266420305: std::cell::RefCell::new(None), __nm_t8c11e0bb4aa165bd: std::cell::RefCell::new(None), __nm_t8d1267e8e8f39ebf: std::cell::RefCell::new(None), __nm_t8d5005861083fa66: std::cell::RefCell::new(None), __nm_t9242bc83823735b9: std::cell::RefCell::new(None), __nm_t9c754a9078ba8bb2: std::cell::RefCell::new(None), __nm_t9dc9fd89e92834aa: std::cell::RefCell::new(None), __nm_tb3567205c278791d: std::cell::RefCell::new(None), __nm_tb60035a18ae29c13: std::cell::RefCell::new(None), __nm_tb844b53cac621fd2: std::cell::RefCell::new(None), __nm_tbb18c4ab865316b5: std::cell::RefCell::new(None), __nm_tbb2bf3380f1b6dba: std::cell::RefCell::new(None), __nm_tbee0c40b8cf09371: std::cell::RefCell::new(None), __nm_tc22facc3875ddbe8: std::cell::RefCell::new(None), __nm_tc4cd55b2173477e5: std::cell::RefCell::new(None), __nm_tcfc205f09bd04b06: std::cell::RefCell::new(None), __nm_td063f340f64eafc6: std::cell::RefCell::new(None), __nm_td51c43696dd2e823: std::cell::RefCell::new(None), __nm_td6990c913e6b9440: std::cell::RefCell::new(None), __nm_tdace191f86c8461e: std::cell::RefCell::new(None), __nm_te0f326f99ea77ff5: std::cell::RefCell::new(None), __nm_te9f3aa9c7eaa1505: std::cell::RefCell::new(None), __nm_tf9665622757f42fe: std::cell::RefCell::new(None), __nm_tfd54bc21bfb4e0e1: std::cell::RefCell::new(None), k_std_map_empty_11ab1106: std::cell::RefCell::new(None), k_std_map_empty_11ab1106_k725186a2: std::cell::RefCell::new(None), k_strata_kernel_blocks_ValueType_parse_8ea9a138_k8e376459: std::cell::RefCell::new(None), k_strata_kernel_blocks_ValueType_parse_8ea9a138_kc38943f8: std::cell::RefCell::new(None), k_strata_kernel_blocks_ValueType_parse_8ea9a138_kd30102a1: std::cell::RefCell::new(None), k_strata_kernel_blocks_ValueType_parse_8ea9a138_kfef4daa0: std::cell::RefCell::new(None), k_strata_kernel_blocks_Walk_block_bdf8931a_u_k02a83d4e: std::cell::RefCell::new(None), k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2a447b27: std::cell::RefCell::new(None), k_strata_kernel_blocks_Walk_block_bdf8931a_u_k2f10b8eb: std::cell::RefCell::new(None), k_strata_kernel_blocks_Walk_block_bdf8931a_u_k60e1fd1c: std::cell::RefCell::new(None), k_strata_kernel_blocks_Walk_block_bdf8931a_u_k65a9aecd: std::cell::RefCell::new(None), k_strata_kernel_blocks_Walk_block_bdf8931a_u_k6c7a1b89: std::cell::RefCell::new(None), k_strata_kernel_blocks_Walk_block_bdf8931a_u_ke42a83c5: std::cell::RefCell::new(None), k_strata_kernel_blocks_Walk_inline_803234a3_u_k08fa090b: std::cell::RefCell::new(None), k_strata_kernel_blocks_Walk_inline_803234a3_u_k13c4c824: std::cell::RefCell::new(None), k_strata_kernel_blocks_Walk_inline_803234a3_u_k3389d047: std::cell::RefCell::new(None), k_strata_kernel_blocks_Walk_inline_803234a3_u_k389eef7b: std::cell::RefCell::new(None), k_strata_kernel_blocks_Walk_inline_803234a3_u_kb3e14af1: std::cell::RefCell::new(None), k_strata_kernel_blocks_analyse_7967b7b1_k2ba4f160: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c27e15a93c2c55271() -> Tstd_Option_19c89ba9 { __NM_KS.with(|k| __nm_kget(&k.__nm_c27e15a93c2c55271, || Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) })) }
#[inline]
fn __nm_c6cacad460f8b5200() -> Tstrata_kernel_blocks_ValueType { __NM_KS.with(|k| __nm_kget(&k.__nm_c6cacad460f8b5200, || Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C2) })) }
#[inline]
fn __nm_c8f058f5f03bf6eb3() -> Tstrata_kernel_blocks_ValueType { __NM_KS.with(|k| __nm_kget(&k.__nm_c8f058f5f03bf6eb3, || Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C1) })) }
#[inline]
fn __nm_caed646f57eb0376d() -> Tstd_Option_dd0b56c6 { __NM_KS.with(|k| __nm_kget(&k.__nm_caed646f57eb0376d, || Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) })) }
#[inline]
fn __nm_cd43cf8430bff6bdd() -> Tstrata_kernel_blocks_ValueType { __NM_KS.with(|k| __nm_kget(&k.__nm_cd43cf8430bff6bdd, || Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C3) })) }
#[inline]
fn __nm_cd5084462e5bf4812() -> Tstrata_kernel_blocks_ValueType { __NM_KS.with(|k| __nm_kget(&k.__nm_cd5084462e5bf4812, || Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t05abde719ee658d4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t05abde719ee658d4, || Arc::new(String::from(" here and as ")))) }
#[inline]
fn __nm_t07f085835daf6bc9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t07f085835daf6bc9, || Arc::new(String::from("a link carries a web (http, https) or mail (mailto) address, a path of the site or a fragment")))) }
#[inline]
fn __nm_t147bb94a94d87089() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t147bb94a94d87089, || Arc::new(String::from("text")))) }
#[inline]
fn __nm_t168dc6d1c9ee3012() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t168dc6d1c9ee3012, || Arc::new(String::from("inlines")))) }
#[inline]
fn __nm_t1bfabb63a7757d81() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1bfabb63a7757d81, || Arc::new(String::from("has no type")))) }
#[inline]
fn __nm_t1cbe2c3134e0ac8e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1cbe2c3134e0ac8e, || Arc::new(String::from("[")))) }
#[inline]
fn __nm_t1e6a7ad1038bccc8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1e6a7ad1038bccc8, || Arc::new(String::from("/")))) }
#[inline]
fn __nm_t23313fdf39d50c95() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t23313fdf39d50c95, || Arc::new(String::from("is not a list of blocks")))) }
#[inline]
fn __nm_t23ed1a47e93b3aea() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t23ed1a47e93b3aea, || Arc::new(String::from("is not an object")))) }
#[inline]
fn __nm_t318883485668d40f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t318883485668d40f, || Arc::new(String::from("an item is not a list of inlines")))) }
#[inline]
fn __nm_t35a775124da7c412() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t35a775124da7c412, || Arc::new(String::from("#")))) }
#[inline]
fn __nm_t370f94ec1a1f27dc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t370f94ec1a1f27dc, || Arc::new(String::from("bool")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t37c9c71d75dc094a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t37c9c71d75dc094a, || Arc::new(String::from("the name of a token is lower-case letters, digits and underscores, beginning with a letter")))) }
#[inline]
fn __nm_t383311c7850c016c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t383311c7850c016c, || Arc::new(String::from("the name of a value is lower-case letters, digits and underscores, beginning with a letter")))) }
#[inline]
fn __nm_t3acd338f821874c4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3acd338f821874c4, || Arc::new(String::from("alt")))) }
#[inline]
fn __nm_t4153aa9ca6ed32a2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4153aa9ca6ed32a2, || Arc::new(String::from("has the member ")))) }
#[inline]
fn __nm_t50209ed4d5fca3a6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t50209ed4d5fca3a6, || Arc::new(String::from("..")))) }
#[inline]
fn __nm_t516a6579558651cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t516a6579558651cb, || Arc::new(String::from("time")))) }
#[inline]
fn __nm_t52ffb4f9d7f4fa50() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t52ffb4f9d7f4fa50, || Arc::new(String::from("src")))) }
#[inline]
fn __nm_t58e04f9486f6852f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t58e04f9486f6852f, || Arc::new(String::from("https://")))) }
#[inline]
fn __nm_t63dc456bc8e95170() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t63dc456bc8e95170, || Arc::new(String::from("the value ")))) }
#[inline]
fn __nm_t6963dc8661045ac2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6963dc8661045ac2, || Arc::new(String::from("children")))) }
#[inline]
fn __nm_t6b20bd1b76e34ff2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6b20bd1b76e34ff2, || Arc::new(String::from("items")))) }
#[inline]
fn __nm_t6e30e22e27d52f8e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6e30e22e27d52f8e, || Arc::new(String::from("is longer than ")))) }
#[inline]
fn __nm_t6f1b48f676662b38() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6f1b48f676662b38, || Arc::new(String::from("http://")))) }
#[inline]
fn __nm_t71e095ff66aad76d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t71e095ff66aad76d, || Arc::new(String::from("the body holds more than ")))) }
#[inline]
fn __nm_t72e17821cf34695f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t72e17821cf34695f, || Arc::new(String::from("str")))) }
#[inline]
fn __nm_t73a0c1fd18b07a91() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t73a0c1fd18b07a91, || Arc::new(String::from("inline elements nest more than ")))) }
#[inline]
fn __nm_t845cbaf71d78daef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t845cbaf71d78daef, || Arc::new(String::from(": ")))) }
#[inline]
fn __nm_t8b9828e266420305() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8b9828e266420305, || Arc::new(String::from("is not JSON text: ")))) }
#[inline]
fn __nm_t8c11e0bb4aa165bd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8c11e0bb4aa165bd, || Arc::new(String::from("/media/")))) }
#[inline]
fn __nm_t8d1267e8e8f39ebf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8d1267e8e8f39ebf, || Arc::new(String::from("href")))) }
#[inline]
fn __nm_t8d5005861083fa66() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8d5005861083fa66, || Arc::new(String::from("ordered")))) }
#[inline]
fn __nm_t9242bc83823735b9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9242bc83823735b9, || Arc::new(String::from("caption")))) }
#[inline]
fn __nm_t9c754a9078ba8bb2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9c754a9078ba8bb2, || Arc::new(String::from("level")))) }
#[inline]
fn __nm_t9dc9fd89e92834aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9dc9fd89e92834aa, || Arc::new(String::from("int")))) }
#[inline]
fn __nm_tb3567205c278791d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb3567205c278791d, || Arc::new(String::from("name")))) }
#[inline]
fn __nm_tb60035a18ae29c13() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb60035a18ae29c13, || Arc::new(String::from("mailto:")))) }
#[inline]
fn __nm_tb844b53cac621fd2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb844b53cac621fd2, || Arc::new(String::from(" is placed as ")))) }
#[inline]
fn __nm_tbb18c4ab865316b5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbb18c4ab865316b5, || Arc::new(String::from("lang has a character that is not a letter or a digit")))) }
#[inline]
fn __nm_tbb2bf3380f1b6dba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbb2bf3380f1b6dba, || Arc::new(String::from("ordered is not true or false")))) }
#[inline]
fn __nm_tbee0c40b8cf09371() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbee0c40b8cf09371, || Arc::new(String::from("src is not a path under /media/")))) }
#[inline]
fn __nm_tc22facc3875ddbe8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc22facc3875ddbe8, || Arc::new(String::from("//")))) }
#[inline]
fn __nm_tc4cd55b2173477e5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc4cd55b2173477e5, || Arc::new(String::from("lang")))) }
#[inline]
fn __nm_tcfc205f09bd04b06() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcfc205f09bd04b06, || Arc::new(String::from("blocks")))) }
#[inline]
fn __nm_td063f340f64eafc6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td063f340f64eafc6, || Arc::new(String::from(".items[")))) }
#[inline]
fn __nm_td51c43696dd2e823() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td51c43696dd2e823, || Arc::new(String::from("value_type")))) }
#[inline]
fn __nm_td6990c913e6b9440() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td6990c913e6b9440, || Arc::new(String::from("quotes nest more than ")))) }
#[inline]
fn __nm_tdace191f86c8461e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdace191f86c8461e, || Arc::new(String::from("has no ")))) }
#[inline]
fn __nm_te0f326f99ea77ff5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te0f326f99ea77ff5, || Arc::new(String::from("value_type is str, int, bool or time")))) }
#[inline]
fn __nm_te9f3aa9c7eaa1505() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te9f3aa9c7eaa1505, || Arc::new(String::from("the level of a heading is 2, 3 or 4")))) }
#[inline]
fn __nm_tf9665622757f42fe() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf9665622757f42fe, || Arc::new(String::from("at ")))) }
#[inline]
fn __nm_tfd54bc21bfb4e0e1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfd54bc21bfb4e0e1, || Arc::new(String::from("type")))) }

