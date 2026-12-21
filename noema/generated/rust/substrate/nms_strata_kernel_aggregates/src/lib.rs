#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_aggregates_aggregates_of_f9b6f456(mut a0: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_AggregateDef>> {
let mut r_1: Arc<Vec<Tstrata_types_AggregateDef>>;
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_1 = k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970();
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_AggregateDef>>;
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970__nm_init() -> Arc<Vec<Tstrata_types_AggregateDef>> {
return Arc::new(Vec::<Tstrata_types_AggregateDef>::new());
}

pub fn k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970() -> Arc<Vec<Tstrata_types_AggregateDef>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970, k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970__nm_init)) }

pub fn k_strata_kernel_aggregates_section_aggrega_402e7555_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryId, mut a2: Tstrata_types_AggregateId) -> Tstd_Option_414b82b7 {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut x_1: Tstd_Option_deb6976a;
let mut r_14: Tstd_Option_414b82b7;
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_44a7418e_u(t_0, a0.f_8, a1);
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_14 = __nm_c809350a0c7113943();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_2: Tstrata_types_QueryDef;
let mut t_3: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_4: Tstd_Option_414b82b7;
let mut t_5: Tstd_Option_414b82b7;
let mut t_7: u64;
let mut t_8: u64;
v_2 = __f0;
t_3 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_2);
t_4 = __nm_c809350a0c7113943();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.aggregates.section_aggregate");
let mut t_6: Tstrata_types_AggregateDef;
let mut r_13: Tstd_Option_414b82b7;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
let mut t_10: u8;
let mut r_11: Tstd_Option_414b82b7;
t_10 = k_strata_types_AggregateId_eq_ff20ac64_u(t_6.f_0.clone(), a2.clone());
if (t_10) != 0 {
r_11 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_6)) };
} else {
r_11 = __nm_c809350a0c7113943();
}
r_13 = r_11;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
r_13 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_13;
t_7 = (t_7).wrapping_add(1u64);
}
r_14 = t_5;
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

struct __nm_Ks {
__nm_c809350a0c7113943: std::cell::RefCell<Option<Tstd_Option_414b82b7>>,
k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_AggregateDef>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c809350a0c7113943: std::cell::RefCell::new(None), k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c809350a0c7113943() -> Tstd_Option_414b82b7 { __NM_KS.with(|k| __nm_kget(&k.__nm_c809350a0c7113943, || Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) })) }

