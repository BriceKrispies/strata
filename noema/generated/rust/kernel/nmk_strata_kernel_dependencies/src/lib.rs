#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_strata_types_1::*;

#[derive(Clone)]
pub struct Tstd_Map_3fb0a56e {
pub f_0: Arc<Vec<Tstd_Tuple2_295394a8>>,
}

impl Tstd_Map_3fb0a56e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_3fb0a56e { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_b4bd2290 {
pub f_0: Arc<Vec<Tstd_Tuple2_b38f3760>>,
}

impl Tstd_Map_b4bd2290 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_b4bd2290 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Set_af8caed9 {
pub f_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>,
}

impl Tstd_Set_af8caed9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_295394a8 {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstd_Map_59c400e5,
}

impl Tstd_Tuple2_295394a8 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_295394a8 { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::<str>::from("") })) }, f_1: Tstd_Map_59c400e5 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_b38f3760 {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstrata_kernel_dependencies_Reads,
}

impl Tstd_Tuple2_b38f3760 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_b38f3760 { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::<str>::from("") })) }, f_1: Tstrata_kernel_dependencies_Reads { f_0: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_dependencies_DependencyGraph {
pub f_0: Tstd_Map_b4bd2290,
}

impl Tstrata_kernel_dependencies_DependencyGraph {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_dependencies_DependencyGraph { f_0: Tstd_Map_b4bd2290 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_dependencies_DependentId {
C0(Tstrata_types_QueryId),
C1(Tstrata_types_PolicyId),
C2(Tstrata_types_WorkflowId),
C3(Tstrata_types_TriggerId),
C4(Tstrata_types_WorkflowId),
C5(Tstrata_types_ViewId),
C6(Tstrata_types_ObjectTypeId, Tstrata_types_ConstraintId),
C7(Tstrata_types_ObjectTypeId, Tstrata_types_ConstraintId),
C8(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId),
C9(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId),
C10(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId),
C11(Tstrata_types_ObjectTypeId),
}
#[derive(Clone)]
pub struct Tstrata_kernel_dependencies_DependentId { pub v: Arc<__nm_Tstrata_kernel_dependencies_DependentId> }

impl Tstrata_kernel_dependencies_DependentId {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::<str>::from("") })) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_dependencies_Reads {
pub f_0: Tstd_Set_ea0251ef,
pub f_1: Tstd_Set_bdc8c710,
pub f_2: Tstd_Set_af8caed9,
}

impl Tstrata_kernel_dependencies_Reads {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_dependencies_Reads { f_0: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } } }
}

pub fn k_std_array_bsearch_c132e0b8_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_6bb949e5_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_eee6da52_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_0eec188a_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_0eec188a_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a3: Tstrata_kernel_dependencies_DependentId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_8: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>);
let mut tcp_a2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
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

pub fn k_std_array_bsearch_go_6bb949e5_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a3: Tstrata_kernel_dependencies_DependentId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
let mut t_8: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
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

pub fn k_std_array_concat_023d3b52_u(mut a0: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a1: Arc<Vec<Tstd_Tuple2_295394a8>>) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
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

pub fn k_std_array_concat_ad94fd56_u(mut a0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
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

pub fn k_std_array_insert_at_39ed1940_u(mut a0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a1: Big, mut a2: Tstrata_kernel_dependencies_DependentId) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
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
return k_std_array_concat_ad94fd56_u(t_3, t_7);
}

pub fn k_std_array_insert_at_77751e1f_u(mut a0: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a1: Big, mut a2: Tstd_Tuple2_295394a8) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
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
return k_std_array_concat_023d3b52_u(t_3, t_7);
}

pub fn k_std_fst_c149a84f(mut a0: Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0.clone();
}

pub fn k_std_map_entries_1e9d8282(mut a0: Tstd_Map_b4bd2290) -> Arc<Vec<Tstd_Tuple2_b38f3760>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_ea108baa(mut a0: Tstd_Map_3fb0a56e) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
return a0.f_0.clone();
}

pub fn k_std_map_get_d32902ca_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Option_cc8b1a0a {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
let mut t_6: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut r_7: Tstd_Option_cc8b1a0a = Tstd_Option_cc8b1a0a::__nm_zero();
x_0 = k_std_map_search_da43d36e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_ea108baa(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_cc8b1a0a { v: Arc::new(__nm_Tstd_Option_cc8b1a0a::C1(t_6)) };
} else {
r_7 = Tstd_Option_cc8b1a0a { v: Arc::new(__nm_Tstd_Option_cc8b1a0a::C0) };
}
return r_7;
}

pub fn k_std_map_insert_e3fee5f9_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId, mut a3: Tstd_Map_59c400e5) -> Tstd_Map_3fb0a56e {
let mut x_0: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_ea108baa(a1.clone());
x_1 = k_std_map_search_da43d36e_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_295394a8 { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_295394a8 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_77751e1f_u(x_0, t_8, t_9);
}
return Tstd_Map_3fb0a56e { f_0: r_10 };
}

pub fn k_std_map_search_da43d36e_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { k_std_fst_c149a84f(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>) };
t_1 = k_std_map_entries_ea108baa(a1);
return k_std_array_bsearch_c132e0b8_u(a0, t_0, t_1, a2);
}

pub fn k_std_set_elements_1e0e2f82(mut a0: Tstd_Set_af8caed9) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
return a0.f_0.clone();
}

fn k_std_set_empty_d71be67b__nm_init() -> Tstd_Set_af8caed9 {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
return Tstd_Set_af8caed9 { f_0: t_0 };
}

pub fn k_std_set_empty_d71be67b() -> Tstd_Set_af8caed9 {
thread_local! { static __NM_C: Tstd_Set_af8caed9 = k_std_set_empty_d71be67b__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_set_insert_a9d5ad60_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Set_af8caed9 {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { k_std_set_insert_a9d5ad60_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>) };
t_2 = k_std_set_elements_1e0e2f82(a1.clone());
x_3 = k_std_array_bsearch_eee6da52_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
t_6 = k_std_set_elements_1e0e2f82(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_39ed1940_u(t_6, t_9, a2);
r_11 = Tstd_Set_af8caed9 { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_insert_a9d5ad60_u_l_0(mut a0: Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId {
return a0;
}

pub fn k_strata_kernel_dependencies_DependencyGra_3bfc424f(mut a0: Tstrata_kernel_dependencies_DependencyGraph) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Tstd_Set_af8caed9 { k_strata_kernel_dependencies_DependencyGra_3bfc424f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9>) };
}

pub fn k_strata_kernel_dependencies_DependencyGra_3bfc424f_l_0(mut cp_1: Tstrata_kernel_dependencies_DependencyGraph, mut a0: Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9 {
let mut t_2: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_4: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_5: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_6: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_15: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_18: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut r_19: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = k_std_map_entries_1e9d8282(t_2);
t_4 = k_std_set_empty_d71be67b();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.readers_of");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = t_6.f_1.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_12 = k_std_Tuple2_cmp_04ec56b6(t_11);
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = (&*(t_12))(t_13);
t_15 = t_10.f_1.clone();
t_16 = k_std_set_has_fc4c0a4e_u(t_14, t_15, a0.clone());
if (t_16) != 0 {
t_17 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_18 = t_6.f_0.clone();
r_19 = k_std_set_insert_a9d5ad60_u(t_17, t_5, t_18);
} else {
r_19 = t_5;
}
t_5 = r_19;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_dependencies_DependencyGra_3bfc424f_u(mut a0: Tstrata_kernel_dependencies_DependencyGraph, mut a1: Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9 {
let mut t_0: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_3: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_4: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_13: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_16: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut r_17: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = k_std_map_entries_1e9d8282(t_0);
t_2 = k_std_set_empty_d71be67b();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.readers_of");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_1.clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_10 = k_std_Tuple2_cmp_04ec56b6(t_9);
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_12 = (&*(t_10))(t_11);
t_13 = t_8.f_1.clone();
t_14 = k_std_set_has_fc4c0a4e_u(t_12, t_13, a1.clone());
if (t_14) != 0 {
t_15 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_16 = t_4.f_0.clone();
r_17 = k_std_set_insert_a9d5ad60_u(t_15, t_3, t_16);
} else {
r_17 = t_3;
}
t_3 = r_17;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Tstd_Ordering { k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0(mut cp_1: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering {
let mut v_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_3: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_4: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_5: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_6: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_7: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_19: Big = Big::default();
let mut x_20: Big = Big::default();
let mut v_21: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_22: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_23: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_24: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_25: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_26: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_38: Big = Big::default();
let mut x_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut v_42: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_43: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_44: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_45: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_46: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_47: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_48: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_49: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_50: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_62: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_63: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_64: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_65: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_66: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_67: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_68: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_69: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_70: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_71: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_83: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_84: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_85: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_86: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_87: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_88: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_89: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_90: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_91: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_92: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_104: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_105: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_106: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_107: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_108: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_109: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_110: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_111: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_112: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_113: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_114: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_115: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_116: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_117: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_120: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_121: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_124: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_125: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_126: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_127: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_128: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_129: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_130: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_131: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_132: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_133: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_134: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_135: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_136: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_137: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_138: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_139: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_140: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_144: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_145: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_146: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_147: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_148: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_149: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_150: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_151: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_152: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_153: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_154: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_155: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_156: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_157: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_158: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_159: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_160: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_161: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_162: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_163: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_164: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_165: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_166: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_167: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_169: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_170: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_171: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_172: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_173: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_174: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_175: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_176: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_177: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_178: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_179: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_180: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_181: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_182: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_183: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_184: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_185: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_186: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_187: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_188: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_189: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_190: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_191: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_192: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_193: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_194: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_195: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_196: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_197: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_198: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_199: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_200: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_201: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_202: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_203: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_204: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_205: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_206: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_207: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_208: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_209: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_210: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_211: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_212: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_213: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_214: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_215: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_216: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_217: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_218: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_219: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_220: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_221: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_222: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_223: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_224: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_225: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_226: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_227: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_228: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_229: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_230: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_231: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_232: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_233: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_234: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_235: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_236: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_237: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_238: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_239: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_240: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_241: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_242: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_243: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_244: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_245: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_246: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_247: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_248: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_249: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_250: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_251: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_252: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_253: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_254: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_255: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_256: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_257: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_258: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_259: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_260: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_261: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_262: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_263: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_264: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_265: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_266: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_267: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_268: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_269: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_270: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_271: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_272: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_273: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_274: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_275: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_276: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_277: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_278: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_279: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_280: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_281: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_282: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_283: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_284: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_285: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_286: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_287: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_288: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_289: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_290: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_291: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_292: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_293: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_294: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_295: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_296: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_297: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_298: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_299: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_300: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_301: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_302: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_303: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_304: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_305: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_306: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_307: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_308: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_309: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_310: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_311: Tstd_Ordering = Tstd_Ordering::__nm_zero();
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_2 = __f0.clone();
r_19 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_3 = __f0.clone();
r_19 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_4 = __f0.clone();
r_19 = Big::S(2i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_5 = __f0.clone();
r_19 = Big::S(3i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_6 = __f0.clone();
r_19 = Big::S(4i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_7 = __f0.clone();
r_19 = Big::S(5i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_19 = Big::S(6i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_19 = Big::S(7i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_19 = Big::S(8i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_19 = Big::S(9i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_19 = Big::S(10i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_18 = __f0.clone();
r_19 = Big::S(11i64);
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_21 = __f0.clone();
r_38 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_22 = __f0.clone();
r_38 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_23 = __f0.clone();
r_38 = Big::S(2i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_24 = __f0.clone();
r_38 = Big::S(3i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_25 = __f0.clone();
r_38 = Big::S(4i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_26 = __f0.clone();
r_38 = Big::S(5i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
r_38 = Big::S(6i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
r_38 = Big::S(7i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
r_38 = Big::S(8i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_38 = Big::S(9i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_38 = Big::S(10i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_37 = __f0.clone();
r_38 = Big::S(11i64);
}
_ => {
__nm_trap();
}
}
}
x_39 = r_38;
t_40 = __nm_blt(x_20.clone(), x_39.clone());
if (t_40) != 0 {
r_311 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_41 = __nm_blt(x_39, x_20);
if (t_41) != 0 {
r_310 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_42 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_types_QueryId_cmp_af888ddf_u(v_42, v_43);
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_45 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_45 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_45 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_45;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_46 = __f0.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_47 = __f0.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_48 = __f0.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_49 = __f0.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_50 = __f0.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_61 = __f0.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_62;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_63 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_64 = __f0.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_65 = __f0.clone();
t_66 = k_strata_types_PolicyId_cmp_5090e73e_u(v_63, v_65);
{ let __nm_s = t_66;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_67 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_67 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_67 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_67;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_68 = __f0.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_69 = __f0.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_70 = __f0.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_71 = __f0.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_82 = __f0.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_83;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_84 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_85 = __f0.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_86 = __f0.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_87 = __f0.clone();
t_88 = k_strata_types_WorkflowId_cmp_c259c6a7_u(v_84, v_87);
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_89 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_89 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_89 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_89;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_90 = __f0.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_91 = __f0.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_92 = __f0.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_103 = __f0.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_104;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_105 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_106 = __f0.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_107 = __f0.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_108 = __f0.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_types_TriggerId_cmp_3c6b0246_u(v_105, v_109);
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_111 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_111 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_111 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_111;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_112 = __f0.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_113 = __f0.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_114 = __f0.clone();
v_115 = __f1.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_116 = __f0.clone();
v_117 = __f1.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_118 = __f0.clone();
v_119 = __f1.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_120 = __f0.clone();
v_121 = __f1.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_124 = __f0.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_125;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_126 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_127 = __f0.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_128 = __f0.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_129 = __f0.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_130 = __f0.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_131 = __f0.clone();
t_132 = k_strata_types_WorkflowId_cmp_c259c6a7_u(v_126, v_131);
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_133 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_133 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_133 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_146 = r_133;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_134 = __f0.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_135 = __f0.clone();
v_136 = __f1.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_137 = __f0.clone();
v_138 = __f1.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_139 = __f0.clone();
v_140 = __f1.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_145 = __f0.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_146;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_147 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_148 = __f0.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_149 = __f0.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_150 = __f0.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_151 = __f0.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_152 = __f0.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_153 = __f0.clone();
t_154 = k_strata_types_ViewId_cmp_1ee8baad_u(v_147, v_153);
{ let __nm_s = t_154;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_155 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_155 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_155 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_167 = r_155;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_156 = __f0.clone();
v_157 = __f1.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_158 = __f0.clone();
v_159 = __f1.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_160 = __f0.clone();
v_161 = __f1.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_162 = __f0.clone();
v_163 = __f1.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_164 = __f0.clone();
v_165 = __f1.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_166 = __f0.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_167;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_170 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_171 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_172 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_173 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_174 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_175 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_176 = __f0.clone();
v_177 = __f1.clone();
t_178 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_168, v_176);
{ let __nm_s = t_178;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_181 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_179 = k_strata_types_ConstraintId_cmp_19766963_u(v_169, v_177);
{ let __nm_s = t_179;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_180 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_180 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_180 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_181 = r_180;
}
__nm_Tstd_Ordering::C2 => {
r_181 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_191 = r_181;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_182 = __f0.clone();
v_183 = __f1.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_184 = __f0.clone();
v_185 = __f1.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_186 = __f0.clone();
v_187 = __f1.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_188 = __f0.clone();
v_189 = __f1.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_190 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_191;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_192 = __f0.clone();
v_193 = __f1.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_194 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_195 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_196 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_197 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_198 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_199 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_200 = __f0.clone();
v_201 = __f1.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_202 = __f0.clone();
v_203 = __f1.clone();
t_204 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_192, v_202);
{ let __nm_s = t_204;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_207 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_205 = k_strata_types_ConstraintId_cmp_19766963_u(v_193, v_203);
{ let __nm_s = t_205;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_206 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_206 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_206 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_207 = r_206;
}
__nm_Tstd_Ordering::C2 => {
r_207 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_215 = r_207;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_208 = __f0.clone();
v_209 = __f1.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_210 = __f0.clone();
v_211 = __f1.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_212 = __f0.clone();
v_213 = __f1.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_214 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_215;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_216 = __f0.clone();
v_217 = __f1.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_218 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_219 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_220 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_221 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_222 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_223 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_224 = __f0.clone();
v_225 = __f1.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_226 = __f0.clone();
v_227 = __f1.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_228 = __f0.clone();
v_229 = __f1.clone();
t_230 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_216, v_228);
{ let __nm_s = t_230;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_233 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_231 = k_strata_types_FieldId_cmp_4d61d8d6_u(v_217, v_229);
{ let __nm_s = t_231;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_232 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_232 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_232 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_233 = r_232;
}
__nm_Tstd_Ordering::C2 => {
r_233 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_239 = r_233;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_234 = __f0.clone();
v_235 = __f1.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_236 = __f0.clone();
v_237 = __f1.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_238 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_239;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_240 = __f0.clone();
v_241 = __f1.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_242 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_243 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_244 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_245 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_246 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_247 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_248 = __f0.clone();
v_249 = __f1.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_250 = __f0.clone();
v_251 = __f1.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_252 = __f0.clone();
v_253 = __f1.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_254 = __f0.clone();
v_255 = __f1.clone();
t_256 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_240, v_254);
{ let __nm_s = t_256;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_259 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_257 = k_strata_types_FieldId_cmp_4d61d8d6_u(v_241, v_255);
{ let __nm_s = t_257;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_258 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_258 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_258 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_259 = r_258;
}
__nm_Tstd_Ordering::C2 => {
r_259 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_263 = r_259;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_260 = __f0.clone();
v_261 = __f1.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_262 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_263;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_264 = __f0.clone();
v_265 = __f1.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_266 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_267 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_268 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_269 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_270 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_271 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_272 = __f0.clone();
v_273 = __f1.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_274 = __f0.clone();
v_275 = __f1.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_276 = __f0.clone();
v_277 = __f1.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_278 = __f0.clone();
v_279 = __f1.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_280 = __f0.clone();
v_281 = __f1.clone();
t_282 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_264, v_280);
{ let __nm_s = t_282;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_285 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_283 = k_strata_types_FieldId_cmp_4d61d8d6_u(v_265, v_281);
{ let __nm_s = t_283;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_284 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_284 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_284 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_285 = r_284;
}
__nm_Tstd_Ordering::C2 => {
r_285 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_287 = r_285;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_286 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_287;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_288 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_289 = __f0.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_290 = __f0.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_291 = __f0.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_292 = __f0.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_293 = __f0.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_294 = __f0.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_295 = __f0.clone();
v_296 = __f1.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_297 = __f0.clone();
v_298 = __f1.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_299 = __f0.clone();
v_300 = __f1.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_301 = __f0.clone();
v_302 = __f1.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_303 = __f0.clone();
v_304 = __f1.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_305 = __f0.clone();
t_306 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_288, v_305);
{ let __nm_s = t_306;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_307 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_307 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_307 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_308 = r_307;
}
_ => {
__nm_trap();
}
}
}
r_309 = r_308;
}
_ => {
__nm_trap();
}
}
}
r_310 = r_309;
}
r_311 = r_310;
}
return r_311;
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<str> {
let mut v_0: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut r_44: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_1));
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_2 = __f0.clone();
t_3 = v_2.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("policy ")), &*(t_3));
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_4 = __f0.clone();
t_5 = v_4.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("workflow ")), &*(t_5));
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_6 = __f0.clone();
t_7 = v_6.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("trigger ")), &*(t_7));
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_8 = __f0.clone();
t_9 = v_8.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_9));
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_10 = __f0.clone();
t_11 = v_10.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("view ")), &*(t_11));
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
t_14 = v_12.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("constraint ")), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(".")));
t_17 = v_13.f_0.clone();
r_44 = __nm_cat(&*(t_16), &*(t_17));
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
t_20 = v_18.f_0.clone();
t_21 = __nm_cat(&*(Arc::<str>::from("unique constraint ")), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(".")));
t_23 = v_19.f_0.clone();
r_44 = __nm_cat(&*(t_22), &*(t_23));
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = v_24.f_0.clone();
t_27 = __nm_cat(&*(Arc::<str>::from("read rule of ")), &*(t_26));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(".")));
t_29 = v_25.f_0.clone();
r_44 = __nm_cat(&*(t_28), &*(t_29));
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
t_32 = v_30.f_0.clone();
t_33 = __nm_cat(&*(Arc::<str>::from("computed field ")), &*(t_32));
t_34 = __nm_cat(&*(t_33), &*(Arc::<str>::from(".")));
t_35 = v_31.f_0.clone();
r_44 = __nm_cat(&*(t_34), &*(t_35));
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
t_38 = v_36.f_0.clone();
t_39 = __nm_cat(&*(Arc::<str>::from("reference ")), &*(t_38));
t_40 = __nm_cat(&*(t_39), &*(Arc::<str>::from(".")));
t_41 = v_37.f_0.clone();
r_44 = __nm_cat(&*(t_40), &*(t_41));
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_42 = __f0.clone();
t_43 = v_42.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("settings of ")), &*(t_43));
}
_ => {
__nm_trap();
}
}
}
return r_44;
}

