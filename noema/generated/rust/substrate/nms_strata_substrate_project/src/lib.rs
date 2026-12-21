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
use nms_strata_kernel_json_de::*;
use nms_strata_kernel_json_de_types_1::*;
use nms_strata_kernel_json_de_types_2::*;
use nms_strata_kernel_json_de_types_3::*;
use nms_strata_kernel_json_decodes::*;
use nms_strata_kernel_json_str::*;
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
pub fn __nm_zero() -> Self { __nm_cb0466221ac75da63() }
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
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_25fc17ea_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_25fc17ea_u(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_6e2c8e64) -> Tstrata_types_RecordId>, mut a2: Arc<Vec<Tstd_Tuple2_6e2c8e64>>, mut a3: Tstrata_types_RecordId, mut a4: Big, mut a5: Big) -> Big {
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
let mut t_7: Tstd_Tuple2_6e2c8e64;
let mut t_8: Tstrata_types_RecordId;
let mut t_9: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_6e2c8e64) -> Tstrata_types_RecordId>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_6e2c8e64>>;
let mut tcp_a3: Tstrata_types_RecordId;
let mut tcp_a4: Big;
let mut tcp_a5: Big;
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*{"division by zero"});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{"array: out of bounds"});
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

pub fn k_std_array_concat_aca2c24e_u(mut a0: Arc<Vec<Tstd_Tuple2_6e2c8e64>>, mut a1: Arc<Vec<Tstd_Tuple2_6e2c8e64>>) -> Arc<Vec<Tstd_Tuple2_6e2c8e64>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_6e2c8e64>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_6e2c8e64;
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
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_6e2c8e64>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_6e2c8e64>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_6e2c8e64>>;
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
return k_std_array_concat_aca2c24e_u(t_3, t_7);
}

pub fn k_std_fst_760c842e(mut a0: Tstd_Tuple2_6e2c8e64) -> Tstrata_types_RecordId {
return a0.f_0;
}

fn k_std_map_empty_cd09f985__nm_init() -> Tstd_Map_4c38d920 {
return k_std_map_empty_cd09f985_kf5775686();
}

pub fn k_std_map_empty_cd09f985() -> Tstd_Map_4c38d920 { __NM_KS.with(|k| __nm_kget(&k.k_std_map_empty_cd09f985, k_std_map_empty_cd09f985__nm_init)) }

fn k_std_map_empty_cd09f985_kf5775686__nm_init() -> Tstd_Map_4c38d920 {
let mut t_0: Arc<Vec<Tstd_Tuple2_6e2c8e64>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_6e2c8e64>::new());
return Tstd_Map_4c38d920 { f_0: t_0 };
}

pub fn k_std_map_empty_cd09f985_kf5775686() -> Tstd_Map_4c38d920 { __NM_KS.with(|k| __nm_kget(&k.k_std_map_empty_cd09f985_kf5775686, k_std_map_empty_cd09f985_kf5775686__nm_init)) }

pub fn k_std_map_entries_9fd05eec(mut a0: Tstd_Map_4c38d920) -> Arc<Vec<Tstd_Tuple2_6e2c8e64>> {
return a0.f_0;
}

pub fn k_std_map_get_b39f3dae_u(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4c38d920, mut a2: Tstrata_types_RecordId) -> Tstd_Option_92efdeff {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_92efdeff;
x_0 = k_std_map_search_312d4632_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_6e2c8e64>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_6e2c8e64;
t_3 = k_std_map_entries_9fd05eec(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{"array: out of bounds"});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_92efdeff { v: Arc::new(__nm_Tstd_Option_92efdeff::C1(t_5.f_1)) };
} else {
r_6 = __nm_cb0466221ac75da63();
}
return r_6;
}

pub fn k_std_map_insert_3a4fb3aa_u(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4c38d920, mut a2: Tstrata_types_RecordId, mut a3: Arc<Vec<Tstrata_substrate_project_RowGroup>>) -> Tstd_Map_4c38d920 {
let mut x_0: Arc<Vec<Tstd_Tuple2_6e2c8e64>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_6e2c8e64>>;
x_0 = k_std_map_entries_9fd05eec(a1.clone());
x_1 = k_std_map_search_312d4632_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_6e2c8e64;
let mut t_5: Big;
t_4 = Tstd_Tuple2_6e2c8e64 { f_0: a2, f_1: a3 };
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
let mut t_9: Tstd_Tuple2_6e2c8e64;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_6e2c8e64 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_7dc44d57_u(x_0, t_8, t_9);
}
return Tstd_Map_4c38d920 { f_0: r_10 };
}

pub fn k_std_map_search_312d4632_u(mut a0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4c38d920, mut a2: Tstrata_types_RecordId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_6e2c8e64) -> Tstrata_types_RecordId>;
let mut t_1: Arc<Vec<Tstd_Tuple2_6e2c8e64>>;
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
let mut t_8: Tstd_Map_b87f8db0;
let mut t_9: Tstrata_types_Value;
t_8 = k_std_map_empty_19180c08();
t_9 = __nm_c053eefea213274eb();
return k_strata_substrate_project_aggregate_reque_c7737def_u(cp_4, cp_5, cp_6, cp_7, a0, t_8, t_9);
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944_u(mut a0: Tstrata_types_ViewSection, mut a1: Tstrata_types_AggregateId, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_f7883c28, mut a4: Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest {
let mut t_0: Tstd_Map_b87f8db0;
let mut t_1: Tstrata_types_Value;
t_0 = k_std_map_empty_19180c08();
t_1 = __nm_c053eefea213274eb();
return k_strata_substrate_project_aggregate_reque_c7737def_u(a0, a1, a2, a3, a4, t_0, t_1);
}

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
let mut t_11: Tstrata_types_ReadRequest;
let mut r_18: Tstd_Map_7ba94ddd;
let mut x_19: Tstd_Map_7ba94ddd;
let mut t_21: Tstd_Map_53439446;
t_11 = k_strata_substrate_project_section_request_ae024f83_u(cp_6.clone(), cp_7, cp_8, cp_9, cp_10, a0);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
let mut v_13: Tstd_Map_7ba94ddd;
v_13 = __f1;
r_18 = v_13;
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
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
let mut t_0: Tstrata_types_ReadRequest;
let mut r_7: Tstd_Map_7ba94ddd;
let mut x_8: Tstd_Map_7ba94ddd;
let mut t_9: Tstd_Map_53439446;
t_0 = k_strata_substrate_project_section_request_ae024f83_u(a0.clone(), a2, a3, a4, a5, a6);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
let mut v_2: Tstd_Map_7ba94ddd;
v_2 = __f1;
r_7 = v_2;
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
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
let mut t_6: Arc<Vec<Tstd_Tuple2_ee79482c>>;
let mut t_7: Tstd_Map_7ba94ddd;
let mut t_8: Tstd_Map_7ba94ddd;
let mut t_10: u64;
let mut t_11: u64;
t_6 = k_std_map_entries_1d1ceaac(cp_5);
t_7 = k_std_map_empty_a5915e25();
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.substrate.project.argument_values");
let mut t_9: Tstd_Tuple2_ee79482c;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut r_47: Tstrata_types_Value;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
{ let __nm_s = t_9.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
let mut v_14: Arc<String>;
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_17: Tstd_Option_ac72a09a;
let mut r_19: Tstrata_types_Value;
v_14 = __f0;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_std_map_get_463cc6c6_u(t_15, cp_16.clone(), v_14);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_19 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_18: Arc<String>;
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
let mut v_20: Arc<String>;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_23: Tstd_Option_ac72a09a;
let mut r_25: Tstrata_types_Value;
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_std_map_get_463cc6c6_u(t_21, cp_22.clone(), v_20);
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_25 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_24: Arc<String>;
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
let mut v_26: Tstrata_types_Value;
v_26 = __f0;
r_47 = v_26;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
let mut v_27: Arc<String>;
let mut v_28: Arc<String>;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_31: Tstd_Option_f50695c4;
let mut r_40: Tstrata_types_Value;
v_27 = __f0;
v_28 = __f1;
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_31 = k_std_map_get_8592d432_u(t_29, cp_30.clone(), v_27);
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f50695c4::C0 => {
r_40 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
let mut v_32: Tstd_Option_f8e46209;
let mut r_39: Tstrata_types_Value;
v_32 = __f0;
{ let __nm_s = v_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_39 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_33: Tstrata_types_Record;
let mut t_34: Tstd_Option_f8e46209;
let mut t_35: Tstrata_types_Result_862bda5f;
let mut r_38: Tstrata_types_Value;
v_33 = __f0;
t_34 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_33)) };
t_35 = k_strata_kernel_expr_attribute_c35d369f_u(t_34, v_28);
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_36: Tstrata_types_Value;
v_36 = __f0;
r_38 = v_36;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_38 = __nm_c053eefea213274eb();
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
let mut v_41: Tstrata_types_SettingId;
let mut t_42: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_c822ccc5;
let mut r_46: Tstrata_types_Value;
v_41 = __f0;
t_42 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_63765e3e_u(t_42, cp_43.clone(), v_41);
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_46 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_45: Tstrata_types_Value;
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
let mut t_0: Arc<Vec<Tstd_Tuple2_ee79482c>>;
let mut t_1: Tstd_Map_7ba94ddd;
let mut t_2: Tstd_Map_7ba94ddd;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_entries_1d1ceaac(a0);
t_1 = k_std_map_empty_a5915e25();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.project.argument_values");
let mut t_3: Tstd_Tuple2_ee79482c;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut r_37: Tstrata_types_Value;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Tstd_Option_ac72a09a;
let mut r_12: Tstrata_types_Value;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_std_map_get_463cc6c6_u(t_9, a1.clone(), v_8);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_11: Arc<String>;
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
let mut v_13: Arc<String>;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Tstd_Option_ac72a09a;
let mut r_17: Tstrata_types_Value;
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_463cc6c6_u(t_14, a2.clone(), v_13);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_16: Arc<String>;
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
let mut v_18: Tstrata_types_Value;
v_18 = __f0;
r_37 = v_18;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
let mut v_19: Arc<String>;
let mut v_20: Arc<String>;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_22: Tstd_Option_f50695c4;
let mut r_31: Tstrata_types_Value;
v_19 = __f0;
v_20 = __f1;
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_std_map_get_8592d432_u(t_21, a3.clone(), v_19);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f50695c4::C0 => {
r_31 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
let mut v_23: Tstd_Option_f8e46209;
let mut r_30: Tstrata_types_Value;
v_23 = __f0;
{ let __nm_s = v_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_30 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_24: Tstrata_types_Record;
let mut t_25: Tstd_Option_f8e46209;
let mut t_26: Tstrata_types_Result_862bda5f;
let mut r_29: Tstrata_types_Value;
v_24 = __f0;
t_25 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_24)) };
t_26 = k_strata_kernel_expr_attribute_c35d369f_u(t_25, v_20);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_27: Tstrata_types_Value;
v_27 = __f0;
r_29 = v_27;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_29 = __nm_c053eefea213274eb();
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
let mut v_32: Tstrata_types_SettingId;
let mut t_33: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_34: Tstd_Option_c822ccc5;
let mut r_36: Tstrata_types_Value;
v_32 = __f0;
t_33 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_34 = k_std_map_get_63765e3e_u(t_33, a4.clone(), v_32);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_36 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_35: Tstrata_types_Value;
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

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe(mut a0: Arc<String>) -> Tstd_Option_05b8896e {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut t_6: u8;
let mut t_7: u8;
let mut r_173: Tstd_Option_05b8896e;
x_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(1i64);
t_2 = __nm_blt(x_0.clone(), t_1);
t_3 = Big::S(0i64);
t_4 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (__nm_ble(t_4, t_3.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"str.byteAt: index out of range"});
} else {
}
t_5 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_3)) as u64));
t_6 = (((t_5) >= (128u8)) as u8);
t_7 = ((t_2) | (t_6));
if (t_7) != 0 {
r_173 = __nm_c4c7638dc76247297();
} else {
r_173 = k_strata_substrate_project_decode_cursor_4ef8bafe_o0(a0, x_0);
}
return r_173;
}

fn k_strata_substrate_project_decode_cursor_4ef8bafe_k1bb09d57__nm_init() -> Tstd_Option_d710a7be {
let mut t_0: Arc<Vec<u8>>;
t_0 = Arc::new(Vec::<u8>::new());
return Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C1(t_0)) };
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_k1bb09d57() -> Tstd_Option_d710a7be { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_project_decode_cursor_4ef8bafe_k1bb09d57, k_strata_substrate_project_decode_cursor_4ef8bafe_k1bb09d57__nm_init)) }

fn k_strata_substrate_project_decode_cursor_4ef8bafe_k972741c8__nm_init() -> Big {
return __nm_blit("18446744073709551615");
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_k972741c8() -> Big { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_project_decode_cursor_4ef8bafe_k972741c8, k_strata_substrate_project_decode_cursor_4ef8bafe_k972741c8__nm_init)) }

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_l_32(mut a0: Big) -> Big {
let mut t_33: Big;
let mut t_34: u8;
let mut t_35: Big;
let mut t_36: u8;
let mut t_37: u8;
let mut r_54: Big;
t_33 = Big::S(48i64);
t_34 = __nm_ble(t_33, a0.clone());
t_35 = Big::S(57i64);
t_36 = __nm_ble(a0.clone(), t_35);
t_37 = ((t_34) & (t_36));
if (t_37) != 0 {
let mut t_38: Big;
t_38 = Big::S(48i64);
r_54 = __nm_bsub(a0, t_38);
} else {
let mut t_39: Big;
let mut t_40: u8;
let mut t_41: Big;
let mut t_42: u8;
let mut t_43: u8;
let mut r_53: Big;
t_39 = Big::S(97i64);
t_40 = __nm_ble(t_39, a0.clone());
t_41 = Big::S(102i64);
t_42 = __nm_ble(a0.clone(), t_41);
t_43 = ((t_40) & (t_42));
if (t_43) != 0 {
let mut t_44: Big;
t_44 = Big::S(87i64);
r_53 = __nm_bsub(a0, t_44);
} else {
let mut t_45: Big;
let mut t_46: u8;
let mut t_47: Big;
let mut t_48: u8;
let mut t_49: u8;
let mut r_52: Big;
t_45 = Big::S(65i64);
t_46 = __nm_ble(t_45, a0.clone());
t_47 = Big::S(70i64);
t_48 = __nm_ble(a0.clone(), t_47);
t_49 = ((t_46) & (t_48));
if (t_49) != 0 {
let mut t_50: Big;
t_50 = Big::S(55i64);
r_52 = __nm_bsub(a0, t_50);
} else {
let mut t_51: Big;
t_51 = Big::S(1i64);
r_52 = __nm_bneg(t_51);
}
r_53 = r_52;
}
r_54 = r_53;
}
return r_54;
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_l_56(mut cp_57: Arc<dyn Fn(Big) -> Big>, mut cp_58: Arc<String>, mut a0: Big) -> Tstd_Option_9a20031c {
let mut t_59: Big;
let mut t_60: u8;
let mut t_61: Big;
let mut x_62: Big;
let mut t_63: Big;
let mut t_64: Big;
let mut t_65: Big;
let mut t_66: u8;
let mut t_67: Big;
let mut x_68: Big;
let mut t_69: Big;
let mut t_70: u8;
let mut r_85: Tstd_Option_9a20031c;
t_59 = __nm_bofu(((__nm_sblen(&*{cp_58.clone()})) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_59, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"str.byteAt: index out of range"});
} else {
}
t_60 = __nm_sbat(&*{cp_58.clone()}, ((__nm_btos(a0.clone())) as u64));
t_61 = __nm_bofu(((t_60) as u128));
x_62 = (&*(cp_57.clone()))(t_61);
t_63 = Big::S(1i64);
t_64 = __nm_badd(a0.clone(), t_63);
t_65 = __nm_bofu(((__nm_sblen(&*{cp_58.clone()})) as u128));
if (((__nm_blt(t_64.clone(), Big::S(0i64))) | (__nm_ble(t_65, t_64.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"str.byteAt: index out of range"});
} else {
}
t_66 = __nm_sbat(&*{cp_58.clone()}, ((__nm_btos(t_64)) as u64));
t_67 = __nm_bofu(((t_66) as u128));
x_68 = (&*(cp_57))(t_67);
t_69 = Big::S(0i64);
t_70 = __nm_blt(x_68.clone(), t_69);
if (t_70) != 0 {
r_85 = __nm_c01743b9f7a353e43();
} else {
let mut t_71: Big;
let mut t_72: u8;
let mut t_73: Big;
let mut t_74: Big;
let mut t_75: u8;
let mut r_84: Tstd_Option_9a20031c;
t_71 = __nm_bofu(((__nm_sblen(&*{cp_58.clone()})) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_71, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"str.byteAt: index out of range"});
} else {
}
t_72 = __nm_sbat(&*{cp_58}, ((__nm_btos(a0)) as u64));
t_73 = __nm_bofu(((t_72) as u128));
t_74 = Big::S(43i64);
t_75 = __nm_beq(t_73, t_74);
if (t_75) != 0 {
let mut t_76: u8;
if (((__nm_blt(x_68.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), x_68.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"u8 out of range"});
} else {
}
t_76 = ((__nm_btos(x_68)) as u8);
r_84 = Tstd_Option_9a20031c { v: Arc::new(__nm_Tstd_Option_9a20031c::C1(t_76)) };
} else {
let mut t_77: Big;
let mut t_78: u8;
let mut r_83: Tstd_Option_9a20031c;
t_77 = Big::S(0i64);
t_78 = __nm_blt(x_62.clone(), t_77);
if (t_78) != 0 {
r_83 = __nm_c01743b9f7a353e43();
} else {
let mut t_79: Big;
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: u8;
t_79 = Big::S(16i64);
t_80 = __nm_bmul(x_62, t_79);
t_81 = __nm_badd(t_80, x_68);
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_81.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"u8 out of range"});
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

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_o0(mut a0: Arc<String>, mut x_0: Big) -> Tstd_Option_05b8896e {
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u64;
let mut x_12: Arc<String>;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u64;
let mut x_18: Arc<String>;
let mut t_19: Big;
let mut x_20: Big;
let mut t_21: u8;
let mut r_172: Tstd_Option_05b8896e;
let mut r_173: Tstd_Option_05b8896e;
t_8 = Big::S(0i64);
t_9 = Big::S(1i64);
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), t_8.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), t_8.clone()), t_9.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"str.slice: range out of bounds"});
} else {
}
t_11 = (((__nm_btos(t_8.clone())) as u64)).wrapping_add(((__nm_btos(t_9.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_11)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"str.slice: not on character boundaries"});
} else {
}
x_12 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_8)) as u64), ((__nm_btos(t_9)) as u64));
t_13 = Big::S(1i64);
t_14 = Big::S(1i64);
t_15 = __nm_bsub(x_0.clone(), t_14);
t_16 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), t_13.clone())) | (__nm_blt(__nm_bsub(t_16.clone(), t_13.clone()), t_15.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"str.slice: range out of bounds"});
} else {
}
t_17 = (((__nm_btos(t_13.clone())) as u64)).wrapping_add(((__nm_btos(t_15.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_13.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_17)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"str.slice: not on character boundaries"});
} else {
}
x_18 = __nm_sslice(&*{a0}, ((__nm_btos(t_13)) as u64), ((__nm_btos(t_15)) as u64));
t_19 = Big::S(1i64);
x_20 = __nm_bsub(x_0, t_19);
t_21 = __nm_seq(&*{x_12.clone()}, &*{"t"});
if (t_21) != 0 {
r_172 = k_strata_substrate_project_decode_cursor_4ef8bafe_o1(x_20, x_18);
} else {
r_172 = k_strata_substrate_project_decode_cursor_4ef8bafe_o2(x_20, x_18, x_12);
}
r_173 = r_172;
return r_173;
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_o1(mut x_20: Big, mut x_18: Arc<String>) -> Tstd_Option_05b8896e {
let mut t_22: Big;
let mut t_23: u8;
let mut t_24: Big;
let mut t_25: u8;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: u8;
let mut t_30: u8;
let mut t_31: u8;
let mut r_119: Tstd_Option_05b8896e;
let mut r_172: Tstd_Option_05b8896e;
t_22 = Big::S(0i64);
t_23 = __nm_beq(x_20.clone(), t_22);
t_24 = k_strata_substrate_project_MAX_POSITION_CU_e332ba86(0u8);
t_25 = __nm_blt(t_24, x_20.clone());
t_26 = Big::S(2i64);
if (__nm_beq(t_26.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"division by zero"});
} else {
}
t_27 = __nm_bemod(x_20.clone(), t_26);
t_28 = Big::S(1i64);
t_29 = __nm_beq(t_27, t_28);
t_30 = ((t_25) | (t_29));
t_31 = ((t_23) | (t_30));
if (t_31) != 0 {
r_119 = __nm_c4c7638dc76247297();
} else {
let mut x_55: Arc<dyn Fn(Big) -> Big>;
let mut x_86: Arc<dyn Fn(Big) -> Tstd_Option_9a20031c>;
let mut t_87: Big;
let mut t_88: Big;
let mut t_89: Big;
let mut t_90: Arc<Vec<Big>>;
let mut t_91: Tstd_Option_d710a7be;
let mut t_92: Tstd_Option_d710a7be;
let mut t_94: u64;
let mut t_95: u64;
let mut x_105: Tstd_Option_d710a7be;
let mut r_118: Tstd_Option_05b8896e;
x_55 = { (Arc::new(move |_a0: Big| -> Big { k_strata_substrate_project_decode_cursor_4ef8bafe_l_32(_a0) }) as Arc<dyn Fn(Big) -> Big>) };
x_86 = { let __c0 = x_55; let __c1 = x_18; (Arc::new(move |_a0: Big| -> Tstd_Option_9a20031c { k_strata_substrate_project_decode_cursor_4ef8bafe_l_56(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstd_Option_9a20031c>) };
t_87 = Big::S(0i64);
t_88 = Big::S(2i64);
if (__nm_beq(t_88.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"division by zero"});
} else {
}
t_89 = __nm_bediv(x_20, t_88);
t_90 = k_std_array_range_b5e8a0dd_u(t_87, t_89);
t_91 = k_strata_substrate_project_decode_cursor_4ef8bafe_k1bb09d57();
t_92 = t_91;
t_94 = 0u64;
t_95 = (t_90.len() as u64);
'l_L_96: loop {
__nm_tick("strata.substrate.project.decode_cursor");
let mut t_93: Big;
let mut r_104: Tstd_Option_d710a7be;
if ((((t_94) >= (t_95)) as u8)) != 0 {
break 'l_L_96;
} else {
}
t_93 = t_90[__nm_ix(t_94)].clone();
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d710a7be::C0 => {
r_104 = __nm_c826edb172b9eaea4();
}
__nm_Tstd_Option_d710a7be::C1(__f0) => {
let mut v_97: Arc<Vec<u8>>;
let mut t_98: Big;
let mut t_99: Big;
let mut t_100: Tstd_Option_9a20031c;
let mut r_103: Tstd_Option_d710a7be;
v_97 = __f0;
t_98 = Big::S(2i64);
t_99 = __nm_bmul(t_93, t_98);
t_100 = (&*(x_86.clone()))(t_99);
{ let __nm_s = t_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9a20031c::C0 => {
r_103 = __nm_c826edb172b9eaea4();
}
__nm_Tstd_Option_9a20031c::C1(__f0) => {
let mut v_101: u8;
let mut t_102: Arc<Vec<u8>>;
v_101 = __f0;
t_102 = { let mut __t = v_97; let __v = v_101; __nm_push("strata.substrate.project.decode_cursor", &mut __t, __v); __t };
r_103 = Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C1(t_102)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_103;
}
_ => {
__nm_trap();
}
}
}
t_92 = r_104;
t_94 = (t_94).wrapping_add(1u64);
}
x_105 = t_92;
{ let __nm_s = x_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d710a7be::C0 => {
r_118 = __nm_c4c7638dc76247297();
}
__nm_Tstd_Option_d710a7be::C1(__f0) => {
let mut v_106: Arc<Vec<u8>>;
let mut t_107: Arc<Vec<u8>>;
let mut t_108: Arc<String>;
let mut t_109: Tstrata_types_Result_9fb7268b;
let mut r_117: Tstd_Option_05b8896e;
v_106 = __f0;
t_107 = k_std_unicode_bytes_of_93048f3a(v_106);
if (((((std::str::from_utf8(&*{t_107.clone()}).is_ok() as u8)) == (0u8)) as u8)) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"str.ofBytes: not valid UTF-8"});
} else {
}
t_108 = (match std::str::from_utf8(&*{t_107}) { Ok(__nm_s) => { __nm_alloc(__nm_s.len()); Arc::new(String::from(__nm_s)) }, Err(_) => __nm_trap() });
t_109 = k_strata_kernel_json_from_str_23ac16b2(t_108);
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fb7268b::C0(__f0) => {
let mut v_110: Tstrata_types_Json;
let mut t_111: Tstrata_types_Result_d45d6f07;
let mut r_115: Tstd_Option_05b8896e;
v_110 = __f0;
t_111 = k_strata_kernel_json_de_types_IndexPositio_97e2a326(v_110);
{ let __nm_s = t_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d45d6f07::C0(__f0) => {
let mut v_112: Tstrata_types_IndexPosition;
let mut t_113: Tstrata_types_PageCursor;
v_112 = __f0;
t_113 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(v_112)) };
r_115 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_113)) };
}
__nm_Tstrata_types_Result_d45d6f07::C1(__f0) => {
r_115 = __nm_c4c7638dc76247297();
}
_ => {
__nm_trap();
}
}
}
r_117 = r_115;
}
__nm_Tstrata_types_Result_9fb7268b::C1(__f0) => {
r_117 = __nm_c4c7638dc76247297();
}
_ => {
__nm_trap();
}
}
}
r_118 = r_117;
}
_ => {
__nm_trap();
}
}
}
r_119 = r_118;
}
r_172 = r_119;
return r_172;
}

pub fn k_strata_substrate_project_decode_cursor_4ef8bafe_o2(mut x_20: Big, mut x_18: Arc<String>, mut x_12: Arc<String>) -> Tstd_Option_05b8896e {
let mut t_120: Big;
let mut t_121: Arc<Vec<Big>>;
let mut t_122: u8;
let mut t_124: u64;
let mut t_125: u64;
let mut x_135: u8;
let mut t_136: Big;
let mut t_137: u8;
let mut t_138: u8;
let mut t_139: u8;
let mut r_171: Tstd_Option_05b8896e;
let mut r_172: Tstd_Option_05b8896e;
t_120 = Big::S(0i64);
t_121 = k_std_array_range_b5e8a0dd_u(t_120, x_20.clone());
t_122 = 1u8;
t_124 = 0u64;
t_125 = (t_121.len() as u64);
'l_L_126: loop {
__nm_tick("strata.substrate.project.decode_cursor");
let mut t_123: Big;
let mut t_127: Big;
let mut t_128: u8;
let mut x_129: Big;
let mut t_130: Big;
let mut t_131: u8;
let mut t_132: Big;
let mut t_133: u8;
let mut t_134: u8;
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = t_121[__nm_ix(t_124)].clone();
t_127 = __nm_bofu(((__nm_sblen(&*{x_18.clone()})) as u128));
if (((__nm_blt(t_123.clone(), Big::S(0i64))) | (__nm_ble(t_127, t_123.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"str.byteAt: index out of range"});
} else {
}
t_128 = __nm_sbat(&*{x_18.clone()}, ((__nm_btos(t_123)) as u64));
x_129 = __nm_bofu(((t_128) as u128));
t_130 = Big::S(48i64);
t_131 = __nm_ble(t_130, x_129.clone());
t_132 = Big::S(57i64);
t_133 = __nm_ble(x_129, t_132);
t_134 = ((t_131) & (t_133));
t_122 = ((t_122) & (t_134));
t_124 = (t_124).wrapping_add(1u64);
}
x_135 = t_122;
t_136 = Big::S(0i64);
t_137 = __nm_beq(x_20.clone(), t_136);
t_138 = ((x_135) ^ (1u8));
t_139 = ((t_137) | (t_138));
if (t_139) != 0 {
r_171 = __nm_c4c7638dc76247297();
} else {
let mut t_140: Big;
let mut t_141: Arc<Vec<Big>>;
let mut t_142: Big;
let mut t_143: Big;
let mut t_145: u64;
let mut t_146: u64;
let mut x_155: Big;
let mut t_156: u8;
let mut r_170: Tstd_Option_05b8896e;
t_140 = Big::S(0i64);
t_141 = k_std_array_range_b5e8a0dd_u(t_140, x_20);
t_142 = Big::S(0i64);
t_143 = t_142;
t_145 = 0u64;
t_146 = (t_141.len() as u64);
'l_L_147: loop {
__nm_tick("strata.substrate.project.decode_cursor");
let mut t_144: Big;
let mut t_148: Big;
let mut t_149: Big;
let mut t_150: Big;
let mut t_151: u8;
let mut t_152: Big;
let mut t_153: Big;
let mut t_154: Big;
if ((((t_145) >= (t_146)) as u8)) != 0 {
break 'l_L_147;
} else {
}
t_144 = t_141[__nm_ix(t_145)].clone();
t_148 = Big::S(10i64);
t_149 = __nm_bmul(t_143, t_148);
t_150 = __nm_bofu(((__nm_sblen(&*{x_18.clone()})) as u128));
if (((__nm_blt(t_144.clone(), Big::S(0i64))) | (__nm_ble(t_150, t_144.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"str.byteAt: index out of range"});
} else {
}
t_151 = __nm_sbat(&*{x_18.clone()}, ((__nm_btos(t_144)) as u64));
t_152 = __nm_bofu(((t_151) as u128));
t_153 = Big::S(48i64);
t_154 = __nm_bsub(t_152, t_153);
t_143 = __nm_badd(t_149, t_154);
t_145 = (t_145).wrapping_add(1u64);
}
x_155 = t_143;
t_156 = __nm_seq(&*{x_12.clone()}, &*{"a"});
if (t_156) != 0 {
let mut t_157: Big;
let mut t_158: u8;
let mut r_162: Tstd_Option_05b8896e;
t_157 = k_strata_substrate_project_decode_cursor_4ef8bafe_k972741c8();
t_158 = __nm_ble(x_155.clone(), t_157);
if (t_158) != 0 {
let mut t_159: u64;
let mut t_160: Tstrata_types_RecordId;
let mut t_161: Tstrata_types_PageCursor;
if (((__nm_blt(x_155.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), x_155.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"u64 out of range"});
} else {
}
t_159 = ((__nm_btos(x_155)) as u64);
t_160 = Tstrata_types_RecordId { f_0: t_159 };
t_161 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(t_160)) };
r_162 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_161)) };
} else {
r_162 = __nm_c4c7638dc76247297();
}
r_170 = r_162;
} else {
let mut t_163: u8;
let mut r_169: Tstd_Option_05b8896e;
t_163 = __nm_seq(&*{x_12}, &*{"o"});
if (t_163) != 0 {
let mut t_164: Big;
let mut t_165: u8;
let mut r_168: Tstd_Option_05b8896e;
t_164 = Big::S(4294967295i64);
t_165 = __nm_ble(x_155.clone(), t_164);
if (t_165) != 0 {
let mut t_166: u32;
let mut t_167: Tstrata_types_PageCursor;
if (((__nm_blt(x_155.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), x_155.clone())))) != 0 {
__nm_fail("strata.substrate.project.decode_cursor", &*{"u32 out of range"});
} else {
}
t_166 = ((__nm_btos(x_155)) as u32);
t_167 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C1(t_166)) };
r_168 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_167)) };
} else {
r_168 = __nm_c4c7638dc76247297();
}
r_169 = r_168;
} else {
r_169 = __nm_c4c7638dc76247297();
}
r_170 = r_169;
}
r_171 = r_170;
}
r_172 = r_171;
return r_172;
}

pub fn k_strata_substrate_project_encode_cursor_a3366b75(mut a0: Tstrata_types_PageCursor) -> Arc<String> {
let mut r_29: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
let mut v_0: Tstrata_types_RecordId;
let mut t_1: Big;
let mut t_2: Arc<String>;
v_0 = __f0;
t_1 = __nm_bofu(((v_0.f_0) as u128));
t_2 = __nm_bdec(t_1);
r_29 = __nm_cat(__nm_tbc6f9628ae35013a(), &*{t_2});
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
let mut v_3: u32;
let mut t_4: Big;
let mut t_5: Arc<String>;
v_3 = __f0;
t_4 = __nm_bofu(((v_3) as u128));
t_5 = __nm_bdec(t_4);
r_29 = __nm_cat(__nm_ta1e25b2e73f9a2a7(), &*{t_5});
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
let mut v_6: Tstrata_types_IndexPosition;
let mut x_7: Arc<String>;
let mut t_8: Arc<Vec<u8>>;
let mut t_9: Arc<String>;
let mut t_11: u64;
let mut t_12: u64;
v_6 = __f0;
x_7 = k_strata_kernel_json_str_types_IndexPositi_cd796eea(v_6);
t_8 = k_std_str_bytes_33c0a508(x_7);
t_9 = __nm_t1817b288f513ba98();
t_11 = 0u64;
t_12 = (t_8.len() as u64);
'l_L_13: loop {
__nm_tick("strata.substrate.project.encode_cursor");
let mut t_10: u8;
let mut t_14: Big;
let mut t_15: Big;
let mut x_16: Big;
let mut t_17: Big;
let mut t_18: Big;
let mut x_19: Big;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u64;
let mut t_23: Arc<String>;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: u64;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_8[__nm_ix(t_11)].clone();
t_14 = __nm_bofu(((t_10) as u128));
t_15 = Big::S(16i64);
if (__nm_beq(t_15.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*{"division by zero"});
} else {
}
x_16 = __nm_bediv(t_14, t_15);
t_17 = __nm_bofu(((t_10) as u128));
t_18 = Big::S(16i64);
if (__nm_beq(t_18.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*{"division by zero"});
} else {
}
x_19 = __nm_bemod(t_17, t_18);
t_20 = Big::S(1i64);
t_21 = __nm_bofu(((__nm_sblen(&*{"0123456789abcdef"})) as u128));
if (((__nm_blt(x_16.clone(), Big::S(0i64))) | (((__nm_blt(t_20.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), x_16.clone())) | (__nm_blt(__nm_bsub(t_21.clone(), x_16.clone()), t_20.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*{"str.slice: range out of bounds"});
} else {
}
t_22 = (((__nm_btos(x_16.clone())) as u64)).wrapping_add(((__nm_btos(t_20.clone())) as u64));
if ((((((__nm_sbound(&*{"0123456789abcdef"}, ((__nm_btos(x_16.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{"0123456789abcdef"}, t_22)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*{"str.slice: not on character boundaries"});
} else {
}
t_23 = __nm_sslice(&*{"0123456789abcdef"}, ((__nm_btos(x_16)) as u64), ((__nm_btos(t_20)) as u64));
t_24 = Big::S(1i64);
t_25 = __nm_bofu(((__nm_sblen(&*{"0123456789abcdef"})) as u128));
if (((__nm_blt(x_19.clone(), Big::S(0i64))) | (((__nm_blt(t_24.clone(), Big::S(0i64))) | (((__nm_blt(t_25.clone(), x_19.clone())) | (__nm_blt(__nm_bsub(t_25.clone(), x_19.clone()), t_24.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*{"str.slice: range out of bounds"});
} else {
}
t_26 = (((__nm_btos(x_19.clone())) as u64)).wrapping_add(((__nm_btos(t_24.clone())) as u64));
if ((((((__nm_sbound(&*{"0123456789abcdef"}, ((__nm_btos(x_19.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{"0123456789abcdef"}, t_26)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.encode_cursor", &*{"str.slice: not on character boundaries"});
} else {
}
t_27 = __nm_sslice(&*{"0123456789abcdef"}, ((__nm_btos(x_19)) as u64), ((__nm_btos(t_24)) as u64));
t_28 = __nm_cat(t_23, &*{t_27});
t_9 = __nm_cat(t_9, &*{t_28});
t_11 = (t_11).wrapping_add(1u64);
}
r_29 = t_9;
}
_ => {
__nm_trap();
}
}
}
return r_29;
}

pub fn k_strata_substrate_project_groups_by_row_35ceed2b(mut a0: Arc<Vec<Tstd_Tuple2_f948a5d9>>) -> Tstd_Map_4c38d920 {
let mut t_0: Tstd_Map_4c38d920;
let mut t_1: Tstd_Map_4c38d920;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_empty_cd09f985();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.substrate.project.groups_by_row");
let mut t_2: Tstd_Tuple2_f948a5d9;
let mut t_6: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_7: Tstd_Option_92efdeff;
let mut r_9: Arc<Vec<Tstrata_substrate_project_RowGroup>>;
let mut x_10: Arc<Vec<Tstrata_substrate_project_RowGroup>>;
let mut t_11: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_12: Arc<Vec<Tstrata_substrate_project_RowGroup>>;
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
let mut v_8: Arc<Vec<Tstrata_substrate_project_RowGroup>>;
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

pub fn k_strata_substrate_project_groups_by_row_35ceed2b_k530935a4() -> Arc<Vec<Tstrata_substrate_project_RowGroup>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_project_groups_by_row_35ceed2b_k530935a4, k_strata_substrate_project_groups_by_row_35ceed2b_k530935a4__nm_init)) }

pub fn k_strata_substrate_project_match_route_b0e7ff1f(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_c7b2ba11> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Option_c7b2ba11 { k_strata_substrate_project_match_route_b0e7ff1f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_c7b2ba11>) };
}

fn k_strata_substrate_project_match_route_b0e7ff1f_k11eb0364__nm_init() -> Tstd_Tuple2_809a89e4 {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = Big::S(0i64);
return Tstd_Tuple2_809a89e4 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_k11eb0364() -> Tstd_Tuple2_809a89e4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_project_match_route_b0e7ff1f_k11eb0364, k_strata_substrate_project_match_route_b0e7ff1f_k11eb0364__nm_init)) }

pub fn k_strata_substrate_project_match_route_b0e7ff1f_l_0(mut cp_36: Tstrata_types_TenantSchema, mut a0: Arc<String>) -> Tstd_Option_c7b2ba11 {
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Arc<Vec<Big>>;
let mut t_4: Tstd_Tuple2_809a89e4;
let mut t_5: Tstd_Tuple2_809a89e4;
let mut t_7: u64;
let mut t_8: u64;
let mut x_24: Tstd_Tuple2_809a89e4;
let mut t_25: Big;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: u8;
let mut r_34: Arc<Vec<Arc<String>>>;
let mut x_35: Arc<Vec<Arc<String>>>;
let mut t_37: Arc<Vec<Tstrata_types_ViewDef>>;
let mut t_38: Tstd_Option_7ef08ce2;
let mut t_39: Tstd_Option_7ef08ce2;
let mut t_41: u64;
let mut t_42: u64;
let mut r_134: Tstd_Option_c7b2ba11;
t_1 = Big::S(0i64);
t_2 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_3 = k_std_array_range_b5e8a0dd_u(t_1, t_2);
t_4 = k_strata_substrate_project_match_route_b0e7ff1f_k11eb0364();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.project.match_route");
let mut t_6: Big;
let mut t_10: Big;
let mut t_11: u8;
let mut t_12: u8;
let mut r_23: Tstd_Tuple2_809a89e4;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_ble(t_10, t_6.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.byteAt: index out of range"});
} else {
}
t_11 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_6.clone())) as u64));
t_12 = (((t_11) == (47u8)) as u8);
if (t_12) != 0 {
r_23 = k_strata_substrate_project_match_route_b0e7ff1f_l_0_o0(t_6, t_5, a0.clone());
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
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: u64;
let mut t_33: Arc<String>;
t_29 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_30 = __nm_bsub(t_29, x_24.f_1.clone());
t_31 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_24.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), Big::S(0i64))) | (((__nm_blt(t_31.clone(), x_24.f_1.clone())) | (__nm_blt(__nm_bsub(t_31.clone(), x_24.f_1.clone()), t_30.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: range out of bounds"});
} else {
}
t_32 = (((__nm_btos(x_24.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_30.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(x_24.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_32)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: not on character boundaries"});
} else {
}
t_33 = __nm_sslice(&*{a0}, ((__nm_btos(x_24.f_1)) as u64), ((__nm_btos(t_30)) as u64));
r_34 = { let mut __t = x_24.f_0; let __v = t_33; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
x_35 = r_34;
t_37 = k_std_map_values_24f5f66b(cp_36.f_9);
t_38 = __nm_c00f09d012f690c11();
t_39 = t_38;
t_41 = 0u64;
t_42 = (t_37.len() as u64);
'l_L_43: loop {
__nm_tick("strata.substrate.project.match_route");
let mut t_40: Tstrata_types_ViewDef;
let mut x_44: Arc<String>;
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: Arc<Vec<Big>>;
let mut t_48: Tstd_Tuple2_809a89e4;
let mut t_49: Tstd_Tuple2_809a89e4;
let mut t_51: u64;
let mut t_52: u64;
let mut x_68: Tstd_Tuple2_809a89e4;
let mut t_69: Big;
let mut t_70: Big;
let mut t_71: Big;
let mut t_72: u8;
let mut r_78: Arc<Vec<Arc<String>>>;
let mut x_79: Arc<Vec<Arc<String>>>;
let mut x_80: Big;
let mut x_81: Big;
let mut t_82: u8;
let mut r_131: Tstd_Option_7ef08ce2;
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
let mut t_50: Big;
let mut t_54: Big;
let mut t_55: u8;
let mut t_56: u8;
let mut r_67: Tstd_Tuple2_809a89e4;
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = t_47[__nm_ix(t_51)].clone();
t_54 = __nm_bofu(((__nm_sblen(&*{x_44.clone()})) as u128));
if (((__nm_blt(t_50.clone(), Big::S(0i64))) | (__nm_ble(t_54, t_50.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.byteAt: index out of range"});
} else {
}
t_55 = __nm_sbat(&*{x_44.clone()}, ((__nm_btos(t_50.clone())) as u64));
t_56 = (((t_55) == (47u8)) as u8);
if (t_56) != 0 {
r_67 = k_strata_substrate_project_match_route_b0e7ff1f_l_0_o1(t_50, t_49, x_44.clone());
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
let mut t_73: Big;
let mut t_74: Big;
let mut t_75: Big;
let mut t_76: u64;
let mut t_77: Arc<String>;
t_73 = __nm_bofu(((__nm_sblen(&*{x_44.clone()})) as u128));
t_74 = __nm_bsub(t_73, x_68.f_1.clone());
t_75 = __nm_bofu(((__nm_sblen(&*{x_44.clone()})) as u128));
if (((__nm_blt(x_68.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_74.clone(), Big::S(0i64))) | (((__nm_blt(t_75.clone(), x_68.f_1.clone())) | (__nm_blt(__nm_bsub(t_75.clone(), x_68.f_1.clone()), t_74.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: range out of bounds"});
} else {
}
t_76 = (((__nm_btos(x_68.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_74.clone())) as u64));
if ((((((__nm_sbound(&*{x_44.clone()}, ((__nm_btos(x_68.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_44.clone()}, t_76)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: not on character boundaries"});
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
r_131 = k_strata_substrate_project_match_route_b0e7ff1f_l_0_o2(x_79, x_35.clone(), x_80, t_39, t_40);
} else {
r_131 = t_39;
}
t_39 = r_131;
t_41 = (t_41).wrapping_add(1u64);
}
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7ef08ce2::C0 => {
r_134 = __nm_cb8fb16ff4ec717e4();
}
__nm_Tstd_Option_7ef08ce2::C1(__f0) => {
let mut v_132: Tstd_Tuple3_cb3e466d;
let mut t_133: Tstd_Tuple2_513366cc;
v_132 = __f0;
t_133 = Tstd_Tuple2_513366cc { f_0: v_132.f_1, f_1: v_132.f_2 };
r_134 = Tstd_Option_c7b2ba11 { v: Arc::new(__nm_Tstd_Option_c7b2ba11::C1(t_133)) };
}
_ => {
__nm_trap();
}
}
}
return r_134;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_l_0_o0(mut t_6: Big, mut t_5: Tstd_Tuple2_809a89e4, mut a0: Arc<String>) -> Tstd_Tuple2_809a89e4 {
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: u8;
let mut r_20: Arc<Vec<Arc<String>>>;
let mut t_21: Big;
let mut t_22: Big;
let mut r_23: Tstd_Tuple2_809a89e4;
t_13 = __nm_bsub(t_6.clone(), t_5.f_1.clone());
t_14 = Big::S(0i64);
t_15 = __nm_beq(t_13, t_14);
if (t_15) != 0 {
r_20 = t_5.f_0;
} else {
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: u64;
let mut t_19: Arc<String>;
t_16 = __nm_bsub(t_6.clone(), t_5.f_1.clone());
t_17 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), Big::S(0i64))) | (((__nm_blt(t_17.clone(), t_5.f_1.clone())) | (__nm_blt(__nm_bsub(t_17.clone(), t_5.f_1.clone()), t_16.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: range out of bounds"});
} else {
}
t_18 = (((__nm_btos(t_5.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_16.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_5.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_18)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: not on character boundaries"});
} else {
}
t_19 = __nm_sslice(&*{a0}, ((__nm_btos(t_5.f_1)) as u64), ((__nm_btos(t_16)) as u64));
r_20 = { let mut __t = t_5.f_0; let __v = t_19; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
t_21 = Big::S(1i64);
t_22 = __nm_badd(t_6, t_21);
r_23 = Tstd_Tuple2_809a89e4 { f_0: r_20, f_1: t_22 };
return r_23;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_l_0_o1(mut t_50: Big, mut t_49: Tstd_Tuple2_809a89e4, mut x_44: Arc<String>) -> Tstd_Tuple2_809a89e4 {
let mut t_57: Big;
let mut t_58: Big;
let mut t_59: u8;
let mut r_64: Arc<Vec<Arc<String>>>;
let mut t_65: Big;
let mut t_66: Big;
let mut r_67: Tstd_Tuple2_809a89e4;
t_57 = __nm_bsub(t_50.clone(), t_49.f_1.clone());
t_58 = Big::S(0i64);
t_59 = __nm_beq(t_57, t_58);
if (t_59) != 0 {
r_64 = t_49.f_0;
} else {
let mut t_60: Big;
let mut t_61: Big;
let mut t_62: u64;
let mut t_63: Arc<String>;
t_60 = __nm_bsub(t_50.clone(), t_49.f_1.clone());
t_61 = __nm_bofu(((__nm_sblen(&*{x_44.clone()})) as u128));
if (((__nm_blt(t_49.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_60.clone(), Big::S(0i64))) | (((__nm_blt(t_61.clone(), t_49.f_1.clone())) | (__nm_blt(__nm_bsub(t_61.clone(), t_49.f_1.clone()), t_60.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: range out of bounds"});
} else {
}
t_62 = (((__nm_btos(t_49.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_60.clone())) as u64));
if ((((((__nm_sbound(&*{x_44.clone()}, ((__nm_btos(t_49.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_44.clone()}, t_62)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: not on character boundaries"});
} else {
}
t_63 = __nm_sslice(&*{x_44}, ((__nm_btos(t_49.f_1)) as u64), ((__nm_btos(t_60)) as u64));
r_64 = { let mut __t = t_49.f_0; let __v = t_63; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
t_65 = Big::S(1i64);
t_66 = __nm_badd(t_50, t_65);
r_67 = Tstd_Tuple2_809a89e4 { f_0: r_64, f_1: t_66 };
return r_67;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_l_0_o2(mut x_79: Arc<Vec<Arc<String>>>, mut x_35: Arc<Vec<Arc<String>>>, mut x_80: Big, mut t_39: Tstd_Option_7ef08ce2, mut t_40: Tstrata_types_ViewDef) -> Tstd_Option_7ef08ce2 {
let mut t_92: Arc<dyn Fn(Big) -> u8>;
let mut t_93: Big;
let mut t_94: Arc<Vec<Big>>;
let mut t_95: u8;
let mut r_130: Tstd_Option_7ef08ce2;
let mut r_131: Tstd_Option_7ef08ce2;
t_92 = { let __c0 = x_79.clone(); let __c1 = x_35.clone(); (Arc::new(move |_a0: Big| -> u8 { k_strata_substrate_project_match_route_b0e7ff1f_l_83(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
t_93 = Big::S(0i64);
t_94 = k_std_array_range_b5e8a0dd_u(t_93, x_80.clone());
t_95 = k_std_array_all_12daa9cd_u(t_92, t_94);
if (t_95) != 0 {
let mut t_96: Big;
let mut t_97: Arc<Vec<Big>>;
let mut t_98: Tstd_Map_f7883c28;
let mut t_99: Tstd_Map_f7883c28;
let mut t_101: u64;
let mut t_102: u64;
let mut x_118: Tstd_Map_f7883c28;
let mut t_121: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_122: Arc<Vec<Arc<String>>>;
let mut x_123: Big;
let mut r_129: Tstd_Option_7ef08ce2;
t_96 = Big::S(0i64);
t_97 = k_std_array_range_b5e8a0dd_u(t_96, x_80);
t_98 = k_std_map_empty_e9a3753c();
t_99 = t_98;
t_101 = 0u64;
t_102 = (t_97.len() as u64);
'l_L_103: loop {
__nm_tick("strata.substrate.project.match_route");
let mut t_100: Big;
let mut t_104: Big;
let mut x_105: Arc<String>;
let mut t_106: u8;
let mut r_117: Tstd_Map_f7883c28;
if ((((t_101) >= (t_102)) as u8)) != 0 {
break 'l_L_103;
} else {
}
t_100 = t_97[__nm_ix(t_101)].clone();
t_104 = __nm_bofu((((x_79.len() as u64)) as u128));
if (((__nm_blt(t_100.clone(), Big::S(0i64))) | (__nm_ble(t_104, t_100.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"array: out of bounds"});
} else {
}
x_105 = x_79[__nm_ix(((__nm_btos(t_100.clone())) as u64))].clone();
t_106 = k_std_str_starts_with_27c40306_u(x_105.clone(), __nm_t51426dc2863367d8());
if (t_106) != 0 {
let mut t_107: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_108: Big;
let mut t_109: Big;
let mut t_110: Big;
let mut t_111: Big;
let mut t_112: Big;
let mut t_113: u64;
let mut t_114: Arc<String>;
let mut t_115: Big;
let mut t_116: Arc<String>;
t_107 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_108 = Big::S(1i64);
t_109 = __nm_bofu(((__nm_sblen(&*{x_105.clone()})) as u128));
t_110 = Big::S(1i64);
t_111 = __nm_bsub(t_109, t_110);
t_112 = __nm_bofu(((__nm_sblen(&*{x_105.clone()})) as u128));
if (((__nm_blt(t_108.clone(), Big::S(0i64))) | (((__nm_blt(t_111.clone(), Big::S(0i64))) | (((__nm_blt(t_112.clone(), t_108.clone())) | (__nm_blt(__nm_bsub(t_112.clone(), t_108.clone()), t_111.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: range out of bounds"});
} else {
}
t_113 = (((__nm_btos(t_108.clone())) as u64)).wrapping_add(((__nm_btos(t_111.clone())) as u64));
if ((((((__nm_sbound(&*{x_105.clone()}, ((__nm_btos(t_108.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_105.clone()}, t_113)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: not on character boundaries"});
} else {
}
t_114 = __nm_sslice(&*{x_105}, ((__nm_btos(t_108)) as u64), ((__nm_btos(t_111)) as u64));
t_115 = __nm_bofu((((x_35.len() as u64)) as u128));
if (((__nm_blt(t_100.clone(), Big::S(0i64))) | (__nm_ble(t_115, t_100.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"array: out of bounds"});
} else {
}
t_116 = x_35[__nm_ix(((__nm_btos(t_100)) as u64))].clone();
r_117 = k_std_map_insert_4382fd7b_u(t_107, t_99, t_114, t_116);
} else {
r_117 = t_99;
}
t_99 = r_117;
t_101 = (t_101).wrapping_add(1u64);
}
x_118 = t_99;
t_121 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_project_match_route_b0e7ff1f_l_119(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_122 = k_std_array_filter_f106dbf4_u(t_121, x_79);
x_123 = __nm_bofu(((({t_122}.len() as u64)) as u128));
{ let __nm_s = t_39.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7ef08ce2::C0 => {
let mut t_124: Tstd_Tuple3_cb3e466d;
t_124 = Tstd_Tuple3_cb3e466d { f_0: x_123, f_1: t_40, f_2: x_118 };
r_129 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C1(t_124)) };
}
__nm_Tstd_Option_7ef08ce2::C1(__f0) => {
let mut v_125: Tstd_Tuple3_cb3e466d;
let mut t_126: u8;
let mut r_128: Tstd_Option_7ef08ce2;
v_125 = __f0.clone();
t_126 = __nm_blt(v_125.f_0, x_123.clone());
if (t_126) != 0 {
let mut t_127: Tstd_Tuple3_cb3e466d;
t_127 = Tstd_Tuple3_cb3e466d { f_0: x_123, f_1: t_40, f_2: x_118 };
r_128 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C1(t_127)) };
} else {
r_128 = t_39;
}
r_129 = r_128;
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
} else {
r_130 = t_39;
}
r_131 = r_130;
return r_131;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_l_119(mut a0: Arc<String>) -> u8 {
let mut t_120: u8;
t_120 = k_std_str_starts_with_27c40306_u(a0, __nm_t51426dc2863367d8());
return ((t_120) ^ (1u8));
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_l_83(mut cp_84: Arc<Vec<Arc<String>>>, mut cp_87: Arc<Vec<Arc<String>>>, mut a0: Big) -> u8 {
let mut t_85: Big;
let mut x_86: Arc<String>;
let mut t_88: Big;
let mut x_89: Arc<String>;
let mut t_90: u8;
let mut r_91: u8;
t_85 = __nm_bofu((((cp_84.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_85, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"array: out of bounds"});
} else {
}
x_86 = {cp_84}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_88 = __nm_bofu((((cp_87.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_88, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"array: out of bounds"});
} else {
}
x_89 = {cp_87}[__nm_ix(((__nm_btos(a0)) as u64))].clone();
t_90 = k_std_str_starts_with_27c40306_u(x_86.clone(), __nm_t51426dc2863367d8());
if (t_90) != 0 {
r_91 = 1u8;
} else {
r_91 = __nm_seq(&*{x_86}, &*{x_89});
}
return r_91;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_c7b2ba11 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Big>>;
let mut t_3: Tstd_Tuple2_809a89e4;
let mut t_4: Tstd_Tuple2_809a89e4;
let mut t_6: u64;
let mut t_7: u64;
let mut x_23: Tstd_Tuple2_809a89e4;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Big;
let mut t_27: u8;
let mut r_33: Arc<Vec<Arc<String>>>;
let mut x_34: Arc<Vec<Arc<String>>>;
let mut t_35: Arc<Vec<Tstrata_types_ViewDef>>;
let mut t_36: Tstd_Option_7ef08ce2;
let mut t_37: Tstd_Option_7ef08ce2;
let mut t_39: u64;
let mut t_40: u64;
let mut r_132: Tstd_Option_c7b2ba11;
t_0 = Big::S(0i64);
t_1 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = k_strata_substrate_project_match_route_b0e7ff1f_u_k4d06c59b();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.substrate.project.match_route");
let mut t_5: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut t_11: u8;
let mut r_22: Tstd_Tuple2_809a89e4;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_9, t_5.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.byteAt: index out of range"});
} else {
}
t_10 = __nm_sbat(&*{a1.clone()}, ((__nm_btos(t_5.clone())) as u64));
t_11 = (((t_10) == (47u8)) as u8);
if (t_11) != 0 {
r_22 = k_strata_substrate_project_match_route_b0e7ff1f_u_o0(t_5, t_4, a1.clone());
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
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: u64;
let mut t_32: Arc<String>;
t_28 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
t_29 = __nm_bsub(t_28, x_23.f_1.clone());
t_30 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
if (((__nm_blt(x_23.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_29.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), x_23.f_1.clone())) | (__nm_blt(__nm_bsub(t_30.clone(), x_23.f_1.clone()), t_29.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: range out of bounds"});
} else {
}
t_31 = (((__nm_btos(x_23.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_29.clone())) as u64));
if ((((((__nm_sbound(&*{a1.clone()}, ((__nm_btos(x_23.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.clone()}, t_31)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: not on character boundaries"});
} else {
}
t_32 = __nm_sslice(&*{a1}, ((__nm_btos(x_23.f_1)) as u64), ((__nm_btos(t_29)) as u64));
r_33 = { let mut __t = x_23.f_0; let __v = t_32; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
x_34 = r_33;
t_35 = k_std_map_values_24f5f66b(a0.f_9);
t_36 = __nm_c00f09d012f690c11();
t_37 = t_36;
t_39 = 0u64;
t_40 = (t_35.len() as u64);
'l_L_41: loop {
__nm_tick("strata.substrate.project.match_route");
let mut t_38: Tstrata_types_ViewDef;
let mut x_42: Arc<String>;
let mut t_43: Big;
let mut t_44: Big;
let mut t_45: Arc<Vec<Big>>;
let mut t_46: Tstd_Tuple2_809a89e4;
let mut t_47: Tstd_Tuple2_809a89e4;
let mut t_49: u64;
let mut t_50: u64;
let mut x_66: Tstd_Tuple2_809a89e4;
let mut t_67: Big;
let mut t_68: Big;
let mut t_69: Big;
let mut t_70: u8;
let mut r_76: Arc<Vec<Arc<String>>>;
let mut x_77: Arc<Vec<Arc<String>>>;
let mut x_78: Big;
let mut x_79: Big;
let mut t_80: u8;
let mut r_129: Tstd_Option_7ef08ce2;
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
let mut t_48: Big;
let mut t_52: Big;
let mut t_53: u8;
let mut t_54: u8;
let mut r_65: Tstd_Tuple2_809a89e4;
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = t_45[__nm_ix(t_49)].clone();
t_52 = __nm_bofu(((__nm_sblen(&*{x_42.clone()})) as u128));
if (((__nm_blt(t_48.clone(), Big::S(0i64))) | (__nm_ble(t_52, t_48.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.byteAt: index out of range"});
} else {
}
t_53 = __nm_sbat(&*{x_42.clone()}, ((__nm_btos(t_48.clone())) as u64));
t_54 = (((t_53) == (47u8)) as u8);
if (t_54) != 0 {
r_65 = k_strata_substrate_project_match_route_b0e7ff1f_u_o1(t_48, t_47, x_42.clone());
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
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: Big;
let mut t_74: u64;
let mut t_75: Arc<String>;
t_71 = __nm_bofu(((__nm_sblen(&*{x_42.clone()})) as u128));
t_72 = __nm_bsub(t_71, x_66.f_1.clone());
t_73 = __nm_bofu(((__nm_sblen(&*{x_42.clone()})) as u128));
if (((__nm_blt(x_66.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_72.clone(), Big::S(0i64))) | (((__nm_blt(t_73.clone(), x_66.f_1.clone())) | (__nm_blt(__nm_bsub(t_73.clone(), x_66.f_1.clone()), t_72.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: range out of bounds"});
} else {
}
t_74 = (((__nm_btos(x_66.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_72.clone())) as u64));
if ((((((__nm_sbound(&*{x_42.clone()}, ((__nm_btos(x_66.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_42.clone()}, t_74)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: not on character boundaries"});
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
r_129 = k_strata_substrate_project_match_route_b0e7ff1f_u_o2(x_77, x_34.clone(), x_78, t_37, t_38);
} else {
r_129 = t_37;
}
t_37 = r_129;
t_39 = (t_39).wrapping_add(1u64);
}
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7ef08ce2::C0 => {
r_132 = __nm_cb8fb16ff4ec717e4();
}
__nm_Tstd_Option_7ef08ce2::C1(__f0) => {
let mut v_130: Tstd_Tuple3_cb3e466d;
let mut t_131: Tstd_Tuple2_513366cc;
v_130 = __f0;
t_131 = Tstd_Tuple2_513366cc { f_0: v_130.f_1, f_1: v_130.f_2 };
r_132 = Tstd_Option_c7b2ba11 { v: Arc::new(__nm_Tstd_Option_c7b2ba11::C1(t_131)) };
}
_ => {
__nm_trap();
}
}
}
return r_132;
}

fn k_strata_substrate_project_match_route_b0e7ff1f_u_k4d06c59b__nm_init() -> Tstd_Tuple2_809a89e4 {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = Big::S(0i64);
return Tstd_Tuple2_809a89e4 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_k4d06c59b() -> Tstd_Tuple2_809a89e4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_project_match_route_b0e7ff1f_u_k4d06c59b, k_strata_substrate_project_match_route_b0e7ff1f_u_k4d06c59b__nm_init)) }

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_l_117(mut a0: Arc<String>) -> u8 {
let mut t_118: u8;
t_118 = k_std_str_starts_with_27c40306_u(a0, __nm_t51426dc2863367d8());
return ((t_118) ^ (1u8));
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_l_81(mut cp_82: Arc<Vec<Arc<String>>>, mut cp_85: Arc<Vec<Arc<String>>>, mut a0: Big) -> u8 {
let mut t_83: Big;
let mut x_84: Arc<String>;
let mut t_86: Big;
let mut x_87: Arc<String>;
let mut t_88: u8;
let mut r_89: u8;
t_83 = __nm_bofu((((cp_82.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_83, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"array: out of bounds"});
} else {
}
x_84 = {cp_82}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_86 = __nm_bofu((((cp_85.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_86, a0.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"array: out of bounds"});
} else {
}
x_87 = {cp_85}[__nm_ix(((__nm_btos(a0)) as u64))].clone();
t_88 = k_std_str_starts_with_27c40306_u(x_84.clone(), __nm_t51426dc2863367d8());
if (t_88) != 0 {
r_89 = 1u8;
} else {
r_89 = __nm_seq(&*{x_84}, &*{x_87});
}
return r_89;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_o0(mut t_5: Big, mut t_4: Tstd_Tuple2_809a89e4, mut a1: Arc<String>) -> Tstd_Tuple2_809a89e4 {
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_19: Arc<Vec<Arc<String>>>;
let mut t_20: Big;
let mut t_21: Big;
let mut r_22: Tstd_Tuple2_809a89e4;
t_12 = __nm_bsub(t_5.clone(), t_4.f_1.clone());
t_13 = Big::S(0i64);
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
r_19 = t_4.f_0;
} else {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u64;
let mut t_18: Arc<String>;
t_15 = __nm_bsub(t_5.clone(), t_4.f_1.clone());
t_16 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
if (((__nm_blt(t_4.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), t_4.f_1.clone())) | (__nm_blt(__nm_bsub(t_16.clone(), t_4.f_1.clone()), t_15.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: range out of bounds"});
} else {
}
t_17 = (((__nm_btos(t_4.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_15.clone())) as u64));
if ((((((__nm_sbound(&*{a1.clone()}, ((__nm_btos(t_4.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.clone()}, t_17)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: not on character boundaries"});
} else {
}
t_18 = __nm_sslice(&*{a1}, ((__nm_btos(t_4.f_1)) as u64), ((__nm_btos(t_15)) as u64));
r_19 = { let mut __t = t_4.f_0; let __v = t_18; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
t_20 = Big::S(1i64);
t_21 = __nm_badd(t_5, t_20);
r_22 = Tstd_Tuple2_809a89e4 { f_0: r_19, f_1: t_21 };
return r_22;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_o1(mut t_48: Big, mut t_47: Tstd_Tuple2_809a89e4, mut x_42: Arc<String>) -> Tstd_Tuple2_809a89e4 {
let mut t_55: Big;
let mut t_56: Big;
let mut t_57: u8;
let mut r_62: Arc<Vec<Arc<String>>>;
let mut t_63: Big;
let mut t_64: Big;
let mut r_65: Tstd_Tuple2_809a89e4;
t_55 = __nm_bsub(t_48.clone(), t_47.f_1.clone());
t_56 = Big::S(0i64);
t_57 = __nm_beq(t_55, t_56);
if (t_57) != 0 {
r_62 = t_47.f_0;
} else {
let mut t_58: Big;
let mut t_59: Big;
let mut t_60: u64;
let mut t_61: Arc<String>;
t_58 = __nm_bsub(t_48.clone(), t_47.f_1.clone());
t_59 = __nm_bofu(((__nm_sblen(&*{x_42.clone()})) as u128));
if (((__nm_blt(t_47.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_58.clone(), Big::S(0i64))) | (((__nm_blt(t_59.clone(), t_47.f_1.clone())) | (__nm_blt(__nm_bsub(t_59.clone(), t_47.f_1.clone()), t_58.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: range out of bounds"});
} else {
}
t_60 = (((__nm_btos(t_47.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_58.clone())) as u64));
if ((((((__nm_sbound(&*{x_42.clone()}, ((__nm_btos(t_47.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_42.clone()}, t_60)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: not on character boundaries"});
} else {
}
t_61 = __nm_sslice(&*{x_42}, ((__nm_btos(t_47.f_1)) as u64), ((__nm_btos(t_58)) as u64));
r_62 = { let mut __t = t_47.f_0; let __v = t_61; __nm_push("strata.substrate.project.match_route", &mut __t, __v); __t };
}
t_63 = Big::S(1i64);
t_64 = __nm_badd(t_48, t_63);
r_65 = Tstd_Tuple2_809a89e4 { f_0: r_62, f_1: t_64 };
return r_65;
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_u_o2(mut x_77: Arc<Vec<Arc<String>>>, mut x_34: Arc<Vec<Arc<String>>>, mut x_78: Big, mut t_37: Tstd_Option_7ef08ce2, mut t_38: Tstrata_types_ViewDef) -> Tstd_Option_7ef08ce2 {
let mut t_90: Arc<dyn Fn(Big) -> u8>;
let mut t_91: Big;
let mut t_92: Arc<Vec<Big>>;
let mut t_93: u8;
let mut r_128: Tstd_Option_7ef08ce2;
let mut r_129: Tstd_Option_7ef08ce2;
t_90 = { let __c0 = x_77.clone(); let __c1 = x_34.clone(); (Arc::new(move |_a0: Big| -> u8 { k_strata_substrate_project_match_route_b0e7ff1f_u_l_81(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
t_91 = Big::S(0i64);
t_92 = k_std_array_range_b5e8a0dd_u(t_91, x_78.clone());
t_93 = k_std_array_all_12daa9cd_u(t_90, t_92);
if (t_93) != 0 {
let mut t_94: Big;
let mut t_95: Arc<Vec<Big>>;
let mut t_96: Tstd_Map_f7883c28;
let mut t_97: Tstd_Map_f7883c28;
let mut t_99: u64;
let mut t_100: u64;
let mut x_116: Tstd_Map_f7883c28;
let mut t_119: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_120: Arc<Vec<Arc<String>>>;
let mut x_121: Big;
let mut r_127: Tstd_Option_7ef08ce2;
t_94 = Big::S(0i64);
t_95 = k_std_array_range_b5e8a0dd_u(t_94, x_78);
t_96 = k_std_map_empty_e9a3753c();
t_97 = t_96;
t_99 = 0u64;
t_100 = (t_95.len() as u64);
'l_L_101: loop {
__nm_tick("strata.substrate.project.match_route");
let mut t_98: Big;
let mut t_102: Big;
let mut x_103: Arc<String>;
let mut t_104: u8;
let mut r_115: Tstd_Map_f7883c28;
if ((((t_99) >= (t_100)) as u8)) != 0 {
break 'l_L_101;
} else {
}
t_98 = t_95[__nm_ix(t_99)].clone();
t_102 = __nm_bofu((((x_77.len() as u64)) as u128));
if (((__nm_blt(t_98.clone(), Big::S(0i64))) | (__nm_ble(t_102, t_98.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"array: out of bounds"});
} else {
}
x_103 = x_77[__nm_ix(((__nm_btos(t_98.clone())) as u64))].clone();
t_104 = k_std_str_starts_with_27c40306_u(x_103.clone(), __nm_t51426dc2863367d8());
if (t_104) != 0 {
let mut t_105: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_106: Big;
let mut t_107: Big;
let mut t_108: Big;
let mut t_109: Big;
let mut t_110: Big;
let mut t_111: u64;
let mut t_112: Arc<String>;
let mut t_113: Big;
let mut t_114: Arc<String>;
t_105 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_106 = Big::S(1i64);
t_107 = __nm_bofu(((__nm_sblen(&*{x_103.clone()})) as u128));
t_108 = Big::S(1i64);
t_109 = __nm_bsub(t_107, t_108);
t_110 = __nm_bofu(((__nm_sblen(&*{x_103.clone()})) as u128));
if (((__nm_blt(t_106.clone(), Big::S(0i64))) | (((__nm_blt(t_109.clone(), Big::S(0i64))) | (((__nm_blt(t_110.clone(), t_106.clone())) | (__nm_blt(__nm_bsub(t_110.clone(), t_106.clone()), t_109.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: range out of bounds"});
} else {
}
t_111 = (((__nm_btos(t_106.clone())) as u64)).wrapping_add(((__nm_btos(t_109.clone())) as u64));
if ((((((__nm_sbound(&*{x_103.clone()}, ((__nm_btos(t_106.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_103.clone()}, t_111)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"str.slice: not on character boundaries"});
} else {
}
t_112 = __nm_sslice(&*{x_103}, ((__nm_btos(t_106)) as u64), ((__nm_btos(t_109)) as u64));
t_113 = __nm_bofu((((x_34.len() as u64)) as u128));
if (((__nm_blt(t_98.clone(), Big::S(0i64))) | (__nm_ble(t_113, t_98.clone())))) != 0 {
__nm_fail("strata.substrate.project.match_route", &*{"array: out of bounds"});
} else {
}
t_114 = x_34[__nm_ix(((__nm_btos(t_98)) as u64))].clone();
r_115 = k_std_map_insert_4382fd7b_u(t_105, t_97, t_112, t_114);
} else {
r_115 = t_97;
}
t_97 = r_115;
t_99 = (t_99).wrapping_add(1u64);
}
x_116 = t_97;
t_119 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_project_match_route_b0e7ff1f_u_l_117(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_120 = k_std_array_filter_f106dbf4_u(t_119, x_77);
x_121 = __nm_bofu(((({t_120}.len() as u64)) as u128));
{ let __nm_s = t_37.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7ef08ce2::C0 => {
let mut t_122: Tstd_Tuple3_cb3e466d;
t_122 = Tstd_Tuple3_cb3e466d { f_0: x_121, f_1: t_38, f_2: x_116 };
r_127 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C1(t_122)) };
}
__nm_Tstd_Option_7ef08ce2::C1(__f0) => {
let mut v_123: Tstd_Tuple3_cb3e466d;
let mut t_124: u8;
let mut r_126: Tstd_Option_7ef08ce2;
v_123 = __f0.clone();
t_124 = __nm_blt(v_123.f_0, x_121.clone());
if (t_124) != 0 {
let mut t_125: Tstd_Tuple3_cb3e466d;
t_125 = Tstd_Tuple3_cb3e466d { f_0: x_121, f_1: t_38, f_2: x_116 };
r_126 = Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C1(t_125)) };
} else {
r_126 = t_37;
}
r_127 = r_126;
}
_ => {
__nm_trap();
}
}
}
r_128 = r_127;
} else {
r_128 = t_37;
}
r_129 = r_128;
return r_129;
}

pub fn k_strata_substrate_project_name_for_reader_b941e297(mut a0: Arc<String>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>>> {
return { let __c0 = a0; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>> { k_strata_substrate_project_name_for_reader_b941e297_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>>>) };
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_l_0(mut cp_21: Arc<String>, mut a0: u8) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>> {
return { let __c0 = cp_21; let __c1 = a0; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a> { k_strata_substrate_project_name_for_reader_b941e297_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>>) };
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_l_1(mut cp_19: Arc<String>, mut cp_20: u8, mut a0: u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; let __c1 = cp_19; let __c2 = cp_20; (Arc::new(move |_a0: Tstd_Option_ac72a09a| -> Tstd_Option_ac72a09a { k_strata_substrate_project_name_for_reader_b941e297_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_l_2(mut cp_3: u8, mut cp_4: Arc<String>, mut cp_7: u8, mut a0: Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a {
let mut r_10: u8;
let mut x_11: u8;
let mut r_18: Tstd_Option_ac72a09a;
if (cp_3) != 0 {
r_10 = 1u8;
} else {
let mut t_5: u8;
let mut r_9: u8;
t_5 = __nm_seq(&*{cp_4.clone()}, &*{"everyone"});
if (t_5) != 0 {
r_9 = 1u8;
} else {
let mut t_6: u8;
let mut r_8: u8;
t_6 = __nm_seq(&*{cp_4}, &*{"nobody"});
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut t_15: u8;
let mut t_16: u8;
let mut r_17: Tstd_Option_ac72a09a;
v_12 = __f0;
t_13 = k_std_str_trim_f3b21b62(v_12.clone());
t_14 = __nm_seq(&*{t_13}, &*{""});
t_15 = ((t_14) ^ (1u8));
t_16 = ((x_11) & (t_15));
if (t_16) != 0 {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_12)) };
} else {
r_17 = __nm_ce976b50b3a22bcf2();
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

pub fn k_strata_substrate_project_name_for_reader_b941e297_u(mut a0: Arc<String>, mut a1: u8, mut a2: u8, mut a3: Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a {
let mut r_4: u8;
let mut x_5: u8;
let mut r_12: Tstd_Option_ac72a09a;
if (a2) != 0 {
r_4 = 1u8;
} else {
let mut t_0: u8;
let mut r_3: u8;
t_0 = __nm_seq(&*{a0.clone()}, &*{"everyone"});
if (t_0) != 0 {
r_3 = 1u8;
} else {
let mut t_1: u8;
let mut r_2: u8;
t_1 = __nm_seq(&*{a0}, &*{"nobody"});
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut t_9: u8;
let mut t_10: u8;
let mut r_11: Tstd_Option_ac72a09a;
v_6 = __f0;
t_7 = k_std_str_trim_f3b21b62(v_6.clone());
t_8 = __nm_seq(&*{t_7}, &*{""});
t_9 = ((t_8) ^ (1u8));
t_10 = ((x_5) & (t_9));
if (t_10) != 0 {
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_6)) };
} else {
r_11 = __nm_ce976b50b3a22bcf2();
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
let mut r_1: Tstrata_types_Value;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
v_0 = __f0;
r_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_0.f_0)) };
}
_ => {
r_1 = __nm_c053eefea213274eb();
}
}
}
return r_1;
}

pub fn k_strata_substrate_project_resolved_settin_45e048f0(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0> { k_strata_substrate_project_resolved_settin_45e048f0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0>>) };
}

pub fn k_strata_substrate_project_resolved_settin_45e048f0_l_0(mut cp_17: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0> {
return { let __c0 = cp_17; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_ViewDef| -> Tstd_Map_b87f8db0 { k_strata_substrate_project_resolved_settin_45e048f0_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0>) };
}

pub fn k_strata_substrate_project_resolved_settin_45e048f0_l_1(mut cp_10: Tstrata_types_TenantState, mut cp_11: Tstrata_types_Principal, mut a0: Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0 {
let mut t_2: Tstd_Set_d0358b3b;
let mut t_3: Arc<Vec<Tstrata_types_SettingId>>;
let mut t_4: Tstd_Map_b87f8db0;
let mut t_5: Tstd_Map_b87f8db0;
let mut t_7: u64;
let mut t_8: u64;
t_2 = k_strata_substrate_project_view_settings_0d061544(a0);
t_3 = k_std_set_elements_171b1d66(t_2);
t_4 = k_std_map_empty_19180c08();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.project.resolved_settings");
let mut t_6: Tstrata_types_SettingId;
let mut t_12: Tstrata_types_Result_f4719800;
let mut r_16: Tstd_Map_b87f8db0;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_12 = k_strata_kernel_settings_resolve_93b8e592_u(cp_10.clone(), cp_11.clone(), t_6.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f4719800::C0(__f0) => {
let mut v_13: Tstrata_types_SettingResolution;
let mut t_14: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
r_16 = k_std_map_insert_7d5c74c7_u(t_14, t_5, t_6, v_13.f_1);
}
__nm_Tstrata_types_Result_f4719800::C1(__f0) => {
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
let mut t_0: Tstd_Set_d0358b3b;
let mut t_1: Arc<Vec<Tstrata_types_SettingId>>;
let mut t_2: Tstd_Map_b87f8db0;
let mut t_3: Tstd_Map_b87f8db0;
let mut t_5: u64;
let mut t_6: u64;
t_0 = k_strata_substrate_project_view_settings_0d061544(a2);
t_1 = k_std_set_elements_171b1d66(t_0);
t_2 = k_std_map_empty_19180c08();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.project.resolved_settings");
let mut t_4: Tstrata_types_SettingId;
let mut t_8: Tstrata_types_Result_f4719800;
let mut r_12: Tstd_Map_b87f8db0;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_settings_resolve_93b8e592_u(a0.clone(), a1.clone(), t_4.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f4719800::C0(__f0) => {
let mut v_9: Tstrata_types_SettingResolution;
let mut t_10: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
r_12 = k_std_map_insert_7d5c74c7_u(t_10, t_3, t_4, v_9.f_1);
}
__nm_Tstrata_types_Result_f4719800::C1(__f0) => {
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
let mut t_10: Tstd_Map_7ba94ddd;
let mut t_11: Tstd_Option_e029f5cd;
let mut t_12: Tstd_Option_05b8896e;
t_10 = k_strata_substrate_project_argument_values_d08af4eb_u(cp_5.f_1, cp_6, cp_7, cp_8, cp_9, a0);
t_11 = __nm_c7b2276ccfbf317bf();
t_12 = __nm_c4c7638dc76247297();
return Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C0(cp_5.f_0, t_10, t_11, t_12)) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_u(mut a0: Tstrata_types_ViewSection, mut a1: Tstd_Map_f7883c28, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_0a5a8fca, mut a4: Tstd_Map_b87f8db0, mut a5: Tstrata_types_Value) -> Tstrata_types_ReadRequest {
let mut t_0: Tstd_Map_7ba94ddd;
let mut t_1: Tstd_Option_e029f5cd;
let mut t_2: Tstd_Option_05b8896e;
t_0 = k_strata_substrate_project_argument_values_d08af4eb_u(a0.f_1, a1, a2, a3, a4, a5);
t_1 = __nm_c7b2276ccfbf317bf();
t_2 = __nm_c4c7638dc76247297();
return Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C0(a0.f_0, t_0, t_1, t_2)) };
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
let mut t_6: Tstd_Map_b87f8db0;
let mut t_7: Tstrata_types_Value;
t_6 = k_std_map_empty_19180c08();
t_7 = __nm_c053eefea213274eb();
return k_strata_substrate_project_section_request_ae024f83_u(cp_3, cp_4, cp_5, a0, t_6, t_7);
}

pub fn k_strata_substrate_project_section_request_aebf8a48_u(mut a0: Tstrata_types_ViewSection, mut a1: Tstd_Map_f7883c28, mut a2: Tstd_Map_f7883c28, mut a3: Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest {
let mut t_0: Tstd_Map_b87f8db0;
let mut t_1: Tstrata_types_Value;
t_0 = k_std_map_empty_19180c08();
t_1 = __nm_c053eefea213274eb();
return k_strata_substrate_project_section_request_ae024f83_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_strata_substrate_project_select_fields_ac3a2d80(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstd_Set_9f8c6afd) -> Tstrata_types_Record> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Set_9f8c6afd| -> Tstrata_types_Record { k_strata_substrate_project_select_fields_ac3a2d80_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_9f8c6afd) -> Tstrata_types_Record>) };
}

pub fn k_strata_substrate_project_select_fields_ac3a2d80_l_0(mut cp_1: Tstrata_types_Record, mut a0: Tstd_Set_9f8c6afd) -> Tstrata_types_Record {
let mut t_2: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_3: Tstd_Map_53439446;
let mut t_4: Tstd_Map_53439446;
let mut t_6: u64;
let mut t_7: u64;
let mut x_13: Tstd_Map_53439446;
t_2 = k_std_map_entries_53c3aff2(cp_1.f_6);
t_3 = k_std_map_empty_4af37d18();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.substrate.project.select_fields");
let mut t_5: Tstd_Tuple2_dbd99d95;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_10: u8;
let mut r_12: Tstd_Map_53439446;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_10 = k_std_set_has_f402d93c_u(t_9, a0.clone(), t_5.f_0.clone());
if (t_10) != 0 {
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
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
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_1: Tstd_Map_53439446;
let mut t_2: Tstd_Map_53439446;
let mut t_4: u64;
let mut t_5: u64;
let mut x_11: Tstd_Map_53439446;
t_0 = k_std_map_entries_53c3aff2(a0.f_6);
t_1 = k_std_map_empty_4af37d18();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.project.select_fields");
let mut t_3: Tstd_Tuple2_dbd99d95;
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_8: u8;
let mut r_10: Tstd_Map_53439446;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = k_std_set_has_f402d93c_u(t_7, a1.clone(), t_3.f_0.clone());
if (t_8) != 0 {
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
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

pub fn k_strata_substrate_project_title_field_ec951105_l_0(mut cp_1: Tstrata_types_ObjectTypeDef, mut a0: Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91 {
let mut x_2: Tstd_Map_32c06dab;
let mut t_3: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_4: Tstd_Option_0e9265c3;
let mut t_5: Tstd_Option_0e9265c3;
let mut t_7: u64;
let mut t_8: u64;
let mut x_24: Tstd_Option_0e9265c3;
let mut t_25: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_26: Tstd_Option_0e9265c3;
let mut t_27: Tstd_Option_0e9265c3;
let mut t_29: u64;
let mut t_30: u64;
let mut x_46: Tstd_Option_0e9265c3;
let mut t_47: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_48: Tstd_Option_0e9265c3;
let mut t_49: Tstd_Option_0e9265c3;
let mut t_51: u64;
let mut t_52: u64;
let mut x_65: Tstd_Option_0e9265c3;
let mut r_69: Tstd_Option_0e9265c3;
let mut r_71: Tstd_Option_e67dac91;
let mut x_72: Tstd_Option_e67dac91;
let mut r_80: Tstd_Option_e67dac91;
x_2 = cp_1.f_2;
t_3 = k_std_map_values_e3472a93(x_2.clone());
t_4 = __nm_c40fe626116957586();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.project.title_field");
let mut t_6: Tstrata_types_FieldDef;
let mut r_23: Tstd_Option_0e9265c3;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut r_16: u8;
let mut t_17: u8;
let mut t_18: Arc<String>;
let mut t_19: u8;
let mut t_20: u8;
let mut r_21: Tstd_Option_0e9265c3;
{ let __nm_s = t_6.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_16 = 1u8;
}
_ => {
r_16 = 0u8;
}
}
}
t_17 = ((t_6.f_3.clone()) & (r_16));
t_18 = t_6.f_0.f_0.clone();
t_19 = __nm_seq(&*{t_18}, &*{"title"});
t_20 = ((t_17) & (t_19));
if (t_20) != 0 {
r_21 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_6)) };
} else {
r_21 = __nm_c40fe626116957586();
}
r_23 = r_21;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
r_23 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_23;
t_7 = (t_7).wrapping_add(1u64);
}
x_24 = t_5;
t_25 = k_std_map_values_e3472a93(x_2.clone());
t_26 = __nm_c40fe626116957586();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.project.title_field");
let mut t_28: Tstrata_types_FieldDef;
let mut r_45: Tstd_Option_0e9265c3;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut r_38: u8;
let mut t_39: u8;
let mut t_40: Arc<String>;
let mut t_41: u8;
let mut t_42: u8;
let mut r_43: Tstd_Option_0e9265c3;
{ let __nm_s = t_28.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_38 = 1u8;
}
_ => {
r_38 = 0u8;
}
}
}
t_39 = ((t_28.f_3.clone()) & (r_38));
t_40 = t_28.f_0.f_0.clone();
t_41 = __nm_seq(&*{t_40}, &*{"name"});
t_42 = ((t_39) & (t_41));
if (t_42) != 0 {
r_43 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_28)) };
} else {
r_43 = __nm_c40fe626116957586();
}
r_45 = r_43;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
r_45 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_45;
t_29 = (t_29).wrapping_add(1u64);
}
x_46 = t_27;
t_47 = k_std_map_values_e3472a93(x_2.clone());
t_48 = __nm_c40fe626116957586();
t_49 = t_48;
t_51 = 0u64;
t_52 = (t_47.len() as u64);
'l_L_53: loop {
__nm_tick("strata.substrate.project.title_field");
let mut t_50: Tstrata_types_FieldDef;
let mut r_64: Tstd_Option_0e9265c3;
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = t_47[__nm_ix(t_51)].clone();
{ let __nm_s = t_49.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut r_60: u8;
let mut t_61: u8;
let mut r_62: Tstd_Option_0e9265c3;
{ let __nm_s = t_50.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_60 = 1u8;
}
_ => {
r_60 = 0u8;
}
}
}
t_61 = ((t_50.f_3.clone()) & (r_60));
if (t_61) != 0 {
r_62 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_50)) };
} else {
r_62 = __nm_c40fe626116957586();
}
r_64 = r_62;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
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
{ let __nm_s = x_24.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut r_67: Tstd_Option_0e9265c3;
{ let __nm_s = x_46.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_67 = x_65;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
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
r_69 = x_24;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_71 = __nm_c7d08040f59e2978b();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_70: Tstrata_types_FieldDef;
v_70 = __f0;
r_71 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_70.f_0)) };
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_15e9a4e0::C0 => {
r_80 = x_72;
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
let mut v_73: Tstrata_types_UiPresentation;
let mut r_79: Tstd_Option_e67dac91;
v_73 = __f0;
{ let __nm_s = v_73.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_79 = x_72;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_74: Tstrata_types_FieldId;
let mut t_75: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_76: Tstd_Option_0e9265c3;
let mut r_78: Tstd_Option_e67dac91;
v_74 = __f0;
t_75 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_76 = k_std_map_get_57f6cd71_u(t_75, x_2, v_74);
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_78 = x_72;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_77: Tstrata_types_FieldDef;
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

pub fn k_strata_substrate_project_title_field_ec951105_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91 {
let mut x_0: Tstd_Map_32c06dab;
let mut t_1: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_2: Tstd_Option_0e9265c3;
let mut t_3: Tstd_Option_0e9265c3;
let mut t_5: u64;
let mut t_6: u64;
let mut x_22: Tstd_Option_0e9265c3;
let mut t_23: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_24: Tstd_Option_0e9265c3;
let mut t_25: Tstd_Option_0e9265c3;
let mut t_27: u64;
let mut t_28: u64;
let mut x_44: Tstd_Option_0e9265c3;
let mut t_45: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_46: Tstd_Option_0e9265c3;
let mut t_47: Tstd_Option_0e9265c3;
let mut t_49: u64;
let mut t_50: u64;
let mut x_63: Tstd_Option_0e9265c3;
let mut r_67: Tstd_Option_0e9265c3;
let mut r_69: Tstd_Option_e67dac91;
let mut x_70: Tstd_Option_e67dac91;
let mut r_78: Tstd_Option_e67dac91;
x_0 = a0.f_2;
t_1 = k_std_map_values_e3472a93(x_0.clone());
t_2 = __nm_c40fe626116957586();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.project.title_field");
let mut t_4: Tstrata_types_FieldDef;
let mut r_21: Tstd_Option_0e9265c3;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut r_14: u8;
let mut t_15: u8;
let mut t_16: Arc<String>;
let mut t_17: u8;
let mut t_18: u8;
let mut r_19: Tstd_Option_0e9265c3;
{ let __nm_s = t_4.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_14 = 1u8;
}
_ => {
r_14 = 0u8;
}
}
}
t_15 = ((t_4.f_3.clone()) & (r_14));
t_16 = t_4.f_0.f_0.clone();
t_17 = __nm_seq(&*{t_16}, &*{"title"});
t_18 = ((t_15) & (t_17));
if (t_18) != 0 {
r_19 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_4)) };
} else {
r_19 = __nm_c40fe626116957586();
}
r_21 = r_19;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
r_21 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_21;
t_5 = (t_5).wrapping_add(1u64);
}
x_22 = t_3;
t_23 = k_std_map_values_e3472a93(x_0.clone());
t_24 = __nm_c40fe626116957586();
t_25 = t_24;
t_27 = 0u64;
t_28 = (t_23.len() as u64);
'l_L_29: loop {
__nm_tick("strata.substrate.project.title_field");
let mut t_26: Tstrata_types_FieldDef;
let mut r_43: Tstd_Option_0e9265c3;
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = t_23[__nm_ix(t_27)].clone();
{ let __nm_s = t_25.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut r_36: u8;
let mut t_37: u8;
let mut t_38: Arc<String>;
let mut t_39: u8;
let mut t_40: u8;
let mut r_41: Tstd_Option_0e9265c3;
{ let __nm_s = t_26.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_36 = 1u8;
}
_ => {
r_36 = 0u8;
}
}
}
t_37 = ((t_26.f_3.clone()) & (r_36));
t_38 = t_26.f_0.f_0.clone();
t_39 = __nm_seq(&*{t_38}, &*{"name"});
t_40 = ((t_37) & (t_39));
if (t_40) != 0 {
r_41 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_26)) };
} else {
r_41 = __nm_c40fe626116957586();
}
r_43 = r_41;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
r_43 = t_25;
}
_ => {
__nm_trap();
}
}
}
t_25 = r_43;
t_27 = (t_27).wrapping_add(1u64);
}
x_44 = t_25;
t_45 = k_std_map_values_e3472a93(x_0.clone());
t_46 = __nm_c40fe626116957586();
t_47 = t_46;
t_49 = 0u64;
t_50 = (t_45.len() as u64);
'l_L_51: loop {
__nm_tick("strata.substrate.project.title_field");
let mut t_48: Tstrata_types_FieldDef;
let mut r_62: Tstd_Option_0e9265c3;
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = t_45[__nm_ix(t_49)].clone();
{ let __nm_s = t_47.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut r_58: u8;
let mut t_59: u8;
let mut r_60: Tstd_Option_0e9265c3;
{ let __nm_s = t_48.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_58 = 1u8;
}
_ => {
r_58 = 0u8;
}
}
}
t_59 = ((t_48.f_3.clone()) & (r_58));
if (t_59) != 0 {
r_60 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_48)) };
} else {
r_60 = __nm_c40fe626116957586();
}
r_62 = r_60;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
r_62 = t_47;
}
_ => {
__nm_trap();
}
}
}
t_47 = r_62;
t_49 = (t_49).wrapping_add(1u64);
}
x_63 = t_47;
{ let __nm_s = x_22.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut r_65: Tstd_Option_0e9265c3;
{ let __nm_s = x_44.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_65 = x_63;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
r_65 = x_44;
}
_ => {
__nm_trap();
}
}
}
r_67 = r_65;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
r_67 = x_22;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_69 = __nm_c7d08040f59e2978b();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_68: Tstrata_types_FieldDef;
v_68 = __f0;
r_69 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_68.f_0)) };
}
_ => {
__nm_trap();
}
}
}
x_70 = r_69;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_15e9a4e0::C0 => {
r_78 = x_70;
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
let mut v_71: Tstrata_types_UiPresentation;
let mut r_77: Tstd_Option_e67dac91;
v_71 = __f0;
{ let __nm_s = v_71.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_77 = x_70;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_72: Tstrata_types_FieldId;
let mut t_73: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_74: Tstd_Option_0e9265c3;
let mut r_76: Tstd_Option_e67dac91;
v_72 = __f0;
t_73 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_74 = k_std_map_get_57f6cd71_u(t_73, x_0, v_72);
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_76 = x_70;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_75: Tstrata_types_FieldDef;
v_75 = __f0;
r_76 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_75.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_78 = r_77;
}
_ => {
__nm_trap();
}
}
}
return r_78;
}

pub fn k_strata_substrate_project_title_of_3634e7d3(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_15e9a4e0| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a> { k_strata_substrate_project_title_of_3634e7d3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a>>) };
}

pub fn k_strata_substrate_project_title_of_3634e7d3_l_0(mut cp_19: Tstrata_types_ObjectTypeDef, mut a0: Tstd_Option_15e9a4e0) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Option_ac72a09a { k_strata_substrate_project_title_of_3634e7d3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_substrate_project_title_of_3634e7d3_l_1(mut cp_2: Tstrata_types_ObjectTypeDef, mut cp_3: Tstd_Option_15e9a4e0, mut a0: Tstrata_types_Record) -> Tstd_Option_ac72a09a {
let mut t_4: Tstd_Option_e67dac91;
let mut r_18: Tstd_Option_ac72a09a;
t_4 = k_strata_substrate_project_title_field_ec951105_u(cp_2, cp_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_18 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_5: Tstrata_types_FieldId;
let mut x_6: Tstrata_types_Value;
let mut r_17: Tstd_Option_ac72a09a;
v_5 = __f0;
x_6 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, v_5);
{ let __nm_s = x_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: u8;
let mut t_12: u8;
let mut r_13: Tstd_Option_ac72a09a;
v_9 = __f0;
t_10 = k_std_str_trim_f3b21b62(v_9.clone());
t_11 = __nm_seq(&*{t_10}, &*{""});
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_9)) };
} else {
r_13 = __nm_ce976b50b3a22bcf2();
}
r_17 = r_13;
}
_ => {
r_17 = __nm_ce976b50b3a22bcf2();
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
let mut t_0: Tstd_Option_e67dac91;
let mut r_14: Tstd_Option_ac72a09a;
t_0 = k_strata_substrate_project_title_field_ec951105_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_14 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_1: Tstrata_types_FieldId;
let mut x_2: Tstrata_types_Value;
let mut r_13: Tstd_Option_ac72a09a;
v_1 = __f0;
x_2 = k_strata_kernel_state_Record_get_4ef205d7_u(a2, v_1);
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: u8;
let mut t_8: u8;
let mut r_9: Tstd_Option_ac72a09a;
v_5 = __f0;
t_6 = k_std_str_trim_f3b21b62(v_5.clone());
t_7 = __nm_seq(&*{t_6}, &*{""});
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_5)) };
} else {
r_9 = __nm_ce976b50b3a22bcf2();
}
r_13 = r_9;
}
_ => {
r_13 = __nm_ce976b50b3a22bcf2();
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

pub fn k_strata_substrate_project_view_capability_fc85f38a(mut a0: Arc<String>) -> Tstd_Option_ac72a09a {
let mut x_0: Big;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_12: Big;
let mut x_13: Big;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u64;
let mut x_17: Arc<String>;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Arc<Vec<Big>>;
let mut t_21: Tstd_Tuple2_809a89e4;
let mut t_22: Tstd_Tuple2_809a89e4;
let mut t_24: u64;
let mut t_25: u64;
let mut x_41: Tstd_Tuple2_809a89e4;
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: Big;
let mut t_45: u8;
let mut r_51: Arc<Vec<Arc<String>>>;
let mut x_52: Arc<Vec<Arc<String>>>;
let mut x_53: Big;
let mut t_54: Big;
let mut t_55: u8;
let mut r_58: Arc<String>;
let mut x_59: Arc<String>;
let mut t_60: Big;
let mut t_61: u8;
let mut r_64: Arc<String>;
let mut x_65: Arc<String>;
let mut t_66: Big;
let mut t_67: u8;
let mut t_68: u8;
let mut t_69: u8;
let mut t_70: u8;
let mut t_71: u8;
let mut r_100: Tstd_Option_ac72a09a;
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), __nm_t24f52ad7c7006428());
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), __nm_t35a775124da7c412());
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_0.clone(), t_2);
if (t_3) != 0 {
let mut t_4: Big;
let mut t_5: u8;
let mut r_6: Big;
t_4 = Big::S(0i64);
t_5 = __nm_blt(x_1.clone(), t_4);
if (t_5) != 0 {
r_6 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
} else {
r_6 = x_1;
}
r_12 = r_6;
} else {
let mut t_7: Big;
let mut t_8: u8;
let mut r_11: Big;
t_7 = Big::S(0i64);
t_8 = __nm_blt(x_1.clone(), t_7);
if (t_8) != 0 {
r_11 = x_0;
} else {
let mut t_9: u8;
let mut r_10: Big;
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
t_15 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(x_13.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), t_14.clone())) | (__nm_blt(__nm_bsub(t_15.clone(), t_14.clone()), x_13.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{"str.slice: range out of bounds"});
} else {
}
t_16 = (((__nm_btos(t_14.clone())) as u64)).wrapping_add(((__nm_btos(x_13.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_14.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_16)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{"str.slice: not on character boundaries"});
} else {
}
x_17 = __nm_sslice(&*{a0}, ((__nm_btos(t_14)) as u64), ((__nm_btos(x_13)) as u64));
t_18 = Big::S(0i64);
t_19 = __nm_bofu(((__nm_sblen(&*{x_17.clone()})) as u128));
t_20 = k_std_array_range_b5e8a0dd_u(t_18, t_19);
t_21 = k_strata_substrate_project_view_capability_fc85f38a_kcce419a4();
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_20.len() as u64);
'l_L_26: loop {
__nm_tick("strata.substrate.project.view_capability");
let mut t_23: Big;
let mut t_27: Big;
let mut t_28: u8;
let mut t_29: u8;
let mut r_40: Tstd_Tuple2_809a89e4;
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_20[__nm_ix(t_24)].clone();
t_27 = __nm_bofu(((__nm_sblen(&*{x_17.clone()})) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_ble(t_27, t_23.clone())))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{"str.byteAt: index out of range"});
} else {
}
t_28 = __nm_sbat(&*{x_17.clone()}, ((__nm_btos(t_23.clone())) as u64));
t_29 = (((t_28) == (47u8)) as u8);
if (t_29) != 0 {
r_40 = k_strata_substrate_project_view_capability_fc85f38a_o0(t_23, t_22, x_17.clone());
} else {
r_40 = Tstd_Tuple2_809a89e4 { f_0: t_22.f_0, f_1: t_22.f_1 };
}
t_22 = r_40;
t_24 = (t_24).wrapping_add(1u64);
}
x_41 = t_22;
t_42 = __nm_bofu(((__nm_sblen(&*{x_17.clone()})) as u128));
t_43 = __nm_bsub(t_42, x_41.f_1.clone());
t_44 = Big::S(0i64);
t_45 = __nm_beq(t_43, t_44);
if (t_45) != 0 {
r_51 = x_41.f_0;
} else {
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: Big;
let mut t_49: u64;
let mut t_50: Arc<String>;
t_46 = __nm_bofu(((__nm_sblen(&*{x_17.clone()})) as u128));
t_47 = __nm_bsub(t_46, x_41.f_1.clone());
t_48 = __nm_bofu(((__nm_sblen(&*{x_17.clone()})) as u128));
if (((__nm_blt(x_41.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_47.clone(), Big::S(0i64))) | (((__nm_blt(t_48.clone(), x_41.f_1.clone())) | (__nm_blt(__nm_bsub(t_48.clone(), x_41.f_1.clone()), t_47.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{"str.slice: range out of bounds"});
} else {
}
t_49 = (((__nm_btos(x_41.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_47.clone())) as u64));
if ((((((__nm_sbound(&*{x_17.clone()}, ((__nm_btos(x_41.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_17.clone()}, t_49)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{"str.slice: not on character boundaries"});
} else {
}
t_50 = __nm_sslice(&*{x_17}, ((__nm_btos(x_41.f_1)) as u64), ((__nm_btos(t_47)) as u64));
r_51 = { let mut __t = x_41.f_0; let __v = t_50; __nm_push("strata.substrate.project.view_capability", &mut __t, __v); __t };
}
x_52 = r_51;
x_53 = __nm_bofu((((x_52.len() as u64)) as u128));
t_54 = Big::S(0i64);
t_55 = __nm_blt(t_54, x_53.clone());
if (t_55) != 0 {
let mut t_56: Big;
let mut t_57: Big;
t_56 = Big::S(0i64);
t_57 = __nm_bofu((((x_52.len() as u64)) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (__nm_ble(t_57, t_56.clone())))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{"array: out of bounds"});
} else {
}
r_58 = x_52[__nm_ix(((__nm_btos(t_56)) as u64))].clone();
} else {
r_58 = __nm_t3776096e9733584b();
}
x_59 = r_58;
t_60 = Big::S(1i64);
t_61 = __nm_blt(t_60, x_53.clone());
if (t_61) != 0 {
let mut t_62: Big;
let mut t_63: Big;
t_62 = Big::S(1i64);
t_63 = __nm_bofu((((x_52.len() as u64)) as u128));
if (((__nm_blt(t_62.clone(), Big::S(0i64))) | (__nm_ble(t_63, t_62.clone())))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{"array: out of bounds"});
} else {
}
r_64 = {x_52}[__nm_ix(((__nm_btos(t_62)) as u64))].clone();
} else {
r_64 = __nm_t3776096e9733584b();
}
x_65 = r_64;
t_66 = Big::S(2i64);
t_67 = __nm_beq(x_53.clone(), t_66);
t_68 = __nm_seq(&*{x_59.clone()}, &*{"desk"});
t_69 = __nm_seq(&*{x_65.clone()}, &*{"settings"});
t_70 = ((t_68) & (t_69));
t_71 = ((t_67) & (t_70));
if (t_71) != 0 {
r_100 = k_strata_substrate_project_view_capability_fc85f38a_k29fbb5b5();
} else {
r_100 = k_strata_substrate_project_view_capability_fc85f38a_o1(x_53, x_59, x_65);
}
return r_100;
}

fn k_strata_substrate_project_view_capability_fc85f38a_k29fbb5b5__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_tc3e0e97772d2e50b())) };
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_k29fbb5b5() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_project_view_capability_fc85f38a_k29fbb5b5, k_strata_substrate_project_view_capability_fc85f38a_k29fbb5b5__nm_init)) }

fn k_strata_substrate_project_view_capability_fc85f38a_k92612567__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_t473d7e392daa3bc2())) };
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_k92612567() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_project_view_capability_fc85f38a_k92612567, k_strata_substrate_project_view_capability_fc85f38a_k92612567__nm_init)) }

fn k_strata_substrate_project_view_capability_fc85f38a_kad3552ad__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_te3351f25a2a5bb13())) };
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_kad3552ad() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_project_view_capability_fc85f38a_kad3552ad, k_strata_substrate_project_view_capability_fc85f38a_kad3552ad__nm_init)) }

fn k_strata_substrate_project_view_capability_fc85f38a_kcce419a4__nm_init() -> Tstd_Tuple2_809a89e4 {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = Big::S(0i64);
return Tstd_Tuple2_809a89e4 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_kcce419a4() -> Tstd_Tuple2_809a89e4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_project_view_capability_fc85f38a_kcce419a4, k_strata_substrate_project_view_capability_fc85f38a_kcce419a4__nm_init)) }

pub fn k_strata_substrate_project_view_capability_fc85f38a_o0(mut t_23: Big, mut t_22: Tstd_Tuple2_809a89e4, mut x_17: Arc<String>) -> Tstd_Tuple2_809a89e4 {
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: u8;
let mut r_37: Arc<Vec<Arc<String>>>;
let mut t_38: Big;
let mut t_39: Big;
let mut r_40: Tstd_Tuple2_809a89e4;
t_30 = __nm_bsub(t_23.clone(), t_22.f_1.clone());
t_31 = Big::S(0i64);
t_32 = __nm_beq(t_30, t_31);
if (t_32) != 0 {
r_37 = t_22.f_0;
} else {
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: u64;
let mut t_36: Arc<String>;
t_33 = __nm_bsub(t_23.clone(), t_22.f_1.clone());
t_34 = __nm_bofu(((__nm_sblen(&*{x_17.clone()})) as u128));
if (((__nm_blt(t_22.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_33.clone(), Big::S(0i64))) | (((__nm_blt(t_34.clone(), t_22.f_1.clone())) | (__nm_blt(__nm_bsub(t_34.clone(), t_22.f_1.clone()), t_33.clone())))))))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{"str.slice: range out of bounds"});
} else {
}
t_35 = (((__nm_btos(t_22.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_33.clone())) as u64));
if ((((((__nm_sbound(&*{x_17.clone()}, ((__nm_btos(t_22.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_17.clone()}, t_35)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.project.view_capability", &*{"str.slice: not on character boundaries"});
} else {
}
t_36 = __nm_sslice(&*{x_17}, ((__nm_btos(t_22.f_1)) as u64), ((__nm_btos(t_33)) as u64));
r_37 = { let mut __t = t_22.f_0; let __v = t_36; __nm_push("strata.substrate.project.view_capability", &mut __t, __v); __t };
}
t_38 = Big::S(1i64);
t_39 = __nm_badd(t_23, t_38);
r_40 = Tstd_Tuple2_809a89e4 { f_0: r_37, f_1: t_39 };
return r_40;
}

pub fn k_strata_substrate_project_view_capability_fc85f38a_o1(mut x_53: Big, mut x_59: Arc<String>, mut x_65: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_72: Big;
let mut t_73: u8;
let mut t_74: u8;
let mut t_75: u8;
let mut r_99: Tstd_Option_ac72a09a;
let mut r_100: Tstd_Option_ac72a09a;
t_72 = Big::S(1i64);
t_73 = __nm_beq(x_53.clone(), t_72);
t_74 = __nm_seq(&*{x_59.clone()}, &*{"settings"});
t_75 = ((t_73) & (t_74));
if (t_75) != 0 {
r_99 = k_strata_substrate_project_view_capability_fc85f38a_kad3552ad();
} else {
let mut t_76: Big;
let mut t_77: u8;
let mut t_78: u8;
let mut t_79: u8;
let mut t_80: u8;
let mut t_81: u8;
let mut t_82: u8;
let mut t_83: u8;
let mut t_84: Big;
let mut t_85: u8;
let mut t_86: u8;
let mut t_87: u8;
let mut t_88: u8;
let mut t_89: u8;
let mut t_90: u8;
let mut t_91: Big;
let mut t_92: u8;
let mut t_93: u8;
let mut t_94: u8;
let mut t_95: u8;
let mut t_96: u8;
let mut t_97: u8;
let mut r_98: Tstd_Option_ac72a09a;
t_76 = Big::S(1i64);
t_77 = __nm_beq(x_53.clone(), t_76);
t_78 = __nm_seq(&*{x_59.clone()}, &*{"desk"});
t_79 = __nm_seq(&*{x_59.clone()}, &*{"lab"});
t_80 = ((t_78) | (t_79));
t_81 = __nm_seq(&*{x_59.clone()}, &*{"reports"});
t_82 = ((t_80) | (t_81));
t_83 = ((t_77) & (t_82));
t_84 = Big::S(2i64);
t_85 = __nm_beq(x_53.clone(), t_84);
t_86 = __nm_seq(&*{x_59.clone()}, &*{"desk"});
t_87 = __nm_seq(&*{x_65.clone()}, &*{"new"});
t_88 = ((t_86) & (t_87));
t_89 = ((t_85) & (t_88));
t_90 = ((t_83) | (t_89));
t_91 = Big::S(3i64);
t_92 = __nm_ble(t_91, x_53);
t_93 = __nm_seq(&*{x_59}, &*{"desk"});
t_94 = __nm_seq(&*{x_65}, &*{"edit"});
t_95 = ((t_93) & (t_94));
t_96 = ((t_92) & (t_95));
t_97 = ((t_90) | (t_96));
if (t_97) != 0 {
r_98 = k_strata_substrate_project_view_capability_fc85f38a_k92612567();
} else {
r_98 = __nm_ce976b50b3a22bcf2();
}
r_99 = r_98;
}
r_100 = r_99;
return r_100;
}

pub fn k_strata_substrate_project_view_reads_read_af51f8e6(mut a0: Tstrata_types_ViewDef) -> u8 {
let mut x_0: Tstd_Map_fbadeb07;
let mut t_24: Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>;
let mut t_25: Arc<Vec<Tstrata_types_ViewSection>>;
x_0 = a0.f_3;
t_24 = { (Arc::new(move |_a0: Tstrata_types_ViewSection| -> u8 { k_strata_substrate_project_view_reads_read_af51f8e6_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>) };
t_25 = k_std_map_values_20b7eab2(x_0);
return k_std_array_any_fafb3e2c_u(t_24, t_25);
}

pub fn k_strata_substrate_project_view_reads_read_af51f8e6_l_1(mut a0: Tstrata_types_ViewSection) -> u8 {
let mut t_10: Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>;
let mut t_11: Arc<Vec<Tstrata_types_ArgSource>>;
let mut t_12: u8;
let mut r_17: u8;
let mut t_18: u8;
let mut r_23: u8;
t_10 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> u8 { k_strata_substrate_project_view_reads_read_af51f8e6_l_2(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>) };
t_11 = k_std_map_values_9d67bb69(a0.f_1);
t_12 = k_std_array_any_354c1bc1_u(t_10, t_11);
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_17 = 0u8;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
let mut v_13: Tstd_Map_cca7c101;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u8;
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
let mut v_19: Tstd_Map_55f0dfeb;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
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
let mut r_9: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C5 => {
r_9 = 1u8;
}
_ => {
r_9 = 0u8;
}
}
}
return r_9;
}

pub fn k_strata_substrate_project_view_settings_0d061544(mut a0: Tstrata_types_ViewDef) -> Tstd_Set_d0358b3b {
let mut x_0: Tstd_Map_fbadeb07;
let mut t_1: Arc<Vec<Tstrata_types_ViewSection>>;
let mut t_2: Tstd_Set_d0358b3b;
let mut t_3: Tstd_Set_d0358b3b;
let mut t_5: u64;
let mut t_6: u64;
x_0 = a0.f_3;
t_1 = k_std_map_values_20b7eab2(x_0);
t_2 = k_std_set_empty_fb4c069a();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.project.view_settings");
let mut t_4: Tstrata_types_ViewSection;
let mut t_8: Arc<Vec<Tstrata_types_ArgSource>>;
let mut t_9: Tstd_Set_d0358b3b;
let mut t_11: u64;
let mut t_12: u64;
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
let mut t_10: Tstrata_types_ArgSource;
let mut r_21: Tstd_Set_d0358b3b;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_8[__nm_ix(t_11)].clone();
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C4(__f0) => {
let mut v_19: Tstrata_types_SettingId;
let mut t_20: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
v_19 = __f0;
t_20 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
r_21 = k_std_set_insert_b2ba1b2d_u(t_20, t_9, v_19);
}
_ => {
r_21 = t_9;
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
let mut r_10: Tstrata_types_ReadRequest;
{ let __nm_s = cp_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
let mut v_3: Tstrata_types_QueryId;
let mut v_4: Tstd_Map_7ba94ddd;
v_3 = __f0;
v_4 = __f1;
r_10 = Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C0(v_3, v_4, cp_7, a0)) };
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
let mut v_8: Tstrata_types_ObjectTypeId;
let mut v_9: Arc<Vec<Tstrata_types_RecordId>>;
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
let mut r_6: Tstrata_types_ReadRequest;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
let mut v_0: Tstrata_types_QueryId;
let mut v_1: Tstd_Map_7ba94ddd;
v_0 = __f0;
v_1 = __f1;
r_6 = Tstrata_types_ReadRequest { v: Arc::new(__nm_Tstrata_types_ReadRequest::C0(v_0, v_1, a1, a2)) };
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
let mut v_4: Tstrata_types_ObjectTypeId;
let mut v_5: Arc<Vec<Tstrata_types_RecordId>>;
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

struct __nm_Ks {
__nm_c00f09d012f690c11: std::cell::RefCell<Option<Tstd_Option_7ef08ce2>>,
__nm_c01743b9f7a353e43: std::cell::RefCell<Option<Tstd_Option_9a20031c>>,
__nm_c053eefea213274eb: std::cell::RefCell<Option<Tstrata_types_Value>>,
__nm_c40fe626116957586: std::cell::RefCell<Option<Tstd_Option_0e9265c3>>,
__nm_c4c7638dc76247297: std::cell::RefCell<Option<Tstd_Option_05b8896e>>,
__nm_c7b2276ccfbf317bf: std::cell::RefCell<Option<Tstd_Option_e029f5cd>>,
__nm_c7d08040f59e2978b: std::cell::RefCell<Option<Tstd_Option_e67dac91>>,
__nm_c826edb172b9eaea4: std::cell::RefCell<Option<Tstd_Option_d710a7be>>,
__nm_cb0466221ac75da63: std::cell::RefCell<Option<Tstd_Option_92efdeff>>,
__nm_cb8fb16ff4ec717e4: std::cell::RefCell<Option<Tstd_Option_c7b2ba11>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t1817b288f513ba98: std::cell::RefCell<Option<Arc<String>>>,
__nm_t24f52ad7c7006428: std::cell::RefCell<Option<Arc<String>>>,
__nm_t35a775124da7c412: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t473d7e392daa3bc2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t51426dc2863367d8: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta1e25b2e73f9a2a7: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbc6f9628ae35013a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc3e0e97772d2e50b: std::cell::RefCell<Option<Arc<String>>>,
__nm_te3351f25a2a5bb13: std::cell::RefCell<Option<Arc<String>>>,
k_std_map_empty_cd09f985: std::cell::RefCell<Option<Tstd_Map_4c38d920>>,
k_std_map_empty_cd09f985_kf5775686: std::cell::RefCell<Option<Tstd_Map_4c38d920>>,
k_strata_substrate_project_decode_cursor_4ef8bafe_k1bb09d57: std::cell::RefCell<Option<Tstd_Option_d710a7be>>,
k_strata_substrate_project_decode_cursor_4ef8bafe_k972741c8: std::cell::RefCell<Option<Big>>,
k_strata_substrate_project_groups_by_row_35ceed2b_k530935a4: std::cell::RefCell<Option<Arc<Vec<Tstrata_substrate_project_RowGroup>>>>,
k_strata_substrate_project_match_route_b0e7ff1f_k11eb0364: std::cell::RefCell<Option<Tstd_Tuple2_809a89e4>>,
k_strata_substrate_project_match_route_b0e7ff1f_u_k4d06c59b: std::cell::RefCell<Option<Tstd_Tuple2_809a89e4>>,
k_strata_substrate_project_view_capability_fc85f38a_k29fbb5b5: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_substrate_project_view_capability_fc85f38a_k92612567: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_substrate_project_view_capability_fc85f38a_kad3552ad: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_substrate_project_view_capability_fc85f38a_kcce419a4: std::cell::RefCell<Option<Tstd_Tuple2_809a89e4>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c00f09d012f690c11: std::cell::RefCell::new(None), __nm_c01743b9f7a353e43: std::cell::RefCell::new(None), __nm_c053eefea213274eb: std::cell::RefCell::new(None), __nm_c40fe626116957586: std::cell::RefCell::new(None), __nm_c4c7638dc76247297: std::cell::RefCell::new(None), __nm_c7b2276ccfbf317bf: std::cell::RefCell::new(None), __nm_c7d08040f59e2978b: std::cell::RefCell::new(None), __nm_c826edb172b9eaea4: std::cell::RefCell::new(None), __nm_cb0466221ac75da63: std::cell::RefCell::new(None), __nm_cb8fb16ff4ec717e4: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t1817b288f513ba98: std::cell::RefCell::new(None), __nm_t24f52ad7c7006428: std::cell::RefCell::new(None), __nm_t35a775124da7c412: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t473d7e392daa3bc2: std::cell::RefCell::new(None), __nm_t51426dc2863367d8: std::cell::RefCell::new(None), __nm_ta1e25b2e73f9a2a7: std::cell::RefCell::new(None), __nm_tbc6f9628ae35013a: std::cell::RefCell::new(None), __nm_tc3e0e97772d2e50b: std::cell::RefCell::new(None), __nm_te3351f25a2a5bb13: std::cell::RefCell::new(None), k_std_map_empty_cd09f985: std::cell::RefCell::new(None), k_std_map_empty_cd09f985_kf5775686: std::cell::RefCell::new(None), k_strata_substrate_project_decode_cursor_4ef8bafe_k1bb09d57: std::cell::RefCell::new(None), k_strata_substrate_project_decode_cursor_4ef8bafe_k972741c8: std::cell::RefCell::new(None), k_strata_substrate_project_groups_by_row_35ceed2b_k530935a4: std::cell::RefCell::new(None), k_strata_substrate_project_match_route_b0e7ff1f_k11eb0364: std::cell::RefCell::new(None), k_strata_substrate_project_match_route_b0e7ff1f_u_k4d06c59b: std::cell::RefCell::new(None), k_strata_substrate_project_view_capability_fc85f38a_k29fbb5b5: std::cell::RefCell::new(None), k_strata_substrate_project_view_capability_fc85f38a_k92612567: std::cell::RefCell::new(None), k_strata_substrate_project_view_capability_fc85f38a_kad3552ad: std::cell::RefCell::new(None), k_strata_substrate_project_view_capability_fc85f38a_kcce419a4: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c00f09d012f690c11() -> Tstd_Option_7ef08ce2 { __NM_KS.with(|k| __nm_kget(&k.__nm_c00f09d012f690c11, || Tstd_Option_7ef08ce2 { v: Arc::new(__nm_Tstd_Option_7ef08ce2::C0) })) }
#[inline]
fn __nm_c01743b9f7a353e43() -> Tstd_Option_9a20031c { __NM_KS.with(|k| __nm_kget(&k.__nm_c01743b9f7a353e43, || Tstd_Option_9a20031c { v: Arc::new(__nm_Tstd_Option_9a20031c::C0) })) }
#[inline]
fn __nm_c053eefea213274eb() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.__nm_c053eefea213274eb, || Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }
#[inline]
fn __nm_c40fe626116957586() -> Tstd_Option_0e9265c3 { __NM_KS.with(|k| __nm_kget(&k.__nm_c40fe626116957586, || Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) })) }
#[inline]
fn __nm_c4c7638dc76247297() -> Tstd_Option_05b8896e { __NM_KS.with(|k| __nm_kget(&k.__nm_c4c7638dc76247297, || Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) })) }
#[inline]
fn __nm_c7b2276ccfbf317bf() -> Tstd_Option_e029f5cd { __NM_KS.with(|k| __nm_kget(&k.__nm_c7b2276ccfbf317bf, || Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) })) }
#[inline]
fn __nm_c7d08040f59e2978b() -> Tstd_Option_e67dac91 { __NM_KS.with(|k| __nm_kget(&k.__nm_c7d08040f59e2978b, || Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) })) }
#[inline]
fn __nm_c826edb172b9eaea4() -> Tstd_Option_d710a7be { __NM_KS.with(|k| __nm_kget(&k.__nm_c826edb172b9eaea4, || Tstd_Option_d710a7be { v: Arc::new(__nm_Tstd_Option_d710a7be::C0) })) }
#[inline]
fn __nm_cb0466221ac75da63() -> Tstd_Option_92efdeff { __NM_KS.with(|k| __nm_kget(&k.__nm_cb0466221ac75da63, || Tstd_Option_92efdeff { v: Arc::new(__nm_Tstd_Option_92efdeff::C0) })) }
#[inline]
fn __nm_cb8fb16ff4ec717e4() -> Tstd_Option_c7b2ba11 { __NM_KS.with(|k| __nm_kget(&k.__nm_cb8fb16ff4ec717e4, || Tstd_Option_c7b2ba11 { v: Arc::new(__nm_Tstd_Option_c7b2ba11::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t1817b288f513ba98() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1817b288f513ba98, || Arc::new(String::from("t")))) }
#[inline]
fn __nm_t24f52ad7c7006428() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t24f52ad7c7006428, || Arc::new(String::from("?")))) }
#[inline]
fn __nm_t35a775124da7c412() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t35a775124da7c412, || Arc::new(String::from("#")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t473d7e392daa3bc2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t473d7e392daa3bc2, || Arc::new(String::from("content-draft-read")))) }
#[inline]
fn __nm_t51426dc2863367d8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t51426dc2863367d8, || Arc::new(String::from(":")))) }
#[inline]
fn __nm_ta1e25b2e73f9a2a7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta1e25b2e73f9a2a7, || Arc::new(String::from("o")))) }
#[inline]
fn __nm_tbc6f9628ae35013a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbc6f9628ae35013a, || Arc::new(String::from("a")))) }
#[inline]
fn __nm_tc3e0e97772d2e50b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc3e0e97772d2e50b, || Arc::new(String::from("site-configure")))) }
#[inline]
fn __nm_te3351f25a2a5bb13() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te3351f25a2a5bb13, || Arc::new(String::from("setting-read")))) }

