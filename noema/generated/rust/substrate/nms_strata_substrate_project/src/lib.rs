#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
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
return k_std_array_concat_aca2c24e_u(t_3, t_7);
}

pub fn k_std_fst_760c842e(mut a0: Tstd_Tuple2_6e2c8e64) -> Tstrata_types_RecordId {
return a0.f_0;
}

fn k_std_map_empty_cd09f985__nm_init() -> Tstd_Map_4c38d920 {
return k_std_map_empty_cd09f985_kf5775686();
}

pub fn k_std_map_empty_cd09f985() -> Tstd_Map_4c38d920 { __nm_konst(14809236611988282454u64, "k_std_map_empty_cd09f985", k_std_map_empty_cd09f985__nm_init) }

fn k_std_map_empty_cd09f985_kf5775686__nm_init() -> Tstd_Map_4c38d920 {
let mut t_0: Arc<Vec<Tstd_Tuple2_6e2c8e64>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_6e2c8e64>::new());
return Tstd_Map_4c38d920 { f_0: t_0 };
}

pub fn k_std_map_empty_cd09f985_kf5775686() -> Tstd_Map_4c38d920 { __nm_konst(10712495340656337854u64, "k_std_map_empty_cd09f985_kf5775686", k_std_map_empty_cd09f985_kf5775686__nm_init) }

pub fn k_std_map_entries_9fd05eec(mut a0: Tstd_Map_4c38d920) -> Arc<Vec<Tstd_Tuple2_6e2c8e64>> {
return a0.f_0;
}

pub fn k_std_map_get_b39f3dae_u(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4c38d920, mut a2: Tstrata_types_RecordId) -> Tstd_Option_92efdeff {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_6e2c8e64>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_6e2c8e64 = Tstd_Tuple2_6e2c8e64::__nm_zero();
let mut r_6: Tstd_Option_92efdeff = Tstd_Option_92efdeff::__nm_zero();
x_0 = k_std_map_search_312d4632_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_9fd05eec(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_92efdeff { v: Arc::new(__nm_Tstd_Option_92efdeff::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_b39f3dae_u_k6819cba7();
}
return r_6;
}

fn k_std_map_get_b39f3dae_u_k6819cba7__nm_init() -> Tstd_Option_92efdeff {
return Tstd_Option_92efdeff { v: Arc::new(__nm_Tstd_Option_92efdeff::C0) };
}

pub fn k_std_map_get_b39f3dae_u_k6819cba7() -> Tstd_Option_92efdeff { __nm_konst(10951384088790729362u64, "k_std_map_get_b39f3dae_u_k6819cba7", k_std_map_get_b39f3dae_u_k6819cba7__nm_init) }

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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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

fn k_strata_substrate_project_aggregate_reque_4f70c944_ka6a64697__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944_ka6a64697() -> Tstrata_types_Value { __nm_konst(18320695250771078250u64, "k_strata_substrate_project_aggregate_reque_4f70c944_ka6a64697", k_strata_substrate_project_aggregate_reque_4f70c944_ka6a64697__nm_init) }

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
t_9 = k_strata_substrate_project_aggregate_reque_4f70c944_ka6a64697();
return k_strata_substrate_project_aggregate_reque_c7737def_u(cp_4, cp_5, cp_6, cp_7, a0, t_8, t_9);
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944_u(mut a0: Tstrata_types_ViewSection, mut a1: Tstrata_types_AggregateId, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_f7883c28, mut a4: Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest {
let mut t_0: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = k_std_map_empty_19180c08();
t_1 = k_strata_substrate_project_aggregate_reque_4f70c944_u_k56d6664b();
return k_strata_substrate_project_aggregate_reque_c7737def_u(a0, a1, a2, a3, a4, t_0, t_1);
}

fn k_strata_substrate_project_aggregate_reque_4f70c944_u_k56d6664b__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944_u_k56d6664b() -> Tstrata_types_Value { __nm_konst(154478174215137619u64, "k_strata_substrate_project_aggregate_reque_4f70c944_u_k56d6664b", k_strata_substrate_project_aggregate_reque_4f70c944_u_k56d6664b__nm_init) }

pub fn k_strata_substrate_project_aggregate_reque_c7737def(mut a0: Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>> { k_strata_substrate_project_aggregate_reque_c7737def_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_0(mut cp_36: Tstrata_types_ViewSection, mut a0: Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>> {
return { let __c0 = cp_36; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>> { k_strata_substrate_project_aggregate_reque_c7737def_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_1(mut cp_34: Tstrata_types_ViewSection, mut cp_35: Tstrata_types_AggregateId, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>> {
return { let __c0 = cp_34; let __c1 = a0; let __c2 = cp_35; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>> { k_strata_substrate_project_aggregate_reque_c7737def_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_2(mut cp_31: Tstrata_types_ViewSection, mut cp_32: Tstd_Map_f7883c28, mut cp_33: Tstrata_types_AggregateId, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>> {
return { let __c0 = cp_31; let __c1 = cp_32; let __c2 = a0; let __c3 = cp_33; (Arc::new(move |_a0: Tstd_Map_0a5a8fca| -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>> { k_strata_substrate_project_aggregate_reque_c7737def_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_3(mut cp_27: Tstrata_types_ViewSection, mut cp_28: Tstd_Map_f7883c28, mut cp_29: Tstd_Map_f7883c28, mut cp_30: Tstrata_types_AggregateId, mut a0: Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>> {
return { let __c0 = cp_27; let __c1 = cp_28; let __c2 = cp_29; let __c3 = a0; let __c4 = cp_30; (Arc::new(move |_a0: Tstd_Map_b87f8db0| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest> { k_strata_substrate_project_aggregate_reque_c7737def_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_4(mut cp_22: Tstrata_types_ViewSection, mut cp_23: Tstd_Map_f7883c28, mut cp_24: Tstd_Map_f7883c28, mut cp_25: Tstd_Map_0a5a8fca, mut cp_26: Tstrata_types_AggregateId, mut a0: Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest> {
return { let __c0 = cp_22; let __c1 = cp_23; let __c2 = cp_24; let __c3 = cp_25; let __c4 = a0; let __c5 = cp_26; (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_AggregateRequest { k_strata_substrate_project_aggregate_reque_c7737def_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_5(mut cp_6: Tstrata_types_ViewSection, mut cp_7: Tstd_Map_f7883c28, mut cp_8: Tstd_Map_f7883c28, mut cp_9: Tstd_Map_0a5a8fca, mut cp_10: Tstd_Map_b87f8db0, mut cp_20: Tstrata_types_AggregateId, mut a0: Tstrata_types_Value) -> Tstrata_types_AggregateRequest {
let mut t_11: Tstrata_types_ReadRequest = Tstrata_types_ReadRequest::__nm_zero();
let mut v_12: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_13: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_14: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_15: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut r_18: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut x_19: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_21: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_11 = k_strata_substrate_project_section_request_ae024f83_u(cp_6.clone(), cp_7, cp_8, cp_9, cp_10, a0);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
v_15 = __f3;
r_18 = v_13;
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
r_18 = k_std_map_empty_a5915e25();
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
t_21 = k_std_map_empty_4af37d18();
return Tstrata_types_AggregateRequest { f_0: cp_6.f_0, f_1: cp_20, f_2: x_19, f_3: t_21 };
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
let mut t_9: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_strata_substrate_project_section_request_ae024f83_u(a0.clone(), a2, a3, a4, a5, a6);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_1 = __f0;
v_2 = __f1;
v_3 = __f2;
v_4 = __f3;
r_7 = v_2;
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_7 = k_std_map_empty_a5915e25();
}
_ => {
__nm_trap();
}
}
}
x_8 = r_7;
t_9 = k_std_map_empty_4af37d18();
return Tstrata_types_AggregateRequest { f_0: a0.f_0, f_1: a1, f_2: x_8, f_3: t_9 };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb(mut a0: Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>> { k_strata_substrate_project_argument_values_d08af4eb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>>>) };
}

fn k_strata_substrate_project_argument_values_d08af4eb_k4fa86588__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_k4fa86588() -> Tstrata_types_Value { __nm_konst(6625138523030962240u64, "k_strata_substrate_project_argument_values_d08af4eb_k4fa86588", k_strata_substrate_project_argument_values_d08af4eb_k4fa86588__nm_init) }

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_0(mut cp_57: Tstd_Map_be31dcb4, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>> {
return { let __c0 = cp_57; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>> { k_strata_substrate_project_argument_values_d08af4eb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_1(mut cp_55: Tstd_Map_be31dcb4, mut cp_56: Tstd_Map_f7883c28, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>> {
return { let __c0 = cp_55; let __c1 = cp_56; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_0a5a8fca| -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>> { k_strata_substrate_project_argument_values_d08af4eb_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_2(mut cp_52: Tstd_Map_be31dcb4, mut cp_53: Tstd_Map_f7883c28, mut cp_54: Tstd_Map_f7883c28, mut a0: Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>> {
return { let __c0 = cp_52; let __c1 = cp_53; let __c2 = cp_54; let __c3 = a0; (Arc::new(move |_a0: Tstd_Map_b87f8db0| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd> { k_strata_substrate_project_argument_values_d08af4eb_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_3(mut cp_48: Tstd_Map_be31dcb4, mut cp_49: Tstd_Map_f7883c28, mut cp_50: Tstd_Map_f7883c28, mut cp_51: Tstd_Map_0a5a8fca, mut a0: Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd> {
return { let __c0 = cp_48; let __c1 = cp_49; let __c2 = cp_50; let __c3 = cp_51; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Value| -> Tstd_Map_7ba94ddd { k_strata_substrate_project_argument_values_d08af4eb_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_4(mut cp_5: Tstd_Map_be31dcb4, mut cp_16: Tstd_Map_f7883c28, mut cp_22: Tstd_Map_f7883c28, mut cp_30: Tstd_Map_0a5a8fca, mut cp_43: Tstd_Map_b87f8db0, mut a0: Tstrata_types_Value) -> Tstd_Map_7ba94ddd {
let mut t_6: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_7: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_8: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_9: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_18: Arc<String> = Arc::new(String::new());
let mut r_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut r_25: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_26: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_27: Arc<String> = Arc::new(String::new());
let mut v_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_31: Tstd_Option_f50695c4 = Tstd_Option_f50695c4::__nm_zero();
let mut v_32: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_33: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_34: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_35: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_36: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_37: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_38: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_39: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_40: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_41: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_42: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_44: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_45: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_46: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_47: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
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
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
{ let __nm_s = t_9.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_14 = __f0;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_std_map_get_463cc6c6_u(t_15, cp_16.clone(), v_14);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_19 = k_strata_substrate_project_argument_values_d08af4eb_k4fa86588();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_18 = __f0;
r_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_19;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_std_map_get_463cc6c6_u(t_21, cp_22.clone(), v_20);
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_25 = k_strata_substrate_project_argument_values_d08af4eb_k4fa86588();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_24 = __f0;
r_25 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_24)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_25;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_26 = __f0;
r_47 = v_26;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_31 = k_std_map_get_8592d432_u(t_29, cp_30.clone(), v_27);
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f50695c4::C0 => {
r_40 = k_strata_substrate_project_argument_values_d08af4eb_k4fa86588();
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
v_32 = __f0;
{ let __nm_s = v_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_39 = k_strata_substrate_project_argument_values_d08af4eb_k4fa86588();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_33 = __f0;
t_34 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_33)) };
t_35 = k_strata_kernel_expr_attribute_c35d369f_u(t_34, v_28);
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_36 = __f0;
r_38 = v_36;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_37 = __f0;
r_38 = k_strata_substrate_project_argument_values_d08af4eb_k4fa86588();
}
_ => {
__nm_trap();
}
}
}
r_39 = r_38;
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
r_47 = r_40;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_41 = __f0;
t_42 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_63765e3e_u(t_42, cp_43.clone(), v_41);
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_46 = k_strata_substrate_project_argument_values_d08af4eb_k4fa86588();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_45 = __f0;
r_46 = v_45;
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_47 = a0.clone();
}
_ => {
__nm_trap();
}
}
}
t_8 = k_std_map_insert_6f72ce72_u(t_13, t_8, t_9.f_0, r_47);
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
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut r_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut r_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_19: Arc<String> = Arc::new(String::new());
let mut v_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_22: Tstd_Option_f50695c4 = Tstd_Option_f50695c4::__nm_zero();
let mut v_23: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_24: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_25: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_26: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_28: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_29: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_31: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_32: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_33: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_34: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_35: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_36: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_37: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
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
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_std_map_get_463cc6c6_u(t_9, a1.clone(), v_8);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = k_strata_substrate_project_argument_values_d08af4eb_u_kc2bcf6ea();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0;
r_12 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_11)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_12;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_463cc6c6_u(t_14, a2.clone(), v_13);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = k_strata_substrate_project_argument_values_d08af4eb_u_kc2bcf6ea();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_16 = __f0;
r_17 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_16)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_17;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_18 = __f0;
r_37 = v_18;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_std_map_get_8592d432_u(t_21, a3.clone(), v_19);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f50695c4::C0 => {
r_31 = k_strata_substrate_project_argument_values_d08af4eb_u_kc2bcf6ea();
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
v_23 = __f0;
{ let __nm_s = v_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_30 = k_strata_substrate_project_argument_values_d08af4eb_u_kc2bcf6ea();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_24 = __f0;
t_25 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_24)) };
t_26 = k_strata_kernel_expr_attribute_c35d369f_u(t_25, v_20);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_27 = __f0;
r_29 = v_27;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_28 = __f0;
r_29 = k_strata_substrate_project_argument_values_d08af4eb_u_kc2bcf6ea();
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
r_31 = r_30;
}
_ => {
__nm_trap();
}
}
}
r_37 = r_31;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_32 = __f0;
t_33 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_34 = k_std_map_get_63765e3e_u(t_33, a4.clone(), v_32);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_36 = k_strata_substrate_project_argument_values_d08af4eb_u_kc2bcf6ea();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_35 = __f0;
r_36 = v_35;
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_37 = a5.clone();
}
_ => {
__nm_trap();
}
}
}
t_2 = k_std_map_insert_6f72ce72_u(t_7, t_2, t_3.f_0, r_37);
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_substrate_project_argument_values_d08af4eb_u_kc2bcf6ea__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_u_kc2bcf6ea() -> Tstrata_types_Value { __nm_konst(10731677074171378579u64, "k_strata_substrate_project_argument_values_d08af4eb_u_kc2bcf6ea", k_strata_substrate_project_argument_values_d08af4eb_u_kc2bcf6ea__nm_init) }

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe(mut a0: Arc<String>) -> Tstd_Option_05b8896e {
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
let mut x_12: Arc<String> = Arc::new(String::new());
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u64 = 0u64;
let mut x_18: Arc<String> = Arc::new(String::new());
let mut t_19: Big = Big::default();
let mut x_20: Big = Big::default();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: u8 = 0u8;
let mut t_23: Big = Big::default();
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut x_56: Arc<dyn Fn(Big) -> Big> = (Arc::new(|_p0: Big| -> Big { __nm_trap() }) as Arc<dyn Fn(Big) -> Big>);
let mut x_87: Arc<dyn Fn(Big) -> Tstd_Option_9a20031c> = (Arc::new(|_p0: Big| -> Tstd_Option_9a20031c { __nm_trap() }) as Arc<dyn Fn(Big) -> Tstd_Option_9a20031c>);
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut t_91: Arc<Vec<Big>> = Arc::new(Vec::new());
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
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Tstrata_types_Result_9fb7268b = Tstrata_types_Result_9fb7268b::__nm_zero();
let mut v_111: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_112: Tstrata_types_Result_d45d6f07 = Tstrata_types_Result_d45d6f07::__nm_zero();
let mut v_113: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_114: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_115: Arc<String> = Arc::new(String::new());
let mut r_116: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut v_117: Arc<String> = Arc::new(String::new());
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
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: u8 = 0u8;
let mut t_159: Big = Big::default();
let mut t_160: u8 = 0u8;
let mut t_161: u64 = 0u64;
let mut t_162: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_163: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_164: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: u8 = 0u8;
let mut t_167: Big = Big::default();
let mut t_168: u8 = 0u8;
let mut t_169: u32 = 0u32;
let mut t_170: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_171: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_172: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_173: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_174: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_175: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_176: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
x_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(1i64);
t_2 = __nm_blt(x_0.clone(), t_1);
t_3 = Big::S(0i64);
t_4 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (__nm_ble(t_4, t_3.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_5 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_3)) as u64));
t_6 = (((t_5) >= (128u8)) as u8);
t_7 = ((t_2) | (t_6));
if (t_7) != 0 {
r_176 = k_strata_substrate_project_decode_cursor_4ef8bafe_k64d0b742();
} else {
t_8 = Big::S(0i64);
t_9 = Big::S(1i64);
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), t_8.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), t_8.clone()), t_9.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_11 = (((__nm_btos(t_8.clone())) as u64)).wrapping_add(((__nm_btos(t_9.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_11)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_12 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_8)) as u64), ((__nm_btos(t_9)) as u64));
t_13 = Big::S(1i64);
t_14 = Big::S(1i64);
t_15 = __nm_bsub(x_0.clone(), t_14);
t_16 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), t_13.clone())) | (__nm_blt(__nm_bsub(t_16.clone(), t_13.clone()), t_15.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_17 = (((__nm_btos(t_13.clone())) as u64)).wrapping_add(((__nm_btos(t_15.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_13.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_17)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_18 = __nm_sslice(&*{a0}, ((__nm_btos(t_13)) as u64), ((__nm_btos(t_15)) as u64));
t_19 = Big::S(1i64);
x_20 = __nm_bsub(x_0, t_19);
t_21 = k_strata_substrate_project_decode_cursor_4ef8bafe_k98dbea15();
t_22 = __nm_seq(&*{x_12.clone()}, &*{t_21});
if (t_22) != 0 {
t_23 = Big::S(0i64);
t_24 = __nm_beq(x_20.clone(), t_23);
t_25 = k_strata_substrate_project_MAX_POSITION_CU_e332ba86(0u8);
t_26 = __nm_blt(t_25, x_20.clone());
t_27 = Big::S(2i64);
if (__nm_beq(t_27.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_28 = __nm_bemod(x_20.clone(), t_27);
t_29 = Big::S(1i64);
t_30 = __nm_beq(t_28, t_29);
t_31 = ((t_26) | (t_30));
t_32 = ((t_24) | (t_31));
if (t_32) != 0 {
r_120 = k_strata_substrate_project_decode_cursor_4ef8bafe_k64d0b742();
} else {
x_56 = { (Arc::new(move |_a0: Big| -> Big { k_strata_substrate_project_decode_cursor_4ef8bafe_l_33(_a0) }) as Arc<dyn Fn(Big) -> Big>) };
x_87 = { let __c0 = x_56; let __c1 = x_18; (Arc::new(move |_a0: Big| -> Tstd_Option_9a20031c { k_strata_substrate_project_decode_cursor_4ef8bafe_l_57(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstd_Option_9a20031c>) };
t_88 = Big::S(0i64);
t_89 = Big::S(2i64);
if (__nm_beq(t_89.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_90 = __nm_bediv(x_20, t_89);
t_91 = k_std_array_range_b5e8a0dd_u(t_88, t_90);
t_92 = k_strata_substrate_project_decode_cursor_4ef8bafe_k1bb09d57();
t_93 = t_92;
t_95 = 0u64;
t_96 = (t_91.len() as u64);
'l_L_97: loop {
__nm_tick("strata.substrate.project.decode_cursor");
if ((((t_95) >= (t_96)) as u8)) != 0 {
break 'l_L_97;
} else {
}
t_94 = t_91[__nm_ix(t_95)].clone();
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d710a7be::C0 => {
r_105 = k_strata_substrate_project_decode_cursor_4ef8bafe_k79ec2fc8();
}
__nm_Tstd_Option_d710a7be::C1(__f0) => {
v_98 = __f0;
t_99 = Big::S(2i64);
t_100 = __nm_bmul(t_94, t_99);
t_101 = (&*(x_87.clone()))(t_100);
{ let __nm_s = t_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9a20031c::C0 => {
r_104 = k_strata_substrate_project_decode_cursor_4ef8bafe_k79ec2fc8();
}
__nm_Tstd_Option_9a20031c::C1(__f0) => {
v_102 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d710a7be::C0 => {
r_119 = k_strata_substrate_project_decode_cursor_4ef8bafe_k64d0b742();
}
__nm_Tstd_Option_d710a7be::C1(__f0) => {
v_107 = __f0;
t_108 = k_std_unicode_bytes_of_93048f3a(v_107);
if (((((std::str::from_utf8(&*{t_108.clone()}).is_ok() as u8)) == (0u8)) as u8)) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("str.ofBytes: not valid UTF-8"))});
} else {
}
t_109 = (match std::str::from_utf8(&*{t_108}) { Ok(__nm_s) => { __nm_alloc(__nm_s.len()); Arc::new(String::from(__nm_s)) }, Err(_) => __nm_trap() });
t_110 = k_strata_kernel_json_from_str_23ac16b2(t_109);
{ let __nm_s = t_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fb7268b::C0(__f0) => {
v_111 = __f0;
t_112 = k_strata_kernel_json_de_types_IndexPositio_97e2a326(v_111);
{ let __nm_s = t_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d45d6f07::C0(__f0) => {
v_113 = __f0;
t_114 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(v_113)) };
r_116 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_114)) };
}
__nm_Tstrata_types_Result_d45d6f07::C1(__f0) => {
v_115 = __f0;
r_116 = k_strata_substrate_project_decode_cursor_4ef8bafe_k64d0b742();
}
_ => {
__nm_trap();
}
}
}
r_118 = r_116;
}
__nm_Tstrata_types_Result_9fb7268b::C1(__f0) => {
v_117 = __f0;
r_118 = k_strata_substrate_project_decode_cursor_4ef8bafe_k64d0b742();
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
r_175 = r_120;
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
t_128 = __nm_bofu(((__nm_sblen(&*{x_18.clone()})) as u128));
if (((__nm_blt(t_124.clone(), Big::S(0i64))) | (__nm_ble(t_128, t_124.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_129 = __nm_sbat(&*{x_18.clone()}, ((__nm_btos(t_124)) as u64));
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
r_174 = k_strata_substrate_project_decode_cursor_4ef8bafe_k64d0b742();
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
t_151 = __nm_bofu(((__nm_sblen(&*{x_18.clone()})) as u128));
if (((__nm_blt(t_145.clone(), Big::S(0i64))) | (__nm_ble(t_151, t_145.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_152 = __nm_sbat(&*{x_18.clone()}, ((__nm_btos(t_145)) as u64));
t_153 = __nm_bofu(((t_152) as u128));
t_154 = Big::S(48i64);
t_155 = __nm_bsub(t_153, t_154);
t_144 = __nm_badd(t_150, t_155);
t_146 = (t_146).wrapping_add(1u64);
}
x_156 = t_144;
t_157 = k_strata_substrate_project_decode_cursor_4ef8bafe_k86379969();
t_158 = __nm_seq(&*{x_12.clone()}, &*{t_157});
if (t_158) != 0 {
t_159 = k_strata_substrate_project_decode_cursor_4ef8bafe_k972741c8();
t_160 = __nm_ble(x_156.clone(), t_159);
if (t_160) != 0 {
if (((__nm_blt(x_156.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), x_156.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_161 = ((__nm_btos(x_156)) as u64);
t_162 = Tstrata_types_RecordId { f_0: t_161 };
t_163 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(t_162)) };
r_164 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_163)) };
} else {
r_164 = k_strata_substrate_project_decode_cursor_4ef8bafe_k64d0b742();
}
r_173 = r_164;
} else {
t_165 = k_strata_substrate_project_decode_cursor_4ef8bafe_k70aa3d7a();
t_166 = __nm_seq(&*{x_12}, &*{t_165});
if (t_166) != 0 {
t_167 = Big::S(4294967295i64);
t_168 = __nm_ble(x_156.clone(), t_167);
if (t_168) != 0 {
if (((__nm_blt(x_156.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), x_156.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_169 = ((__nm_btos(x_156)) as u32);
t_170 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C1(t_169)) };
r_171 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_170)) };
} else {
r_171 = k_strata_substrate_project_decode_cursor_4ef8bafe_k64d0b742();
}
r_172 = r_171;
} else {
r_172 = k_strata_substrate_project_decode_cursor_4ef8bafe_k64d0b742();
}
r_173 = r_172;
}
r_174 = r_173;
}
r_175 = r_174;
}
r_176 = r_175;
}
return r_176;
}

fn k_strata_substrate_project_decode_cursor_4ef8bafe_k1bb09d57__nm_init() -> Tstd_Option_d710a7be {
let mut t_0: Arc<Vec<u8>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u8>::new());
return Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C1(t_0)) };
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_k1bb09d57() -> Tstd_Option_d710a7be { __nm_konst(5547392959318613293u64, "k_strata_substrate_project_decode_cursor_4ef8bafe_k1bb09d57", k_strata_substrate_project_decode_cursor_4ef8bafe_k1bb09d57__nm_init) }

fn k_strata_substrate_project_decode_cursor_4ef8bafe_k64d0b742__nm_init() -> Tstd_Option_05b8896e {
return Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_k64d0b742() -> Tstd_Option_05b8896e { __nm_konst(17977987010512811126u64, "k_strata_substrate_project_decode_cursor_4ef8bafe_k64d0b742", k_strata_substrate_project_decode_cursor_4ef8bafe_k64d0b742__nm_init) }

fn k_strata_substrate_project_decode_cursor_4ef8bafe_k70aa3d7a__nm_init() -> Arc<String> {
return Arc::new(String::from("o"));
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_k70aa3d7a() -> Arc<String> { __nm_konst(13507665766116078836u64, "k_strata_substrate_project_decode_cursor_4ef8bafe_k70aa3d7a", k_strata_substrate_project_decode_cursor_4ef8bafe_k70aa3d7a__nm_init) }

fn k_strata_substrate_project_decode_cursor_4ef8bafe_k79ec2fc8__nm_init() -> Tstd_Option_d710a7be {
return Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C0) };
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_k79ec2fc8() -> Tstd_Option_d710a7be { __nm_konst(6687431700160808260u64, "k_strata_substrate_project_decode_cursor_4ef8bafe_k79ec2fc8", k_strata_substrate_project_decode_cursor_4ef8bafe_k79ec2fc8__nm_init) }

fn k_strata_substrate_project_decode_cursor_4ef8bafe_k86379969__nm_init() -> Arc<String> {
return Arc::new(String::from("a"));
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_k86379969() -> Arc<String> { __nm_konst(7455445974175001947u64, "k_strata_substrate_project_decode_cursor_4ef8bafe_k86379969", k_strata_substrate_project_decode_cursor_4ef8bafe_k86379969__nm_init) }

fn k_strata_substrate_project_decode_cursor_4ef8bafe_k972741c8__nm_init() -> Big {
return __nm_blit("18446744073709551615");
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_k972741c8() -> Big { __nm_konst(7586054375994540562u64, "k_strata_substrate_project_decode_cursor_4ef8bafe_k972741c8", k_strata_substrate_project_decode_cursor_4ef8bafe_k972741c8__nm_init) }

fn k_strata_substrate_project_decode_cursor_4ef8bafe_k98dbea15__nm_init() -> Arc<String> {
return Arc::new(String::from("t"));
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_k98dbea15() -> Arc<String> { __nm_konst(1875840407275273839u64, "k_strata_substrate_project_decode_cursor_4ef8bafe_k98dbea15", k_strata_substrate_project_decode_cursor_4ef8bafe_k98dbea15__nm_init) }

fn k_strata_substrate_project_decode_cursor_4ef8bafe_kd23d30a3__nm_init() -> Tstd_Option_9a20031c {
return Tstd_Option_9a20031c { v: Arc::new(__nm_Tstd_Option_9a20031c::C0) };
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_kd23d30a3() -> Tstd_Option_9a20031c { __nm_konst(2037337097372798467u64, "k_strata_substrate_project_decode_cursor_4ef8bafe_kd23d30a3", k_strata_substrate_project_decode_cursor_4ef8bafe_kd23d30a3__nm_init) }

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_l_33(mut a0: Big) -> Big {
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u8 = 0u8;
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: u8 = 0u8;
let mut t_48: Big = Big::default();
let mut t_49: u8 = 0u8;
let mut t_50: u8 = 0u8;
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut r_53: Big = Big::default();
let mut r_54: Big = Big::default();
let mut r_55: Big = Big::default();
t_34 = Big::S(48i64);
t_35 = __nm_ble(t_34, a0.clone());
t_36 = Big::S(57i64);
t_37 = __nm_ble(a0.clone(), t_36);
t_38 = ((t_35) & (t_37));
if (t_38) != 0 {
t_39 = Big::S(48i64);
r_55 = __nm_bsub(a0, t_39);
} else {
t_40 = Big::S(97i64);
t_41 = __nm_ble(t_40, a0.clone());
t_42 = Big::S(102i64);
t_43 = __nm_ble(a0.clone(), t_42);
t_44 = ((t_41) & (t_43));
if (t_44) != 0 {
t_45 = Big::S(87i64);
r_54 = __nm_bsub(a0, t_45);
} else {
t_46 = Big::S(65i64);
t_47 = __nm_ble(t_46, a0.clone());
t_48 = Big::S(70i64);
t_49 = __nm_ble(a0.clone(), t_48);
t_50 = ((t_47) & (t_49));
if (t_50) != 0 {
t_51 = Big::S(55i64);
r_53 = __nm_bsub(a0, t_51);
} else {
t_52 = Big::S(1i64);
r_53 = __nm_bneg(t_52);
}
r_54 = r_53;
}
r_55 = r_54;
}
return r_55;
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_l_57(mut cp_58: Arc<dyn Fn(Big) -> Big>, mut cp_59: Arc<String>, mut a0: Big) -> Tstd_Option_9a20031c {
let mut t_60: Big = Big::default();
let mut t_61: u8 = 0u8;
let mut t_62: Big = Big::default();
let mut x_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: u8 = 0u8;
let mut t_68: Big = Big::default();
let mut x_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: u8 = 0u8;
let mut t_72: Big = Big::default();
let mut t_73: u8 = 0u8;
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut t_78: Big = Big::default();
let mut t_79: u8 = 0u8;
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: u8 = 0u8;
let mut r_84: Tstd_Option_9a20031c = Tstd_Option_9a20031c::__nm_zero();
let mut r_85: Tstd_Option_9a20031c = Tstd_Option_9a20031c::__nm_zero();
let mut r_86: Tstd_Option_9a20031c = Tstd_Option_9a20031c::__nm_zero();
t_60 = __nm_bofu(((__nm_sblen(&*{cp_59.clone()})) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_60, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_61 = __nm_sbat(&*{cp_59.clone()}, ((__nm_btos(a0.clone())) as u64));
t_62 = __nm_bofu(((t_61) as u128));
x_63 = (&*(cp_58.clone()))(t_62);
t_64 = Big::S(1i64);
t_65 = __nm_badd(a0.clone(), t_64);
t_66 = __nm_bofu(((__nm_sblen(&*{cp_59.clone()})) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (__nm_ble(t_66, t_65.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_67 = __nm_sbat(&*{cp_59.clone()}, ((__nm_btos(t_65)) as u64));
t_68 = __nm_bofu(((t_67) as u128));
x_69 = (&*(cp_58))(t_68);
t_70 = Big::S(0i64);
t_71 = __nm_blt(x_69.clone(), t_70);
if (t_71) != 0 {
r_86 = k_strata_substrate_project_decode_cursor_4ef8bafe_kd23d30a3();
} else {
t_72 = __nm_bofu(((__nm_sblen(&*{cp_59.clone()})) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_72, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_73 = __nm_sbat(&*{cp_59}, ((__nm_btos(a0)) as u64));
t_74 = __nm_bofu(((t_73) as u128));
t_75 = Big::S(43i64);
t_76 = __nm_beq(t_74, t_75);
if (t_76) != 0 {
if (((__nm_blt(x_69.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), x_69.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_77 = ((__nm_btos(x_69)) as u8);
r_85 = Tstd_Option_9a20031c { v: Arc::new(__nm_Tstd_Option_9a20031c::C1(t_77)) };
} else {
t_78 = Big::S(0i64);
t_79 = __nm_blt(x_63.clone(), t_78);
if (t_79) != 0 {
r_84 = k_strata_substrate_project_decode_cursor_4ef8bafe_kd23d30a3();
} else {
t_80 = Big::S(16i64);
t_81 = __nm_bmul(x_63, t_80);
t_82 = __nm_badd(t_81, x_69);
if (((__nm_blt(t_82.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_82.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_83 = ((__nm_btos(t_82)) as u8);
r_84 = Tstd_Option_9a20031c { v: Arc::new(__nm_Tstd_Option_9a20031c::C1(t_83)) };
}
r_85 = r_84;
}
r_86 = r_85;
}
return r_86;
}

pub fn k_strata_substrate_project_encode_cursor_a3366b75(mut a0: Tstrata_types_PageCursor) -> Arc<String> {
let mut v_0: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Big = Big::default();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut v_4: u32 = 0u32;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Big = Big::default();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut x_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: u8 = 0u8;
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut x_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut x_22: Big = Big::default();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: u64 = 0u64;
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u64 = 0u64;
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut r_34: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_substrate_project_encode_cursor_a3366b75_kedf1ffb3();
t_2 = __nm_bofu(((v_0.f_0) as u128));
t_3 = __nm_bdec(t_2);
r_34 = __nm_cat(t_1, &*{t_3});
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_4 = __f0;
t_5 = k_strata_substrate_project_encode_cursor_a3366b75_k8f821f32();
t_6 = __nm_bofu(((v_4) as u128));
t_7 = __nm_bdec(t_6);
r_34 = __nm_cat(t_5, &*{t_7});
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_8 = __f0;
x_9 = k_strata_kernel_json_str_types_IndexPositi_cd796eea(v_8);
t_10 = k_std_str_bytes_33c0a508(x_9);
t_11 = k_strata_substrate_project_encode_cursor_a3366b75_k84325453();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.substrate.project.encode_cursor");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
t_17 = __nm_bofu(((t_13) as u128));
t_18 = Big::S(16i64);
if (__nm_beq(t_18.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_19 = __nm_bediv(t_17, t_18);
t_20 = __nm_bofu(((t_13) as u128));
t_21 = Big::S(16i64);
if (__nm_beq(t_21.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_22 = __nm_bemod(t_20, t_21);
t_23 = k_strata_substrate_project_encode_cursor_a3366b75_k2dbd3d88();
t_24 = Big::S(1i64);
t_25 = __nm_bofu(((__nm_sblen(&*{t_23.clone()})) as u128));
if (((__nm_blt(x_19.clone(), Big::S(0i64))) | (((__nm_blt(t_24.clone(), Big::S(0i64))) | (((__nm_blt(t_25.clone(), x_19.clone())) | (__nm_blt(__nm_bsub(t_25.clone(), x_19.clone()), t_24.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_26 = (((__nm_btos(x_19.clone())) as u64)).wrapping_add(((__nm_btos(t_24.clone())) as u64));
if ((((((__nm_sbound(&*{t_23.clone()}, ((__nm_btos(x_19.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_23.clone()}, t_26)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_27 = __nm_sslice(&*{t_23}, ((__nm_btos(x_19)) as u64), ((__nm_btos(t_24)) as u64));
t_28 = k_strata_substrate_project_encode_cursor_a3366b75_k2dbd3d88();
t_29 = Big::S(1i64);
t_30 = __nm_bofu(((__nm_sblen(&*{t_28.clone()})) as u128));
if (((__nm_blt(x_22.clone(), Big::S(0i64))) | (((__nm_blt(t_29.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), x_22.clone())) | (__nm_blt(__nm_bsub(t_30.clone(), x_22.clone()), t_29.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_31 = (((__nm_btos(x_22.clone())) as u64)).wrapping_add(((__nm_btos(t_29.clone())) as u64));
if ((((((__nm_sbound(&*{t_28.clone()}, ((__nm_btos(x_22.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_28.clone()}, t_31)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_32 = __nm_sslice(&*{t_28}, ((__nm_btos(x_22)) as u64), ((__nm_btos(t_29)) as u64));
t_33 = __nm_cat(t_27, &*{t_32});
t_12 = __nm_cat(t_12, &*{t_33});
t_14 = (t_14).wrapping_add(1u64);
}
r_34 = t_12;
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

fn k_strata_substrate_project_encode_cursor_a3366b75_k2dbd3d88__nm_init() -> Arc<String> {
return Arc::new(String::from("0123456789abcdef"));
}

pub fn k_strata_substrate_project_encode_cursor_a3366b75_k2dbd3d88() -> Arc<String> { __nm_konst(3803991560880596395u64, "k_strata_substrate_project_encode_cursor_a3366b75_k2dbd3d88", k_strata_substrate_project_encode_cursor_a3366b75_k2dbd3d88__nm_init) }

fn k_strata_substrate_project_encode_cursor_a3366b75_k84325453__nm_init() -> Arc<String> {
return Arc::new(String::from("t"));
}

pub fn k_strata_substrate_project_encode_cursor_a3366b75_k84325453() -> Arc<String> { __nm_konst(17384216716590148106u64, "k_strata_substrate_project_encode_cursor_a3366b75_k84325453", k_strata_substrate_project_encode_cursor_a3366b75_k84325453__nm_init) }

fn k_strata_substrate_project_encode_cursor_a3366b75_k8f821f32__nm_init() -> Arc<String> {
return Arc::new(String::from("o"));
}

pub fn k_strata_substrate_project_encode_cursor_a3366b75_k8f821f32() -> Arc<String> { __nm_konst(1930447750946714372u64, "k_strata_substrate_project_encode_cursor_a3366b75_k8f821f32", k_strata_substrate_project_encode_cursor_a3366b75_k8f821f32__nm_init) }

fn k_strata_substrate_project_encode_cursor_a3366b75_kedf1ffb3__nm_init() -> Arc<String> {
return Arc::new(String::from("a"));
}

pub fn k_strata_substrate_project_encode_cursor_a3366b75_kedf1ffb3() -> Arc<String> { __nm_konst(14299387788193551045u64, "k_strata_substrate_project_encode_cursor_a3366b75_kedf1ffb3", k_strata_substrate_project_encode_cursor_a3366b75_kedf1ffb3__nm_init) }

pub fn k_strata_substrate_project_groups_by_row_35ceed2b(mut a0: Arc<Vec<Tstd_Tuple2_f948a5d9>>) -> Tstd_Map_4c38d920 {
let mut t_0: Tstd_Map_4c38d920 = Tstd_Map_4c38d920::__nm_zero();
let mut t_1: Tstd_Map_4c38d920 = Tstd_Map_4c38d920::__nm_zero();
let mut t_2: Tstd_Tuple2_f948a5d9 = Tstd_Tuple2_f948a5d9::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Option_92efdeff = Tstd_Option_92efdeff::__nm_zero();
let mut v_8: Arc<Vec<Tstrata_substrate_project_RowGroup>> = Arc::new(Vec::new());
let mut r_9: Arc<Vec<Tstrata_substrate_project_RowGroup>> = Arc::new(Vec::new());
let mut x_10: Arc<Vec<Tstrata_substrate_project_RowGroup>> = Arc::new(Vec::new());
let mut t_11: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_12: Arc<Vec<Tstrata_substrate_project_RowGroup>> = Arc::new(Vec::new());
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
t_7 = k_std_map_get_b39f3dae_u(t_6, t_1.clone(), t_2.f_0.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_92efdeff::C0 => {
r_9 = k_strata_substrate_project_groups_by_row_35ceed2b_k530935a4();
}
__nm_Tstd_Option_92efdeff::C1(__f0) => {
v_8 = __f0;
r_9 = v_8;
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_12 = { let mut __t = x_10; let __v = t_2.f_1; __nm_push("strata.substrate.project.groups_by_row", &mut __t, __v); __t };
t_1 = k_std_map_insert_3a4fb3aa_u(t_11, t_1, t_2.f_0, t_12);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_substrate_project_groups_by_row_35ceed2b_k530935a4__nm_init() -> Arc<Vec<Tstrata_substrate_project_RowGroup>> {
return Arc::new(Vec::<Tstrata_substrate_project_RowGroup>::new());
}

pub fn k_strata_substrate_project_groups_by_row_35ceed2b_k530935a4() -> Arc<Vec<Tstrata_substrate_project_RowGroup>> { __nm_konst(6274703464264157260u64, "k_strata_substrate_project_groups_by_row_35ceed2b_k530935a4", k_strata_substrate_project_groups_by_row_35ceed2b_k530935a4__nm_init) }

pub fn k_strata_substrate_project_match_route_b0e7ff1f(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_c7b2ba11> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Option_c7b2ba11 { k_strata_substrate_project_match_route_b0e7ff1f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_c7b2ba11>) };
}

fn k_strata_substrate_project_match_route_b0e7ff1f_k11eb0364__nm_init() -> Tstd_Tuple2_809a89e4 {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = Big::S(0i64);
return Tstd_Tuple2_809a89e4 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_k11eb0364() -> Tstd_Tuple2_809a89e4 { __nm_konst(14353185099190101882u64, "k_strata_substrate_project_match_route_b0e7ff1f_k11eb0364", k_strata_substrate_project_match_route_b0e7ff1f_k11eb0364__nm_init) }

fn k_strata_substrate_project_match_route_b0e7ff1f_k15b0f83b__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_k15b0f83b() -> Arc<String> { __nm_konst(366185531974856606u64, "k_strata_substrate_project_match_route_b0e7ff1f_k15b0f83b", k_strata_substrate_project_match_route_b0e7ff1f_k15b0f83b__nm_init) }

fn k_strata_substrate_project_match_route_b0e7ff1f_k34c06a74__nm_init() -> Tstd_Option_c7b2ba11 {
return Tstd_Option_c7b2ba11 { v: Arc::new(__nm_Tstd_Option_c7b2ba11::C0) };
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_k34c06a74() -> Tstd_Option_c7b2ba11 { __nm_konst(15017962032396549071u64, "k_strata_substrate_project_match_route_b0e7ff1f_k34c06a74", k_strata_substrate_project_match_route_b0e7ff1f_k34c06a74__nm_init) }

fn k_strata_substrate_project_match_route_b0e7ff1f_kcc551fdd__nm_init() -> Tstd_Option_7ef08ce2 {
return Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C0) };
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_kcc551fdd() -> Tstd_Option_7ef08ce2 { __nm_konst(5096593165618252163u64, "k_strata_substrate_project_match_route_b0e7ff1f_kcc551fdd", k_strata_substrate_project_match_route_b0e7ff1f_kcc551fdd__nm_init) }

pub fn k_strata_substrate_project_match_route_b0e7ff1f_l_0(mut cp_36: Tstrata_types_TenantSchema, mut a0: Arc<String>) -> Tstd_Option_c7b2ba11 {
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_4: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_5: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u64 = 0u64;
let mut t_19: Arc<String> = Arc::new(String::new());
let mut r_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut r_23: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut x_24: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u64 = 0u64;
let mut t_33: Arc<String> = Arc::new(String::new());
let mut r_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_35: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_38: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut t_39: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut t_40: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_41: u64 = 0u64;
let mut t_42: u64 = 0u64;
let mut x_44: Arc<String> = Arc::new(String::new());
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_48: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_49: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_50: Big = Big::default();
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut t_54: Big = Big::default();
let mut t_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: u64 = 0u64;
let mut t_63: Arc<String> = Arc::new(String::new());
let mut r_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut r_67: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut x_68: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: u8 = 0u8;
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: u64 = 0u64;
let mut t_77: Arc<String> = Arc::new(String::new());
let mut r_78: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_79: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_80: Big = Big::default();
let mut x_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut t_93: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut t_94: Big = Big::default();
let mut t_95: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_96: u8 = 0u8;
let mut t_97: Big = Big::default();
let mut t_98: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_99: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_100: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_101: Big = Big::default();
let mut t_102: u64 = 0u64;
let mut t_103: u64 = 0u64;
let mut t_105: Big = Big::default();
let mut x_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: u8 = 0u8;
let mut t_109: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_110: Big = Big::default();
let mut t_111: Big = Big::default();
let mut t_112: Big = Big::default();
let mut t_113: Big = Big::default();
let mut t_114: Big = Big::default();
let mut t_115: u64 = 0u64;
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Big = Big::default();
let mut t_118: Arc<String> = Arc::new(String::new());
let mut r_119: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut x_120: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_124: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_125: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_126: Big = Big::default();
let mut t_127: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut v_128: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut t_129: u8 = 0u8;
let mut t_130: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut r_131: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut r_132: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut r_133: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut r_134: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut v_135: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut t_136: Tstd_Tuple2_513366cc = Tstd_Tuple2_513366cc::__nm_zero();
let mut r_137: Tstd_Option_c7b2ba11 = Tstd_Option_c7b2ba11::__nm_zero();
t_1 = Big::S(0i64);
t_2 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_3 = k_std_array_range_b5e8a0dd_u(t_1, t_2);
t_4 = k_strata_substrate_project_match_route_b0e7ff1f_k11eb0364();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_ble(t_10, t_6.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_11 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_6.clone())) as u64));
t_12 = (((t_11) == (47u8)) as u8);
if (t_12) != 0 {
t_13 = __nm_bsub(t_6.clone(), t_5.f_1.clone());
t_14 = Big::S(0i64);
t_15 = __nm_beq(t_13, t_14);
if (t_15) != 0 {
r_20 = t_5.f_0;
} else {
t_16 = __nm_bsub(t_6.clone(), t_5.f_1.clone());
t_17 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), Big::S(0i64))) | (((__nm_blt(t_17.clone(), t_5.f_1.clone())) | (__nm_blt(__nm_bsub(t_17.clone(), t_5.f_1.clone()), t_16.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_18 = (((__nm_btos(t_5.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_16.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_5.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_18)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_19 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_5.f_1)) as u64), ((__nm_btos(t_16)) as u64));
r_20 = { let mut __t = t_5.f_0; let __v = t_19; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
t_21 = Big::S(1i64);
t_22 = __nm_badd(t_6, t_21);
r_23 = Tstd_Tuple2_809a89e4 { f_0: r_20, f_1: t_22 };
} else {
r_23 = Tstd_Tuple2_809a89e4 { f_0: t_5.f_0, f_1: t_5.f_1 };
}
t_5 = r_23;
t_7 = (t_7).wrapping_add(1u64);
}
x_24 = t_5;
t_25 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_26 = __nm_bsub(t_25, x_24.f_1.clone());
t_27 = Big::S(0i64);
t_28 = __nm_beq(t_26, t_27);
if (t_28) != 0 {
r_34 = x_24.f_0;
} else {
t_29 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_30 = __nm_bsub(t_29, x_24.f_1.clone());
t_31 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_24.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), Big::S(0i64))) | (((__nm_blt(t_31.clone(), x_24.f_1.clone())) | (__nm_blt(__nm_bsub(t_31.clone(), x_24.f_1.clone()), t_30.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_32 = (((__nm_btos(x_24.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_30.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(x_24.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_32)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_33 = __nm_sslice(&*{a0}, ((__nm_btos(x_24.f_1)) as u64), ((__nm_btos(t_30)) as u64));
r_34 = { let mut __t = x_24.f_0; let __v = t_33; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
x_35 = r_34;
t_37 = k_std_map_values_24f5f66b(cp_36.f_9);
t_38 = k_strata_substrate_project_match_route_b0e7ff1f_kcc551fdd();
t_39 = t_38;
t_41 = 0u64;
t_42 = (t_37.len() as u64);
'l_L_43: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = t_37[__nm_ix(t_41)].clone();
x_44 = t_40.f_1.clone();
t_45 = Big::S(0i64);
t_46 = __nm_bofu(((__nm_sblen(&*{x_44.clone()})) as u128));
t_47 = k_std_array_range_b5e8a0dd_u(t_45, t_46);
t_48 = k_strata_substrate_project_match_route_b0e7ff1f_k11eb0364();
t_49 = t_48;
t_51 = 0u64;
t_52 = (t_47.len() as u64);
'l_L_53: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = t_47[__nm_ix(t_51)].clone();
t_54 = __nm_bofu(((__nm_sblen(&*{x_44.clone()})) as u128));
if (((__nm_blt(t_50.clone(), Big::S(0i64))) | (__nm_ble(t_54, t_50.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_55 = __nm_sbat(&*{x_44.clone()}, ((__nm_btos(t_50.clone())) as u64));
t_56 = (((t_55) == (47u8)) as u8);
if (t_56) != 0 {
t_57 = __nm_bsub(t_50.clone(), t_49.f_1.clone());
t_58 = Big::S(0i64);
t_59 = __nm_beq(t_57, t_58);
if (t_59) != 0 {
r_64 = t_49.f_0;
} else {
t_60 = __nm_bsub(t_50.clone(), t_49.f_1.clone());
t_61 = __nm_bofu(((__nm_sblen(&*{x_44.clone()})) as u128));
if (((__nm_blt(t_49.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_60.clone(), Big::S(0i64))) | (((__nm_blt(t_61.clone(), t_49.f_1.clone())) | (__nm_blt(__nm_bsub(t_61.clone(), t_49.f_1.clone()), t_60.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_62 = (((__nm_btos(t_49.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_60.clone())) as u64));
if ((((((__nm_sbound(&*{x_44.clone()}, ((__nm_btos(t_49.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_44.clone()}, t_62)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_63 = __nm_sslice(&*{x_44.clone()}, ((__nm_btos(t_49.f_1)) as u64), ((__nm_btos(t_60)) as u64));
r_64 = { let mut __t = t_49.f_0; let __v = t_63; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
t_65 = Big::S(1i64);
t_66 = __nm_badd(t_50, t_65);
r_67 = Tstd_Tuple2_809a89e4 { f_0: r_64, f_1: t_66 };
} else {
r_67 = Tstd_Tuple2_809a89e4 { f_0: t_49.f_0, f_1: t_49.f_1 };
}
t_49 = r_67;
t_51 = (t_51).wrapping_add(1u64);
}
x_68 = t_49;
t_69 = __nm_bofu(((__nm_sblen(&*{x_44.clone()})) as u128));
t_70 = __nm_bsub(t_69, x_68.f_1.clone());
t_71 = Big::S(0i64);
t_72 = __nm_beq(t_70, t_71);
if (t_72) != 0 {
r_78 = x_68.f_0;
} else {
t_73 = __nm_bofu(((__nm_sblen(&*{x_44.clone()})) as u128));
t_74 = __nm_bsub(t_73, x_68.f_1.clone());
t_75 = __nm_bofu(((__nm_sblen(&*{x_44.clone()})) as u128));
if (((__nm_blt(x_68.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_74.clone(), Big::S(0i64))) | (((__nm_blt(t_75.clone(), x_68.f_1.clone())) | (__nm_blt(__nm_bsub(t_75.clone(), x_68.f_1.clone()), t_74.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_76 = (((__nm_btos(x_68.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_74.clone())) as u64));
if ((((((__nm_sbound(&*{x_44.clone()}, ((__nm_btos(x_68.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_44.clone()}, t_76)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_77 = __nm_sslice(&*{x_44}, ((__nm_btos(x_68.f_1)) as u64), ((__nm_btos(t_74)) as u64));
r_78 = { let mut __t = x_68.f_0; let __v = t_77; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
x_79 = r_78;
x_80 = __nm_bofu((((x_79.len() as u64)) as u128));
x_81 = __nm_bofu((((x_35.len() as u64)) as u128));
t_82 = __nm_beq(x_80.clone(), x_81);
if (t_82) != 0 {
t_93 = { let __c0 = x_79.clone(); let __c1 = x_35.clone(); (Arc::new(move |_a0: Big| -> u8 { k_strata_substrate_project_match_route_b0e7ff1f_l_83(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
t_94 = Big::S(0i64);
t_95 = k_std_array_range_b5e8a0dd_u(t_94, x_80.clone());
t_96 = k_std_array_all_12daa9cd_u(t_93, t_95);
if (t_96) != 0 {
t_97 = Big::S(0i64);
t_98 = k_std_array_range_b5e8a0dd_u(t_97, x_80);
t_99 = k_std_map_empty_e9a3753c();
t_100 = t_99;
t_102 = 0u64;
t_103 = (t_98.len() as u64);
'l_L_104: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_102) >= (t_103)) as u8)) != 0 {
break 'l_L_104;
} else {
}
t_101 = t_98[__nm_ix(t_102)].clone();
t_105 = __nm_bofu((((x_79.len() as u64)) as u128));
if (((__nm_blt(t_101.clone(), Big::S(0i64))) | (__nm_ble(t_105, t_101.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_106 = x_79[__nm_ix(((__nm_btos(t_101.clone())) as u64))].clone();
t_107 = k_strata_substrate_project_match_route_b0e7ff1f_k15b0f83b();
t_108 = k_std_str_starts_with_27c40306_u(x_106.clone(), t_107);
if (t_108) != 0 {
t_109 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_110 = Big::S(1i64);
t_111 = __nm_bofu(((__nm_sblen(&*{x_106.clone()})) as u128));
t_112 = Big::S(1i64);
t_113 = __nm_bsub(t_111, t_112);
t_114 = __nm_bofu(((__nm_sblen(&*{x_106.clone()})) as u128));
if (((__nm_blt(t_110.clone(), Big::S(0i64))) | (((__nm_blt(t_113.clone(), Big::S(0i64))) | (((__nm_blt(t_114.clone(), t_110.clone())) | (__nm_blt(__nm_bsub(t_114.clone(), t_110.clone()), t_113.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_115 = (((__nm_btos(t_110.clone())) as u64)).wrapping_add(((__nm_btos(t_113.clone())) as u64));
if ((((((__nm_sbound(&*{x_106.clone()}, ((__nm_btos(t_110.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_106.clone()}, t_115)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_116 = __nm_sslice(&*{x_106}, ((__nm_btos(t_110)) as u64), ((__nm_btos(t_113)) as u64));
t_117 = __nm_bofu((((x_35.len() as u64)) as u128));
if (((__nm_blt(t_101.clone(), Big::S(0i64))) | (__nm_ble(t_117, t_101.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_118 = x_35[__nm_ix(((__nm_btos(t_101)) as u64))].clone();
r_119 = k_std_map_insert_4382fd7b_u(t_109, t_100, t_116, t_118);
} else {
r_119 = t_100;
}
t_100 = r_119;
t_102 = (t_102).wrapping_add(1u64);
}
x_120 = t_100;
t_124 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_project_match_route_b0e7ff1f_l_121(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_125 = k_std_array_filter_f106dbf4_u(t_124, x_79);
x_126 = __nm_bofu(((({t_125}.len() as u64)) as u128));
{ let __nm_s = t_39.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7ef08ce2::C0 => {
t_127 = Tstd_Tuple3_cb3e466d { f_0: x_126, f_1: t_40, f_2: x_120 };
r_132 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C1(t_127)) };
}
__nm_Tstd_Option_7ef08ce2::C1(__f0) => {
v_128 = __f0.clone();
t_129 = __nm_blt(v_128.f_0, x_126.clone());
if (t_129) != 0 {
t_130 = Tstd_Tuple3_cb3e466d { f_0: x_126, f_1: t_40, f_2: x_120 };
r_131 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C1(t_130)) };
} else {
r_131 = t_39;
}
r_132 = r_131;
}
_ => {
__nm_trap();
}
}
}
r_133 = r_132;
} else {
r_133 = t_39;
}
r_134 = r_133;
} else {
r_134 = t_39;
}
t_39 = r_134;
t_41 = (t_41).wrapping_add(1u64);
}
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7ef08ce2::C0 => {
r_137 = k_strata_substrate_project_match_route_b0e7ff1f_k34c06a74();
}
__nm_Tstd_Option_7ef08ce2::C1(__f0) => {
v_135 = __f0;
t_136 = Tstd_Tuple2_513366cc { f_0: v_135.f_1, f_1: v_135.f_2 };
r_137 = Tstd_Option_c7b2ba11 { v: Arc::new(__nm_Tstd_Option_c7b2ba11::C1(t_136)) };
}
_ => {
__nm_trap();
}
}
}
return r_137;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_l_121(mut a0: Arc<String>) -> u8 {
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: u8 = 0u8;
t_122 = k_strata_substrate_project_match_route_b0e7ff1f_k15b0f83b();
t_123 = k_std_str_starts_with_27c40306_u(a0, t_122);
return ((t_123) ^ (1u8));
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_l_83(mut cp_84: Arc<Vec<Arc<String>>>, mut cp_87: Arc<Vec<Arc<String>>>, mut a0: Big) -> u8 {
let mut t_85: Big = Big::default();
let mut x_86: Arc<String> = Arc::new(String::new());
let mut t_88: Big = Big::default();
let mut x_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: u8 = 0u8;
let mut r_92: u8 = 0u8;
t_85 = __nm_bofu((((cp_84.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_85, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_86 = {cp_84}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_88 = __nm_bofu((((cp_87.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_88, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_89 = {cp_87}[__nm_ix(((__nm_btos(a0)) as u64))].clone();
t_90 = k_strata_substrate_project_match_route_b0e7ff1f_k15b0f83b();
t_91 = k_std_str_starts_with_27c40306_u(x_86.clone(), t_90);
if (t_91) != 0 {
r_92 = 1u8;
} else {
r_92 = __nm_seq(&*{x_86}, &*{x_89});
}
return r_92;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_c7b2ba11 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_4: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u64 = 0u64;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut r_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut r_22: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut x_23: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u64 = 0u64;
let mut t_32: Arc<String> = Arc::new(String::new());
let mut r_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_36: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut t_37: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut t_38: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut x_42: Arc<String> = Arc::new(String::new());
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_46: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_47: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_48: Big = Big::default();
let mut t_49: u64 = 0u64;
let mut t_50: u64 = 0u64;
let mut t_52: Big = Big::default();
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: u8 = 0u8;
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: u64 = 0u64;
let mut t_61: Arc<String> = Arc::new(String::new());
let mut r_62: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut r_65: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut x_66: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: u8 = 0u8;
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: u64 = 0u64;
let mut t_75: Arc<String> = Arc::new(String::new());
let mut r_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_77: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_78: Big = Big::default();
let mut x_79: Big = Big::default();
let mut t_80: u8 = 0u8;
let mut t_91: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut t_92: Big = Big::default();
let mut t_93: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_94: u8 = 0u8;
let mut t_95: Big = Big::default();
let mut t_96: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_97: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_98: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_99: Big = Big::default();
let mut t_100: u64 = 0u64;
let mut t_101: u64 = 0u64;
let mut t_103: Big = Big::default();
let mut x_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: u8 = 0u8;
let mut t_107: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut t_110: Big = Big::default();
let mut t_111: Big = Big::default();
let mut t_112: Big = Big::default();
let mut t_113: u64 = 0u64;
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Big = Big::default();
let mut t_116: Arc<String> = Arc::new(String::new());
let mut r_117: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut x_118: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_122: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_123: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_124: Big = Big::default();
let mut t_125: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut v_126: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut t_127: u8 = 0u8;
let mut t_128: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut r_129: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut r_130: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut r_131: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut r_132: Tstd_Option_7ef08ce2 = Tstd_Option_7ef08ce2::__nm_zero();
let mut v_133: Tstd_Tuple3_cb3e466d = Tstd_Tuple3_cb3e466d::__nm_zero();
let mut t_134: Tstd_Tuple2_513366cc = Tstd_Tuple2_513366cc::__nm_zero();
let mut r_135: Tstd_Option_c7b2ba11 = Tstd_Option_c7b2ba11::__nm_zero();
t_0 = Big::S(0i64);
t_1 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = k_strata_substrate_project_match_route_b0e7ff1f_u_k4d06c59b();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_9, t_5.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_10 = __nm_sbat(&*{a1.clone()}, ((__nm_btos(t_5.clone())) as u64));
t_11 = (((t_10) == (47u8)) as u8);
if (t_11) != 0 {
t_12 = __nm_bsub(t_5.clone(), t_4.f_1.clone());
t_13 = Big::S(0i64);
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
r_19 = t_4.f_0;
} else {
t_15 = __nm_bsub(t_5.clone(), t_4.f_1.clone());
t_16 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
if (((__nm_blt(t_4.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), t_4.f_1.clone())) | (__nm_blt(__nm_bsub(t_16.clone(), t_4.f_1.clone()), t_15.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_17 = (((__nm_btos(t_4.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_15.clone())) as u64));
if ((((((__nm_sbound(&*{a1.clone()}, ((__nm_btos(t_4.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.clone()}, t_17)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_18 = __nm_sslice(&*{a1.clone()}, ((__nm_btos(t_4.f_1)) as u64), ((__nm_btos(t_15)) as u64));
r_19 = { let mut __t = t_4.f_0; let __v = t_18; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
t_20 = Big::S(1i64);
t_21 = __nm_badd(t_5, t_20);
r_22 = Tstd_Tuple2_809a89e4 { f_0: r_19, f_1: t_21 };
} else {
r_22 = Tstd_Tuple2_809a89e4 { f_0: t_4.f_0, f_1: t_4.f_1 };
}
t_4 = r_22;
t_6 = (t_6).wrapping_add(1u64);
}
x_23 = t_4;
t_24 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
t_25 = __nm_bsub(t_24, x_23.f_1.clone());
t_26 = Big::S(0i64);
t_27 = __nm_beq(t_25, t_26);
if (t_27) != 0 {
r_33 = x_23.f_0;
} else {
t_28 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
t_29 = __nm_bsub(t_28, x_23.f_1.clone());
t_30 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
if (((__nm_blt(x_23.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_29.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), x_23.f_1.clone())) | (__nm_blt(__nm_bsub(t_30.clone(), x_23.f_1.clone()), t_29.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_31 = (((__nm_btos(x_23.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_29.clone())) as u64));
if ((((((__nm_sbound(&*{a1.clone()}, ((__nm_btos(x_23.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.clone()}, t_31)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_32 = __nm_sslice(&*{a1}, ((__nm_btos(x_23.f_1)) as u64), ((__nm_btos(t_29)) as u64));
r_33 = { let mut __t = x_23.f_0; let __v = t_32; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
x_34 = r_33;
t_35 = k_std_map_values_24f5f66b(a0.f_9);
t_36 = k_strata_substrate_project_match_route_b0e7ff1f_u_k1101fff6();
t_37 = t_36;
t_39 = 0u64;
t_40 = (t_35.len() as u64);
'l_L_41: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = t_35[__nm_ix(t_39)].clone();
x_42 = t_38.f_1.clone();
t_43 = Big::S(0i64);
t_44 = __nm_bofu(((__nm_sblen(&*{x_42.clone()})) as u128));
t_45 = k_std_array_range_b5e8a0dd_u(t_43, t_44);
t_46 = k_strata_substrate_project_match_route_b0e7ff1f_u_k4d06c59b();
t_47 = t_46;
t_49 = 0u64;
t_50 = (t_45.len() as u64);
'l_L_51: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = t_45[__nm_ix(t_49)].clone();
t_52 = __nm_bofu(((__nm_sblen(&*{x_42.clone()})) as u128));
if (((__nm_blt(t_48.clone(), Big::S(0i64))) | (__nm_ble(t_52, t_48.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_53 = __nm_sbat(&*{x_42.clone()}, ((__nm_btos(t_48.clone())) as u64));
t_54 = (((t_53) == (47u8)) as u8);
if (t_54) != 0 {
t_55 = __nm_bsub(t_48.clone(), t_47.f_1.clone());
t_56 = Big::S(0i64);
t_57 = __nm_beq(t_55, t_56);
if (t_57) != 0 {
r_62 = t_47.f_0;
} else {
t_58 = __nm_bsub(t_48.clone(), t_47.f_1.clone());
t_59 = __nm_bofu(((__nm_sblen(&*{x_42.clone()})) as u128));
if (((__nm_blt(t_47.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_58.clone(), Big::S(0i64))) | (((__nm_blt(t_59.clone(), t_47.f_1.clone())) | (__nm_blt(__nm_bsub(t_59.clone(), t_47.f_1.clone()), t_58.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_60 = (((__nm_btos(t_47.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_58.clone())) as u64));
if ((((((__nm_sbound(&*{x_42.clone()}, ((__nm_btos(t_47.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_42.clone()}, t_60)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_61 = __nm_sslice(&*{x_42.clone()}, ((__nm_btos(t_47.f_1)) as u64), ((__nm_btos(t_58)) as u64));
r_62 = { let mut __t = t_47.f_0; let __v = t_61; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
t_63 = Big::S(1i64);
t_64 = __nm_badd(t_48, t_63);
r_65 = Tstd_Tuple2_809a89e4 { f_0: r_62, f_1: t_64 };
} else {
r_65 = Tstd_Tuple2_809a89e4 { f_0: t_47.f_0, f_1: t_47.f_1 };
}
t_47 = r_65;
t_49 = (t_49).wrapping_add(1u64);
}
x_66 = t_47;
t_67 = __nm_bofu(((__nm_sblen(&*{x_42.clone()})) as u128));
t_68 = __nm_bsub(t_67, x_66.f_1.clone());
t_69 = Big::S(0i64);
t_70 = __nm_beq(t_68, t_69);
if (t_70) != 0 {
r_76 = x_66.f_0;
} else {
t_71 = __nm_bofu(((__nm_sblen(&*{x_42.clone()})) as u128));
t_72 = __nm_bsub(t_71, x_66.f_1.clone());
t_73 = __nm_bofu(((__nm_sblen(&*{x_42.clone()})) as u128));
if (((__nm_blt(x_66.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_72.clone(), Big::S(0i64))) | (((__nm_blt(t_73.clone(), x_66.f_1.clone())) | (__nm_blt(__nm_bsub(t_73.clone(), x_66.f_1.clone()), t_72.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_74 = (((__nm_btos(x_66.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_72.clone())) as u64));
if ((((((__nm_sbound(&*{x_42.clone()}, ((__nm_btos(x_66.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_42.clone()}, t_74)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_75 = __nm_sslice(&*{x_42}, ((__nm_btos(x_66.f_1)) as u64), ((__nm_btos(t_72)) as u64));
r_76 = { let mut __t = x_66.f_0; let __v = t_75; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
x_77 = r_76;
x_78 = __nm_bofu((((x_77.len() as u64)) as u128));
x_79 = __nm_bofu((((x_34.len() as u64)) as u128));
t_80 = __nm_beq(x_78.clone(), x_79);
if (t_80) != 0 {
t_91 = { let __c0 = x_77.clone(); let __c1 = x_34.clone(); (Arc::new(move |_a0: Big| -> u8 { k_strata_substrate_project_match_route_b0e7ff1f_u_l_81(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
t_92 = Big::S(0i64);
t_93 = k_std_array_range_b5e8a0dd_u(t_92, x_78.clone());
t_94 = k_std_array_all_12daa9cd_u(t_91, t_93);
if (t_94) != 0 {
t_95 = Big::S(0i64);
t_96 = k_std_array_range_b5e8a0dd_u(t_95, x_78);
t_97 = k_std_map_empty_e9a3753c();
t_98 = t_97;
t_100 = 0u64;
t_101 = (t_96.len() as u64);
'l_L_102: loop {
__nm_tick("strata.substrate.project.match_route");
if ((((t_100) >= (t_101)) as u8)) != 0 {
break 'l_L_102;
} else {
}
t_99 = t_96[__nm_ix(t_100)].clone();
t_103 = __nm_bofu((((x_77.len() as u64)) as u128));
if (((__nm_blt(t_99.clone(), Big::S(0i64))) | (__nm_ble(t_103, t_99.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_104 = x_77[__nm_ix(((__nm_btos(t_99.clone())) as u64))].clone();
t_105 = k_strata_substrate_project_match_route_b0e7ff1f_u_k5a8bfc12();
t_106 = k_std_str_starts_with_27c40306_u(x_104.clone(), t_105);
if (t_106) != 0 {
t_107 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_108 = Big::S(1i64);
t_109 = __nm_bofu(((__nm_sblen(&*{x_104.clone()})) as u128));
t_110 = Big::S(1i64);
t_111 = __nm_bsub(t_109, t_110);
t_112 = __nm_bofu(((__nm_sblen(&*{x_104.clone()})) as u128));
if (((__nm_blt(t_108.clone(), Big::S(0i64))) | (((__nm_blt(t_111.clone(), Big::S(0i64))) | (((__nm_blt(t_112.clone(), t_108.clone())) | (__nm_blt(__nm_bsub(t_112.clone(), t_108.clone()), t_111.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_113 = (((__nm_btos(t_108.clone())) as u64)).wrapping_add(((__nm_btos(t_111.clone())) as u64));
if ((((((__nm_sbound(&*{x_104.clone()}, ((__nm_btos(t_108.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_104.clone()}, t_113)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_114 = __nm_sslice(&*{x_104}, ((__nm_btos(t_108)) as u64), ((__nm_btos(t_111)) as u64));
t_115 = __nm_bofu((((x_34.len() as u64)) as u128));
if (((__nm_blt(t_99.clone(), Big::S(0i64))) | (__nm_ble(t_115, t_99.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_116 = x_34[__nm_ix(((__nm_btos(t_99)) as u64))].clone();
r_117 = k_std_map_insert_4382fd7b_u(t_107, t_98, t_114, t_116);
} else {
r_117 = t_98;
}
t_98 = r_117;
t_100 = (t_100).wrapping_add(1u64);
}
x_118 = t_98;
t_122 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_project_match_route_b0e7ff1f_u_l_119(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_123 = k_std_array_filter_f106dbf4_u(t_122, x_77);
x_124 = __nm_bofu(((({t_123}.len() as u64)) as u128));
{ let __nm_s = t_37.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7ef08ce2::C0 => {
t_125 = Tstd_Tuple3_cb3e466d { f_0: x_124, f_1: t_38, f_2: x_118 };
r_130 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C1(t_125)) };
}
__nm_Tstd_Option_7ef08ce2::C1(__f0) => {
v_126 = __f0.clone();
t_127 = __nm_blt(v_126.f_0, x_124.clone());
if (t_127) != 0 {
t_128 = Tstd_Tuple3_cb3e466d { f_0: x_124, f_1: t_38, f_2: x_118 };
r_129 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C1(t_128)) };
} else {
r_129 = t_37;
}
r_130 = r_129;
}
_ => {
__nm_trap();
}
}
}
r_131 = r_130;
} else {
r_131 = t_37;
}
r_132 = r_131;
} else {
r_132 = t_37;
}
t_37 = r_132;
t_39 = (t_39).wrapping_add(1u64);
}
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7ef08ce2::C0 => {
r_135 = k_strata_substrate_project_match_route_b0e7ff1f_u_kcc0be9e6();
}
__nm_Tstd_Option_7ef08ce2::C1(__f0) => {
v_133 = __f0;
t_134 = Tstd_Tuple2_513366cc { f_0: v_133.f_1, f_1: v_133.f_2 };
r_135 = Tstd_Option_c7b2ba11 { v: Arc::new(__nm_Tstd_Option_c7b2ba11::C1(t_134)) };
}
_ => {
__nm_trap();
}
}
}
return r_135;
}

fn k_strata_substrate_project_match_route_b0e7ff1f_u_k1101fff6__nm_init() -> Tstd_Option_7ef08ce2 {
return Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C0) };
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_k1101fff6() -> Tstd_Option_7ef08ce2 { __nm_konst(16057946471072865974u64, "k_strata_substrate_project_match_route_b0e7ff1f_u_k1101fff6", k_strata_substrate_project_match_route_b0e7ff1f_u_k1101fff6__nm_init) }

fn k_strata_substrate_project_match_route_b0e7ff1f_u_k4d06c59b__nm_init() -> Tstd_Tuple2_809a89e4 {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = Big::S(0i64);
return Tstd_Tuple2_809a89e4 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_k4d06c59b() -> Tstd_Tuple2_809a89e4 { __nm_konst(7366492423604248031u64, "k_strata_substrate_project_match_route_b0e7ff1f_u_k4d06c59b", k_strata_substrate_project_match_route_b0e7ff1f_u_k4d06c59b__nm_init) }

fn k_strata_substrate_project_match_route_b0e7ff1f_u_k5a8bfc12__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_k5a8bfc12() -> Arc<String> { __nm_konst(13205297364630019255u64, "k_strata_substrate_project_match_route_b0e7ff1f_u_k5a8bfc12", k_strata_substrate_project_match_route_b0e7ff1f_u_k5a8bfc12__nm_init) }

fn k_strata_substrate_project_match_route_b0e7ff1f_u_kcc0be9e6__nm_init() -> Tstd_Option_c7b2ba11 {
return Tstd_Option_c7b2ba11 { v: Arc::new(__nm_Tstd_Option_c7b2ba11::C0) };
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_kcc0be9e6() -> Tstd_Option_c7b2ba11 { __nm_konst(5857716322190496314u64, "k_strata_substrate_project_match_route_b0e7ff1f_u_kcc0be9e6", k_strata_substrate_project_match_route_b0e7ff1f_u_kcc0be9e6__nm_init) }

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_l_119(mut a0: Arc<String>) -> u8 {
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: u8 = 0u8;
t_120 = k_strata_substrate_project_match_route_b0e7ff1f_u_k5a8bfc12();
t_121 = k_std_str_starts_with_27c40306_u(a0, t_120);
return ((t_121) ^ (1u8));
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_l_81(mut cp_82: Arc<Vec<Arc<String>>>, mut cp_85: Arc<Vec<Arc<String>>>, mut a0: Big) -> u8 {
let mut t_83: Big = Big::default();
let mut x_84: Arc<String> = Arc::new(String::new());
let mut t_86: Big = Big::default();
let mut x_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: u8 = 0u8;
let mut r_90: u8 = 0u8;
t_83 = __nm_bofu((((cp_82.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_83, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_84 = {cp_82}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_86 = __nm_bofu((((cp_85.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_86, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_87 = {cp_85}[__nm_ix(((__nm_btos(a0)) as u64))].clone();
t_88 = k_strata_substrate_project_match_route_b0e7ff1f_u_k5a8bfc12();
t_89 = k_std_str_starts_with_27c40306_u(x_84.clone(), t_88);
if (t_89) != 0 {
r_90 = 1u8;
} else {
r_90 = __nm_seq(&*{x_84}, &*{x_87});
}
return r_90;
}

pub fn k_strata_substrate_project_name_for_reader_b941e297(mut a0: Arc<String>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>>> {
return { let __c0 = a0; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>> { k_strata_substrate_project_name_for_reader_b941e297_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>>>) };
}

fn k_strata_substrate_project_name_for_reader_b941e297_k472b1b72__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_k472b1b72() -> Arc<String> { __nm_konst(16775320796312119701u64, "k_strata_substrate_project_name_for_reader_b941e297_k472b1b72", k_strata_substrate_project_name_for_reader_b941e297_k472b1b72__nm_init) }

fn k_strata_substrate_project_name_for_reader_b941e297_k62d8e832__nm_init() -> Arc<String> {
return Arc::new(String::from("everyone"));
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_k62d8e832() -> Arc<String> { __nm_konst(1120366134917985408u64, "k_strata_substrate_project_name_for_reader_b941e297_k62d8e832", k_strata_substrate_project_name_for_reader_b941e297_k62d8e832__nm_init) }

fn k_strata_substrate_project_name_for_reader_b941e297_ka7f13bfa__nm_init() -> Arc<String> {
return Arc::new(String::from("nobody"));
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_ka7f13bfa() -> Arc<String> { __nm_konst(7446897355621156748u64, "k_strata_substrate_project_name_for_reader_b941e297_ka7f13bfa", k_strata_substrate_project_name_for_reader_b941e297_ka7f13bfa__nm_init) }

fn k_strata_substrate_project_name_for_reader_b941e297_kc4f7a43a__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_kc4f7a43a() -> Tstd_Option_ac72a09a { __nm_konst(758488950608361675u64, "k_strata_substrate_project_name_for_reader_b941e297_kc4f7a43a", k_strata_substrate_project_name_for_reader_b941e297_kc4f7a43a__nm_init) }

pub fn k_strata_substrate_project_name_for_reader_b941e297_l_0(mut cp_24: Arc<String>, mut a0: u8) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>> {
return { let __c0 = cp_24; let __c1 = a0; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a> { k_strata_substrate_project_name_for_reader_b941e297_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>>) };
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_l_1(mut cp_22: Arc<String>, mut cp_23: u8, mut a0: u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; let __c1 = cp_22; let __c2 = cp_23; (Arc::new(move |_a0: Tstd_Option_ac72a09a| -> Tstd_Option_ac72a09a { k_strata_substrate_project_name_for_reader_b941e297_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_l_2(mut cp_3: u8, mut cp_4: Arc<String>, mut cp_9: u8, mut a0: Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a {
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: u8 = 0u8;
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
let mut x_13: u8 = 0u8;
let mut v_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut r_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
if (cp_3) != 0 {
r_12 = 1u8;
} else {
t_5 = k_strata_substrate_project_name_for_reader_b941e297_k62d8e832();
t_6 = __nm_seq(&*{cp_4.clone()}, &*{t_5});
if (t_6) != 0 {
r_11 = 1u8;
} else {
t_7 = k_strata_substrate_project_name_for_reader_b941e297_ka7f13bfa();
t_8 = __nm_seq(&*{cp_4}, &*{t_7});
if (t_8) != 0 {
r_10 = 0u8;
} else {
r_10 = cp_9;
}
r_11 = r_10;
}
r_12 = r_11;
}
x_13 = r_12;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_21 = k_strata_substrate_project_name_for_reader_b941e297_kc4f7a43a();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_14 = __f0;
t_15 = k_std_str_trim_f3b21b62(v_14.clone());
t_16 = k_strata_substrate_project_name_for_reader_b941e297_k472b1b72();
t_17 = __nm_seq(&*{t_15}, &*{t_16});
t_18 = ((t_17) ^ (1u8));
t_19 = ((x_13) & (t_18));
if (t_19) != 0 {
r_20 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_14)) };
} else {
r_20 = k_strata_substrate_project_name_for_reader_b941e297_kc4f7a43a();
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

pub fn k_strata_substrate_project_name_for_reader_b941e297_u(mut a0: Arc<String>, mut a1: u8, mut a2: u8, mut a3: Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut x_7: u8 = 0u8;
let mut v_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
if (a2) != 0 {
r_6 = 1u8;
} else {
t_0 = k_strata_substrate_project_name_for_reader_b941e297_u_k415aeaaf();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
r_5 = 1u8;
} else {
t_2 = k_strata_substrate_project_name_for_reader_b941e297_u_k3c7ccddb();
t_3 = __nm_seq(&*{a0}, &*{t_2});
if (t_3) != 0 {
r_4 = 0u8;
} else {
r_4 = a1;
}
r_5 = r_4;
}
r_6 = r_5;
}
x_7 = r_6;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_15 = k_strata_substrate_project_name_for_reader_b941e297_u_k7c42169c();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_8 = __f0;
t_9 = k_std_str_trim_f3b21b62(v_8.clone());
t_10 = k_strata_substrate_project_name_for_reader_b941e297_u_kdfdd83ee();
t_11 = __nm_seq(&*{t_9}, &*{t_10});
t_12 = ((t_11) ^ (1u8));
t_13 = ((x_7) & (t_12));
if (t_13) != 0 {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_8)) };
} else {
r_14 = k_strata_substrate_project_name_for_reader_b941e297_u_k7c42169c();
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

fn k_strata_substrate_project_name_for_reader_b941e297_u_k3c7ccddb__nm_init() -> Arc<String> {
return Arc::new(String::from("nobody"));
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_u_k3c7ccddb() -> Arc<String> { __nm_konst(13683096056283437820u64, "k_strata_substrate_project_name_for_reader_b941e297_u_k3c7ccddb", k_strata_substrate_project_name_for_reader_b941e297_u_k3c7ccddb__nm_init) }

fn k_strata_substrate_project_name_for_reader_b941e297_u_k415aeaaf__nm_init() -> Arc<String> {
return Arc::new(String::from("everyone"));
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_u_k415aeaaf() -> Arc<String> { __nm_konst(4974929974464552721u64, "k_strata_substrate_project_name_for_reader_b941e297_u_k415aeaaf", k_strata_substrate_project_name_for_reader_b941e297_u_k415aeaaf__nm_init) }

fn k_strata_substrate_project_name_for_reader_b941e297_u_k7c42169c__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_u_k7c42169c() -> Tstd_Option_ac72a09a { __nm_konst(14800102297890446627u64, "k_strata_substrate_project_name_for_reader_b941e297_u_k7c42169c", k_strata_substrate_project_name_for_reader_b941e297_u_k7c42169c__nm_init) }

fn k_strata_substrate_project_name_for_reader_b941e297_u_kdfdd83ee__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_u_kdfdd83ee() -> Arc<String> { __nm_konst(15177397875491371081u64, "k_strata_substrate_project_name_for_reader_b941e297_u_kdfdd83ee", k_strata_substrate_project_name_for_reader_b941e297_u_kdfdd83ee__nm_init) }

pub fn k_strata_substrate_project_principal_value_ae0dec38(mut a0: Tstrata_types_Principal) -> Tstrata_types_Value {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_1 = k_strata_substrate_project_principal_value_ae0dec38_kcf5704a4();
}
__nm_Tstrata_types_Principal::C1 => {
r_1 = k_strata_substrate_project_principal_value_ae0dec38_kcf5704a4();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0;
r_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_0.f_0)) };
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_substrate_project_principal_value_ae0dec38_kcf5704a4__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_substrate_project_principal_value_ae0dec38_kcf5704a4() -> Tstrata_types_Value { __nm_konst(9166812888232179895u64, "k_strata_substrate_project_principal_value_ae0dec38_kcf5704a4", k_strata_substrate_project_principal_value_ae0dec38_kcf5704a4__nm_init) }

pub fn k_strata_substrate_project_resolved_settin_45e048f0(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0> { k_strata_substrate_project_resolved_settin_45e048f0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0>>) };
}

pub fn k_strata_substrate_project_resolved_settin_45e048f0_l_0(mut cp_17: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0> {
return { let __c0 = cp_17; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_ViewDef| -> Tstd_Map_b87f8db0 { k_strata_substrate_project_resolved_settin_45e048f0_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0>) };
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
let mut v_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_16: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f4719800::C0(__f0) => {
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
r_16 = k_std_map_insert_7d5c74c7_u(t_14, t_5, t_6, v_13.f_1);
}
__nm_Tstrata_types_Result_f4719800::C1(__f0) => {
v_15 = __f0;
r_16 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_16;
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
let mut v_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_12: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f4719800::C0(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
r_12 = k_std_map_insert_7d5c74c7_u(t_10, t_3, t_4, v_9.f_1);
}
__nm_Tstrata_types_Result_f4719800::C1(__f0) => {
v_11 = __f0;
r_12 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_12;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_substrate_project_section_request_ae024f83(mut a0: Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>> { k_strata_substrate_project_section_request_ae024f83_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>>>) };
}

fn k_strata_substrate_project_section_request_ae024f83_k08062724__nm_init() -> Tstd_Option_05b8896e {
return Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_k08062724() -> Tstd_Option_05b8896e { __nm_konst(9653083629969710943u64, "k_strata_substrate_project_section_request_ae024f83_k08062724", k_strata_substrate_project_section_request_ae024f83_k08062724__nm_init) }

fn k_strata_substrate_project_section_request_ae024f83_k4aa79bf9__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_k4aa79bf9() -> Tstd_Option_e029f5cd { __nm_konst(13782179715894909494u64, "k_strata_substrate_project_section_request_ae024f83_k4aa79bf9", k_strata_substrate_project_section_request_ae024f83_k4aa79bf9__nm_init) }

pub fn k_strata_substrate_project_section_request_ae024f83_l_0(mut cp_22: Tstrata_types_ViewSection, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>> {
return { let __c0 = cp_22; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>> { k_strata_substrate_project_section_request_ae024f83_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_1(mut cp_20: Tstrata_types_ViewSection, mut cp_21: Tstd_Map_f7883c28, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>> {
return { let __c0 = cp_20; let __c1 = cp_21; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_0a5a8fca| -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>> { k_strata_substrate_project_section_request_ae024f83_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_2(mut cp_17: Tstrata_types_ViewSection, mut cp_18: Tstd_Map_f7883c28, mut cp_19: Tstd_Map_f7883c28, mut a0: Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = cp_19; let __c3 = a0; (Arc::new(move |_a0: Tstd_Map_b87f8db0| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest> { k_strata_substrate_project_section_request_ae024f83_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_3(mut cp_13: Tstrata_types_ViewSection, mut cp_14: Tstd_Map_f7883c28, mut cp_15: Tstd_Map_f7883c28, mut cp_16: Tstd_Map_0a5a8fca, mut a0: Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest> {
return { let __c0 = cp_13; let __c1 = cp_14; let __c2 = cp_15; let __c3 = cp_16; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_ReadRequest { k_strata_substrate_project_section_request_ae024f83_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_4(mut cp_5: Tstrata_types_ViewSection, mut cp_6: Tstd_Map_f7883c28, mut cp_7: Tstd_Map_f7883c28, mut cp_8: Tstd_Map_0a5a8fca, mut cp_9: Tstd_Map_b87f8db0, mut a0: Tstrata_types_Value) -> Tstrata_types_ReadRequest {
let mut t_10: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_11: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_12: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
t_10 = k_strata_substrate_project_argument_values_d08af4eb_u(cp_5.f_1, cp_6, cp_7, cp_8, cp_9, a0);
t_11 = k_strata_substrate_project_section_request_ae024f83_k4aa79bf9();
t_12 = k_strata_substrate_project_section_request_ae024f83_k08062724();
return Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C0(cp_5.f_0, t_10, t_11, t_12)) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_u(mut a0: Tstrata_types_ViewSection, mut a1: Tstd_Map_f7883c28, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_0a5a8fca, mut a4: Tstd_Map_b87f8db0, mut a5: Tstrata_types_Value) -> Tstrata_types_ReadRequest {
let mut t_0: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_1: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_2: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
t_0 = k_strata_substrate_project_argument_values_d08af4eb_u(a0.f_1, a1, a2, a3, a4, a5);
t_1 = k_strata_substrate_project_section_request_ae024f83_u_k21411528();
t_2 = k_strata_substrate_project_section_request_ae024f83_u_k90d24ceb();
return Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C0(a0.f_0, t_0, t_1, t_2)) };
}

fn k_strata_substrate_project_section_request_ae024f83_u_k21411528__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_u_k21411528() -> Tstd_Option_e029f5cd { __nm_konst(13571997637702292621u64, "k_strata_substrate_project_section_request_ae024f83_u_k21411528", k_strata_substrate_project_section_request_ae024f83_u_k21411528__nm_init) }

fn k_strata_substrate_project_section_request_ae024f83_u_k90d24ceb__nm_init() -> Tstd_Option_05b8896e {
return Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_u_k90d24ceb() -> Tstd_Option_05b8896e { __nm_konst(7849525985848450655u64, "k_strata_substrate_project_section_request_ae024f83_u_k90d24ceb", k_strata_substrate_project_section_request_ae024f83_u_k90d24ceb__nm_init) }

pub fn k_strata_substrate_project_section_request_aebf8a48(mut a0: Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>> { k_strata_substrate_project_section_request_aebf8a48_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>>>) };
}

fn k_strata_substrate_project_section_request_aebf8a48_kca1da69f__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_substrate_project_section_request_aebf8a48_kca1da69f() -> Tstrata_types_Value { __nm_konst(922075630477864512u64, "k_strata_substrate_project_section_request_aebf8a48_kca1da69f", k_strata_substrate_project_section_request_aebf8a48_kca1da69f__nm_init) }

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
t_7 = k_strata_substrate_project_section_request_aebf8a48_kca1da69f();
return k_strata_substrate_project_section_request_ae024f83_u(cp_3, cp_4, cp_5, a0, t_6, t_7);
}

pub fn k_strata_substrate_project_section_request_aebf8a48_u(mut a0: Tstrata_types_ViewSection, mut a1: Tstd_Map_f7883c28, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest {
let mut t_0: Tstd_Map_b87f8db0 = Tstd_Map_b87f8db0::__nm_zero();
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = k_std_map_empty_19180c08();
t_1 = k_strata_substrate_project_section_request_aebf8a48_u_k7deadd73();
return k_strata_substrate_project_section_request_ae024f83_u(a0, a1, a2, a3, t_0, t_1);
}

fn k_strata_substrate_project_section_request_aebf8a48_u_k7deadd73__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_substrate_project_section_request_aebf8a48_u_k7deadd73() -> Tstrata_types_Value { __nm_konst(8228028425704380821u64, "k_strata_substrate_project_section_request_aebf8a48_u_k7deadd73", k_strata_substrate_project_section_request_aebf8a48_u_k7deadd73__nm_init) }

pub fn k_strata_substrate_project_select_fields_ac3a2d80(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstd_Set_9f8c6afd) -> Tstrata_types_Record> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Set_9f8c6afd| -> Tstrata_types_Record { k_strata_substrate_project_select_fields_ac3a2d80_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_9f8c6afd) -> Tstrata_types_Record>) };
}

pub fn k_strata_substrate_project_select_fields_ac3a2d80_l_0(mut cp_1: Tstrata_types_Record, mut a0: Tstd_Set_9f8c6afd) -> Tstrata_types_Record {
let mut t_2: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_3: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_4: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_5: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_12: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_13: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_2 = k_std_map_entries_53c3aff2(cp_1.f_6);
t_3 = k_std_map_empty_4af37d18();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.substrate.project.select_fields");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_10 = k_std_set_has_f402d93c_u(t_9, a0.clone(), t_5.f_0.clone());
if (t_10) != 0 {
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_12 = k_std_map_insert_a112722b_u(t_11, t_4, t_5.f_0, t_5.f_1);
} else {
r_12 = t_4;
}
t_4 = r_12;
t_6 = (t_6).wrapping_add(1u64);
}
x_13 = t_4;
return Tstrata_types_Record { f_0: cp_1.f_0, f_1: cp_1.f_1, f_2: cp_1.f_2, f_3: cp_1.f_3, f_4: cp_1.f_4, f_5: cp_1.f_5, f_6: x_13 };
}

pub fn k_strata_substrate_project_select_fields_ac3a2d80_u(mut a0: Tstrata_types_Record, mut a1: Tstd_Set_9f8c6afd) -> Tstrata_types_Record {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_2: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_3: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_8: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_10: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_11: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_std_map_entries_53c3aff2(a0.f_6);
t_1 = k_std_map_empty_4af37d18();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.project.select_fields");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = k_std_set_has_f402d93c_u(t_7, a1.clone(), t_3.f_0.clone());
if (t_8) != 0 {
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_10 = k_std_map_insert_a112722b_u(t_9, t_2, t_3.f_0, t_3.f_1);
} else {
r_10 = t_2;
}
t_2 = r_10;
t_4 = (t_4).wrapping_add(1u64);
}
x_11 = t_2;
return Tstrata_types_Record { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: x_11 };
}

pub fn k_strata_substrate_project_title_field_ec951105(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_15e9a4e0| -> Tstd_Option_e67dac91 { k_strata_substrate_project_title_field_ec951105_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91>) };
}

fn k_strata_substrate_project_title_field_ec951105_k70662c7c__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_substrate_project_title_field_ec951105_k70662c7c() -> Arc<String> { __nm_konst(2117469299017955741u64, "k_strata_substrate_project_title_field_ec951105_k70662c7c", k_strata_substrate_project_title_field_ec951105_k70662c7c__nm_init) }

fn k_strata_substrate_project_title_field_ec951105_k8c89827c__nm_init() -> Tstd_Option_e67dac91 {
return Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}

pub fn k_strata_substrate_project_title_field_ec951105_k8c89827c() -> Tstd_Option_e67dac91 { __nm_konst(3532964927893314065u64, "k_strata_substrate_project_title_field_ec951105_k8c89827c", k_strata_substrate_project_title_field_ec951105_k8c89827c__nm_init) }

fn k_strata_substrate_project_title_field_ec951105_kac17fc9f__nm_init() -> Arc<String> {
return Arc::new(String::from("title"));
}

pub fn k_strata_substrate_project_title_field_ec951105_kac17fc9f() -> Arc<String> { __nm_konst(14858703274876469111u64, "k_strata_substrate_project_title_field_ec951105_kac17fc9f", k_strata_substrate_project_title_field_ec951105_kac17fc9f__nm_init) }

fn k_strata_substrate_project_title_field_ec951105_kcabb9aad__nm_init() -> Tstd_Option_0e9265c3 {
return Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}

pub fn k_strata_substrate_project_title_field_ec951105_kcabb9aad() -> Tstd_Option_0e9265c3 { __nm_konst(1209140749921065798u64, "k_strata_substrate_project_title_field_ec951105_kcabb9aad", k_strata_substrate_project_title_field_ec951105_kcabb9aad__nm_init) }

pub fn k_strata_substrate_project_title_field_ec951105_l_0(mut cp_1: Tstrata_types_ObjectTypeDef, mut a0: Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91 {
let mut x_2: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_5: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_6: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_12: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_14: u64 = 0u64;
let mut v_15: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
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
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_35: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_36: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_37: u64 = 0u64;
let mut v_38: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut r_45: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_46: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_47: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut x_48: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_49: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_50: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_51: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_52: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_58: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_60: u64 = 0u64;
let mut v_61: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut r_64: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_65: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_66: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut x_67: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_68: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_69: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_70: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_71: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_72: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_73: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_74: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_75: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_77: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_78: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_79: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_80: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut r_81: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut r_82: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
x_2 = cp_1.f_2;
t_3 = k_std_map_values_e3472a93(x_2.clone());
t_4 = k_strata_substrate_project_title_field_ec951105_kcabb9aad();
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
{ let __nm_s = t_6.f_2.clone();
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
t_17 = ((t_6.f_3.clone()) & (r_16));
t_18 = t_6.f_0.f_0.clone();
t_19 = k_strata_substrate_project_title_field_ec951105_kac17fc9f();
t_20 = __nm_seq(&*{t_18}, &*{t_19});
t_21 = ((t_17) & (t_20));
if (t_21) != 0 {
r_22 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_6)) };
} else {
r_22 = k_strata_substrate_project_title_field_ec951105_kcabb9aad();
}
r_24 = r_22;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_23 = __f0.clone();
r_24 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_24;
t_7 = (t_7).wrapping_add(1u64);
}
x_25 = t_5;
t_26 = k_std_map_values_e3472a93(x_2.clone());
t_27 = k_strata_substrate_project_title_field_ec951105_kcabb9aad();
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
{ let __nm_s = t_29.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_39 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_39 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_39 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_39 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_39 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_35 = __f0.clone();
r_39 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_39 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_39 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_40 = ((t_29.f_3.clone()) & (r_39));
t_41 = t_29.f_0.f_0.clone();
t_42 = k_strata_substrate_project_title_field_ec951105_k70662c7c();
t_43 = __nm_seq(&*{t_41}, &*{t_42});
t_44 = ((t_40) & (t_43));
if (t_44) != 0 {
r_45 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_29)) };
} else {
r_45 = k_strata_substrate_project_title_field_ec951105_kcabb9aad();
}
r_47 = r_45;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_46 = __f0.clone();
r_47 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_47;
t_30 = (t_30).wrapping_add(1u64);
}
x_48 = t_28;
t_49 = k_std_map_values_e3472a93(x_2.clone());
t_50 = k_strata_substrate_project_title_field_ec951105_kcabb9aad();
t_51 = t_50;
t_53 = 0u64;
t_54 = (t_49.len() as u64);
'l_L_55: loop {
__nm_tick("strata.substrate.project.title_field");
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = t_49[__nm_ix(t_53)].clone();
{ let __nm_s = t_51.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
{ let __nm_s = t_52.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_62 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_58 = __f0.clone();
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
v_61 = __f2.clone();
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_62 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_63 = ((t_52.f_3.clone()) & (r_62));
if (t_63) != 0 {
r_64 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_52)) };
} else {
r_64 = k_strata_substrate_project_title_field_ec951105_kcabb9aad();
}
r_66 = r_64;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_65 = __f0.clone();
r_66 = t_51;
}
_ => {
__nm_trap();
}
}
}
t_51 = r_66;
t_53 = (t_53).wrapping_add(1u64);
}
x_67 = t_51;
{ let __nm_s = x_25.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
{ let __nm_s = x_48.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_69 = x_67;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_68 = __f0.clone();
r_69 = x_48;
}
_ => {
__nm_trap();
}
}
}
r_71 = r_69;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_70 = __f0.clone();
r_71 = x_25;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_73 = k_strata_substrate_project_title_field_ec951105_k8c89827c();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_72 = __f0;
r_73 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_72.f_0)) };
}
_ => {
__nm_trap();
}
}
}
x_74 = r_73;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_15e9a4e0::C0 => {
r_82 = x_74;
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
v_75 = __f0;
{ let __nm_s = v_75.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_81 = x_74;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_76 = __f0;
t_77 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_78 = k_std_map_get_57f6cd71_u(t_77, x_2, v_76);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_80 = x_74;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_79 = __f0;
r_80 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_79.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_81 = r_80;
}
_ => {
__nm_trap();
}
}
}
r_82 = r_81;
}
_ => {
__nm_trap();
}
}
}
return r_82;
}

pub fn k_strata_substrate_project_title_field_ec951105_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91 {
let mut x_0: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_3: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_10: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_12: u64 = 0u64;
let mut v_13: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut r_20: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_21: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_22: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut x_23: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_25: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_26: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_27: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_33: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_35: u64 = 0u64;
let mut v_36: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut r_43: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_44: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_45: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut x_46: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_48: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_49: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_50: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_56: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_57: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_58: u64 = 0u64;
let mut v_59: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_60: u8 = 0u8;
let mut t_61: u8 = 0u8;
let mut r_62: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_63: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_64: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut x_65: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_66: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_67: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_68: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_69: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_70: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_71: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_72: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_73: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut v_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_76: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_77: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_78: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut r_79: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut r_80: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
x_0 = a0.f_2;
t_1 = k_std_map_values_e3472a93(x_0.clone());
t_2 = k_strata_substrate_project_title_field_ec951105_u_k22cc0590();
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
{ let __nm_s = t_4.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_14 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_14 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_14 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_14 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_14 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_10 = __f0.clone();
r_14 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
r_14 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_15 = ((t_4.f_3.clone()) & (r_14));
t_16 = t_4.f_0.f_0.clone();
t_17 = k_strata_substrate_project_title_field_ec951105_u_k2b12bf44();
t_18 = __nm_seq(&*{t_16}, &*{t_17});
t_19 = ((t_15) & (t_18));
if (t_19) != 0 {
r_20 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_4)) };
} else {
r_20 = k_strata_substrate_project_title_field_ec951105_u_k22cc0590();
}
r_22 = r_20;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_21 = __f0.clone();
r_22 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_22;
t_5 = (t_5).wrapping_add(1u64);
}
x_23 = t_3;
t_24 = k_std_map_values_e3472a93(x_0.clone());
t_25 = k_strata_substrate_project_title_field_ec951105_u_k22cc0590();
t_26 = t_25;
t_28 = 0u64;
t_29 = (t_24.len() as u64);
'l_L_30: loop {
__nm_tick("strata.substrate.project.title_field");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_24[__nm_ix(t_28)].clone();
{ let __nm_s = t_26.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
{ let __nm_s = t_27.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_37 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_33 = __f0.clone();
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_37 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_38 = ((t_27.f_3.clone()) & (r_37));
t_39 = t_27.f_0.f_0.clone();
t_40 = k_strata_substrate_project_title_field_ec951105_u_k6bc6a4cc();
t_41 = __nm_seq(&*{t_39}, &*{t_40});
t_42 = ((t_38) & (t_41));
if (t_42) != 0 {
r_43 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_27)) };
} else {
r_43 = k_strata_substrate_project_title_field_ec951105_u_k22cc0590();
}
r_45 = r_43;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_44 = __f0.clone();
r_45 = t_26;
}
_ => {
__nm_trap();
}
}
}
t_26 = r_45;
t_28 = (t_28).wrapping_add(1u64);
}
x_46 = t_26;
t_47 = k_std_map_values_e3472a93(x_0.clone());
t_48 = k_strata_substrate_project_title_field_ec951105_u_k22cc0590();
t_49 = t_48;
t_51 = 0u64;
t_52 = (t_47.len() as u64);
'l_L_53: loop {
__nm_tick("strata.substrate.project.title_field");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = t_47[__nm_ix(t_51)].clone();
{ let __nm_s = t_49.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
{ let __nm_s = t_50.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_60 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_60 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_60 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_60 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_60 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_56 = __f0.clone();
r_60 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
v_59 = __f2.clone();
r_60 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_60 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_61 = ((t_50.f_3.clone()) & (r_60));
if (t_61) != 0 {
r_62 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_50)) };
} else {
r_62 = k_strata_substrate_project_title_field_ec951105_u_k22cc0590();
}
r_64 = r_62;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_63 = __f0.clone();
r_64 = t_49;
}
_ => {
__nm_trap();
}
}
}
t_49 = r_64;
t_51 = (t_51).wrapping_add(1u64);
}
x_65 = t_49;
{ let __nm_s = x_23.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
{ let __nm_s = x_46.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_67 = x_65;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_66 = __f0.clone();
r_67 = x_46;
}
_ => {
__nm_trap();
}
}
}
r_69 = r_67;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_68 = __f0.clone();
r_69 = x_23;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_71 = k_strata_substrate_project_title_field_ec951105_u_k2a1c65db();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_70 = __f0;
r_71 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_70.f_0)) };
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_15e9a4e0::C0 => {
r_80 = x_72;
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
v_73 = __f0;
{ let __nm_s = v_73.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_79 = x_72;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_74 = __f0;
t_75 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_76 = k_std_map_get_57f6cd71_u(t_75, x_0, v_74);
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_78 = x_72;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_77 = __f0;
r_78 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_77.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_79 = r_78;
}
_ => {
__nm_trap();
}
}
}
r_80 = r_79;
}
_ => {
__nm_trap();
}
}
}
return r_80;
}

fn k_strata_substrate_project_title_field_ec951105_u_k22cc0590__nm_init() -> Tstd_Option_0e9265c3 {
return Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}

pub fn k_strata_substrate_project_title_field_ec951105_u_k22cc0590() -> Tstd_Option_0e9265c3 { __nm_konst(1873711475028034004u64, "k_strata_substrate_project_title_field_ec951105_u_k22cc0590", k_strata_substrate_project_title_field_ec951105_u_k22cc0590__nm_init) }

fn k_strata_substrate_project_title_field_ec951105_u_k2a1c65db__nm_init() -> Tstd_Option_e67dac91 {
return Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}

pub fn k_strata_substrate_project_title_field_ec951105_u_k2a1c65db() -> Tstd_Option_e67dac91 { __nm_konst(3049716930804315348u64, "k_strata_substrate_project_title_field_ec951105_u_k2a1c65db", k_strata_substrate_project_title_field_ec951105_u_k2a1c65db__nm_init) }

fn k_strata_substrate_project_title_field_ec951105_u_k2b12bf44__nm_init() -> Arc<String> {
return Arc::new(String::from("title"));
}

pub fn k_strata_substrate_project_title_field_ec951105_u_k2b12bf44() -> Arc<String> { __nm_konst(3387361459626695918u64, "k_strata_substrate_project_title_field_ec951105_u_k2b12bf44", k_strata_substrate_project_title_field_ec951105_u_k2b12bf44__nm_init) }

fn k_strata_substrate_project_title_field_ec951105_u_k6bc6a4cc__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_substrate_project_title_field_ec951105_u_k6bc6a4cc() -> Arc<String> { __nm_konst(12729427893442187354u64, "k_strata_substrate_project_title_field_ec951105_u_k6bc6a4cc", k_strata_substrate_project_title_field_ec951105_u_k6bc6a4cc__nm_init) }

pub fn k_strata_substrate_project_title_of_3634e7d3(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_15e9a4e0| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a> { k_strata_substrate_project_title_of_3634e7d3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a>>) };
}

fn k_strata_substrate_project_title_of_3634e7d3_k215c763d__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_project_title_of_3634e7d3_k215c763d() -> Tstd_Option_ac72a09a { __nm_konst(9343761257695783141u64, "k_strata_substrate_project_title_of_3634e7d3_k215c763d", k_strata_substrate_project_title_of_3634e7d3_k215c763d__nm_init) }

fn k_strata_substrate_project_title_of_3634e7d3_k24bc5d6f__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_project_title_of_3634e7d3_k24bc5d6f() -> Arc<String> { __nm_konst(3843644478499253382u64, "k_strata_substrate_project_title_of_3634e7d3_k24bc5d6f", k_strata_substrate_project_title_of_3634e7d3_k24bc5d6f__nm_init) }

pub fn k_strata_substrate_project_title_of_3634e7d3_l_0(mut cp_20: Tstrata_types_ObjectTypeDef, mut a0: Tstd_Option_15e9a4e0) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a> {
return { let __c0 = cp_20; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Option_ac72a09a { k_strata_substrate_project_title_of_3634e7d3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_substrate_project_title_of_3634e7d3_l_1(mut cp_2: Tstrata_types_ObjectTypeDef, mut cp_3: Tstd_Option_15e9a4e0, mut a0: Tstrata_types_Record) -> Tstd_Option_ac72a09a {
let mut t_4: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_7: u8 = 0u8;
let mut v_8: i64 = 0i64;
let mut v_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_15: i64 = 0i64;
let mut v_16: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_17: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_18: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_4 = k_strata_substrate_project_title_field_ec951105_u(cp_2, cp_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_19 = k_strata_substrate_project_title_of_3634e7d3_k215c763d();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_5 = __f0;
x_6 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, v_5);
{ let __nm_s = x_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_18 = k_strata_substrate_project_title_of_3634e7d3_k215c763d();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_7 = __f0;
r_18 = k_strata_substrate_project_title_of_3634e7d3_k215c763d();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_8 = __f0;
r_18 = k_strata_substrate_project_title_of_3634e7d3_k215c763d();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_9 = __f0;
t_10 = k_std_str_trim_f3b21b62(v_9.clone());
t_11 = k_strata_substrate_project_title_of_3634e7d3_k24bc5d6f();
t_12 = __nm_seq(&*{t_10}, &*{t_11});
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_9)) };
} else {
r_14 = k_strata_substrate_project_title_of_3634e7d3_k215c763d();
}
r_18 = r_14;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_15 = __f0;
r_18 = k_strata_substrate_project_title_of_3634e7d3_k215c763d();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_16 = __f0;
r_18 = k_strata_substrate_project_title_of_3634e7d3_k215c763d();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_17 = __f0;
r_18 = k_strata_substrate_project_title_of_3634e7d3_k215c763d();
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
return r_19;
}

pub fn k_strata_substrate_project_title_of_3634e7d3_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstd_Option_15e9a4e0, mut a2: Tstrata_types_Record) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_3: u8 = 0u8;
let mut v_4: i64 = 0i64;
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: i64 = 0i64;
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_substrate_project_title_field_ec951105_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_15 = k_strata_substrate_project_title_of_3634e7d3_u_k8b6b69d6();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_1 = __f0;
x_2 = k_strata_kernel_state_Record_get_4ef205d7_u(a2, v_1);
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_14 = k_strata_substrate_project_title_of_3634e7d3_u_k8b6b69d6();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_3 = __f0;
r_14 = k_strata_substrate_project_title_of_3634e7d3_u_k8b6b69d6();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_4 = __f0;
r_14 = k_strata_substrate_project_title_of_3634e7d3_u_k8b6b69d6();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_5 = __f0;
t_6 = k_std_str_trim_f3b21b62(v_5.clone());
t_7 = k_strata_substrate_project_title_of_3634e7d3_u_kd87056db();
t_8 = __nm_seq(&*{t_6}, &*{t_7});
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_5)) };
} else {
r_10 = k_strata_substrate_project_title_of_3634e7d3_u_k8b6b69d6();
}
r_14 = r_10;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_11 = __f0;
r_14 = k_strata_substrate_project_title_of_3634e7d3_u_k8b6b69d6();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_12 = __f0;
r_14 = k_strata_substrate_project_title_of_3634e7d3_u_k8b6b69d6();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_13 = __f0;
r_14 = k_strata_substrate_project_title_of_3634e7d3_u_k8b6b69d6();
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

fn k_strata_substrate_project_title_of_3634e7d3_u_k8b6b69d6__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_project_title_of_3634e7d3_u_k8b6b69d6() -> Tstd_Option_ac72a09a { __nm_konst(15726443781480015324u64, "k_strata_substrate_project_title_of_3634e7d3_u_k8b6b69d6", k_strata_substrate_project_title_of_3634e7d3_u_k8b6b69d6__nm_init) }

fn k_strata_substrate_project_title_of_3634e7d3_u_kd87056db__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_project_title_of_3634e7d3_u_kd87056db() -> Arc<String> { __nm_konst(8352318087916514599u64, "k_strata_substrate_project_title_of_3634e7d3_u_kd87056db", k_strata_substrate_project_title_of_3634e7d3_u_kd87056db__nm_init) }

pub fn k_strata_substrate_project_view_capability_fc85f38a(mut a0: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Big = Big::default();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut r_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut r_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut x_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u64 = 0u64;
let mut x_19: Arc<String> = Arc::new(String::new());
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Arc<Vec<Big>> = Arc::new(Vec::new());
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
let mut t_34: u8 = 0u8;
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u64 = 0u64;
let mut t_38: Arc<String> = Arc::new(String::new());
let mut r_39: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut r_42: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut x_43: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: u8 = 0u8;
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: u64 = 0u64;
let mut t_52: Arc<String> = Arc::new(String::new());
let mut r_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_54: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: u8 = 0u8;
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut r_60: Arc<String> = Arc::new(String::new());
let mut x_61: Arc<String> = Arc::new(String::new());
let mut t_62: Big = Big::default();
let mut t_63: u8 = 0u8;
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut r_66: Arc<String> = Arc::new(String::new());
let mut x_67: Arc<String> = Arc::new(String::new());
let mut t_68: Big = Big::default();
let mut t_69: u8 = 0u8;
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: u8 = 0u8;
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: u8 = 0u8;
let mut t_76: Big = Big::default();
let mut t_77: u8 = 0u8;
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
let mut t_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: u8 = 0u8;
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: u8 = 0u8;
let mut t_87: u8 = 0u8;
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: u8 = 0u8;
let mut t_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut t_92: Big = Big::default();
let mut t_93: u8 = 0u8;
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: u8 = 0u8;
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: u8 = 0u8;
let mut t_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: u8 = 0u8;
let mut t_101: Big = Big::default();
let mut t_102: u8 = 0u8;
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: u8 = 0u8;
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: u8 = 0u8;
let mut t_107: u8 = 0u8;
let mut t_108: u8 = 0u8;
let mut t_109: u8 = 0u8;
let mut r_110: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_111: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_112: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_substrate_project_view_capability_fc85f38a_k8c88c0b6();
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), t_0);
t_2 = k_strata_substrate_project_view_capability_fc85f38a_k501e2c23();
x_3 = k_std_str_find_f01bda8b_u(a0.clone(), t_2);
t_4 = Big::S(0i64);
t_5 = __nm_blt(x_1.clone(), t_4);
if (t_5) != 0 {
t_6 = Big::S(0i64);
t_7 = __nm_blt(x_3.clone(), t_6);
if (t_7) != 0 {
r_8 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
} else {
r_8 = x_3;
}
r_14 = r_8;
} else {
t_9 = Big::S(0i64);
t_10 = __nm_blt(x_3.clone(), t_9);
if (t_10) != 0 {
r_13 = x_1;
} else {
t_11 = __nm_blt(x_1.clone(), x_3.clone());
if (t_11) != 0 {
r_12 = x_1;
} else {
r_12 = x_3;
}
r_13 = r_12;
}
r_14 = r_13;
}
x_15 = r_14;
t_16 = Big::S(0i64);
t_17 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (((__nm_blt(x_15.clone(), Big::S(0i64))) | (((__nm_blt(t_17.clone(), t_16.clone())) | (__nm_blt(__nm_bsub(t_17.clone(), t_16.clone()), x_15.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_18 = (((__nm_btos(t_16.clone())) as u64)).wrapping_add(((__nm_btos(x_15.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_16.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_18)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_19 = __nm_sslice(&*{a0}, ((__nm_btos(t_16)) as u64), ((__nm_btos(x_15)) as u64));
t_20 = Big::S(0i64);
t_21 = __nm_bofu(((__nm_sblen(&*{x_19.clone()})) as u128));
t_22 = k_std_array_range_b5e8a0dd_u(t_20, t_21);
t_23 = k_strata_substrate_project_view_capability_fc85f38a_kcce419a4();
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.substrate.project.view_capability");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_22[__nm_ix(t_26)].clone();
t_29 = __nm_bofu(((__nm_sblen(&*{x_19.clone()})) as u128));
if (((__nm_blt(t_25.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_25.clone())))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_30 = __nm_sbat(&*{x_19.clone()}, ((__nm_btos(t_25.clone())) as u64));
t_31 = (((t_30) == (47u8)) as u8);
if (t_31) != 0 {
t_32 = __nm_bsub(t_25.clone(), t_24.f_1.clone());
t_33 = Big::S(0i64);
t_34 = __nm_beq(t_32, t_33);
if (t_34) != 0 {
r_39 = t_24.f_0;
} else {
t_35 = __nm_bsub(t_25.clone(), t_24.f_1.clone());
t_36 = __nm_bofu(((__nm_sblen(&*{x_19.clone()})) as u128));
if (((__nm_blt(t_24.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_35.clone(), Big::S(0i64))) | (((__nm_blt(t_36.clone(), t_24.f_1.clone())) | (__nm_blt(__nm_bsub(t_36.clone(), t_24.f_1.clone()), t_35.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_37 = (((__nm_btos(t_24.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_35.clone())) as u64));
if ((((((__nm_sbound(&*{x_19.clone()}, ((__nm_btos(t_24.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_19.clone()}, t_37)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_38 = __nm_sslice(&*{x_19.clone()}, ((__nm_btos(t_24.f_1)) as u64), ((__nm_btos(t_35)) as u64));
r_39 = { let mut __t = t_24.f_0; let __v = t_38; __nm_push("strata.substrate.project.view_capability", &mut __t, __v); __t };
}
t_40 = Big::S(1i64);
t_41 = __nm_badd(t_25, t_40);
r_42 = Tstd_Tuple2_809a89e4 { f_0: r_39, f_1: t_41 };
} else {
r_42 = Tstd_Tuple2_809a89e4 { f_0: t_24.f_0, f_1: t_24.f_1 };
}
t_24 = r_42;
t_26 = (t_26).wrapping_add(1u64);
}
x_43 = t_24;
t_44 = __nm_bofu(((__nm_sblen(&*{x_19.clone()})) as u128));
t_45 = __nm_bsub(t_44, x_43.f_1.clone());
t_46 = Big::S(0i64);
t_47 = __nm_beq(t_45, t_46);
if (t_47) != 0 {
r_53 = x_43.f_0;
} else {
t_48 = __nm_bofu(((__nm_sblen(&*{x_19.clone()})) as u128));
t_49 = __nm_bsub(t_48, x_43.f_1.clone());
t_50 = __nm_bofu(((__nm_sblen(&*{x_19.clone()})) as u128));
if (((__nm_blt(x_43.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_49.clone(), Big::S(0i64))) | (((__nm_blt(t_50.clone(), x_43.f_1.clone())) | (__nm_blt(__nm_bsub(t_50.clone(), x_43.f_1.clone()), t_49.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_51 = (((__nm_btos(x_43.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_49.clone())) as u64));
if ((((((__nm_sbound(&*{x_19.clone()}, ((__nm_btos(x_43.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_19.clone()}, t_51)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_52 = __nm_sslice(&*{x_19}, ((__nm_btos(x_43.f_1)) as u64), ((__nm_btos(t_49)) as u64));
r_53 = { let mut __t = x_43.f_0; let __v = t_52; __nm_push("strata.substrate.project.view_capability", &mut __t, __v); __t };
}
x_54 = r_53;
x_55 = __nm_bofu((((x_54.len() as u64)) as u128));
t_56 = Big::S(0i64);
t_57 = __nm_blt(t_56, x_55.clone());
if (t_57) != 0 {
t_58 = Big::S(0i64);
t_59 = __nm_bofu((((x_54.len() as u64)) as u128));
if (((__nm_blt(t_58.clone(), Big::S(0i64))) | (__nm_ble(t_59, t_58.clone())))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_60 = x_54[__nm_ix(((__nm_btos(t_58)) as u64))].clone();
} else {
r_60 = k_strata_substrate_project_view_capability_fc85f38a_ka48a7404();
}
x_61 = r_60;
t_62 = Big::S(1i64);
t_63 = __nm_blt(t_62, x_55.clone());
if (t_63) != 0 {
t_64 = Big::S(1i64);
t_65 = __nm_bofu((((x_54.len() as u64)) as u128));
if (((__nm_blt(t_64.clone(), Big::S(0i64))) | (__nm_ble(t_65, t_64.clone())))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_66 = {x_54}[__nm_ix(((__nm_btos(t_64)) as u64))].clone();
} else {
r_66 = k_strata_substrate_project_view_capability_fc85f38a_ka48a7404();
}
x_67 = r_66;
t_68 = Big::S(2i64);
t_69 = __nm_beq(x_55.clone(), t_68);
t_70 = k_strata_substrate_project_view_capability_fc85f38a_k3bda0e7f();
t_71 = __nm_seq(&*{x_61.clone()}, &*{t_70});
t_72 = k_strata_substrate_project_view_capability_fc85f38a_k1e097488();
t_73 = __nm_seq(&*{x_67.clone()}, &*{t_72});
t_74 = ((t_71) & (t_73));
t_75 = ((t_69) & (t_74));
if (t_75) != 0 {
r_112 = k_strata_substrate_project_view_capability_fc85f38a_k29fbb5b5();
} else {
t_76 = Big::S(1i64);
t_77 = __nm_beq(x_55.clone(), t_76);
t_78 = k_strata_substrate_project_view_capability_fc85f38a_k1e097488();
t_79 = __nm_seq(&*{x_61.clone()}, &*{t_78});
t_80 = ((t_77) & (t_79));
if (t_80) != 0 {
r_111 = k_strata_substrate_project_view_capability_fc85f38a_kad3552ad();
} else {
t_81 = Big::S(1i64);
t_82 = __nm_beq(x_55.clone(), t_81);
t_83 = k_strata_substrate_project_view_capability_fc85f38a_k3bda0e7f();
t_84 = __nm_seq(&*{x_61.clone()}, &*{t_83});
t_85 = k_strata_substrate_project_view_capability_fc85f38a_k59a35f92();
t_86 = __nm_seq(&*{x_61.clone()}, &*{t_85});
t_87 = ((t_84) | (t_86));
t_88 = k_strata_substrate_project_view_capability_fc85f38a_k01072489();
t_89 = __nm_seq(&*{x_61.clone()}, &*{t_88});
t_90 = ((t_87) | (t_89));
t_91 = ((t_82) & (t_90));
t_92 = Big::S(2i64);
t_93 = __nm_beq(x_55.clone(), t_92);
t_94 = k_strata_substrate_project_view_capability_fc85f38a_k3bda0e7f();
t_95 = __nm_seq(&*{x_61.clone()}, &*{t_94});
t_96 = k_strata_substrate_project_view_capability_fc85f38a_k2a9b2478();
t_97 = __nm_seq(&*{x_67.clone()}, &*{t_96});
t_98 = ((t_95) & (t_97));
t_99 = ((t_93) & (t_98));
t_100 = ((t_91) | (t_99));
t_101 = Big::S(3i64);
t_102 = __nm_ble(t_101, x_55);
t_103 = k_strata_substrate_project_view_capability_fc85f38a_k3bda0e7f();
t_104 = __nm_seq(&*{x_61}, &*{t_103});
t_105 = k_strata_substrate_project_view_capability_fc85f38a_k9948a3aa();
t_106 = __nm_seq(&*{x_67}, &*{t_105});
t_107 = ((t_104) & (t_106));
t_108 = ((t_102) & (t_107));
t_109 = ((t_100) | (t_108));
if (t_109) != 0 {
r_110 = k_strata_substrate_project_view_capability_fc85f38a_k92612567();
} else {
r_110 = k_strata_substrate_project_view_capability_fc85f38a_k2c0dc130();
}
r_111 = r_110;
}
r_112 = r_111;
}
return r_112;
}

fn k_strata_substrate_project_view_capability_fc85f38a_k01072489__nm_init() -> Arc<String> {
return Arc::new(String::from("reports"));
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_k01072489() -> Arc<String> { __nm_konst(12814480935403859151u64, "k_strata_substrate_project_view_capability_fc85f38a_k01072489", k_strata_substrate_project_view_capability_fc85f38a_k01072489__nm_init) }

fn k_strata_substrate_project_view_capability_fc85f38a_k1e097488__nm_init() -> Arc<String> {
return Arc::new(String::from("settings"));
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_k1e097488() -> Arc<String> { __nm_konst(11564176180064885528u64, "k_strata_substrate_project_view_capability_fc85f38a_k1e097488", k_strata_substrate_project_view_capability_fc85f38a_k1e097488__nm_init) }

fn k_strata_substrate_project_view_capability_fc85f38a_k29fbb5b5__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("site-configure")))) };
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_k29fbb5b5() -> Tstd_Option_ac72a09a { __nm_konst(14978601665261099927u64, "k_strata_substrate_project_view_capability_fc85f38a_k29fbb5b5", k_strata_substrate_project_view_capability_fc85f38a_k29fbb5b5__nm_init) }

fn k_strata_substrate_project_view_capability_fc85f38a_k2a9b2478__nm_init() -> Arc<String> {
return Arc::new(String::from("new"));
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_k2a9b2478() -> Arc<String> { __nm_konst(5808428646781740006u64, "k_strata_substrate_project_view_capability_fc85f38a_k2a9b2478", k_strata_substrate_project_view_capability_fc85f38a_k2a9b2478__nm_init) }

fn k_strata_substrate_project_view_capability_fc85f38a_k2c0dc130__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_k2c0dc130() -> Tstd_Option_ac72a09a { __nm_konst(12302367439588177708u64, "k_strata_substrate_project_view_capability_fc85f38a_k2c0dc130", k_strata_substrate_project_view_capability_fc85f38a_k2c0dc130__nm_init) }

fn k_strata_substrate_project_view_capability_fc85f38a_k3bda0e7f__nm_init() -> Arc<String> {
return Arc::new(String::from("desk"));
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_k3bda0e7f() -> Arc<String> { __nm_konst(7803740297507251716u64, "k_strata_substrate_project_view_capability_fc85f38a_k3bda0e7f", k_strata_substrate_project_view_capability_fc85f38a_k3bda0e7f__nm_init) }

fn k_strata_substrate_project_view_capability_fc85f38a_k501e2c23__nm_init() -> Arc<String> {
return Arc::new(String::from("#"));
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_k501e2c23() -> Arc<String> { __nm_konst(10055041059146435299u64, "k_strata_substrate_project_view_capability_fc85f38a_k501e2c23", k_strata_substrate_project_view_capability_fc85f38a_k501e2c23__nm_init) }

fn k_strata_substrate_project_view_capability_fc85f38a_k59a35f92__nm_init() -> Arc<String> {
return Arc::new(String::from("lab"));
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_k59a35f92() -> Arc<String> { __nm_konst(13737746565964508438u64, "k_strata_substrate_project_view_capability_fc85f38a_k59a35f92", k_strata_substrate_project_view_capability_fc85f38a_k59a35f92__nm_init) }

fn k_strata_substrate_project_view_capability_fc85f38a_k8c88c0b6__nm_init() -> Arc<String> {
return Arc::new(String::from("?"));
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_k8c88c0b6() -> Arc<String> { __nm_konst(16350421260529313210u64, "k_strata_substrate_project_view_capability_fc85f38a_k8c88c0b6", k_strata_substrate_project_view_capability_fc85f38a_k8c88c0b6__nm_init) }

fn k_strata_substrate_project_view_capability_fc85f38a_k92612567__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("content-draft-read")))) };
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_k92612567() -> Tstd_Option_ac72a09a { __nm_konst(18240767235331186635u64, "k_strata_substrate_project_view_capability_fc85f38a_k92612567", k_strata_substrate_project_view_capability_fc85f38a_k92612567__nm_init) }

fn k_strata_substrate_project_view_capability_fc85f38a_k9948a3aa__nm_init() -> Arc<String> {
return Arc::new(String::from("edit"));
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_k9948a3aa() -> Arc<String> { __nm_konst(1212773468810219304u64, "k_strata_substrate_project_view_capability_fc85f38a_k9948a3aa", k_strata_substrate_project_view_capability_fc85f38a_k9948a3aa__nm_init) }

fn k_strata_substrate_project_view_capability_fc85f38a_ka48a7404__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_ka48a7404() -> Arc<String> { __nm_konst(3245322472547814123u64, "k_strata_substrate_project_view_capability_fc85f38a_ka48a7404", k_strata_substrate_project_view_capability_fc85f38a_ka48a7404__nm_init) }

fn k_strata_substrate_project_view_capability_fc85f38a_kad3552ad__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("setting-read")))) };
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_kad3552ad() -> Tstd_Option_ac72a09a { __nm_konst(1285133217136218999u64, "k_strata_substrate_project_view_capability_fc85f38a_kad3552ad", k_strata_substrate_project_view_capability_fc85f38a_kad3552ad__nm_init) }

fn k_strata_substrate_project_view_capability_fc85f38a_kcce419a4__nm_init() -> Tstd_Tuple2_809a89e4 {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = Big::S(0i64);
return Tstd_Tuple2_809a89e4 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_kcce419a4() -> Tstd_Tuple2_809a89e4 { __nm_konst(5720227237758180083u64, "k_strata_substrate_project_view_capability_fc85f38a_kcce419a4", k_strata_substrate_project_view_capability_fc85f38a_kcce419a4__nm_init) }

pub fn k_strata_substrate_project_view_reads_read_af51f8e6(mut a0: Tstrata_types_ViewDef) -> u8 {
let mut x_0: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_24: Arc<dyn Fn(Tstrata_types_ViewSection) -> u8> = (Arc::new(|_p0: Tstrata_types_ViewSection| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>);
let mut t_25: Arc<Vec<Tstrata_types_ViewSection>> = Arc::new(Vec::new());
x_0 = a0.f_3;
t_24 = { (Arc::new(move |_a0: Tstrata_types_ViewSection| -> u8 { k_strata_substrate_project_view_reads_read_af51f8e6_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>) };
t_25 = k_std_map_values_20b7eab2(x_0);
return k_std_array_any_fafb3e2c_u(t_24, t_25);
}

pub fn k_strata_substrate_project_view_reads_read_af51f8e6_l_1(mut a0: Tstrata_types_ViewSection) -> u8 {
let mut t_10: Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>);
let mut t_11: Arc<Vec<Tstrata_types_ArgSource>> = Arc::new(Vec::new());
let mut t_12: u8 = 0u8;
let mut v_13: Tstd_Map_cca7c101 = Tstd_Map_cca7c101::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut v_19: Tstd_Map_55f0dfeb = Tstd_Map_55f0dfeb::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
t_10 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> u8 { k_strata_substrate_project_view_reads_read_af51f8e6_l_2(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>) };
t_11 = k_std_map_values_9d67bb69(a0.f_1);
t_12 = k_std_array_any_354c1bc1_u(t_10, t_11);
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_17 = 0u8;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_13 = __f0;
t_14 = k_std_map_size_b10a8f13(v_13);
t_15 = Big::S(0i64);
t_16 = __nm_beq(t_14, t_15);
r_17 = ((t_16) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
t_18 = ((t_12) | (r_17));
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_23 = 0u8;
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_19 = __f0;
t_20 = k_std_map_size_5c380548(v_19);
t_21 = Big::S(0i64);
t_22 = __nm_beq(t_20, t_21);
r_23 = ((t_22) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
return ((t_18) | (r_23));
}

pub fn k_strata_substrate_project_view_reads_read_af51f8e6_l_2(mut a0: Tstrata_types_ArgSource) -> u8 {
let mut v_3: Arc<String> = Arc::new(String::new());
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_9: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_3 = __f0;
r_9 = 0u8;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_4 = __f0;
r_9 = 0u8;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_5 = __f0;
r_9 = 0u8;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
r_9 = 0u8;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_8 = __f0;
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
let mut t_8: Arc<Vec<Tstrata_types_ArgSource>> = Arc::new(Vec::new());
let mut t_9: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_10: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Arc<String> = Arc::new(String::new());
let mut v_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut v_18: Arc<String> = Arc::new(String::new());
let mut v_19: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut r_21: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
x_0 = a0.f_3;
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
t_8 = k_std_map_values_9d67bb69(t_4.f_1);
t_9 = t_3;
t_11 = 0u64;
t_12 = (t_8.len() as u64);
'l_L_13: loop {
__nm_tick("strata.substrate.project.view_settings");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_8[__nm_ix(t_11)].clone();
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_14 = __f0;
r_21 = t_9;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_15 = __f0;
r_21 = t_9;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_16 = __f0;
r_21 = t_9;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_21 = t_9;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_19 = __f0;
t_20 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
r_21 = k_std_set_insert_b2ba1b2d_u(t_20, t_9, v_19);
}
__nm_Tstrata_types_ArgSource::C5 => {
r_21 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
t_3 = t_9;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
v_6 = __f3;
r_10 = Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C0(v_3, v_4, cp_7, a0)) };
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_8 = __f0;
v_9 = __f1;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
v_3 = __f3;
r_6 = Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C0(v_0, v_1, a1, a2)) };
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
r_6 = Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C1(v_4, v_5)) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

