#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
use nms_std_char_cyc_4::*;
use nms_std_char_cyc_5::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_f64::*;
use nms_std_int::*;
use nms_std_json::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_declared_types::*;
use nms_strata_kernel_expr_cyc::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_json::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_scoped::*;
use nms_strata_kernel_settings::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

#[derive(Clone)]
pub struct Tstd_Map_4c38d920 {
pub f_0: Arc<Vec<Tstd_Tuple2_6e2c8e64>>,
}

impl Tstd_Map_4c38d920 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_4c38d920 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_92efdeff {
C0,
C1(Arc<Vec<Tstrata_substrate_project_RowGroup>>),
}
#[derive(Clone)]
pub struct Tstd_Option_92efdeff { pub v: Arc<__nm_Tstd_Option_92efdeff> }

impl Tstd_Option_92efdeff {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_92efdeff { v: Arc::new(__nm_Tstd_Option_92efdeff::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_6e2c8e64 {
pub f_0: Tstrata_types_RecordId,
pub f_1: Arc<Vec<Tstrata_substrate_project_RowGroup>>,
}

impl Tstd_Tuple2_6e2c8e64 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_6e2c8e64 { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_f948a5d9 {
pub f_0: Tstrata_types_RecordId,
pub f_1: Tstrata_substrate_project_RowGroup,
}

impl Tstd_Tuple2_f948a5d9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_f948a5d9 { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_substrate_project_RowGroup { f_0: Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) }, f_1: Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) } } } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_project_RowGroup {
pub f_0: Tstd_Option_c822ccc5,
pub f_1: Tstd_Option_c822ccc5,
}

impl Tstrata_substrate_project_RowGroup {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_project_RowGroup { f_0: Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) }, f_1: Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) } } }
}

pub fn k_std_array_bsearch_a64d9a79_u(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_6e2c8e64) -> Tstrata_types_RecordId>, mut a2: Arc<Vec<Tstd_Tuple2_6e2c8e64>>, mut a3: Tstrata_types_RecordId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_25fc17ea_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_25fc17ea_u(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_6e2c8e64) -> Tstrata_types_RecordId>, mut a2: Arc<Vec<Tstd_Tuple2_6e2c8e64>>, mut a3: Tstrata_types_RecordId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_6e2c8e64 = Tstd_Tuple2_6e2c8e64::__nm_zero();
let mut t_8: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_6e2c8e64) -> Tstrata_types_RecordId> = (Arc::new(|_p0: Tstd_Tuple2_6e2c8e64| -> Tstrata_types_RecordId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6e2c8e64) -> Tstrata_types_RecordId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_6e2c8e64>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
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

pub fn k_std_array_concat_aca2c24e_u(mut a0: Arc<Vec<Tstd_Tuple2_6e2c8e64>>, mut a1: Arc<Vec<Tstd_Tuple2_6e2c8e64>>) -> Arc<Vec<Tstd_Tuple2_6e2c8e64>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_6e2c8e64>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_6e2c8e64 = Tstd_Tuple2_6e2c8e64::__nm_zero();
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

pub fn k_std_array_insert_at_7dc44d57_u(mut a0: Arc<Vec<Tstd_Tuple2_6e2c8e64>>, mut a1: Big, mut a2: Tstd_Tuple2_6e2c8e64) -> Arc<Vec<Tstd_Tuple2_6e2c8e64>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_6e2c8e64>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_6e2c8e64>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_6e2c8e64>> = Arc::new(Vec::new());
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
return k_std_array_concat_aca2c24e_u(t_3, t_7);
}

pub fn k_std_fst_760c842e(mut a0: Tstd_Tuple2_6e2c8e64) -> Tstrata_types_RecordId {
return a0.f_0.clone();
}

fn k_std_map_empty_cd09f985__nm_init() -> Tstd_Map_4c38d920 {
let mut t_0: Arc<Vec<Tstd_Tuple2_6e2c8e64>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_6e2c8e64>::new());
return Tstd_Map_4c38d920 { f_0: t_0 };
}

pub fn k_std_map_empty_cd09f985() -> Tstd_Map_4c38d920 {
thread_local! { static __NM_C: Tstd_Map_4c38d920 = k_std_map_empty_cd09f985__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_map_entries_9fd05eec(mut a0: Tstd_Map_4c38d920) -> Arc<Vec<Tstd_Tuple2_6e2c8e64>> {
return a0.f_0.clone();
}

pub fn k_std_map_get_b39f3dae_u(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4c38d920, mut a2: Tstrata_types_RecordId) -> Tstd_Option_92efdeff {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_6e2c8e64>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_6e2c8e64 = Tstd_Tuple2_6e2c8e64::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_substrate_project_RowGroup>> = Arc::new(Vec::new());
let mut r_7: Tstd_Option_92efdeff = Tstd_Option_92efdeff::__nm_zero();
x_0 = k_std_map_search_312d4632_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_9fd05eec(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_92efdeff { v: Arc::new(__nm_Tstd_Option_92efdeff::C1(t_6)) };
} else {
r_7 = Tstd_Option_92efdeff { v: Arc::new(__nm_Tstd_Option_92efdeff::C0) };
}
return r_7;
}

pub fn k_std_map_insert_3a4fb3aa_u(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4c38d920, mut a2: Tstrata_types_RecordId, mut a3: Arc<Vec<Tstrata_substrate_project_RowGroup>>) -> Tstd_Map_4c38d920 {
let mut x_0: Arc<Vec<Tstd_Tuple2_6e2c8e64>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_6e2c8e64 = Tstd_Tuple2_6e2c8e64::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_6e2c8e64 = Tstd_Tuple2_6e2c8e64::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_6e2c8e64>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_9fd05eec(a1.clone());
x_1 = k_std_map_search_312d4632_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_6e2c8e64 { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_6e2c8e64 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_7dc44d57_u(x_0, t_8, t_9);
}
return Tstd_Map_4c38d920 { f_0: r_10 };
}

pub fn k_std_map_search_312d4632_u(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4c38d920, mut a2: Tstrata_types_RecordId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_6e2c8e64) -> Tstrata_types_RecordId> = (Arc::new(|_p0: Tstd_Tuple2_6e2c8e64| -> Tstrata_types_RecordId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6e2c8e64) -> Tstrata_types_RecordId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_6e2c8e64>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_6e2c8e64| -> Tstrata_types_RecordId { k_std_fst_760c842e(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_6e2c8e64) -> Tstrata_types_RecordId>) };
t_1 = k_std_map_entries_9fd05eec(a1);
return k_std_array_bsearch_a64d9a79_u(a0, t_0, t_1, a2);
}

pub fn k_strata_substrate_project_MAX_POSITION_CU_e332ba86(mut a0: u8) -> Big {
return Big::S(2048i64);
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944(mut a0: Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>>> { k_strata_substrate_project_aggregate_reque_4f70c944_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944_l_0(mut cp_15: Tstrata_types_ViewSection, mut a0: Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>>> {
return { let __c0 = cp_15; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>> { k_strata_substrate_project_aggregate_reque_4f70c944_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944_l_1(mut cp_13: Tstrata_types_ViewSection, mut cp_14: Tstrata_types_AggregateId, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>> {
return { let __c0 = cp_13; let __c1 = cp_14; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest> { k_strata_substrate_project_aggregate_reque_4f70c944_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944_l_2(mut cp_10: Tstrata_types_ViewSection, mut cp_11: Tstrata_types_AggregateId, mut cp_12: Tstd_Map_f7883c28, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest> {
return { let __c0 = cp_10; let __c1 = cp_11; let __c2 = cp_12; let __c3 = a0; (Arc::new(move |_a0: Tstd_Map_0a5a8fca| -> Tstrata_types_AggregateRequest { k_strata_substrate_project_aggregate_reque_4f70c944_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>) };
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944_l_3(mut cp_4: Tstrata_types_ViewSection, mut cp_5: Tstrata_types_AggregateId, mut cp_6: Tstd_Map_f7883c28, mut cp_7: Tstd_Map_f7883c28, mut a0: Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest {
let mut t_8: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_8 = k_std_map_empty_19180c08();
t_9 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return k_strata_substrate_project_aggregate_reque_c7737def_u(cp_4, cp_5, cp_6, cp_7, a0, t_8, t_9);
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944_u(mut a0: Tstrata_types_ViewSection, mut a1: Tstrata_types_AggregateId, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_f7883c28, mut a4: Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest {
let mut t_0: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = k_std_map_empty_19180c08();
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return k_strata_substrate_project_aggregate_reque_c7737def_u(a0, a1, a2, a3, a4, t_0, t_1);
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def(mut a0: Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>> { k_strata_substrate_project_aggregate_reque_c7737def_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_0(mut cp_37: Tstrata_types_ViewSection, mut a0: Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>> {
return { let __c0 = cp_37; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>> { k_strata_substrate_project_aggregate_reque_c7737def_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_1(mut cp_35: Tstrata_types_ViewSection, mut cp_36: Tstrata_types_AggregateId, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>> {
return { let __c0 = cp_35; let __c1 = a0; let __c2 = cp_36; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>> { k_strata_substrate_project_aggregate_reque_c7737def_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_2(mut cp_32: Tstrata_types_ViewSection, mut cp_33: Tstd_Map_f7883c28, mut cp_34: Tstrata_types_AggregateId, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>> {
return { let __c0 = cp_32; let __c1 = cp_33; let __c2 = a0; let __c3 = cp_34; (Arc::new(move |_a0: Tstd_Map_0a5a8fca| -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>> { k_strata_substrate_project_aggregate_reque_c7737def_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_3(mut cp_28: Tstrata_types_ViewSection, mut cp_29: Tstd_Map_f7883c28, mut cp_30: Tstd_Map_f7883c28, mut cp_31: Tstrata_types_AggregateId, mut a0: Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>> {
return { let __c0 = cp_28; let __c1 = cp_29; let __c2 = cp_30; let __c3 = a0; let __c4 = cp_31; (Arc::new(move |_a0: Tstd_Map_b87f8db0| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest> { k_strata_substrate_project_aggregate_reque_c7737def_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_4(mut cp_23: Tstrata_types_ViewSection, mut cp_24: Tstd_Map_f7883c28, mut cp_25: Tstd_Map_f7883c28, mut cp_26: Tstd_Map_0a5a8fca, mut cp_27: Tstrata_types_AggregateId, mut a0: Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest> {
return { let __c0 = cp_23; let __c1 = cp_24; let __c2 = cp_25; let __c3 = cp_26; let __c4 = a0; let __c5 = cp_27; (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_AggregateRequest { k_strata_substrate_project_aggregate_reque_c7737def_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_5(mut cp_6: Tstrata_types_ViewSection, mut cp_7: Tstd_Map_f7883c28, mut cp_8: Tstd_Map_f7883c28, mut cp_9: Tstd_Map_0a5a8fca, mut cp_10: Tstd_Map_b87f8db0, mut cp_21: Tstrata_types_AggregateId, mut a0: Tstrata_types_Value) -> Tstrata_types_AggregateRequest {
let mut t_11: Tstrata_types_ReadRequest = Tstrata_types_ReadRequest::__nm_zero();
let mut v_12: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_13: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_14: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_15: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut r_18: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut x_19: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_20: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_22: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_11 = k_strata_substrate_project_section_request_ae024f83_u(cp_6.clone(), cp_7, cp_8, cp_9, cp_10, a0);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
v_15 = __f3.clone();
r_18 = v_13;
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_18 = k_std_map_empty_a5915e25();
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
t_20 = cp_6.f_0.clone();
t_22 = k_std_map_empty_4af37d18();
return Tstrata_types_AggregateRequest { f_0: t_20, f_1: cp_21, f_2: x_19, f_3: t_22 };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_u(mut a0: Tstrata_types_ViewSection, mut a1: Tstrata_types_AggregateId, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_f7883c28, mut a4: Tstd_Map_0a5a8fca, mut a5: Tstd_Map_b87f8db0, mut a6: Tstrata_types_Value) -> Tstrata_types_AggregateRequest {
let mut t_0: Tstrata_types_ReadRequest = Tstrata_types_ReadRequest::__nm_zero();
let mut v_1: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_2: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_3: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_4: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut r_7: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut x_8: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_9: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_10: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_strata_substrate_project_section_request_ae024f83_u(a0.clone(), a2, a3, a4, a5, a6);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
v_3 = __f2.clone();
v_4 = __f3.clone();
r_7 = v_2;
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_7 = k_std_map_empty_a5915e25();
}
_ => {
__nm_trap();
}
}
}
x_8 = r_7;
t_9 = a0.f_0.clone();
t_10 = k_std_map_empty_4af37d18();
return Tstrata_types_AggregateRequest { f_0: t_9, f_1: a1, f_2: x_8, f_3: t_10 };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb(mut a0: Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>> { k_strata_substrate_project_argument_values_d08af4eb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>>>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_0(mut cp_59: Tstd_Map_be31dcb4, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>> {
return { let __c0 = cp_59; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>> { k_strata_substrate_project_argument_values_d08af4eb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_1(mut cp_57: Tstd_Map_be31dcb4, mut cp_58: Tstd_Map_f7883c28, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>> {
return { let __c0 = cp_57; let __c1 = cp_58; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_0a5a8fca| -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>> { k_strata_substrate_project_argument_values_d08af4eb_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_2(mut cp_54: Tstd_Map_be31dcb4, mut cp_55: Tstd_Map_f7883c28, mut cp_56: Tstd_Map_f7883c28, mut a0: Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>> {
return { let __c0 = cp_54; let __c1 = cp_55; let __c2 = cp_56; let __c3 = a0; (Arc::new(move |_a0: Tstd_Map_b87f8db0| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd> { k_strata_substrate_project_argument_values_d08af4eb_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_3(mut cp_50: Tstd_Map_be31dcb4, mut cp_51: Tstd_Map_f7883c28, mut cp_52: Tstd_Map_f7883c28, mut cp_53: Tstd_Map_0a5a8fca, mut a0: Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd> {
return { let __c0 = cp_50; let __c1 = cp_51; let __c2 = cp_52; let __c3 = cp_53; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Value| -> Tstd_Map_7ba94ddd { k_strata_substrate_project_argument_values_d08af4eb_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_4(mut cp_5: Tstd_Map_be31dcb4, mut cp_18: Tstd_Map_f7883c28, mut cp_24: Tstd_Map_f7883c28, mut cp_32: Tstd_Map_0a5a8fca, mut cp_45: Tstd_Map_b87f8db0, mut a0: Tstrata_types_Value) -> Tstd_Map_7ba94ddd {
let mut t_6: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_7: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_8: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_9: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut r_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_28: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_33: Tstd_Option_f50695c4 = Tstd_Option_f50695c4::__nm_zero();
let mut v_34: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_35: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_36: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_37: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_38: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_39: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_40: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_41: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_42: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_43: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_44: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_46: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_47: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_48: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_49: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_6 = k_std_map_entries_1d1ceaac(cp_5);
t_7 = k_std_map_empty_a5915e25();
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.substrate.project.argument_values");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = t_9.f_0.clone();
t_15 = t_9.f_1.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_16 = __f0.clone();
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = k_std_map_get_463cc6c6_u(t_17, cp_18.clone(), v_16);
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_21 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_20 = __f0.clone();
r_21 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_21;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_22 = __f0.clone();
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = k_std_map_get_463cc6c6_u(t_23, cp_24.clone(), v_22);
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_26 = __f0.clone();
r_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_27;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_28 = __f0.clone();
r_49 = v_28;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_33 = k_std_map_get_8592d432_u(t_31, cp_32.clone(), v_29);
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstd_Option_f50695c4::C0 => {
r_42 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
v_34 = __f0.clone();
{ let __nm_s = v_34;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_41 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_35 = __f0.clone();
t_36 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_35)) };
t_37 = k_strata_kernel_expr_attribute_c35d369f_u(t_36, v_30);
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_38 = __f0.clone();
r_40 = v_38;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_39 = __f0.clone();
r_40 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_40;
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
r_49 = r_42;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_43 = __f0.clone();
t_44 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_63765e3e_u(t_44, cp_45.clone(), v_43);
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_48 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_47 = __f0.clone();
r_48 = v_47;
}
_ => {
__nm_trap();
}
}
}
r_49 = r_48;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_49 = a0.clone();
}
_ => {
__nm_trap();
}
}
}
t_8 = k_std_map_insert_6f72ce72_u(t_13, t_8, t_14, r_49);
t_10 = (t_10).wrapping_add(1u64);
}
return t_8;
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_u(mut a0: Tstd_Map_be31dcb4, mut a1: Tstd_Map_f7883c28, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_0a5a8fca, mut a4: Tstd_Map_b87f8db0, mut a5: Tstrata_types_Value) -> Tstd_Map_7ba94ddd {
let mut t_0: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_2: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_3: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut r_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: Tstd_Option_f50695c4 = Tstd_Option_f50695c4::__nm_zero();
let mut v_25: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_26: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_27: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_28: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_29: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_30: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_31: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_32: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_33: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_34: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_36: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_37: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_38: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_39: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = k_std_map_entries_1d1ceaac(a0);
t_1 = k_std_map_empty_a5915e25();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.project.argument_values");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = t_3.f_1.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_std_map_get_463cc6c6_u(t_11, a1.clone(), v_10);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
r_14 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_13)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_14;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = k_std_map_get_463cc6c6_u(t_16, a2.clone(), v_15);
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_18 = __f0.clone();
r_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_19;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_20 = __f0.clone();
r_39 = v_20;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_24 = k_std_map_get_8592d432_u(t_23, a3.clone(), v_21);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_f50695c4::C0 => {
r_33 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
v_25 = __f0.clone();
{ let __nm_s = v_25;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_32 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_26 = __f0.clone();
t_27 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_26)) };
t_28 = k_strata_kernel_expr_attribute_c35d369f_u(t_27, v_22);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_29 = __f0.clone();
r_31 = v_29;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_30 = __f0.clone();
r_31 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_31;
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
}
_ => {
__nm_trap();
}
}
}
r_39 = r_33;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_34 = __f0.clone();
t_35 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_36 = k_std_map_get_63765e3e_u(t_35, a4.clone(), v_34);
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_38 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_37 = __f0.clone();
r_38 = v_37;
}
_ => {
__nm_trap();
}
}
}
r_39 = r_38;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_39 = a5.clone();
}
_ => {
__nm_trap();
}
}
}
t_2 = k_std_map_insert_6f72ce72_u(t_7, t_2, t_8, r_39);
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe(mut a0: Arc<str>) -> Tstd_Option_05b8896e {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u64 = 0u64;
let mut x_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u64 = 0u64;
let mut x_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Big = Big::default();
let mut x_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut x_55: Arc<dyn Fn(Big) -> Big> = (Arc::new(|_p0: Big| -> Big { __nm_trap() }) as Arc<dyn Fn(Big) -> Big>);
let mut x_86: Arc<dyn Fn(Big) -> Tstd_Option_9a20031c> = (Arc::new(|_p0: Big| -> Tstd_Option_9a20031c { __nm_trap() }) as Arc<dyn Fn(Big) -> Tstd_Option_9a20031c>);
let mut t_87: Big = Big::default();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_91: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_92: Tstd_Option_d710a7be = Tstd_Option_d710a7be::__nm_zero();
let mut t_93: Tstd_Option_d710a7be = Tstd_Option_d710a7be::__nm_zero();
let mut t_94: Big = Big::default();
let mut t_95: u64 = 0u64;
let mut t_96: u64 = 0u64;
let mut v_98: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_99: Big = Big::default();
let mut t_100: Big = Big::default();
let mut t_101: Tstd_Option_9a20031c = Tstd_Option_9a20031c::__nm_zero();
let mut v_102: u8 = 0u8;
let mut t_103: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_104: Tstd_Option_d710a7be = Tstd_Option_d710a7be::__nm_zero();
let mut r_105: Tstd_Option_d710a7be = Tstd_Option_d710a7be::__nm_zero();
let mut x_106: Tstd_Option_d710a7be = Tstd_Option_d710a7be::__nm_zero();
let mut v_107: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_108: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstrata_types_Result_9fb7268b = Tstrata_types_Result_9fb7268b::__nm_zero();
let mut v_111: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_112: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut v_113: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_114: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_115: Arc<str> = Arc::<str>::from("");
let mut r_116: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut v_117: Arc<str> = Arc::<str>::from("");
let mut r_118: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_119: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_120: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_121: Big = Big::default();
let mut t_122: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_123: u8 = 0u8;
let mut t_124: Big = Big::default();
let mut t_125: u64 = 0u64;
let mut t_126: u64 = 0u64;
let mut t_128: Big = Big::default();
let mut t_129: u8 = 0u8;
let mut x_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut t_132: u8 = 0u8;
let mut t_133: Big = Big::default();
let mut t_134: u8 = 0u8;
let mut t_135: u8 = 0u8;
let mut x_136: u8 = 0u8;
let mut t_137: Big = Big::default();
let mut t_138: u8 = 0u8;
let mut t_139: u8 = 0u8;
let mut t_140: u8 = 0u8;
let mut t_141: Big = Big::default();
let mut t_142: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_143: Big = Big::default();
let mut t_144: Big = Big::default();
let mut t_145: Big = Big::default();
let mut t_146: u64 = 0u64;
let mut t_147: u64 = 0u64;
let mut t_149: Big = Big::default();
let mut t_150: Big = Big::default();
let mut t_151: Big = Big::default();
let mut t_152: u8 = 0u8;
let mut t_153: Big = Big::default();
let mut t_154: Big = Big::default();
let mut t_155: Big = Big::default();
let mut x_156: Big = Big::default();
let mut t_157: u8 = 0u8;
let mut t_158: Big = Big::default();
let mut t_159: u8 = 0u8;
let mut t_160: u64 = 0u64;
let mut t_161: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_162: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_163: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_164: u8 = 0u8;
let mut t_165: Big = Big::default();
let mut t_166: u8 = 0u8;
let mut t_167: u32 = 0u32;
let mut t_168: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_169: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_170: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_171: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_172: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_173: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_174: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
x_0 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_1 = Big::S(1i64);
t_2 = __nm_blt(x_0.clone(), t_1);
t_3 = Big::S(0i64);
t_4 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (__nm_ble(t_4, t_3.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_5 = __nm_sbat(&*(a0.clone()), ((__nm_btos(t_3)) as u64));
t_6 = (((t_5) >= (128u8)) as u8);
t_7 = ((t_2) | (t_6));
if (t_7) != 0 {
r_174 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
} else {
t_8 = Big::S(0i64);
t_9 = Big::S(1i64);
t_10 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), t_8.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), t_8.clone()), t_9.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_11 = (((__nm_btos(t_8.clone())) as u64)).wrapping_add(((__nm_btos(t_9.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_11)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_12 = __nm_sslice(&*(a0.clone()), ((__nm_btos(t_8)) as u64), ((__nm_btos(t_9)) as u64));
t_13 = Big::S(1i64);
t_14 = Big::S(1i64);
t_15 = __nm_bsub(x_0.clone(), t_14);
t_16 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), t_13.clone())) | (__nm_blt(__nm_bsub(t_16.clone(), t_13.clone()), t_15.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_17 = (((__nm_btos(t_13.clone())) as u64)).wrapping_add(((__nm_btos(t_15.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_13.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_17)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_18 = __nm_sslice(&*(a0), ((__nm_btos(t_13)) as u64), ((__nm_btos(t_15)) as u64));
t_19 = Big::S(1i64);
x_20 = __nm_bsub(x_0, t_19);
t_21 = __nm_seq(&*(x_12.clone()), &*(Arc::<str>::from("t")));
if (t_21) != 0 {
t_22 = Big::S(0i64);
t_23 = __nm_beq(x_20.clone(), t_22);
t_24 = k_strata_substrate_project_MAX_POSITION_CU_e332ba86(0u8);
t_25 = __nm_blt(t_24, x_20.clone());
t_26 = Big::S(2i64);
if (__nm_beq(t_26.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("division by zero")));
} else {
}
t_27 = __nm_bemod(x_20.clone(), t_26);
t_28 = Big::S(1i64);
t_29 = __nm_beq(t_27, t_28);
t_30 = ((t_25) | (t_29));
t_31 = ((t_23) | (t_30));
if (t_31) != 0 {
r_120 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
} else {
x_55 = { (Arc::new(move |_a0: Big| -> Big { k_strata_substrate_project_decode_cursor_4ef8bafe_l_32(_a0) }) as Arc<dyn Fn(Big) -> Big>) };
x_86 = { let __c0 = x_55; let __c1 = x_18; (Arc::new(move |_a0: Big| -> Tstd_Option_9a20031c { k_strata_substrate_project_decode_cursor_4ef8bafe_l_56(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstd_Option_9a20031c>) };
t_87 = Big::S(0i64);
t_88 = Big::S(2i64);
if (__nm_beq(t_88.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("division by zero")));
} else {
}
t_89 = __nm_bediv(x_20, t_88);
t_90 = k_std_array_range_b5e8a0dd_u(t_87, t_89);
t_91 = Arc::new(Vec::<u8>::new());
t_92 = Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C1(t_91)) };
t_93 = t_92;
t_95 = 0u64;
t_96 = (t_90.len() as u64);
'l_L_97: loop {
__nm_tick("strata.substrate.project.decode_cursor");
if ((((t_95) >= (t_96)) as u8)) != 0 {
break 'l_L_97;
} else {
}
t_94 = t_90[__nm_ix(t_95)].clone();
{ let __nm_s = t_93;
match &*__nm_s.v {
__nm_Tstd_Option_d710a7be::C0 => {
r_105 = Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C0) };
}
__nm_Tstd_Option_d710a7be::C1(__f0) => {
v_98 = __f0.clone();
t_99 = Big::S(2i64);
t_100 = __nm_bmul(t_94, t_99);
t_101 = (&*(x_86.clone()))(t_100);
{ let __nm_s = t_101;
match &*__nm_s.v {
__nm_Tstd_Option_9a20031c::C0 => {
r_104 = Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C0) };
}
__nm_Tstd_Option_9a20031c::C1(__f0) => {
v_102 = __f0.clone();
t_103 = { let mut __t = v_98; let __v = v_102; __nm_push("strata.substrate.project.decode_cursor", &mut __t, __v); __t };
r_104 = Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C1(t_103)) };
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
t_93 = r_105;
t_95 = (t_95).wrapping_add(1u64);
}
x_106 = t_93;
{ let __nm_s = x_106;
match &*__nm_s.v {
__nm_Tstd_Option_d710a7be::C0 => {
r_119 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}
__nm_Tstd_Option_d710a7be::C1(__f0) => {
v_107 = __f0.clone();
t_108 = k_std_unicode_bytes_of_93048f3a(v_107);
if (((((std::str::from_utf8(&*(t_108.clone())).is_ok() as u8)) == (0u8)) as u8)) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("str.ofBytes: not valid UTF-8")));
} else {
}
t_109 = (match std::str::from_utf8(&*(t_108)) { Ok(__nm_s) => { __nm_alloc(__nm_s.len()); Arc::<str>::from(__nm_s) }, Err(_) => __nm_trap() });
t_110 = k_strata_kernel_json_from_str_23ac16b2(t_109);
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9fb7268b::C0(__f0) => {
v_111 = __f0.clone();
t_112 = k_strata_kernel_json_de_types_IndexPositio_97e2a326(v_111);
{ let __nm_s = t_112;
match &*__nm_s.v {
__nm_Tstrata_types_Result_d45d6f07::C0(__f0) => {
v_113 = __f0.clone();
t_114 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(v_113)) };
r_116 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_114)) };
}
__nm_Tstrata_types_Result_d45d6f07::C1(__f0) => {
v_115 = __f0.clone();
r_116 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_116;
}
__nm_Tstrata_types_Result_9fb7268b::C1(__f0) => {
v_117 = __f0.clone();
r_118 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_118;
}
_ => {
__nm_trap();
}
}
}
r_120 = r_119;
}
r_173 = r_120;
} else {
t_121 = Big::S(0i64);
t_122 = k_std_array_range_b5e8a0dd_u(t_121, x_20.clone());
t_123 = 1u8;
t_125 = 0u64;
t_126 = (t_122.len() as u64);
'l_L_127: loop {
__nm_tick("strata.substrate.project.decode_cursor");
if ((((t_125) >= (t_126)) as u8)) != 0 {
break 'l_L_127;
} else {
}
t_124 = t_122[__nm_ix(t_125)].clone();
t_128 = __nm_bofu(((__nm_sblen(&*(x_18.clone()))) as u128));
if (((__nm_blt(t_124.clone(), Big::S(0i64))) | (__nm_ble(t_128, t_124.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_129 = __nm_sbat(&*(x_18.clone()), ((__nm_btos(t_124)) as u64));
x_130 = __nm_bofu(((t_129) as u128));
t_131 = Big::S(48i64);
t_132 = __nm_ble(t_131, x_130.clone());
t_133 = Big::S(57i64);
t_134 = __nm_ble(x_130, t_133);
t_135 = ((t_132) & (t_134));
t_123 = ((t_123) & (t_135));
t_125 = (t_125).wrapping_add(1u64);
}
x_136 = t_123;
t_137 = Big::S(0i64);
t_138 = __nm_beq(x_20.clone(), t_137);
t_139 = ((x_136) ^ (1u8));
t_140 = ((t_138) | (t_139));
if (t_140) != 0 {
r_172 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
} else {
t_141 = Big::S(0i64);
t_142 = k_std_array_range_b5e8a0dd_u(t_141, x_20);
t_143 = Big::S(0i64);
t_144 = t_143;
t_146 = 0u64;
t_147 = (t_142.len() as u64);
'l_L_148: loop {
__nm_tick("strata.substrate.project.decode_cursor");
if ((((t_146) >= (t_147)) as u8)) != 0 {
break 'l_L_148;
} else {
}
t_145 = t_142[__nm_ix(t_146)].clone();
t_149 = Big::S(10i64);
t_150 = __nm_bmul(t_144, t_149);
t_151 = __nm_bofu(((__nm_sblen(&*(x_18.clone()))) as u128));
if (((__nm_blt(t_145.clone(), Big::S(0i64))) | (__nm_ble(t_151, t_145.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_152 = __nm_sbat(&*(x_18.clone()), ((__nm_btos(t_145)) as u64));
t_153 = __nm_bofu(((t_152) as u128));
t_154 = Big::S(48i64);
t_155 = __nm_bsub(t_153, t_154);
t_144 = __nm_badd(t_150, t_155);
t_146 = (t_146).wrapping_add(1u64);
}
x_156 = t_144;
t_157 = __nm_seq(&*(x_12.clone()), &*(Arc::<str>::from("a")));
if (t_157) != 0 {
t_158 = __nm_blit("18446744073709551615");
t_159 = __nm_ble(x_156.clone(), t_158);
if (t_159) != 0 {
if (((__nm_blt(x_156.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), x_156.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_160 = ((__nm_btos(x_156)) as u64);
t_161 = Tstrata_types_RecordId { f_0: t_160 };
t_162 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(t_161)) };
r_163 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_162)) };
} else {
r_163 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}
r_171 = r_163;
} else {
t_164 = __nm_seq(&*(x_12), &*(Arc::<str>::from("o")));
if (t_164) != 0 {
t_165 = Big::S(4294967295i64);
t_166 = __nm_ble(x_156.clone(), t_165);
if (t_166) != 0 {
if (((__nm_blt(x_156.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), x_156.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_167 = ((__nm_btos(x_156)) as u32);
t_168 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C1(t_167)) };
r_169 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_168)) };
} else {
r_169 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}
r_170 = r_169;
} else {
r_170 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}
r_171 = r_170;
}
r_172 = r_171;
}
r_173 = r_172;
}
r_174 = r_173;
}
return r_174;
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_l_32(mut a0: Big) -> Big {
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: Big = Big::default();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: u8 = 0u8;
let mut t_47: Big = Big::default();
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut r_52: Big = Big::default();
let mut r_53: Big = Big::default();
let mut r_54: Big = Big::default();
t_33 = Big::S(48i64);
t_34 = __nm_ble(t_33, a0.clone());
t_35 = Big::S(57i64);
t_36 = __nm_ble(a0.clone(), t_35);
t_37 = ((t_34) & (t_36));
if (t_37) != 0 {
t_38 = Big::S(48i64);
r_54 = __nm_bsub(a0, t_38);
} else {
t_39 = Big::S(97i64);
t_40 = __nm_ble(t_39, a0.clone());
t_41 = Big::S(102i64);
t_42 = __nm_ble(a0.clone(), t_41);
t_43 = ((t_40) & (t_42));
if (t_43) != 0 {
t_44 = Big::S(87i64);
r_53 = __nm_bsub(a0, t_44);
} else {
t_45 = Big::S(65i64);
t_46 = __nm_ble(t_45, a0.clone());
t_47 = Big::S(70i64);
t_48 = __nm_ble(a0.clone(), t_47);
t_49 = ((t_46) & (t_48));
if (t_49) != 0 {
t_50 = Big::S(55i64);
r_52 = __nm_bsub(a0, t_50);
} else {
t_51 = Big::S(1i64);
r_52 = __nm_bneg(t_51);
}
r_53 = r_52;
}
r_54 = r_53;
}
return r_54;
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_l_56(mut cp_57: Arc<dyn Fn(Big) -> Big>, mut cp_58: Arc<str>, mut a0: Big) -> Tstd_Option_9a20031c {
let mut t_59: Big = Big::default();
let mut t_60: u8 = 0u8;
let mut t_61: Big = Big::default();
let mut x_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: u8 = 0u8;
let mut t_67: Big = Big::default();
let mut x_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: u8 = 0u8;
let mut t_71: Big = Big::default();
let mut t_72: u8 = 0u8;
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: u8 = 0u8;
let mut t_76: u8 = 0u8;
let mut t_77: Big = Big::default();
let mut t_78: u8 = 0u8;
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut r_83: Tstd_Option_9a20031c = Tstd_Option_9a20031c::__nm_zero();
let mut r_84: Tstd_Option_9a20031c = Tstd_Option_9a20031c::__nm_zero();
let mut r_85: Tstd_Option_9a20031c = Tstd_Option_9a20031c::__nm_zero();
t_59 = __nm_bofu(((__nm_sblen(&*(cp_58.clone()))) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_59, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_60 = __nm_sbat(&*(cp_58.clone()), ((__nm_btos(a0.clone())) as u64));
t_61 = __nm_bofu(((t_60) as u128));
x_62 = (&*(cp_57.clone()))(t_61);
t_63 = Big::S(1i64);
t_64 = __nm_badd(a0.clone(), t_63);
t_65 = __nm_bofu(((__nm_sblen(&*(cp_58.clone()))) as u128));
if (((__nm_blt(t_64.clone(), Big::S(0i64))) | (__nm_ble(t_65, t_64.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_66 = __nm_sbat(&*(cp_58.clone()), ((__nm_btos(t_64)) as u64));
t_67 = __nm_bofu(((t_66) as u128));
x_68 = (&*(cp_57))(t_67);
t_69 = Big::S(0i64);
t_70 = __nm_blt(x_68.clone(), t_69);
if (t_70) != 0 {
r_85 = Tstd_Option_9a20031c { v: Arc::new(__nm_Tstd_Option_9a20031c::C0) };
} else {
t_71 = __nm_bofu(((__nm_sblen(&*(cp_58.clone()))) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_71, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_72 = __nm_sbat(&*(cp_58), ((__nm_btos(a0)) as u64));
t_73 = __nm_bofu(((t_72) as u128));
t_74 = Big::S(43i64);
t_75 = __nm_beq(t_73, t_74);
if (t_75) != 0 {
if (((__nm_blt(x_68.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), x_68.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("u8 out of range")));
} else {
}
t_76 = ((__nm_btos(x_68)) as u8);
r_84 = Tstd_Option_9a20031c { v: Arc::new(__nm_Tstd_Option_9a20031c::C1(t_76)) };
} else {
t_77 = Big::S(0i64);
t_78 = __nm_blt(x_62.clone(), t_77);
if (t_78) != 0 {
r_83 = Tstd_Option_9a20031c { v: Arc::new(__nm_Tstd_Option_9a20031c::C0) };
} else {
t_79 = Big::S(16i64);
t_80 = __nm_bmul(x_62, t_79);
t_81 = __nm_badd(t_80, x_68);
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_81.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*(Arc::<str>::from("u8 out of range")));
} else {
}
t_82 = ((__nm_btos(t_81)) as u8);
r_83 = Tstd_Option_9a20031c { v: Arc::new(__nm_Tstd_Option_9a20031c::C1(t_82)) };
}
r_84 = r_83;
}
r_85 = r_84;
}
return r_85;
}

pub fn k_strata_substrate_project_encode_cursor_a3366b75(mut a0: Tstrata_types_PageCursor) -> Arc<str> {
let mut v_0: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: Big = Big::default();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: u32 = 0u32;
let mut t_5: Big = Big::default();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u8 = 0u8;
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut x_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut x_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u64 = 0u64;
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u64 = 0u64;
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_0.clone();
t_2 = __nm_bofu(((t_1) as u128));
t_3 = __nm_bdec(t_2);
r_30 = __nm_cat(&*(Arc::<str>::from("a")), &*(t_3));
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_4 = __f0.clone();
t_5 = __nm_bofu(((v_4) as u128));
t_6 = __nm_bdec(t_5);
r_30 = __nm_cat(&*(Arc::<str>::from("o")), &*(t_6));
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_7 = __f0.clone();
x_8 = k_strata_kernel_json_str_types_IndexPositi_cd796eea(v_7);
t_9 = k_std_str_bytes_33c0a508(x_8);
t_10 = Arc::<str>::from("t");
t_12 = 0u64;
t_13 = (t_9.len() as u64);
'l_L_14: loop {
__nm_tick("strata.substrate.project.encode_cursor");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_9[__nm_ix(t_12)].clone();
t_15 = __nm_bofu(((t_11) as u128));
t_16 = Big::S(16i64);
if (__nm_beq(t_16.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*(Arc::<str>::from("division by zero")));
} else {
}
x_17 = __nm_bediv(t_15, t_16);
t_18 = __nm_bofu(((t_11) as u128));
t_19 = Big::S(16i64);
if (__nm_beq(t_19.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*(Arc::<str>::from("division by zero")));
} else {
}
x_20 = __nm_bemod(t_18, t_19);
t_21 = Big::S(1i64);
t_22 = __nm_bofu(((__nm_sblen(&*(Arc::<str>::from("0123456789abcdef")))) as u128));
if (((__nm_blt(x_17.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), x_17.clone())) | (__nm_blt(__nm_bsub(t_22.clone(), x_17.clone()), t_21.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_23 = (((__nm_btos(x_17.clone())) as u64)).wrapping_add(((__nm_btos(t_21.clone())) as u64));
if ((((((__nm_sbound(&*(Arc::<str>::from("0123456789abcdef")), ((__nm_btos(x_17.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(Arc::<str>::from("0123456789abcdef")), t_23)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_24 = __nm_sslice(&*(Arc::<str>::from("0123456789abcdef")), ((__nm_btos(x_17)) as u64), ((__nm_btos(t_21)) as u64));
t_25 = Big::S(1i64);
t_26 = __nm_bofu(((__nm_sblen(&*(Arc::<str>::from("0123456789abcdef")))) as u128));
if (((__nm_blt(x_20.clone(), Big::S(0i64))) | (((__nm_blt(t_25.clone(), Big::S(0i64))) | (((__nm_blt(t_26.clone(), x_20.clone())) | (__nm_blt(__nm_bsub(t_26.clone(), x_20.clone()), t_25.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_27 = (((__nm_btos(x_20.clone())) as u64)).wrapping_add(((__nm_btos(t_25.clone())) as u64));
if ((((((__nm_sbound(&*(Arc::<str>::from("0123456789abcdef")), ((__nm_btos(x_20.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(Arc::<str>::from("0123456789abcdef")), t_27)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_28 = __nm_sslice(&*(Arc::<str>::from("0123456789abcdef")), ((__nm_btos(x_20)) as u64), ((__nm_btos(t_25)) as u64));
t_29 = __nm_cat(&*(t_24), &*(t_28));
t_10 = __nm_cat(&*(t_10), &*(t_29));
t_12 = (t_12).wrapping_add(1u64);
}
r_30 = t_10;
}
_ => {
__nm_trap();
}
}
}
return r_30;
}

pub fn k_strata_substrate_project_groups_by_row_35ceed2b(mut a0: Arc<Vec<Tstd_Tuple2_f948a5d9>>) -> Tstd_Map_4c38d920 {
let mut t_0: Tstd_Map_4c38d920 = Tstd_Map_4c38d920::__nm_zero();
let mut t_1: Tstd_Map_4c38d920 = Tstd_Map_4c38d920::__nm_zero();
let mut t_2: Tstd_Tuple2_f948a5d9 = Tstd_Tuple2_f948a5d9::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_8: Tstd_Option_92efdeff = Tstd_Option_92efdeff::__nm_zero();
let mut v_9: Arc<Vec<Tstrata_substrate_project_RowGroup>> = Arc::new(Vec::new());
let mut r_10: Arc<Vec<Tstrata_substrate_project_RowGroup>> = Arc::new(Vec::new());
let mut x_11: Arc<Vec<Tstrata_substrate_project_RowGroup>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_13: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_14: Tstrata_substrate_project_RowGroup = Tstrata_substrate_project_RowGroup::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_substrate_project_RowGroup>> = Arc::new(Vec::new());
t_0 = k_std_map_empty_cd09f985();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.substrate.project.groups_by_row");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_7 = t_2.f_0.clone();
t_8 = k_std_map_get_b39f3dae_u(t_6, t_1.clone(), t_7);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_92efdeff::C0 => {
r_10 = Arc::new(Vec::<Tstrata_substrate_project_RowGroup>::new());
}
__nm_Tstd_Option_92efdeff::C1(__f0) => {
v_9 = __f0.clone();
r_10 = v_9;
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
t_12 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_13 = t_2.f_0.clone();
t_14 = t_2.f_1.clone();
t_15 = { let mut __t = x_11; let __v = t_14; __nm_push("strata.substrate.project.groups_by_row", &mut __t, __v); __t };
t_1 = k_std_map_insert_3a4fb3aa_u(t_12, t_1, t_13, t_15);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<str>) -> Tstd_Option_c7b2ba11> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstd_Option_c7b2ba11 { k_strata_substrate_project_match_route_b0e7ff1f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstd_Option_c7b2ba11>) };
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_l_0(mut cp_48: Tstrata_types_TenantSchema, mut a0: Arc<str>) -> Tstd_Option_c7b2ba11 {
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_7: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: u64 = 0u64;
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut r_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: Big = Big::default();
let mut r_31: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut x_32: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u64 = 0u64;
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut r_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_49: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_50: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_51: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut t_52: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut t_53: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut x_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: Big = Big::default();
let mut t_63: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_64: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_65: Big = Big::default();
let mut t_66: u64 = 0u64;
let mut t_67: u64 = 0u64;
let mut t_69: Big = Big::default();
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: u8 = 0u8;
let mut t_76: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: u64 = 0u64;
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut r_83: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_87: Big = Big::default();
let mut r_88: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut x_89: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: u8 = 0u8;
let mut t_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut t_100: Big = Big::default();
let mut t_101: u64 = 0u64;
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut r_103: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_105: Big = Big::default();
let mut x_106: Big = Big::default();
let mut t_107: u8 = 0u8;
let mut t_117: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut t_118: Big = Big::default();
let mut t_119: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_120: u8 = 0u8;
let mut t_121: Big = Big::default();
let mut t_122: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_123: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_124: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_125: Big = Big::default();
let mut t_126: u64 = 0u64;
let mut t_127: u64 = 0u64;
let mut t_129: Big = Big::default();
let mut x_130: Arc<str> = Arc::<str>::from("");
let mut t_131: u8 = 0u8;
let mut t_132: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_133: Big = Big::default();
let mut t_134: Big = Big::default();
let mut t_135: Big = Big::default();
let mut t_136: Big = Big::default();
let mut t_137: Big = Big::default();
let mut t_138: u64 = 0u64;
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Big = Big::default();
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut r_142: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut x_143: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_146: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_147: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_148: Big = Big::default();
let mut t_149: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut v_150: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut t_151: Big = Big::default();
let mut t_152: u8 = 0u8;
let mut t_153: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut r_154: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut r_155: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut r_156: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut r_157: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut v_158: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut t_159: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_160: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_161: Tstd_Tuple2_513366cc = Tstd_Tuple2_513366cc::__nm_zero();
let mut r_162: Tstd_Option_c7b2ba11 = Tstd_Option_c7b2ba11::__nm_zero();
t_1 = Big::S(0i64);
t_2 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_3 = k_std_array_range_b5e8a0dd_u(t_1, t_2);
t_4 = Arc::new(Vec::<Arc<str>>::new());
t_5 = Big::S(0i64);
t_6 = Tstd_Tuple2_809a89e4 { f_0: t_4, f_1: t_5 };
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_3.len() as u64);
'l_L_11: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_3[__nm_ix(t_9)].clone();
t_12 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_8.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_13 = __nm_sbat(&*(a0.clone()), ((__nm_btos(t_8.clone())) as u64));
t_14 = (((t_13) == (47u8)) as u8);
if (t_14) != 0 {
t_15 = t_7.f_1.clone();
t_16 = __nm_bsub(t_8.clone(), t_15);
t_17 = Big::S(0i64);
t_18 = __nm_beq(t_16, t_17);
if (t_18) != 0 {
r_26 = t_7.f_0.clone();
} else {
t_19 = t_7.f_0.clone();
t_20 = t_7.f_1.clone();
t_21 = t_7.f_1.clone();
t_22 = __nm_bsub(t_8.clone(), t_21);
t_23 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), Big::S(0i64))) | (((__nm_blt(t_23.clone(), t_20.clone())) | (__nm_blt(__nm_bsub(t_23.clone(), t_20.clone()), t_22.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_24 = (((__nm_btos(t_20.clone())) as u64)).wrapping_add(((__nm_btos(t_22.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_20.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_24)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_25 = __nm_sslice(&*(a0.clone()), ((__nm_btos(t_20)) as u64), ((__nm_btos(t_22)) as u64));
r_26 = { let mut __t = t_19; let __v = t_25; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
t_27 = Big::S(1i64);
t_28 = __nm_badd(t_8, t_27);
r_31 = Tstd_Tuple2_809a89e4 { f_0: r_26, f_1: t_28 };
} else {
t_29 = t_7.f_0.clone();
t_30 = t_7.f_1.clone();
r_31 = Tstd_Tuple2_809a89e4 { f_0: t_29, f_1: t_30 };
}
t_7 = r_31;
t_9 = (t_9).wrapping_add(1u64);
}
x_32 = t_7;
t_33 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_34 = x_32.f_1.clone();
t_35 = __nm_bsub(t_33, t_34);
t_36 = Big::S(0i64);
t_37 = __nm_beq(t_35, t_36);
if (t_37) != 0 {
r_46 = x_32.f_0.clone();
} else {
t_38 = x_32.f_0.clone();
t_39 = x_32.f_1.clone();
t_40 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_41 = x_32.f_1.clone();
t_42 = __nm_bsub(t_40, t_41);
t_43 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(t_42.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), t_39.clone())) | (__nm_blt(__nm_bsub(t_43.clone(), t_39.clone()), t_42.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_44 = (((__nm_btos(t_39.clone())) as u64)).wrapping_add(((__nm_btos(t_42.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_39.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_44)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_45 = __nm_sslice(&*(a0), ((__nm_btos(t_39)) as u64), ((__nm_btos(t_42)) as u64));
r_46 = { let mut __t = t_38; let __v = t_45; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
x_47 = r_46;
t_49 = cp_48.f_9.clone();
t_50 = k_std_map_values_24f5f66b(t_49);
t_51 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C0) };
t_52 = t_51;
t_54 = 0u64;
t_55 = (t_50.len() as u64);
'l_L_56: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_50[__nm_ix(t_54)].clone();
x_57 = t_53.f_1.clone();
t_58 = Big::S(0i64);
t_59 = __nm_bofu(((__nm_sblen(&*(x_57.clone()))) as u128));
t_60 = k_std_array_range_b5e8a0dd_u(t_58, t_59);
t_61 = Arc::new(Vec::<Arc<str>>::new());
t_62 = Big::S(0i64);
t_63 = Tstd_Tuple2_809a89e4 { f_0: t_61, f_1: t_62 };
t_64 = t_63;
t_66 = 0u64;
t_67 = (t_60.len() as u64);
'l_L_68: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_66) >= (t_67)) as u8)) != 0 {
break 'l_L_68;
} else {
}
t_65 = t_60[__nm_ix(t_66)].clone();
t_69 = __nm_bofu(((__nm_sblen(&*(x_57.clone()))) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (__nm_ble(t_69, t_65.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_70 = __nm_sbat(&*(x_57.clone()), ((__nm_btos(t_65.clone())) as u64));
t_71 = (((t_70) == (47u8)) as u8);
if (t_71) != 0 {
t_72 = t_64.f_1.clone();
t_73 = __nm_bsub(t_65.clone(), t_72);
t_74 = Big::S(0i64);
t_75 = __nm_beq(t_73, t_74);
if (t_75) != 0 {
r_83 = t_64.f_0.clone();
} else {
t_76 = t_64.f_0.clone();
t_77 = t_64.f_1.clone();
t_78 = t_64.f_1.clone();
t_79 = __nm_bsub(t_65.clone(), t_78);
t_80 = __nm_bofu(((__nm_sblen(&*(x_57.clone()))) as u128));
if (((__nm_blt(t_77.clone(), Big::S(0i64))) | (((__nm_blt(t_79.clone(), Big::S(0i64))) | (((__nm_blt(t_80.clone(), t_77.clone())) | (__nm_blt(__nm_bsub(t_80.clone(), t_77.clone()), t_79.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_81 = (((__nm_btos(t_77.clone())) as u64)).wrapping_add(((__nm_btos(t_79.clone())) as u64));
if ((((((__nm_sbound(&*(x_57.clone()), ((__nm_btos(t_77.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_57.clone()), t_81)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_82 = __nm_sslice(&*(x_57.clone()), ((__nm_btos(t_77)) as u64), ((__nm_btos(t_79)) as u64));
r_83 = { let mut __t = t_76; let __v = t_82; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
t_84 = Big::S(1i64);
t_85 = __nm_badd(t_65, t_84);
r_88 = Tstd_Tuple2_809a89e4 { f_0: r_83, f_1: t_85 };
} else {
t_86 = t_64.f_0.clone();
t_87 = t_64.f_1.clone();
r_88 = Tstd_Tuple2_809a89e4 { f_0: t_86, f_1: t_87 };
}
t_64 = r_88;
t_66 = (t_66).wrapping_add(1u64);
}
x_89 = t_64;
t_90 = __nm_bofu(((__nm_sblen(&*(x_57.clone()))) as u128));
t_91 = x_89.f_1.clone();
t_92 = __nm_bsub(t_90, t_91);
t_93 = Big::S(0i64);
t_94 = __nm_beq(t_92, t_93);
if (t_94) != 0 {
r_103 = x_89.f_0.clone();
} else {
t_95 = x_89.f_0.clone();
t_96 = x_89.f_1.clone();
t_97 = __nm_bofu(((__nm_sblen(&*(x_57.clone()))) as u128));
t_98 = x_89.f_1.clone();
t_99 = __nm_bsub(t_97, t_98);
t_100 = __nm_bofu(((__nm_sblen(&*(x_57.clone()))) as u128));
if (((__nm_blt(t_96.clone(), Big::S(0i64))) | (((__nm_blt(t_99.clone(), Big::S(0i64))) | (((__nm_blt(t_100.clone(), t_96.clone())) | (__nm_blt(__nm_bsub(t_100.clone(), t_96.clone()), t_99.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_101 = (((__nm_btos(t_96.clone())) as u64)).wrapping_add(((__nm_btos(t_99.clone())) as u64));
if ((((((__nm_sbound(&*(x_57.clone()), ((__nm_btos(t_96.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_57.clone()), t_101)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_102 = __nm_sslice(&*(x_57), ((__nm_btos(t_96)) as u64), ((__nm_btos(t_99)) as u64));
r_103 = { let mut __t = t_95; let __v = t_102; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
x_104 = r_103;
x_105 = __nm_bofu((((x_104.len() as u64)) as u128));
x_106 = __nm_bofu((((x_47.len() as u64)) as u128));
t_107 = __nm_beq(x_105.clone(), x_106);
if (t_107) != 0 {
t_117 = { let __c0 = x_104.clone(); let __c1 = x_47.clone(); (Arc::new(move |_a0: Big| -> u8 { k_strata_substrate_project_match_route_b0e7ff1f_l_108(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
t_118 = Big::S(0i64);
t_119 = k_std_array_range_b5e8a0dd_u(t_118, x_105.clone());
t_120 = k_std_array_all_12daa9cd_u(t_117, t_119);
if (t_120) != 0 {
t_121 = Big::S(0i64);
t_122 = k_std_array_range_b5e8a0dd_u(t_121, x_105);
t_123 = k_std_map_empty_e9a3753c();
t_124 = t_123;
t_126 = 0u64;
t_127 = (t_122.len() as u64);
'l_L_128: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_126) >= (t_127)) as u8)) != 0 {
break 'l_L_128;
} else {
}
t_125 = t_122[__nm_ix(t_126)].clone();
t_129 = __nm_bofu((((x_104.len() as u64)) as u128));
if (((__nm_blt(t_125.clone(), Big::S(0i64))) | (__nm_ble(t_129, t_125.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_130 = x_104[__nm_ix(((__nm_btos(t_125.clone())) as u64))].clone();
t_131 = k_std_str_starts_with_27c40306_u(x_130.clone(), Arc::<str>::from(":"));
if (t_131) != 0 {
t_132 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_133 = Big::S(1i64);
t_134 = __nm_bofu(((__nm_sblen(&*(x_130.clone()))) as u128));
t_135 = Big::S(1i64);
t_136 = __nm_bsub(t_134, t_135);
t_137 = __nm_bofu(((__nm_sblen(&*(x_130.clone()))) as u128));
if (((__nm_blt(t_133.clone(), Big::S(0i64))) | (((__nm_blt(t_136.clone(), Big::S(0i64))) | (((__nm_blt(t_137.clone(), t_133.clone())) | (__nm_blt(__nm_bsub(t_137.clone(), t_133.clone()), t_136.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_138 = (((__nm_btos(t_133.clone())) as u64)).wrapping_add(((__nm_btos(t_136.clone())) as u64));
if ((((((__nm_sbound(&*(x_130.clone()), ((__nm_btos(t_133.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_130.clone()), t_138)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_139 = __nm_sslice(&*(x_130), ((__nm_btos(t_133)) as u64), ((__nm_btos(t_136)) as u64));
t_140 = __nm_bofu((((x_47.len() as u64)) as u128));
if (((__nm_blt(t_125.clone(), Big::S(0i64))) | (__nm_ble(t_140, t_125.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_141 = x_47[__nm_ix(((__nm_btos(t_125)) as u64))].clone();
r_142 = k_std_map_insert_4382fd7b_u(t_132, t_124, t_139, t_141);
} else {
r_142 = t_124;
}
t_124 = r_142;
t_126 = (t_126).wrapping_add(1u64);
}
x_143 = t_124;
t_146 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_substrate_project_match_route_b0e7ff1f_l_144(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_147 = k_std_array_filter_f106dbf4_u(t_146, x_104);
x_148 = __nm_bofu((((t_147.len() as u64)) as u128));
{ let __nm_s = t_52.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7ef08ce2::C0 => {
t_149 = Tstd_Tuple3_cb3e466d { f_0: x_148, f_1: t_53, f_2: x_143 };
r_155 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C1(t_149)) };
}
__nm_Tstd_Option_7ef08ce2::C1(__f0) => {
v_150 = __f0.clone();
t_151 = v_150.f_0.clone();
t_152 = __nm_blt(t_151, x_148.clone());
if (t_152) != 0 {
t_153 = Tstd_Tuple3_cb3e466d { f_0: x_148, f_1: t_53, f_2: x_143 };
r_154 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C1(t_153)) };
} else {
r_154 = t_52;
}
r_155 = r_154;
}
_ => {
__nm_trap();
}
}
}
r_156 = r_155;
} else {
r_156 = t_52;
}
r_157 = r_156;
} else {
r_157 = t_52;
}
t_52 = r_157;
t_54 = (t_54).wrapping_add(1u64);
}
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstd_Option_7ef08ce2::C0 => {
r_162 = Tstd_Option_c7b2ba11 { v: Arc::new(__nm_Tstd_Option_c7b2ba11::C0) };
}
__nm_Tstd_Option_7ef08ce2::C1(__f0) => {
v_158 = __f0.clone();
t_159 = v_158.f_1.clone();
t_160 = v_158.f_2.clone();
t_161 = Tstd_Tuple2_513366cc { f_0: t_159, f_1: t_160 };
r_162 = Tstd_Option_c7b2ba11 { v: Arc::new(__nm_Tstd_Option_c7b2ba11::C1(t_161)) };
}
_ => {
__nm_trap();
}
}
}
return r_162;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_l_108(mut cp_109: Arc<Vec<Arc<str>>>, mut cp_112: Arc<Vec<Arc<str>>>, mut a0: Big) -> u8 {
let mut t_110: Big = Big::default();
let mut x_111: Arc<str> = Arc::<str>::from("");
let mut t_113: Big = Big::default();
let mut x_114: Arc<str> = Arc::<str>::from("");
let mut t_115: u8 = 0u8;
let mut r_116: u8 = 0u8;
t_110 = __nm_bofu((((cp_109.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_110, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_111 = cp_109[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_113 = __nm_bofu((((cp_112.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_113, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_114 = cp_112[__nm_ix(((__nm_btos(a0)) as u64))].clone();
t_115 = k_std_str_starts_with_27c40306_u(x_111.clone(), Arc::<str>::from(":"));
if (t_115) != 0 {
r_116 = 1u8;
} else {
r_116 = __nm_seq(&*(x_111), &*(x_114));
}
return r_116;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_l_144(mut a0: Arc<str>) -> u8 {
let mut t_145: u8 = 0u8;
t_145 = k_std_str_starts_with_27c40306_u(a0, Arc::<str>::from(":"));
return ((t_145) ^ (1u8));
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>) -> Tstd_Option_c7b2ba11 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_6: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u64 = 0u64;
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Big = Big::default();
let mut r_30: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut x_31: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u64 = 0u64;
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut r_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_47: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_49: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut t_50: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut t_51: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut x_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_60: Big = Big::default();
let mut t_61: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_62: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_63: Big = Big::default();
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut t_67: Big = Big::default();
let mut t_68: u8 = 0u8;
let mut t_69: u8 = 0u8;
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: u8 = 0u8;
let mut t_74: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: u64 = 0u64;
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut r_81: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_82: Big = Big::default();
let mut t_83: Big = Big::default();
let mut t_84: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_85: Big = Big::default();
let mut r_86: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut x_87: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: u8 = 0u8;
let mut t_93: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: u64 = 0u64;
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut r_101: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_102: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_103: Big = Big::default();
let mut x_104: Big = Big::default();
let mut t_105: u8 = 0u8;
let mut t_115: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut t_116: Big = Big::default();
let mut t_117: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_118: u8 = 0u8;
let mut t_119: Big = Big::default();
let mut t_120: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_121: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_122: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_123: Big = Big::default();
let mut t_124: u64 = 0u64;
let mut t_125: u64 = 0u64;
let mut t_127: Big = Big::default();
let mut x_128: Arc<str> = Arc::<str>::from("");
let mut t_129: u8 = 0u8;
let mut t_130: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_131: Big = Big::default();
let mut t_132: Big = Big::default();
let mut t_133: Big = Big::default();
let mut t_134: Big = Big::default();
let mut t_135: Big = Big::default();
let mut t_136: u64 = 0u64;
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Big = Big::default();
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut r_140: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut x_141: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_144: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_145: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_146: Big = Big::default();
let mut t_147: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut v_148: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut t_149: Big = Big::default();
let mut t_150: u8 = 0u8;
let mut t_151: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut r_152: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut r_153: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut r_154: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut r_155: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut v_156: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut t_157: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_158: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_159: Tstd_Tuple2_513366cc = Tstd_Tuple2_513366cc::__nm_zero();
let mut r_160: Tstd_Option_c7b2ba11 = Tstd_Option_c7b2ba11::__nm_zero();
t_0 = Big::S(0i64);
t_1 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = Arc::new(Vec::<Arc<str>>::new());
t_4 = Big::S(0i64);
t_5 = Tstd_Tuple2_809a89e4 { f_0: t_3, f_1: t_4 };
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_2.len() as u64);
'l_L_10: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_2[__nm_ix(t_8)].clone();
t_11 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_7.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_12 = __nm_sbat(&*(a1.clone()), ((__nm_btos(t_7.clone())) as u64));
t_13 = (((t_12) == (47u8)) as u8);
if (t_13) != 0 {
t_14 = t_6.f_1.clone();
t_15 = __nm_bsub(t_7.clone(), t_14);
t_16 = Big::S(0i64);
t_17 = __nm_beq(t_15, t_16);
if (t_17) != 0 {
r_25 = t_6.f_0.clone();
} else {
t_18 = t_6.f_0.clone();
t_19 = t_6.f_1.clone();
t_20 = t_6.f_1.clone();
t_21 = __nm_bsub(t_7.clone(), t_20);
t_22 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), t_19.clone())) | (__nm_blt(__nm_bsub(t_22.clone(), t_19.clone()), t_21.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_23 = (((__nm_btos(t_19.clone())) as u64)).wrapping_add(((__nm_btos(t_21.clone())) as u64));
if ((((((__nm_sbound(&*(a1.clone()), ((__nm_btos(t_19.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a1.clone()), t_23)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_24 = __nm_sslice(&*(a1.clone()), ((__nm_btos(t_19)) as u64), ((__nm_btos(t_21)) as u64));
r_25 = { let mut __t = t_18; let __v = t_24; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
t_26 = Big::S(1i64);
t_27 = __nm_badd(t_7, t_26);
r_30 = Tstd_Tuple2_809a89e4 { f_0: r_25, f_1: t_27 };
} else {
t_28 = t_6.f_0.clone();
t_29 = t_6.f_1.clone();
r_30 = Tstd_Tuple2_809a89e4 { f_0: t_28, f_1: t_29 };
}
t_6 = r_30;
t_8 = (t_8).wrapping_add(1u64);
}
x_31 = t_6;
t_32 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
t_33 = x_31.f_1.clone();
t_34 = __nm_bsub(t_32, t_33);
t_35 = Big::S(0i64);
t_36 = __nm_beq(t_34, t_35);
if (t_36) != 0 {
r_45 = x_31.f_0.clone();
} else {
t_37 = x_31.f_0.clone();
t_38 = x_31.f_1.clone();
t_39 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
t_40 = x_31.f_1.clone();
t_41 = __nm_bsub(t_39, t_40);
t_42 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (((__nm_blt(t_41.clone(), Big::S(0i64))) | (((__nm_blt(t_42.clone(), t_38.clone())) | (__nm_blt(__nm_bsub(t_42.clone(), t_38.clone()), t_41.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_43 = (((__nm_btos(t_38.clone())) as u64)).wrapping_add(((__nm_btos(t_41.clone())) as u64));
if ((((((__nm_sbound(&*(a1.clone()), ((__nm_btos(t_38.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a1.clone()), t_43)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_44 = __nm_sslice(&*(a1), ((__nm_btos(t_38)) as u64), ((__nm_btos(t_41)) as u64));
r_45 = { let mut __t = t_37; let __v = t_44; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
x_46 = r_45;
t_47 = a0.f_9.clone();
t_48 = k_std_map_values_24f5f66b(t_47);
t_49 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C0) };
t_50 = t_49;
t_52 = 0u64;
t_53 = (t_48.len() as u64);
'l_L_54: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_48[__nm_ix(t_52)].clone();
x_55 = t_51.f_1.clone();
t_56 = Big::S(0i64);
t_57 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
t_58 = k_std_array_range_b5e8a0dd_u(t_56, t_57);
t_59 = Arc::new(Vec::<Arc<str>>::new());
t_60 = Big::S(0i64);
t_61 = Tstd_Tuple2_809a89e4 { f_0: t_59, f_1: t_60 };
t_62 = t_61;
t_64 = 0u64;
t_65 = (t_58.len() as u64);
'l_L_66: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
t_63 = t_58[__nm_ix(t_64)].clone();
t_67 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (__nm_ble(t_67, t_63.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_68 = __nm_sbat(&*(x_55.clone()), ((__nm_btos(t_63.clone())) as u64));
t_69 = (((t_68) == (47u8)) as u8);
if (t_69) != 0 {
t_70 = t_62.f_1.clone();
t_71 = __nm_bsub(t_63.clone(), t_70);
t_72 = Big::S(0i64);
t_73 = __nm_beq(t_71, t_72);
if (t_73) != 0 {
r_81 = t_62.f_0.clone();
} else {
t_74 = t_62.f_0.clone();
t_75 = t_62.f_1.clone();
t_76 = t_62.f_1.clone();
t_77 = __nm_bsub(t_63.clone(), t_76);
t_78 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
if (((__nm_blt(t_75.clone(), Big::S(0i64))) | (((__nm_blt(t_77.clone(), Big::S(0i64))) | (((__nm_blt(t_78.clone(), t_75.clone())) | (__nm_blt(__nm_bsub(t_78.clone(), t_75.clone()), t_77.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_79 = (((__nm_btos(t_75.clone())) as u64)).wrapping_add(((__nm_btos(t_77.clone())) as u64));
if ((((((__nm_sbound(&*(x_55.clone()), ((__nm_btos(t_75.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_55.clone()), t_79)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_80 = __nm_sslice(&*(x_55.clone()), ((__nm_btos(t_75)) as u64), ((__nm_btos(t_77)) as u64));
r_81 = { let mut __t = t_74; let __v = t_80; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
t_82 = Big::S(1i64);
t_83 = __nm_badd(t_63, t_82);
r_86 = Tstd_Tuple2_809a89e4 { f_0: r_81, f_1: t_83 };
} else {
t_84 = t_62.f_0.clone();
t_85 = t_62.f_1.clone();
r_86 = Tstd_Tuple2_809a89e4 { f_0: t_84, f_1: t_85 };
}
t_62 = r_86;
t_64 = (t_64).wrapping_add(1u64);
}
x_87 = t_62;
t_88 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
t_89 = x_87.f_1.clone();
t_90 = __nm_bsub(t_88, t_89);
t_91 = Big::S(0i64);
t_92 = __nm_beq(t_90, t_91);
if (t_92) != 0 {
r_101 = x_87.f_0.clone();
} else {
t_93 = x_87.f_0.clone();
t_94 = x_87.f_1.clone();
t_95 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
t_96 = x_87.f_1.clone();
t_97 = __nm_bsub(t_95, t_96);
t_98 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
if (((__nm_blt(t_94.clone(), Big::S(0i64))) | (((__nm_blt(t_97.clone(), Big::S(0i64))) | (((__nm_blt(t_98.clone(), t_94.clone())) | (__nm_blt(__nm_bsub(t_98.clone(), t_94.clone()), t_97.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_99 = (((__nm_btos(t_94.clone())) as u64)).wrapping_add(((__nm_btos(t_97.clone())) as u64));
if ((((((__nm_sbound(&*(x_55.clone()), ((__nm_btos(t_94.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_55.clone()), t_99)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_100 = __nm_sslice(&*(x_55), ((__nm_btos(t_94)) as u64), ((__nm_btos(t_97)) as u64));
r_101 = { let mut __t = t_93; let __v = t_100; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
x_102 = r_101;
x_103 = __nm_bofu((((x_102.len() as u64)) as u128));
x_104 = __nm_bofu((((x_46.len() as u64)) as u128));
t_105 = __nm_beq(x_103.clone(), x_104);
if (t_105) != 0 {
t_115 = { let __c0 = x_102.clone(); let __c1 = x_46.clone(); (Arc::new(move |_a0: Big| -> u8 { k_strata_substrate_project_match_route_b0e7ff1f_u_l_106(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
t_116 = Big::S(0i64);
t_117 = k_std_array_range_b5e8a0dd_u(t_116, x_103.clone());
t_118 = k_std_array_all_12daa9cd_u(t_115, t_117);
if (t_118) != 0 {
t_119 = Big::S(0i64);
t_120 = k_std_array_range_b5e8a0dd_u(t_119, x_103);
t_121 = k_std_map_empty_e9a3753c();
t_122 = t_121;
t_124 = 0u64;
t_125 = (t_120.len() as u64);
'l_L_126: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = t_120[__nm_ix(t_124)].clone();
t_127 = __nm_bofu((((x_102.len() as u64)) as u128));
if (((__nm_blt(t_123.clone(), Big::S(0i64))) | (__nm_ble(t_127, t_123.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_128 = x_102[__nm_ix(((__nm_btos(t_123.clone())) as u64))].clone();
t_129 = k_std_str_starts_with_27c40306_u(x_128.clone(), Arc::<str>::from(":"));
if (t_129) != 0 {
t_130 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_131 = Big::S(1i64);
t_132 = __nm_bofu(((__nm_sblen(&*(x_128.clone()))) as u128));
t_133 = Big::S(1i64);
t_134 = __nm_bsub(t_132, t_133);
t_135 = __nm_bofu(((__nm_sblen(&*(x_128.clone()))) as u128));
if (((__nm_blt(t_131.clone(), Big::S(0i64))) | (((__nm_blt(t_134.clone(), Big::S(0i64))) | (((__nm_blt(t_135.clone(), t_131.clone())) | (__nm_blt(__nm_bsub(t_135.clone(), t_131.clone()), t_134.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_136 = (((__nm_btos(t_131.clone())) as u64)).wrapping_add(((__nm_btos(t_134.clone())) as u64));
if ((((((__nm_sbound(&*(x_128.clone()), ((__nm_btos(t_131.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_128.clone()), t_136)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_137 = __nm_sslice(&*(x_128), ((__nm_btos(t_131)) as u64), ((__nm_btos(t_134)) as u64));
t_138 = __nm_bofu((((x_46.len() as u64)) as u128));
if (((__nm_blt(t_123.clone(), Big::S(0i64))) | (__nm_ble(t_138, t_123.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_139 = x_46[__nm_ix(((__nm_btos(t_123)) as u64))].clone();
r_140 = k_std_map_insert_4382fd7b_u(t_130, t_122, t_137, t_139);
} else {
r_140 = t_122;
}
t_122 = r_140;
t_124 = (t_124).wrapping_add(1u64);
}
x_141 = t_122;
t_144 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_substrate_project_match_route_b0e7ff1f_u_l_142(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_145 = k_std_array_filter_f106dbf4_u(t_144, x_102);
x_146 = __nm_bofu((((t_145.len() as u64)) as u128));
{ let __nm_s = t_50.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7ef08ce2::C0 => {
t_147 = Tstd_Tuple3_cb3e466d { f_0: x_146, f_1: t_51, f_2: x_141 };
r_153 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C1(t_147)) };
}
__nm_Tstd_Option_7ef08ce2::C1(__f0) => {
v_148 = __f0.clone();
t_149 = v_148.f_0.clone();
t_150 = __nm_blt(t_149, x_146.clone());
if (t_150) != 0 {
t_151 = Tstd_Tuple3_cb3e466d { f_0: x_146, f_1: t_51, f_2: x_141 };
r_152 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C1(t_151)) };
} else {
r_152 = t_50;
}
r_153 = r_152;
}
_ => {
__nm_trap();
}
}
}
r_154 = r_153;
} else {
r_154 = t_50;
}
r_155 = r_154;
} else {
r_155 = t_50;
}
t_50 = r_155;
t_52 = (t_52).wrapping_add(1u64);
}
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstd_Option_7ef08ce2::C0 => {
r_160 = Tstd_Option_c7b2ba11 { v: Arc::new(__nm_Tstd_Option_c7b2ba11::C0) };
}
__nm_Tstd_Option_7ef08ce2::C1(__f0) => {
v_156 = __f0.clone();
t_157 = v_156.f_1.clone();
t_158 = v_156.f_2.clone();
t_159 = Tstd_Tuple2_513366cc { f_0: t_157, f_1: t_158 };
r_160 = Tstd_Option_c7b2ba11 { v: Arc::new(__nm_Tstd_Option_c7b2ba11::C1(t_159)) };
}
_ => {
__nm_trap();
}
}
}
return r_160;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_l_106(mut cp_107: Arc<Vec<Arc<str>>>, mut cp_110: Arc<Vec<Arc<str>>>, mut a0: Big) -> u8 {
let mut t_108: Big = Big::default();
let mut x_109: Arc<str> = Arc::<str>::from("");
let mut t_111: Big = Big::default();
let mut x_112: Arc<str> = Arc::<str>::from("");
let mut t_113: u8 = 0u8;
let mut r_114: u8 = 0u8;
t_108 = __nm_bofu((((cp_107.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_108, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_109 = cp_107[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_111 = __nm_bofu((((cp_110.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_111, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_112 = cp_110[__nm_ix(((__nm_btos(a0)) as u64))].clone();
t_113 = k_std_str_starts_with_27c40306_u(x_109.clone(), Arc::<str>::from(":"));
if (t_113) != 0 {
r_114 = 1u8;
} else {
r_114 = __nm_seq(&*(x_109), &*(x_112));
}
return r_114;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_l_142(mut a0: Arc<str>) -> u8 {
let mut t_143: u8 = 0u8;
t_143 = k_std_str_starts_with_27c40306_u(a0, Arc::<str>::from(":"));
return ((t_143) ^ (1u8));
}

pub fn k_strata_substrate_project_name_for_reader_b941e297(mut a0: Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>>> {
return { let __c0 = a0; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>> { k_strata_substrate_project_name_for_reader_b941e297_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>>>) };
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_l_0(mut cp_21: Arc<str>, mut a0: u8) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>> {
return { let __c0 = cp_21; let __c1 = a0; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a> { k_strata_substrate_project_name_for_reader_b941e297_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>>) };
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_l_1(mut cp_19: Arc<str>, mut cp_20: u8, mut a0: u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; let __c1 = cp_19; let __c2 = cp_20; (Arc::new(move |_a0: Tstd_Option_ac72a09a| -> Tstd_Option_ac72a09a { k_strata_substrate_project_name_for_reader_b941e297_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_l_2(mut cp_3: u8, mut cp_4: Arc<str>, mut cp_7: u8, mut a0: Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a {
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut r_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut x_11: u8 = 0u8;
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut r_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_18: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
if (cp_3) != 0 {
r_10 = 1u8;
} else {
t_5 = __nm_seq(&*(cp_4.clone()), &*(Arc::<str>::from("everyone")));
if (t_5) != 0 {
r_9 = 1u8;
} else {
t_6 = __nm_seq(&*(cp_4), &*(Arc::<str>::from("nobody")));
if (t_6) != 0 {
r_8 = 0u8;
} else {
r_8 = cp_7;
}
r_9 = r_8;
}
r_10 = r_9;
}
x_11 = r_10;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_12 = __f0.clone();
t_13 = k_std_str_trim_f3b21b62(v_12.clone());
t_14 = __nm_seq(&*(t_13), &*(Arc::<str>::from("")));
t_15 = ((t_14) ^ (1u8));
t_16 = ((x_11) & (t_15));
if (t_16) != 0 {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_12)) };
} else {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_18 = r_17;
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_u(mut a0: Arc<str>, mut a1: u8, mut a2: u8, mut a3: Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut x_5: u8 = 0u8;
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
if (a2) != 0 {
r_4 = 1u8;
} else {
t_0 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("everyone")));
if (t_0) != 0 {
r_3 = 1u8;
} else {
t_1 = __nm_seq(&*(a0), &*(Arc::<str>::from("nobody")));
if (t_1) != 0 {
r_2 = 0u8;
} else {
r_2 = a1;
}
r_3 = r_2;
}
r_4 = r_3;
}
x_5 = r_4;
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_6 = __f0.clone();
t_7 = k_std_str_trim_f3b21b62(v_6.clone());
t_8 = __nm_seq(&*(t_7), &*(Arc::<str>::from("")));
t_9 = ((t_8) ^ (1u8));
t_10 = ((x_5) & (t_9));
if (t_10) != 0 {
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_6)) };
} else {
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_12 = r_11;
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_substrate_project_principal_value_ae0dec38(mut a0: Tstrata_types_Principal) -> Tstrata_types_Value {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut r_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_0.clone();
r_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1)) };
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_substrate_project_resolved_settin_45e048f0(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0> { k_strata_substrate_project_resolved_settin_45e048f0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0>>) };
}

pub fn k_strata_substrate_project_resolved_settin_45e048f0_l_0(mut cp_18: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0> {
return { let __c0 = cp_18; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_ViewDef| -> Tstd_Map_b87f8db0 { k_strata_substrate_project_resolved_settin_45e048f0_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0>) };
}

pub fn k_strata_substrate_project_resolved_settin_45e048f0_l_1(mut cp_10: Tstrata_types_TenantState, mut cp_11: Tstrata_types_Principal, mut a0: Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0 {
let mut t_2: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_SettingId>> = Arc::new(Vec::new());
let mut t_4: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
let mut t_5: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
let mut t_6: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_12: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
let mut v_13: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_14: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_15: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_17: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
t_2 = k_strata_substrate_project_view_settings_0d061544(a0);
t_3 = k_std_set_elements_171b1d66(t_2);
t_4 = k_std_map_empty_19180c08();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.project.resolved_settings");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_12 = k_strata_kernel_settings_resolve_93b8e592_u(cp_10.clone(), cp_11.clone(), t_6.clone());
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f4719800::C0(__f0) => {
v_13 = __f0.clone();
t_14 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_15 = v_13.f_1.clone();
r_17 = k_std_map_insert_7d5c74c7_u(t_14, t_5, t_6, t_15);
}
__nm_Tstrata_types_Result_f4719800::C1(__f0) => {
v_16 = __f0.clone();
r_17 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_substrate_project_resolved_settin_45e048f0_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0 {
let mut t_0: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_SettingId>> = Arc::new(Vec::new());
let mut t_2: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
let mut t_3: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
let mut t_4: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
let mut v_9: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_13: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
t_0 = k_strata_substrate_project_view_settings_0d061544(a2);
t_1 = k_std_set_elements_171b1d66(t_0);
t_2 = k_std_map_empty_19180c08();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.project.resolved_settings");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_settings_resolve_93b8e592_u(a0.clone(), a1.clone(), t_4.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f4719800::C0(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_11 = v_9.f_1.clone();
r_13 = k_std_map_insert_7d5c74c7_u(t_10, t_3, t_4, t_11);
}
__nm_Tstrata_types_Result_f4719800::C1(__f0) => {
v_12 = __f0.clone();
r_13 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_13;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_substrate_project_section_request_ae024f83(mut a0: Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>> { k_strata_substrate_project_section_request_ae024f83_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>>>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_0(mut cp_24: Tstrata_types_ViewSection, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>> {
return { let __c0 = cp_24; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>> { k_strata_substrate_project_section_request_ae024f83_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_1(mut cp_22: Tstrata_types_ViewSection, mut cp_23: Tstd_Map_f7883c28, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>> {
return { let __c0 = cp_22; let __c1 = cp_23; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_0a5a8fca| -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>> { k_strata_substrate_project_section_request_ae024f83_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_2(mut cp_19: Tstrata_types_ViewSection, mut cp_20: Tstd_Map_f7883c28, mut cp_21: Tstd_Map_f7883c28, mut a0: Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>> {
return { let __c0 = cp_19; let __c1 = cp_20; let __c2 = cp_21; let __c3 = a0; (Arc::new(move |_a0: Tstd_Map_b87f8db0| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest> { k_strata_substrate_project_section_request_ae024f83_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_3(mut cp_15: Tstrata_types_ViewSection, mut cp_16: Tstd_Map_f7883c28, mut cp_17: Tstd_Map_f7883c28, mut cp_18: Tstd_Map_0a5a8fca, mut a0: Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest> {
return { let __c0 = cp_15; let __c1 = cp_16; let __c2 = cp_17; let __c3 = cp_18; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_ReadRequest { k_strata_substrate_project_section_request_ae024f83_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_4(mut cp_5: Tstrata_types_ViewSection, mut cp_8: Tstd_Map_f7883c28, mut cp_9: Tstd_Map_f7883c28, mut cp_10: Tstd_Map_0a5a8fca, mut cp_11: Tstd_Map_b87f8db0, mut a0: Tstrata_types_Value) -> Tstrata_types_ReadRequest {
let mut t_6: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_7: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_12: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_13: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_14: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
t_6 = cp_5.f_0.clone();
t_7 = cp_5.f_1.clone();
t_12 = k_strata_substrate_project_argument_values_d08af4eb_u(t_7, cp_8, cp_9, cp_10, cp_11, a0);
t_13 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
t_14 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
return Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C0(t_6, t_12, t_13, t_14)) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_u(mut a0: Tstrata_types_ViewSection, mut a1: Tstd_Map_f7883c28, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_0a5a8fca, mut a4: Tstd_Map_b87f8db0, mut a5: Tstrata_types_Value) -> Tstrata_types_ReadRequest {
let mut t_0: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_2: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_3: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_4: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a0.f_1.clone();
t_2 = k_strata_substrate_project_argument_values_d08af4eb_u(t_1, a1, a2, a3, a4, a5);
t_3 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
t_4 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
return Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C0(t_0, t_2, t_3, t_4)) };
}

pub fn k_strata_substrate_project_section_request_aebf8a48(mut a0: Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>> { k_strata_substrate_project_section_request_aebf8a48_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>>>) };
}

pub fn k_strata_substrate_project_section_request_aebf8a48_l_0(mut cp_10: Tstrata_types_ViewSection, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>> {
return { let __c0 = cp_10; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest> { k_strata_substrate_project_section_request_aebf8a48_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>>) };
}

pub fn k_strata_substrate_project_section_request_aebf8a48_l_1(mut cp_8: Tstrata_types_ViewSection, mut cp_9: Tstd_Map_f7883c28, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_0a5a8fca| -> Tstrata_types_ReadRequest { k_strata_substrate_project_section_request_aebf8a48_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>) };
}

pub fn k_strata_substrate_project_section_request_aebf8a48_l_2(mut cp_3: Tstrata_types_ViewSection, mut cp_4: Tstd_Map_f7883c28, mut cp_5: Tstd_Map_f7883c28, mut a0: Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest {
let mut t_6: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
let mut t_7: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_6 = k_std_map_empty_19180c08();
t_7 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return k_strata_substrate_project_section_request_ae024f83_u(cp_3, cp_4, cp_5, a0, t_6, t_7);
}

pub fn k_strata_substrate_project_section_request_aebf8a48_u(mut a0: Tstrata_types_ViewSection, mut a1: Tstd_Map_f7883c28, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest {
let mut t_0: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = k_std_map_empty_19180c08();
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return k_strata_substrate_project_section_request_ae024f83_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_strata_substrate_project_select_fields_ac3a2d80(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstd_Set_9f8c6afd) -> Tstrata_types_Record> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Set_9f8c6afd| -> Tstrata_types_Record { k_strata_substrate_project_select_fields_ac3a2d80_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_9f8c6afd) -> Tstrata_types_Record>) };
}

pub fn k_strata_substrate_project_select_fields_ac3a2d80_l_0(mut cp_1: Tstrata_types_Record, mut a0: Tstd_Set_9f8c6afd) -> Tstrata_types_Record {
let mut t_2: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_4: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_5: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_6: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_15: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_16: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_17: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_18: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_22: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_23: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
t_2 = cp_1.f_6.clone();
t_3 = k_std_map_entries_53c3aff2(t_2);
t_4 = k_std_map_empty_4af37d18();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.project.select_fields");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_11 = t_6.f_0.clone();
t_12 = k_std_set_has_f402d93c_u(t_10, a0.clone(), t_11);
if (t_12) != 0 {
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = t_6.f_0.clone();
t_15 = t_6.f_1.clone();
r_16 = k_std_map_insert_a112722b_u(t_13, t_5, t_14, t_15);
} else {
r_16 = t_5;
}
t_5 = r_16;
t_7 = (t_7).wrapping_add(1u64);
}
x_17 = t_5;
t_18 = cp_1.f_0.clone();
t_19 = cp_1.f_1.clone();
t_20 = cp_1.f_2.clone();
t_21 = cp_1.f_3.clone();
t_22 = cp_1.f_4.clone();
t_23 = cp_1.f_5.clone();
return Tstrata_types_Record { f_0: t_18, f_1: t_19, f_2: t_20, f_3: t_21, f_4: t_22, f_5: t_23, f_6: x_17 };
}

pub fn k_strata_substrate_project_select_fields_ac3a2d80_u(mut a0: Tstrata_types_Record, mut a1: Tstd_Set_9f8c6afd) -> Tstrata_types_Record {
let mut t_0: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_2: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_3: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_4: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_14: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_15: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_16: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_20: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_21: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
t_0 = a0.f_6.clone();
t_1 = k_std_map_entries_53c3aff2(t_0);
t_2 = k_std_map_empty_4af37d18();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.project.select_fields");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_9 = t_4.f_0.clone();
t_10 = k_std_set_has_f402d93c_u(t_8, a1.clone(), t_9);
if (t_10) != 0 {
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_12 = t_4.f_0.clone();
t_13 = t_4.f_1.clone();
r_14 = k_std_map_insert_a112722b_u(t_11, t_3, t_12, t_13);
} else {
r_14 = t_3;
}
t_3 = r_14;
t_5 = (t_5).wrapping_add(1u64);
}
x_15 = t_3;
t_16 = a0.f_0.clone();
t_17 = a0.f_1.clone();
t_18 = a0.f_2.clone();
t_19 = a0.f_3.clone();
t_20 = a0.f_4.clone();
t_21 = a0.f_5.clone();
return Tstrata_types_Record { f_0: t_16, f_1: t_17, f_2: t_18, f_3: t_19, f_4: t_20, f_5: t_21, f_6: x_15 };
}

pub fn k_strata_substrate_project_title_field_ec951105(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_15e9a4e0| -> Tstd_Option_e67dac91 { k_strata_substrate_project_title_field_ec951105_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91>) };
}

pub fn k_strata_substrate_project_title_field_ec951105_l_0(mut cp_1: Tstrata_types_ObjectTypeDef, mut a0: Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91 {
let mut x_2: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_5: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_6: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_14: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_16: u64 = 0u64;
let mut v_17: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut r_24: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_25: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_26: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut x_27: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_29: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_30: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_31: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: u8 = 0u8;
let mut t_36: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_39: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_41: u64 = 0u64;
let mut v_42: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: u8 = 0u8;
let mut t_48: u8 = 0u8;
let mut r_49: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_50: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_51: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut x_52: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_53: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_54: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_55: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_56: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut t_60: u8 = 0u8;
let mut t_61: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_63: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_64: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_65: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_66: u64 = 0u64;
let mut v_67: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_68: u8 = 0u8;
let mut t_69: u8 = 0u8;
let mut r_70: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_71: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_72: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut x_73: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_74: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_75: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_76: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_77: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_78: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_80: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_81: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_82: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_83: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_85: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_86: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_87: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_89: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut r_90: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut r_91: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
x_2 = cp_1.f_2.clone();
t_3 = k_std_map_values_e3472a93(x_2.clone());
t_4 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.project.title_field");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_10 = t_6.f_3.clone();
t_11 = t_6.f_2.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_18 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_18 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_18 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_18 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_18 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_14 = __f0.clone();
r_18 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
v_17 = __f2.clone();
r_18 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_18 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_19 = ((t_10) & (r_18));
t_20 = t_6.f_0.clone();
t_21 = t_20.f_0.clone();
t_22 = __nm_seq(&*(t_21), &*(Arc::<str>::from("title")));
t_23 = ((t_19) & (t_22));
if (t_23) != 0 {
r_24 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_6)) };
} else {
r_24 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
r_26 = r_24;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_25 = __f0.clone();
r_26 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_26;
t_7 = (t_7).wrapping_add(1u64);
}
x_27 = t_5;
t_28 = k_std_map_values_e3472a93(x_2.clone());
t_29 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.substrate.project.title_field");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
{ let __nm_s = t_30.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_35 = t_31.f_3.clone();
t_36 = t_31.f_2.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_43 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_39 = __f0.clone();
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
v_42 = __f2.clone();
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_43 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_44 = ((t_35) & (r_43));
t_45 = t_31.f_0.clone();
t_46 = t_45.f_0.clone();
t_47 = __nm_seq(&*(t_46), &*(Arc::<str>::from("name")));
t_48 = ((t_44) & (t_47));
if (t_48) != 0 {
r_49 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_31)) };
} else {
r_49 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
r_51 = r_49;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_50 = __f0.clone();
r_51 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_30 = r_51;
t_32 = (t_32).wrapping_add(1u64);
}
x_52 = t_30;
t_53 = k_std_map_values_e3472a93(x_2.clone());
t_54 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
t_55 = t_54;
t_57 = 0u64;
t_58 = (t_53.len() as u64);
'l_L_59: loop {
__nm_tick("strata.substrate.project.title_field");
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = t_53[__nm_ix(t_57)].clone();
{ let __nm_s = t_55.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_60 = t_56.f_3.clone();
t_61 = t_56.f_2.clone();
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_68 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_68 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_68 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_68 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_64 = __f0.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
v_67 = __f2.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_68 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_69 = ((t_60) & (r_68));
if (t_69) != 0 {
r_70 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_56)) };
} else {
r_70 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
r_72 = r_70;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_71 = __f0.clone();
r_72 = t_55;
}
_ => {
__nm_trap();
}
}
}
t_55 = r_72;
t_57 = (t_57).wrapping_add(1u64);
}
x_73 = t_55;
{ let __nm_s = x_27.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
{ let __nm_s = x_52.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_75 = x_73;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_74 = __f0.clone();
r_75 = x_52;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_75;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_76 = __f0.clone();
r_77 = x_27;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_77;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_80 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_78 = __f0.clone();
t_79 = v_78.f_0.clone();
r_80 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
x_81 = r_80;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_15e9a4e0::C0 => {
r_91 = x_81;
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
v_82 = __f0.clone();
t_83 = v_82.f_1.clone();
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_90 = x_81;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_84 = __f0.clone();
t_85 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_86 = k_std_map_get_57f6cd71_u(t_85, x_2, v_84);
{ let __nm_s = t_86;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_89 = x_81;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_87 = __f0.clone();
t_88 = v_87.f_0.clone();
r_89 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_88)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_89;
}
_ => {
__nm_trap();
}
}
}
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
return r_91;
}

pub fn k_strata_substrate_project_title_field_ec951105_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91 {
let mut x_0: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_3: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_12: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_14: u64 = 0u64;
let mut v_15: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut r_22: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_23: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_24: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut x_25: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_27: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_28: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_29: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: u8 = 0u8;
let mut t_34: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_37: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_39: u64 = 0u64;
let mut v_40: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut t_43: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut r_47: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_48: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_49: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut x_50: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_51: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_52: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_53: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_54: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_55: u64 = 0u64;
let mut t_56: u64 = 0u64;
let mut t_58: u8 = 0u8;
let mut t_59: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_62: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_64: u64 = 0u64;
let mut v_65: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut r_68: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_69: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_70: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut x_71: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_72: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_73: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_74: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_75: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_76: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_78: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_79: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_80: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_81: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_82: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_83: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_84: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_85: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_86: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_87: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut r_88: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut r_89: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
x_0 = a0.f_2.clone();
t_1 = k_std_map_values_e3472a93(x_0.clone());
t_2 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.project.title_field");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_8 = t_4.f_3.clone();
t_9 = t_4.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_16 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_16 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_16 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_16 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_12 = __f0.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
v_15 = __f2.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_16 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_17 = ((t_8) & (r_16));
t_18 = t_4.f_0.clone();
t_19 = t_18.f_0.clone();
t_20 = __nm_seq(&*(t_19), &*(Arc::<str>::from("title")));
t_21 = ((t_17) & (t_20));
if (t_21) != 0 {
r_22 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_4)) };
} else {
r_22 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
r_24 = r_22;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_23 = __f0.clone();
r_24 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_24;
t_5 = (t_5).wrapping_add(1u64);
}
x_25 = t_3;
t_26 = k_std_map_values_e3472a93(x_0.clone());
t_27 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.substrate.project.title_field");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_33 = t_29.f_3.clone();
t_34 = t_29.f_2.clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_41 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_37 = __f0.clone();
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_41 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_42 = ((t_33) & (r_41));
t_43 = t_29.f_0.clone();
t_44 = t_43.f_0.clone();
t_45 = __nm_seq(&*(t_44), &*(Arc::<str>::from("name")));
t_46 = ((t_42) & (t_45));
if (t_46) != 0 {
r_47 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_29)) };
} else {
r_47 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
r_49 = r_47;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_48 = __f0.clone();
r_49 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_49;
t_30 = (t_30).wrapping_add(1u64);
}
x_50 = t_28;
t_51 = k_std_map_values_e3472a93(x_0.clone());
t_52 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
t_53 = t_52;
t_55 = 0u64;
t_56 = (t_51.len() as u64);
'l_L_57: loop {
__nm_tick("strata.substrate.project.title_field");
if ((((t_55) >= (t_56)) as u8)) != 0 {
break 'l_L_57;
} else {
}
t_54 = t_51[__nm_ix(t_55)].clone();
{ let __nm_s = t_53.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_58 = t_54.f_3.clone();
t_59 = t_54.f_2.clone();
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_66 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_66 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_66 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_66 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
r_66 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_62 = __f0.clone();
r_66 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
v_65 = __f2.clone();
r_66 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_66 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_67 = ((t_58) & (r_66));
if (t_67) != 0 {
r_68 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_54)) };
} else {
r_68 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
r_70 = r_68;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_69 = __f0.clone();
r_70 = t_53;
}
_ => {
__nm_trap();
}
}
}
t_53 = r_70;
t_55 = (t_55).wrapping_add(1u64);
}
x_71 = t_53;
{ let __nm_s = x_25.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
{ let __nm_s = x_50.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_73 = x_71;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_72 = __f0.clone();
r_73 = x_50;
}
_ => {
__nm_trap();
}
}
}
r_75 = r_73;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_74 = __f0.clone();
r_75 = x_25;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_75;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_78 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_76 = __f0.clone();
t_77 = v_76.f_0.clone();
r_78 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_77)) };
}
_ => {
__nm_trap();
}
}
}
x_79 = r_78;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_15e9a4e0::C0 => {
r_89 = x_79;
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
v_80 = __f0.clone();
t_81 = v_80.f_1.clone();
{ let __nm_s = t_81;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_88 = x_79;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_82 = __f0.clone();
t_83 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_84 = k_std_map_get_57f6cd71_u(t_83, x_0, v_82);
{ let __nm_s = t_84;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_87 = x_79;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_85 = __f0.clone();
t_86 = v_85.f_0.clone();
r_87 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_86)) };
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
r_89 = r_88;
}
_ => {
__nm_trap();
}
}
}
return r_89;
}

pub fn k_strata_substrate_project_title_of_3634e7d3(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_15e9a4e0| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a> { k_strata_substrate_project_title_of_3634e7d3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a>>) };
}

pub fn k_strata_substrate_project_title_of_3634e7d3_l_0(mut cp_19: Tstrata_types_ObjectTypeDef, mut a0: Tstd_Option_15e9a4e0) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Option_ac72a09a { k_strata_substrate_project_title_of_3634e7d3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_substrate_project_title_of_3634e7d3_l_1(mut cp_2: Tstrata_types_ObjectTypeDef, mut cp_3: Tstd_Option_15e9a4e0, mut a0: Tstrata_types_Record) -> Tstd_Option_ac72a09a {
let mut t_4: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_7: u8 = 0u8;
let mut v_8: i64 = 0i64;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: i64 = 0i64;
let mut v_15: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_16: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_18: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_4 = k_strata_substrate_project_title_field_ec951105_u(cp_2, cp_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_18 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_5 = __f0.clone();
x_6 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, v_5);
{ let __nm_s = x_6;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_7 = __f0.clone();
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_8 = __f0.clone();
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_9 = __f0.clone();
t_10 = k_std_str_trim_f3b21b62(v_9.clone());
t_11 = __nm_seq(&*(t_10), &*(Arc::<str>::from("")));
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_9)) };
} else {
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_17 = r_13;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_14 = __f0.clone();
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_15 = __f0.clone();
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_16 = __f0.clone();
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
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
return r_18;
}

pub fn k_strata_substrate_project_title_of_3634e7d3_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstd_Option_15e9a4e0, mut a2: Tstrata_types_Record) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_3: u8 = 0u8;
let mut v_4: i64 = 0i64;
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut r_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_10: i64 = 0i64;
let mut v_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_substrate_project_title_field_ec951105_u(a0, a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_1 = __f0.clone();
x_2 = k_strata_kernel_state_Record_get_4ef205d7_u(a2, v_1);
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_3 = __f0.clone();
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_4 = __f0.clone();
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_5 = __f0.clone();
t_6 = k_std_str_trim_f3b21b62(v_5.clone());
t_7 = __nm_seq(&*(t_6), &*(Arc::<str>::from("")));
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_5)) };
} else {
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_13 = r_9;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_10 = __f0.clone();
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_11 = __f0.clone();
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_12 = __f0.clone();
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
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

pub fn k_strata_substrate_project_view_capability_fc85f38a(mut a0: Arc<str>) -> Tstd_Option_ac72a09a {
let mut x_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut r_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut r_10: Big = Big::default();
let mut r_11: Big = Big::default();
let mut r_12: Big = Big::default();
let mut x_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u64 = 0u64;
let mut x_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Big = Big::default();
let mut t_23: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_24: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_25: Big = Big::default();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u64 = 0u64;
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut r_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_47: Big = Big::default();
let mut r_48: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut x_49: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: u8 = 0u8;
let mut t_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: u64 = 0u64;
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut r_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_64: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: u8 = 0u8;
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut r_70: Arc<str> = Arc::<str>::from("");
let mut x_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Big = Big::default();
let mut t_73: u8 = 0u8;
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut r_76: Arc<str> = Arc::<str>::from("");
let mut x_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Big = Big::default();
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
let mut t_81: u8 = 0u8;
let mut t_82: u8 = 0u8;
let mut t_83: u8 = 0u8;
let mut t_84: Big = Big::default();
let mut t_85: u8 = 0u8;
let mut t_86: u8 = 0u8;
let mut t_87: u8 = 0u8;
let mut t_88: Big = Big::default();
let mut t_89: u8 = 0u8;
let mut t_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut t_92: u8 = 0u8;
let mut t_93: u8 = 0u8;
let mut t_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut t_96: Big = Big::default();
let mut t_97: u8 = 0u8;
let mut t_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: u8 = 0u8;
let mut t_101: u8 = 0u8;
let mut t_102: u8 = 0u8;
let mut t_103: Big = Big::default();
let mut t_104: u8 = 0u8;
let mut t_105: u8 = 0u8;
let mut t_106: u8 = 0u8;
let mut t_107: u8 = 0u8;
let mut t_108: u8 = 0u8;
let mut t_109: u8 = 0u8;
let mut r_110: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_111: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_112: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), Arc::<str>::from("?"));
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), Arc::<str>::from("#"));
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_0.clone(), t_2);
if (t_3) != 0 {
t_4 = Big::S(0i64);
t_5 = __nm_blt(x_1.clone(), t_4);
if (t_5) != 0 {
r_6 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
} else {
r_6 = x_1;
}
r_12 = r_6;
} else {
t_7 = Big::S(0i64);
t_8 = __nm_blt(x_1.clone(), t_7);
if (t_8) != 0 {
r_11 = x_0;
} else {
t_9 = __nm_blt(x_0.clone(), x_1.clone());
if (t_9) != 0 {
r_10 = x_0;
} else {
r_10 = x_1;
}
r_11 = r_10;
}
r_12 = r_11;
}
x_13 = r_12;
t_14 = Big::S(0i64);
t_15 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(x_13.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), t_14.clone())) | (__nm_blt(__nm_bsub(t_15.clone(), t_14.clone()), x_13.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_16 = (((__nm_btos(t_14.clone())) as u64)).wrapping_add(((__nm_btos(x_13.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_14.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_16)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_17 = __nm_sslice(&*(a0), ((__nm_btos(t_14)) as u64), ((__nm_btos(x_13)) as u64));
t_18 = Big::S(0i64);
t_19 = __nm_bofu(((__nm_sblen(&*(x_17.clone()))) as u128));
t_20 = k_std_array_range_b5e8a0dd_u(t_18, t_19);
t_21 = Arc::new(Vec::<Arc<str>>::new());
t_22 = Big::S(0i64);
t_23 = Tstd_Tuple2_809a89e4 { f_0: t_21, f_1: t_22 };
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_20.len() as u64);
'l_L_28: loop {
__nm_tick("strata.substrate.project.view_capability");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_20[__nm_ix(t_26)].clone();
t_29 = __nm_bofu(((__nm_sblen(&*(x_17.clone()))) as u128));
if (((__nm_blt(t_25.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_25.clone())))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_30 = __nm_sbat(&*(x_17.clone()), ((__nm_btos(t_25.clone())) as u64));
t_31 = (((t_30) == (47u8)) as u8);
if (t_31) != 0 {
t_32 = t_24.f_1.clone();
t_33 = __nm_bsub(t_25.clone(), t_32);
t_34 = Big::S(0i64);
t_35 = __nm_beq(t_33, t_34);
if (t_35) != 0 {
r_43 = t_24.f_0.clone();
} else {
t_36 = t_24.f_0.clone();
t_37 = t_24.f_1.clone();
t_38 = t_24.f_1.clone();
t_39 = __nm_bsub(t_25.clone(), t_38);
t_40 = __nm_bofu(((__nm_sblen(&*(x_17.clone()))) as u128));
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(t_40.clone(), t_37.clone())) | (__nm_blt(__nm_bsub(t_40.clone(), t_37.clone()), t_39.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_41 = (((__nm_btos(t_37.clone())) as u64)).wrapping_add(((__nm_btos(t_39.clone())) as u64));
if ((((((__nm_sbound(&*(x_17.clone()), ((__nm_btos(t_37.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_17.clone()), t_41)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_42 = __nm_sslice(&*(x_17.clone()), ((__nm_btos(t_37)) as u64), ((__nm_btos(t_39)) as u64));
r_43 = { let mut __t = t_36; let __v = t_42; __nm_push("strata.substrate.project.view_capability", &mut __t, __v); __t };
}
t_44 = Big::S(1i64);
t_45 = __nm_badd(t_25, t_44);
r_48 = Tstd_Tuple2_809a89e4 { f_0: r_43, f_1: t_45 };
} else {
t_46 = t_24.f_0.clone();
t_47 = t_24.f_1.clone();
r_48 = Tstd_Tuple2_809a89e4 { f_0: t_46, f_1: t_47 };
}
t_24 = r_48;
t_26 = (t_26).wrapping_add(1u64);
}
x_49 = t_24;
t_50 = __nm_bofu(((__nm_sblen(&*(x_17.clone()))) as u128));
t_51 = x_49.f_1.clone();
t_52 = __nm_bsub(t_50, t_51);
t_53 = Big::S(0i64);
t_54 = __nm_beq(t_52, t_53);
if (t_54) != 0 {
r_63 = x_49.f_0.clone();
} else {
t_55 = x_49.f_0.clone();
t_56 = x_49.f_1.clone();
t_57 = __nm_bofu(((__nm_sblen(&*(x_17.clone()))) as u128));
t_58 = x_49.f_1.clone();
t_59 = __nm_bsub(t_57, t_58);
t_60 = __nm_bofu(((__nm_sblen(&*(x_17.clone()))) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (((__nm_blt(t_59.clone(), Big::S(0i64))) | (((__nm_blt(t_60.clone(), t_56.clone())) | (__nm_blt(__nm_bsub(t_60.clone(), t_56.clone()), t_59.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_61 = (((__nm_btos(t_56.clone())) as u64)).wrapping_add(((__nm_btos(t_59.clone())) as u64));
if ((((((__nm_sbound(&*(x_17.clone()), ((__nm_btos(t_56.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_17.clone()), t_61)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_62 = __nm_sslice(&*(x_17), ((__nm_btos(t_56)) as u64), ((__nm_btos(t_59)) as u64));
r_63 = { let mut __t = t_55; let __v = t_62; __nm_push("strata.substrate.project.view_capability", &mut __t, __v); __t };
}
x_64 = r_63;
x_65 = __nm_bofu((((x_64.len() as u64)) as u128));
t_66 = Big::S(0i64);
t_67 = __nm_blt(t_66, x_65.clone());
if (t_67) != 0 {
t_68 = Big::S(0i64);
t_69 = __nm_bofu((((x_64.len() as u64)) as u128));
if (((__nm_blt(t_68.clone(), Big::S(0i64))) | (__nm_ble(t_69, t_68.clone())))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_70 = x_64[__nm_ix(((__nm_btos(t_68)) as u64))].clone();
} else {
r_70 = Arc::<str>::from("");
}
x_71 = r_70;
t_72 = Big::S(1i64);
t_73 = __nm_blt(t_72, x_65.clone());
if (t_73) != 0 {
t_74 = Big::S(1i64);
t_75 = __nm_bofu((((x_64.len() as u64)) as u128));
if (((__nm_blt(t_74.clone(), Big::S(0i64))) | (__nm_ble(t_75, t_74.clone())))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_76 = x_64[__nm_ix(((__nm_btos(t_74)) as u64))].clone();
} else {
r_76 = Arc::<str>::from("");
}
x_77 = r_76;
t_78 = Big::S(2i64);
t_79 = __nm_beq(x_65.clone(), t_78);
t_80 = __nm_seq(&*(x_71.clone()), &*(Arc::<str>::from("desk")));
t_81 = __nm_seq(&*(x_77.clone()), &*(Arc::<str>::from("settings")));
t_82 = ((t_80) & (t_81));
t_83 = ((t_79) & (t_82));
if (t_83) != 0 {
r_112 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("site-configure"))) };
} else {
t_84 = Big::S(1i64);
t_85 = __nm_beq(x_65.clone(), t_84);
t_86 = __nm_seq(&*(x_71.clone()), &*(Arc::<str>::from("settings")));
t_87 = ((t_85) & (t_86));
if (t_87) != 0 {
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("setting-read"))) };
} else {
t_88 = Big::S(1i64);
t_89 = __nm_beq(x_65.clone(), t_88);
t_90 = __nm_seq(&*(x_71.clone()), &*(Arc::<str>::from("desk")));
t_91 = __nm_seq(&*(x_71.clone()), &*(Arc::<str>::from("lab")));
t_92 = ((t_90) | (t_91));
t_93 = __nm_seq(&*(x_71.clone()), &*(Arc::<str>::from("reports")));
t_94 = ((t_92) | (t_93));
t_95 = ((t_89) & (t_94));
t_96 = Big::S(2i64);
t_97 = __nm_beq(x_65.clone(), t_96);
t_98 = __nm_seq(&*(x_71.clone()), &*(Arc::<str>::from("desk")));
t_99 = __nm_seq(&*(x_77.clone()), &*(Arc::<str>::from("new")));
t_100 = ((t_98) & (t_99));
t_101 = ((t_97) & (t_100));
t_102 = ((t_95) | (t_101));
t_103 = Big::S(3i64);
t_104 = __nm_ble(t_103, x_65);
t_105 = __nm_seq(&*(x_71), &*(Arc::<str>::from("desk")));
t_106 = __nm_seq(&*(x_77), &*(Arc::<str>::from("edit")));
t_107 = ((t_105) & (t_106));
t_108 = ((t_104) & (t_107));
t_109 = ((t_102) | (t_108));
if (t_109) != 0 {
r_110 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("content-draft-read"))) };
} else {
r_110 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_111 = r_110;
}
r_112 = r_111;
}
return r_112;
}

pub fn k_strata_substrate_project_view_reads_read_af51f8e6(mut a0: Tstrata_types_ViewDef) -> u8 {
let mut x_0: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_ViewSection) -> u8> = (Arc::new(|_p0: Tstrata_types_ViewSection| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>);
let mut t_28: Arc<Vec<Tstrata_types_ViewSection>> = Arc::new(Vec::new());
x_0 = a0.f_3.clone();
t_27 = { (Arc::new(move |_a0: Tstrata_types_ViewSection| -> u8 { k_strata_substrate_project_view_reads_read_af51f8e6_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>) };
t_28 = k_std_map_values_20b7eab2(x_0);
return k_std_array_any_fafb3e2c_u(t_27, t_28);
}

pub fn k_strata_substrate_project_view_reads_read_af51f8e6_l_1(mut a0: Tstrata_types_ViewSection) -> u8 {
let mut t_10: Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>);
let mut t_11: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_ArgSource>> = Arc::new(Vec::new());
let mut t_13: u8 = 0u8;
let mut t_14: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut v_15: Tstd_Map_cca7c101 = Tstd_Map_cca7c101::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut v_22: Tstd_Map_55f0dfeb = Tstd_Map_55f0dfeb::__nm_zero();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
t_10 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> u8 { k_strata_substrate_project_view_reads_read_af51f8e6_l_2(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>) };
t_11 = a0.f_1.clone();
t_12 = k_std_map_values_9d67bb69(t_11);
t_13 = k_std_array_any_354c1bc1_u(t_10, t_12);
t_14 = a0.f_6.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_19 = 0u8;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_15 = __f0.clone();
t_16 = k_std_map_size_b10a8f13(v_15);
t_17 = Big::S(0i64);
t_18 = __nm_beq(t_16, t_17);
r_19 = ((t_18) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
t_20 = ((t_13) | (r_19));
t_21 = a0.f_7.clone();
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_26 = 0u8;
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_22 = __f0.clone();
t_23 = k_std_map_size_5c380548(v_22);
t_24 = Big::S(0i64);
t_25 = __nm_beq(t_23, t_24);
r_26 = ((t_25) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
return ((t_20) | (r_26));
}

pub fn k_strata_substrate_project_view_reads_read_af51f8e6_l_2(mut a0: Tstrata_types_ArgSource) -> u8 {
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_9: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_3 = __f0.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_4 = __f0.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_5 = __f0.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_8 = __f0.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_9 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_substrate_project_view_settings_0d061544(mut a0: Tstrata_types_ViewDef) -> Tstd_Set_d0358b3b {
let mut x_0: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ViewSection>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_3: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_4: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_ArgSource>> = Arc::new(Vec::new());
let mut t_10: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_11: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut r_22: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
x_0 = a0.f_3.clone();
t_1 = k_std_map_values_20b7eab2(x_0);
t_2 = k_std_set_empty_fb4c069a();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.project.view_settings");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_1.clone();
t_9 = k_std_map_values_9d67bb69(t_8);
t_10 = t_3;
t_12 = 0u64;
t_13 = (t_9.len() as u64);
'l_L_14: loop {
__nm_tick("strata.substrate.project.view_settings");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_9[__nm_ix(t_12)].clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_15 = __f0.clone();
r_22 = t_10;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_16 = __f0.clone();
r_22 = t_10;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_17 = __f0.clone();
r_22 = t_10;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_22 = t_10;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
r_22 = k_std_set_insert_b2ba1b2d_u(t_21, t_10, v_20);
}
__nm_Tstrata_types_ArgSource::C5 => {
r_22 = t_10;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_22;
t_12 = (t_12).wrapping_add(1u64);
}
t_3 = t_10;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_substrate_project_with_page_7fc4381f(mut a0: Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Arc<dyn Fn(Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest> { k_strata_substrate_project_with_page_7fc4381f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest>>) };
}

pub fn k_strata_substrate_project_with_page_7fc4381f_l_0(mut cp_11: Tstrata_types_ReadRequest, mut a0: Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest> {
return { let __c0 = cp_11; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_05b8896e| -> Tstrata_types_ReadRequest { k_strata_substrate_project_with_page_7fc4381f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest>) };
}

pub fn k_strata_substrate_project_with_page_7fc4381f_l_1(mut cp_2: Tstrata_types_ReadRequest, mut cp_7: Tstd_Option_e029f5cd, mut a0: Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest {
let mut v_3: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_4: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_5: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_6: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut r_10: Tstrata_types_ReadRequest = Tstrata_types_ReadRequest::__nm_zero();
{ let __nm_s = cp_2;
match &*__nm_s.v {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
v_6 = __f3.clone();
r_10 = Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C0(v_3, v_4, cp_7, a0)) };
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_10 = Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C1(v_8, v_9)) };
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_substrate_project_with_page_7fc4381f_u(mut a0: Tstrata_types_ReadRequest, mut a1: Tstd_Option_e029f5cd, mut a2: Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest {
let mut v_0: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_3: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut r_6: Tstrata_types_ReadRequest = Tstrata_types_ReadRequest::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
v_3 = __f3.clone();
r_6 = Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C0(v_0, v_1, a1, a2)) };
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_6 = Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C1(v_4, v_5)) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

