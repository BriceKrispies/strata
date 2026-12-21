#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc::*;
use nmv_std_cmp::*;
use nmv_std_crypto::*;
use nmv_std_eq::*;
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_fn::*;
use nmv_strata_kernel_activation::*;
use nmv_strata_kernel_agents_cyc_1::*;
use nmv_strata_kernel_agents_cyc_2::*;
use nmv_strata_kernel_agents_cyc_3::*;
use nmv_strata_kernel_agents_cyc_4::*;
use nmv_strata_kernel_agents_cyc_5::*;
use nmv_strata_kernel_agents_cyc_6::*;
use nmv_strata_kernel_agents_cyc_7::*;
use nmv_strata_kernel_aggregates::*;
use nmv_strata_kernel_append_only::*;
use nmv_strata_kernel_approvals::*;
use nmv_strata_kernel_automation::*;
use nmv_strata_kernel_blocks::*;
use nmv_strata_kernel_canon::*;
use nmv_strata_kernel_capabilities::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_debug_cyc_2::*;
use nmv_strata_kernel_debug_cyc_3::*;
use nmv_strata_kernel_declared_types::*;
use nmv_strata_kernel_intent::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_ledger_chain::*;
use nmv_strata_kernel_ledger_policy::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_normalise::*;
use nmv_strata_kernel_products::*;
use nmv_strata_kernel_query_plan::*;
use nmv_strata_kernel_search::*;
use nmv_strata_kernel_segments::*;
use nmv_strata_kernel_state::*;
use nmv_strata_kernel_templates::*;
use nmv_strata_kernel_types::*;
use nmv_strata_kernel_ui::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;
use nmv_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_f4e30456 {
C0,
C1(Tstrata_kernel_summary_Acc),
}
#[derive(Clone)]
pub struct Tstd_Option_f4e30456 { pub v: Arc<__nm_Tstd_Option_f4e30456> }

impl Tstd_Option_f4e30456 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_f4e30456 { v: Arc::new(__nm_Tstd_Option_f4e30456::C0) } }
}

pub fn k_std_array_bsearch_5987092e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>, mut a2: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a3: Arc<Vec<Tstrata_types_Value>>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_ec0dc7fe_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_ec0dc7fe_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>, mut a2: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a3: Arc<Vec<Tstrata_types_Value>>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>> = (Arc::new(|_p0: Tstd_Tuple2_5136176b| -> Arc<Vec<Tstrata_types_Value>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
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

pub fn k_std_array_concat_f118d8b3_u(mut a0: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a1: Arc<Vec<Tstd_Tuple2_5136176b>>) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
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

pub fn k_std_array_insert_at_3af9d128_u(mut a0: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a1: Big, mut a2: Tstd_Tuple2_5136176b) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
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
return k_std_array_concat_f118d8b3_u(t_3, t_7);
}

pub fn k_std_fst_bbfb9977(mut a0: Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>> {
return a0.f_0;
}

pub fn k_std_map_get_22c543c1_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>) -> Tstd_Option_f4e30456 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut r_6: Tstd_Option_f4e30456 = Tstd_Option_f4e30456::__nm_zero();
x_0 = k_std_map_search_1e9c4c68_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_3d74ce94(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_f4e30456 { v: Arc::new(__nm_Tstd_Option_f4e30456::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_22c543c1_u_k2c1e3cee();
}
return r_6;
}

fn k_std_map_get_22c543c1_u_k2c1e3cee__nm_init() -> Tstd_Option_f4e30456 {
return Tstd_Option_f4e30456 { v: Arc::new(__nm_Tstd_Option_f4e30456::C0) };
}

pub fn k_std_map_get_22c543c1_u_k2c1e3cee() -> Tstd_Option_f4e30456 { __nm_konst(12901757403310169762u64, "k_std_map_get_22c543c1_u_k2c1e3cee", k_std_map_get_22c543c1_u_k2c1e3cee__nm_init) }

pub fn k_std_map_get_fde456ee_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<String>) -> Tstd_Option_0802e22f {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut r_6: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
x_0 = k_std_map_search_a86fbae0_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_0733fae9(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_0802e22f { v: Arc::new(__nm_Tstd_Option_0802e22f::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_fde456ee_u_kf2e2bf85();
}
return r_6;
}

fn k_std_map_get_fde456ee_u_kf2e2bf85__nm_init() -> Tstd_Option_0802e22f {
return Tstd_Option_0802e22f { v: Arc::new(__nm_Tstd_Option_0802e22f::C0) };
}

pub fn k_std_map_get_fde456ee_u_kf2e2bf85() -> Tstd_Option_0802e22f { __nm_konst(8441619119791064161u64, "k_std_map_get_fde456ee_u_kf2e2bf85", k_std_map_get_fde456ee_u_kf2e2bf85__nm_init) }

pub fn k_std_map_has_0cafb61a_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<String>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_a86fbae0_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_0cc4fda7_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>, mut a3: Tstrata_kernel_summary_Acc) -> Tstd_Map_70813393 {
let mut x_0: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_3d74ce94(a1.clone());
x_1 = k_std_map_search_1e9c4c68_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_5136176b { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_5136176b { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_3af9d128_u(x_0, t_8, t_9);
}
return Tstd_Map_70813393 { f_0: r_10 };
}

pub fn k_std_map_search_1e9c4c68_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>> = (Arc::new(|_p0: Tstd_Tuple2_5136176b| -> Arc<Vec<Tstrata_types_Value>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_5136176b| -> Arc<Vec<Tstrata_types_Value>> { k_std_fst_bbfb9977(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>) };
t_1 = k_std_map_entries_3d74ce94(a1);
return k_std_array_bsearch_5987092e_u(a0, t_0, t_1, a2);
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldOperationId, mut a5: Tstrata_types_HoldDecision, mut a6: u64, mut a7: Tstd_Option_ac72a09a) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_1: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_e85340a8 = Tstd_Option_e85340a8::__nm_zero();
let mut x_4: Tstd_Option_e85340a8 = Tstd_Option_e85340a8::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_11: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut r_25: u8 = 0u8;
let mut t_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_27: Arc<String> = Arc::new(String::new());
let mut r_28: u8 = 0u8;
let mut v_29: Tstrata_types_AgentCall = Tstrata_types_AgentCall::__nm_zero();
let mut r_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_36: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_39: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_44: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_45: u8 = 0u8;
let mut r_46: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut x_47: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_52: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_53: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_54: u8 = 0u8;
let mut v_55: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_68: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_69: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Big = Big::default();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Big = Big::default();
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Big = Big::default();
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_96: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_97: i64 = 0i64;
let mut t_98: Big = Big::default();
let mut t_99: i64 = 0i64;
let mut t_100: Big = Big::default();
let mut t_101: u8 = 0u8;
let mut t_102: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: i64 = 0i64;
let mut t_106: Big = Big::default();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: i64 = 0i64;
let mut t_113: Big = Big::default();
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_116: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_117: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut t_118: u8 = 0u8;
let mut v_119: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_120: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut r_121: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_122: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_123: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_124: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut t_125: u8 = 0u8;
let mut v_126: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_129: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_130: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_131: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_132: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut t_133: u8 = 0u8;
let mut t_134: u64 = 0u64;
let mut t_135: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_136: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_137: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_138: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_139: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_140: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_141: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_142: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_143: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_144: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_145: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_146: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_147: u64 = 0u64;
let mut t_148: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_149: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_150: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_151: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_152: Arc<String> = Arc::new(String::new());
let mut t_153: u8 = 0u8;
let mut t_154: u8 = 0u8;
let mut t_155: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_164: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_165: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_166: Tstd_Option_a1cfebd0 = Tstd_Option_a1cfebd0::__nm_zero();
let mut x_167: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_168: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut x_169: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_170: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_171: u64 = 0u64;
let mut t_172: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_173: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_174: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_175: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut x_176: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut x_177: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_178: Big = Big::default();
let mut t_179: Big = Big::default();
let mut t_180: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_181: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_182: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_183: Big = Big::default();
let mut t_184: u64 = 0u64;
let mut t_185: u64 = 0u64;
let mut t_187: Big = Big::default();
let mut t_188: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut v_189: Arc<String> = Arc::new(String::new());
let mut v_190: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_191: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_192: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_193: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_194: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_195: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_196: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_197: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_198: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_199: Arc<String> = Arc::new(String::new());
let mut v_200: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_201: u64 = 0u64;
let mut v_202: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_203: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_204: u8 = 0u8;
let mut r_205: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut x_206: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_207: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_208: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_209: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_210: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_211: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_212: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_213: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_214: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut v_215: Big = Big::default();
let mut t_216: Big = Big::default();
let mut t_217: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut v_218: Arc<String> = Arc::new(String::new());
let mut t_219: Big = Big::default();
let mut v_220: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_221: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut v_222: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_223: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_224: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_225: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_226: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_227: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_228: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_229: Big = Big::default();
let mut v_230: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_231: Big = Big::default();
let mut v_232: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_233: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_234: Big = Big::default();
let mut v_235: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_236: Big = Big::default();
let mut v_237: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_238: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_239: Arc<String> = Arc::new(String::new());
let mut t_240: Big = Big::default();
let mut v_241: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_242: u64 = 0u64;
let mut t_243: Big = Big::default();
let mut v_244: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_245: Big = Big::default();
let mut v_246: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_247: Big = Big::default();
let mut r_248: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_249: Big = Big::default();
let mut r_250: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_251: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_252: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_253: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_254: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_255: u64 = 0u64;
let mut t_256: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_257: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_258: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_259: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_260: u8 = 0u8;
let mut t_261: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_266: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut t_271: Arc<String> = Arc::new(String::new());
let mut t_272: Arc<String> = Arc::new(String::new());
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_275: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_276: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_277: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_278: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_279: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_280: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_281: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_282: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_283: Arc<String> = Arc::new(String::new());
let mut t_284: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_285: Arc<String> = Arc::new(String::new());
let mut t_286: Arc<String> = Arc::new(String::new());
let mut t_287: Arc<String> = Arc::new(String::new());
let mut t_288: Arc<String> = Arc::new(String::new());
let mut t_289: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_290: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_291: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_292: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_293: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_294: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_295: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_296: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_297: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut t_298: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Arc<String> = Arc::new(String::new());
let mut t_301: Arc<String> = Arc::new(String::new());
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut t_304: Arc<String> = Arc::new(String::new());
let mut t_305: Arc<String> = Arc::new(String::new());
let mut t_306: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_307: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut t_308: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_309: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_310: Arc<String> = Arc::new(String::new());
let mut t_311: Arc<String> = Arc::new(String::new());
let mut t_312: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_313: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_314: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_315: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
t_0 = a1.f_5.f_23.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_3 = k_strata_kernel_holds_decide_2123c8c5_u_ka4c900a0();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_6b3d96d6_u(t_2, v_1, a4.clone());
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e85340a8::C0 => {
t_5 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_6 = k_strata_kernel_holds_decide_2123c8c5_u_ka46181d2();
t_7 = k_strata_kernel_holds_decide_2123c8c5_u_kedbb5d45();
t_8 = k_strata_kernel_holds_decide_2123c8c5_u_kf54ad5d3();
t_9 = __nm_cat(t_8, &*{a4.f_0});
t_10 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_5, t_6, t_7, t_9);
r_315 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_10)) };
}
__nm_Tstd_Option_e85340a8::C1(__f0) => {
v_11 = __f0;
{ let __nm_s = a2.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_12 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_13 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_14 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_15 = k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a();
t_16 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_12, t_13, t_14, t_15);
r_314 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_16)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_17 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_18 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_19 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_20 = k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a();
t_21 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_17, t_18, t_19, t_20);
r_314 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_21)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_22 = __f0.clone();
t_23 = k_strata_kernel_automation_automation_name_41922c09(v_22.clone());
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_25 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_24 = __f0;
r_25 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_26 = k_strata_kernel_agents_agent_named_60dd6bb0(v_22.clone());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_28 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_27 = __f0;
r_28 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_30 = 1u8;
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
v_29 = __f0.clone();
r_30 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_31 = ((r_28) & (r_30));
t_32 = ((r_25) & (t_31));
if (t_32) != 0 {
t_33 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_34 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_35 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_34, v_22.f_0.clone());
x_36 = { let mut __t = t_33; let __v = t_35; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_37 = v_11.f_2.f_0.clone();
t_38 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_37)) };
t_39 = k_std_set_singleton_448112f6(t_38);
t_40 = k_strata_kernel_rules_holds_any_eacfda35_u(a1.clone(), a2.f_1.clone(), t_39);
if (t_40) != 0 {
t_41 = k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c();
t_42 = v_11.f_2.f_0.clone();
t_43 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_41, t_42);
x_44 = { let mut __t = x_36; let __v = t_43; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_45 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), v_11.f_3.clone());
if (t_45) != 0 {
r_46 = k_strata_kernel_ledger_transaction_approva_8343325b_u(a2.f_1, v_11.f_4.clone(), v_11.f_5.clone());
} else {
r_46 = k_strata_kernel_holds_decide_2123c8c5_u_kc4c3adf1();
}
x_47 = r_46;
{ let __nm_s = x_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_48 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), v_11.f_3.clone());
if (t_48) != 0 {
t_49 = k_strata_kernel_holds_decide_2123c8c5_u_k9f911d5c();
t_50 = k_strata_kernel_holds_decide_2123c8c5_u_kd5257847();
t_51 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_49, t_50);
r_52 = { let mut __t = x_44; let __v = t_51; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
} else {
r_52 = x_44;
}
x_53 = r_52;
t_54 = k_strata_types_PrincipalId_eq_f32e258b_u(v_22.clone(), v_11.f_4.clone());
{ let __nm_s = v_11.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_56 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_55 = __f0.clone();
r_56 = k_strata_types_PrincipalId_eq_f32e258b_u(v_55, v_22.clone());
}
_ => {
__nm_trap();
}
}
}
t_57 = ((t_54) | (r_56));
if (t_57) != 0 {
t_58 = k_strata_kernel_holds_decide_2123c8c5_u_k80a27a58();
t_59 = k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4();
t_60 = k_strata_kernel_holds_decide_2123c8c5_u_k569aa1d3();
t_61 = k_strata_kernel_holds_decide_2123c8c5_u_kbf85492e();
t_62 = __nm_cat(a4.f_0, &*{t_61});
t_63 = __nm_cat(t_60, &*{t_62});
t_64 = __nm_cat(v_22.f_0, &*{t_63});
t_65 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_53, t_58, t_59, t_64);
r_293 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_65)) };
} else {
t_66 = k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4();
t_67 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_66, v_22.f_0.clone());
x_68 = { let mut __t = x_53; let __v = t_67; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_69 = k_strata_kernel_holds_decide_2123c8c5_u_k221209e7();
t_70 = k_strata_types_HoldState_eq_953db6cf_u(v_11.f_10.clone(), t_69);
t_71 = ((t_70) ^ (1u8));
t_72 = (((v_11.f_9.clone()) == (a6)) as u8);
t_73 = ((t_72) ^ (1u8));
t_74 = ((t_71) | (t_73));
if (t_74) != 0 {
t_75 = k_strata_kernel_holds_decide_2123c8c5_u_k73d5ce1c();
t_76 = k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb();
t_77 = k_strata_kernel_holds_decide_2123c8c5_u_kd922e117();
t_78 = k_strata_kernel_debug_types_HoldState_b4a637c5(v_11.f_10);
t_79 = k_strata_kernel_holds_decide_2123c8c5_u_k3843d3fb();
t_80 = __nm_bofu(((v_11.f_9) as u128));
t_81 = __nm_bdec(t_80);
t_82 = k_strata_kernel_holds_decide_2123c8c5_u_kdbf2160a();
t_83 = __nm_bofu(((a6) as u128));
t_84 = __nm_bdec(t_83);
t_85 = __nm_cat(t_82, &*{t_84});
t_86 = __nm_cat(t_81, &*{t_85});
t_87 = __nm_cat(t_79, &*{t_86});
t_88 = __nm_cat(t_78, &*{t_87});
t_89 = __nm_cat(t_77, &*{t_88});
t_90 = __nm_cat(a4.f_0, &*{t_89});
t_91 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_68, t_75, t_76, t_90);
r_292 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_91)) };
} else {
t_92 = k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb();
t_93 = __nm_bofu(((a6) as u128));
t_94 = __nm_bdec(t_93);
t_95 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_92, t_94);
x_96 = { let mut __t = x_68; let __v = t_95; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_97 = v_11.f_7.f_0.clone();
t_98 = __nm_bofs(((t_97) as i128));
t_99 = a2.f_3.f_0.clone();
t_100 = __nm_bofs(((t_99) as i128));
t_101 = __nm_blt(t_98, t_100);
if (t_101) != 0 {
t_102 = k_strata_kernel_holds_decide_2123c8c5_u_k5558f534();
t_103 = k_strata_kernel_holds_decide_2123c8c5_u_k646abc70();
t_104 = k_strata_kernel_holds_decide_2123c8c5_u_kd397a75a();
t_105 = v_11.f_7.f_0;
t_106 = __nm_bofs(((t_105) as i128));
t_107 = __nm_bdec(t_106);
t_108 = __nm_cat(t_104, &*{t_107});
t_109 = __nm_cat(a4.f_0, &*{t_108});
t_110 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_96, t_102, t_103, t_109);
r_291 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_110)) };
} else {
t_111 = k_strata_kernel_holds_decide_2123c8c5_u_k646abc70();
t_112 = v_11.f_7.f_0.clone();
t_113 = __nm_bofs(((t_112) as i128));
t_114 = __nm_bdec(t_113);
t_115 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_111, t_114);
x_116 = { let mut __t = x_96; let __v = t_115; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_117 = k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3();
t_118 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_117);
if (t_118) != 0 {
{ let __nm_s = v_11.f_14.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_121 = k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_119 = __f0.clone();
t_120 = k_strata_kernel_holds_intent_of_c57e0e9d(v_11.f_3.clone());
r_121 = k_strata_kernel_agents_recheck_7d5b1f0e_u(a1.clone(), v_119, t_120);
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
} else {
r_122 = k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb();
}
x_123 = r_122;
{ let __nm_s = x_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_124 = k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3();
t_125 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_124);
if (t_125) != 0 {
{ let __nm_s = v_11.f_14.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_129 = x_116;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_126 = __f0.clone();
t_127 = k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e();
t_128 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_127, v_126.f_0);
r_129 = { let mut __t = x_116; let __v = t_128; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
} else {
r_130 = x_116;
}
x_131 = r_130;
t_132 = k_strata_kernel_holds_decide_2123c8c5_u_kcc646acf();
t_133 = k_strata_types_HoldDecision_eq_7f08681b_u(a5, t_132);
if (t_133) != 0 {
t_134 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_134) < (v_11.f_9.clone())) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_135 = k_strata_kernel_holds_decide_2123c8c5_u_kdd069717();
t_136 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_22)) };
t_137 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a2.f_3)) };
x_138 = Tstrata_types_HeldOperation { f_0: v_11.f_0.clone(), f_1: v_11.f_1, f_2: v_11.f_2, f_3: v_11.f_3, f_4: v_11.f_4, f_5: v_11.f_5, f_6: v_11.f_6, f_7: v_11.f_7, f_8: v_11.f_8, f_9: t_134, f_10: t_135, f_11: t_136, f_12: t_137, f_13: a7, f_14: v_11.f_14 };
t_139 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_140 = a1.f_5.f_23.clone();
{ let __nm_s = t_140;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_142 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_141 = __f0;
r_142 = v_141;
}
_ => {
__nm_trap();
}
}
}
t_143 = k_std_map_insert_391452eb_u(t_139, r_142, v_11.f_0.clone(), x_138);
t_144 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_143)) };
t_145 = Tstrata_types_TenantSchema { f_23: t_144, ..a1.f_5.clone() };
t_146 = k_strata_kernel_holds_decide_2123c8c5_u_kdd069717();
t_147 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_147) < (v_11.f_9)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_148 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C12(v_11.f_0, t_146, t_147)) };
t_149 = k_strata_kernel_holds_schema_transition_47fcf75e_u(a1, t_145, x_131, t_148);
r_282 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_149)) };
} else {
t_150 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: a0.f_2.clone() };
t_151 = k_strata_kernel_holds_input_hash_829adf54_u(t_150, v_11.f_3.clone());
{ let __nm_s = t_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_152 = __f0;
t_153 = __nm_seq(&*{v_152}, &*{v_11.f_8.clone()});
t_154 = ((t_153) ^ (1u8));
if (t_154) != 0 {
t_155 = k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd();
t_156 = k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b();
t_157 = k_strata_kernel_holds_decide_2123c8c5_u_k5398562b();
t_158 = k_strata_kernel_holds_decide_2123c8c5_u_ke4184b46();
t_159 = __nm_cat(a4.f_0, &*{t_158});
t_160 = __nm_cat(t_157, &*{t_159});
t_161 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_131, t_155, t_156, t_160);
r_279 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_161)) };
} else {
t_162 = k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b();
t_163 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_162, v_11.f_8.clone());
x_164 = { let mut __t = x_131; let __v = t_163; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_165 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_11.f_4.clone())) };
t_166 = k_strata_kernel_holds_decide_2123c8c5_u_k4dec1ab1();
x_167 = Tstrata_types_Context { f_0: a2.f_0, f_1: t_165, f_2: t_166, f_3: a2.f_3.clone(), f_4: a2.f_4, f_5: a2.f_5, f_6: a2.f_6, f_7: a2.f_7, f_8: a2.f_8, f_9: a2.f_9 };
t_168 = k_strata_kernel_holds_intent_of_c57e0e9d(v_11.f_3.clone());
x_169 = k_strata_kernel_transition_transition_unhe_f2afef14_u(a0, t_168, x_167, a3);
{ let __nm_s = x_169;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_170 = __f0;
t_171 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_171) < (v_11.f_9.clone())) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_172 = k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a();
t_173 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_22)) };
t_174 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a2.f_3)) };
x_175 = Tstrata_types_HeldOperation { f_0: v_11.f_0.clone(), f_1: v_11.f_1, f_2: v_11.f_2, f_3: v_11.f_3, f_4: v_11.f_4, f_5: v_11.f_5, f_6: v_11.f_6, f_7: v_11.f_7, f_8: v_11.f_8, f_9: t_171, f_10: t_172, f_11: t_173, f_12: t_174, f_13: a7, f_14: v_11.f_14 };
x_176 = v_170.f_0;
x_177 = x_176.f_5;
t_178 = Big::S(0i64);
t_179 = __nm_bofu((((x_177.len() as u64)) as u128));
t_180 = k_std_array_range_b5e8a0dd_u(t_178, t_179);
t_181 = k_strata_kernel_holds_decide_2123c8c5_u_k7be926e9();
t_182 = t_181;
t_184 = 0u64;
t_185 = (t_180.len() as u64);
'l_L_186: loop {
__nm_tick("strata.kernel.holds.decide");
if ((((t_184) >= (t_185)) as u8)) != 0 {
break 'l_L_186;
} else {
}
t_183 = t_180[__nm_ix(t_184)].clone();
t_187 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(t_183.clone(), Big::S(0i64))) | (__nm_ble(t_187, t_183.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_188 = x_177[__nm_ix(((__nm_btos(t_183.clone())) as u64))].clone();
{ let __nm_s = t_188;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_189 = __f0;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_190 = __f0;
r_204 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_191 = __f0;
v_192 = __f1;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_193 = __f0;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_194 = __f0;
v_195 = __f1;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_196 = __f0;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_197 = __f0;
v_198 = __f1;
v_199 = __f2;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_200 = __f0;
v_201 = __f1;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_202 = __f0;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_203 = __f0;
r_204 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_204) != 0 {
r_205 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_183)) };
} else {
r_205 = t_182;
}
t_182 = r_205;
t_184 = (t_184).wrapping_add(1u64);
}
x_206 = t_182;
{ let __nm_s = x_206;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
t_207 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_208 = a1.f_5.f_23.clone();
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_210 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_209 = __f0;
r_210 = v_209;
}
_ => {
__nm_trap();
}
}
}
t_211 = k_std_map_insert_391452eb_u(t_207, r_210, v_11.f_0.clone(), x_175);
t_212 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_211)) };
t_213 = Tstrata_types_TenantSchema { f_23: t_212, ..a1.f_5 };
t_214 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_213)) };
r_250 = { let mut __t = x_177; let __v = t_214; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_215 = __f0;
t_216 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_216, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_217 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
{ let __nm_s = t_217;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_218 = __f0;
t_219 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_219, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_220 = __f0;
t_221 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
{ let __nm_s = v_220.f_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_223 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_222 = __f0;
r_223 = v_222;
}
_ => {
__nm_trap();
}
}
}
t_224 = k_std_map_insert_391452eb_u(t_221, r_223, v_11.f_0.clone(), x_175);
t_225 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_224)) };
t_226 = Tstrata_types_TenantSchema { f_0: v_220.f_0, f_1: v_220.f_1, f_2: v_220.f_2, f_3: v_220.f_3, f_4: v_220.f_4, f_5: v_220.f_5, f_6: v_220.f_6, f_7: v_220.f_7, f_8: v_220.f_8, f_9: v_220.f_9, f_10: v_220.f_10, f_11: v_220.f_11, f_12: v_220.f_12, f_13: v_220.f_13, f_14: v_220.f_14, f_15: v_220.f_15, f_16: v_220.f_16, f_17: v_220.f_17, f_18: v_220.f_18, f_19: v_220.f_19, f_20: v_220.f_20, f_21: v_220.f_21, f_22: v_220.f_22, f_23: t_225, f_24: v_220.f_24 };
r_248 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_226)) };
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_227 = __f0;
v_228 = __f1;
t_229 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_229, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_230 = __f0;
t_231 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_231, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_232 = __f0;
v_233 = __f1;
t_234 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_234, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_235 = __f0;
t_236 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_236, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_237 = __f0;
v_238 = __f1;
v_239 = __f2;
t_240 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_240, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_241 = __f0;
v_242 = __f1;
t_243 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_243, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_244 = __f0;
t_245 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_245, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_246 = __f0;
t_247 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_247, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
_ => {
__nm_trap();
}
}
}
t_249 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_249, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_250 = { let mut __t = x_177; let __i = __nm_ix(((__nm_btos(v_215)) as u64)); let __v = r_248; __nm_set("strata.kernel.holds.decide", &mut __t, __i, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_251 = r_250;
t_252 = Tstrata_types_StateDelta { f_0: x_176.f_0, f_1: x_176.f_1, f_2: x_176.f_2, f_3: x_176.f_3, f_4: x_176.f_4, f_5: x_251 };
t_253 = k_std_array_concat_a022c4f7_u(x_164, v_170.f_3);
t_254 = k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a();
t_255 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_255) < (v_11.f_9)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_256 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C12(v_11.f_0, t_254, t_255)) };
t_257 = Tstrata_types_TransitionResult { f_0: t_252, f_1: v_170.f_1, f_2: v_170.f_2, f_3: t_253, f_4: t_256 };
r_278 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_257)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_258 = __f0;
t_259 = k_strata_kernel_holds_decide_2123c8c5_u_k23b35884();
t_260 = k_strata_types_ErrorKind_eq_2f326402_u(v_258.f_0.clone(), t_259);
if (t_260) != 0 {
r_277 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_258)) };
} else {
t_261 = k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd();
t_262 = k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb();
t_263 = __nm_cat(t_262, &*{v_258.f_1.clone()});
t_264 = __nm_cat(a4.f_0, &*{t_263});
t_265 = k_strata_kernel_intent_DomainError_new_996df661_u(t_261, t_264);
t_266 = k_std_array_concat_a022c4f7_u(x_164, v_258.f_2);
t_267 = k_strata_kernel_holds_decide_2123c8c5_u_k00ad9ebe();
t_268 = k_strata_kernel_holds_decide_2123c8c5_u_k1b21ef11();
t_269 = v_11.f_4.f_0;
t_270 = k_strata_kernel_holds_decide_2123c8c5_u_k7ca5f592();
t_271 = __nm_cat(t_270, &*{v_258.f_1});
t_272 = __nm_cat(t_269, &*{t_271});
t_273 = __nm_cat(t_268, &*{t_272});
t_274 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_267, t_273);
t_275 = { let mut __t = t_266; let __v = t_274; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_276 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_265, t_275);
r_277 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_276)) };
}
r_278 = r_277;
}
_ => {
__nm_trap();
}
}
}
r_279 = r_278;
}
r_281 = r_279;
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_280 = __f0;
r_281 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_280)) };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_281;
}
r_290 = r_282;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_283 = __f0;
t_284 = k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd();
t_285 = k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e();
t_286 = k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb();
t_287 = __nm_cat(t_286, &*{v_283});
t_288 = __nm_cat(a4.f_0, &*{t_287});
t_289 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_116, t_284, t_285, t_288);
r_290 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_289)) };
}
_ => {
__nm_trap();
}
}
}
r_291 = r_290;
}
r_292 = r_291;
}
r_293 = r_292;
}
r_297 = r_293;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_294 = __f0;
t_295 = k_std_array_concat_a022c4f7_u(x_44, v_294.f_2);
t_296 = Tstrata_types_DomainError { f_0: v_294.f_0, f_1: v_294.f_1, f_2: t_295, f_3: v_294.f_3 };
r_297 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_296)) };
}
_ => {
__nm_trap();
}
}
}
r_307 = r_297;
} else {
t_298 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_299 = k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c();
t_300 = k_strata_kernel_holds_decide_2123c8c5_u_kc487ec5c();
t_301 = k_strata_kernel_holds_decide_2123c8c5_u_k171f3f52();
t_302 = v_11.f_2.f_0;
t_303 = __nm_cat(t_301, &*{t_302});
t_304 = __nm_cat(a4.f_0, &*{t_303});
t_305 = __nm_cat(t_300, &*{t_304});
t_306 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_36, t_298, t_299, t_305);
r_307 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_306)) };
}
r_313 = r_307;
} else {
t_308 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_309 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_310 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_311 = k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a();
t_312 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_308, t_309, t_310, t_311);
r_313 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_312)) };
}
r_314 = r_313;
}
_ => {
__nm_trap();
}
}
}
r_315 = r_314;
}
_ => {
__nm_trap();
}
}
}
return r_315;
}

pub fn k_strata_kernel_holds_file_a8909d19_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldChange, mut a5: Tstrata_types_CapabilityName, mut a6: Tstd_Option_f944c8a9, mut a7: Tstd_Option_1e1b3699) -> Tstrata_types_Result_738e0f60 {
let mut v_0: Tstrata_types_AgentCall = Tstrata_types_AgentCall::__nm_zero();
let mut r_1: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_2: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_18: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_21: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_22: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_23: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut x_24: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut t_27: Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8> = (Arc::new(|_p0: Tstrata_types_HeldOperation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>);
let mut t_28: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut x_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_38: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_39: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_40: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut x_41: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_42: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_43: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_44: Arc<String> = Arc::new(String::new());
let mut t_45: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_46: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_47: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut x_48: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_49: Arc<Vec<Tstrata_types_HeldOperationId>> = Arc::new(Vec::new());
let mut t_50: u64 = 0u64;
let mut t_51: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut x_55: u64 = 0u64;
let mut t_56: u8 = 0u8;
let mut r_57: u64 = 0u64;
let mut x_58: u64 = 0u64;
let mut t_59: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_78: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_e6fda874| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>);
let mut t_79: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_80: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut x_81: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: u64 = 0u64;
let mut t_84: Big = Big::default();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Tstrata_types_Result_07e2054f = Tstrata_types_Result_07e2054f::__nm_zero();
let mut v_88: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_89: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_90: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut r_91: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut x_92: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_93: i64 = 0i64;
let mut t_94: Big = Big::default();
let mut t_95: i64 = 0i64;
let mut t_96: Big = Big::default();
let mut x_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: u8 = 0u8;
let mut t_100: Big = Big::default();
let mut t_101: u8 = 0u8;
let mut r_102: Big = Big::default();
let mut r_103: Big = Big::default();
let mut x_104: Big = Big::default();
let mut t_105: i64 = 0i64;
let mut x_106: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Big = Big::default();
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_124: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_125: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_126: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_127: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_128: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_129: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_130: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_131: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_132: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_133: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_134: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_135: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_136: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_137: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_138: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_139: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_140: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_141: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_142: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_143: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_144: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_145: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_146: Arc<String> = Arc::new(String::new());
let mut t_147: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_150: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_151: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_1 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_0.f_0)) };
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_3 = k_strata_kernel_holds_file_a8909d19_u_k08b76974();
t_4 = k_strata_kernel_holds_file_a8909d19_u_kff279ff7();
t_5 = k_strata_kernel_holds_file_a8909d19_u_kb9406d8b();
t_6 = k_strata_kernel_holds_file_a8909d19_u_k28a4d935();
t_7 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_3, t_4, t_5, t_6);
r_151 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_7)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_8 = k_strata_kernel_holds_file_a8909d19_u_k08b76974();
t_9 = k_strata_kernel_holds_file_a8909d19_u_kff279ff7();
t_10 = k_strata_kernel_holds_file_a8909d19_u_kb9406d8b();
t_11 = k_strata_kernel_holds_file_a8909d19_u_k28a4d935();
t_12 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_8, t_9, t_10, t_11);
r_151 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_12)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_13 = __f0.clone();
t_14 = k_strata_kernel_holds_file_a8909d19_u_k08b76974();
t_15 = k_strata_kernel_holds_file_a8909d19_u_kb9406d8b();
t_16 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_15, v_13.f_0.clone());
x_17 = { let mut __t = t_14; let __v = t_16; __nm_push("strata.kernel.holds.file", &mut __t, __v); __t };
{ let __nm_s = a6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f944c8a9::C0 => {
r_19 = k_strata_kernel_holds_approver_problem_c6c0a820_u(a1.f_5.clone(), a5.f_0.clone());
}
__nm_Tstd_Option_f944c8a9::C1(__f0) => {
v_18 = __f0.clone();
r_19 = k_strata_kernel_holds_file_a8909d19_u_k1a3b3189();
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_21 = a1.f_5.f_23.clone();
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_23 = k_strata_kernel_holds_file_a8909d19_u_ke3d7f03e();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_22 = __f0;
r_23 = k_std_map_values_074bcf29(v_22);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_27 = { (Arc::new(move |_a0: Tstrata_types_HeldOperation| -> u8 { k_strata_kernel_holds_file_a8909d19_u_l_25(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>) };
t_28 = k_std_array_filter_006e2f36_u(t_27, x_24);
x_29 = __nm_bofu(((({t_28}.len() as u64)) as u128));
t_30 = k_strata_kernel_holds_MAX_PENDING_HOLDS_9b3aa698(0u8);
t_31 = __nm_ble(t_30, x_29.clone());
if (t_31) != 0 {
t_32 = k_strata_kernel_holds_file_a8909d19_u_k333c4262();
t_33 = k_strata_kernel_holds_file_a8909d19_u_ka3a622f3();
t_34 = __nm_bdec(x_29);
t_35 = k_strata_kernel_holds_file_a8909d19_u_k198988e5();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_17, t_32, t_33, t_36);
r_145 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_37)) };
} else {
t_38 = k_strata_kernel_holds_intent_of_c57e0e9d(a4.clone());
t_39 = k_strata_kernel_transition_transition_unhe_f2afef14_u(a0.clone(), t_38, a2.clone(), a3);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_40 = __f0;
x_41 = k_std_array_concat_a022c4f7_u(x_17, v_40.f_3);
t_42 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: a0.f_2 };
t_43 = k_strata_kernel_holds_input_hash_829adf54_u(t_42, a4.clone());
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_44 = __f0;
t_45 = a1.f_5.f_23.clone();
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_47 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_46 = __f0;
r_47 = v_46;
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
t_49 = k_std_map_keys_5249b320(x_48.clone());
t_50 = 0u64;
t_52 = 0u64;
t_53 = (t_49.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.holds.file");
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_49[__nm_ix(t_52)].clone();
x_55 = k_strata_kernel_holds_number_of_8700ed1c(t_51);
t_56 = (((t_50) < (x_55)) as u8);
if (t_56) != 0 {
r_57 = x_55;
} else {
r_57 = t_50;
}
t_50 = r_57;
t_52 = (t_52).wrapping_add(1u64);
}
x_58 = t_50;
t_59 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_78 = { let __c0 = x_58; let __c1 = a2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_e6fda874| -> u8 { k_strata_kernel_holds_file_a8909d19_u_l_60(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>) };
t_79 = k_std_map_entries_8e3646ce(x_48);
t_80 = k_std_array_filter_3eb33eb5_u(t_78, t_79);
x_81 = k_std_map_of_entries_752415e7_u(t_59, t_80);
t_82 = k_strata_kernel_holds_file_a8909d19_u_k2cc1ff61();
t_83 = (x_58).wrapping_add(1u64);
if ((((t_83) < (x_58)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.file", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_84 = __nm_bofu(((t_83) as u128));
t_85 = __nm_bdec(t_84);
t_86 = __nm_cat(t_82, &*{t_85});
t_87 = k_strata_kernel_model_HeldOperationId_new_11c7084d(t_86);
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_07e2054f::C0(__f0) => {
v_88 = __f0;
r_91 = v_88;
}
__nm_Tstrata_types_Result_07e2054f::C1(__f0) => {
v_89 = __f0;
__nm_fail("strata.kernel.holds.file", &*{Arc::new(String::from("h-<n> is a hold id"))});
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
t_93 = a2.f_3.f_0.clone();
t_94 = __nm_bofs(((t_93) as i128));
t_95 = k_strata_kernel_holds_HOLD_LIFETIME_MS_9701f018(0u8);
t_96 = __nm_bofs(((t_95) as i128));
x_97 = __nm_badd(t_94, t_96);
t_98 = Big::S(9223372036854775807i64);
t_99 = __nm_blt(t_98, x_97.clone());
if (t_99) != 0 {
r_103 = Big::S(9223372036854775807i64);
} else {
t_100 = k_strata_kernel_holds_file_a8909d19_u_k458e5e7d();
t_101 = __nm_blt(x_97.clone(), t_100);
if (t_101) != 0 {
r_102 = k_strata_kernel_holds_file_a8909d19_u_k458e5e7d();
} else {
r_102 = x_97;
}
r_103 = r_102;
}
x_104 = r_103;
if (((__nm_blt(x_104.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_104.clone())))) != 0 {
__nm_fail("strata.kernel.holds.file", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_105 = ((__nm_btos(x_104)) as i64);
x_106 = Tstrata_types_Timestamp { f_0: t_105 };
t_107 = k_strata_kernel_holds_file_a8909d19_u_k3515895d();
t_108 = k_strata_kernel_holds_file_a8909d19_u_k5aaebd1e();
t_109 = k_strata_kernel_holds_file_a8909d19_u_kfd40b843();
t_110 = k_strata_kernel_holds_intent_name_02dcf8c8(a4.clone());
t_111 = k_strata_kernel_holds_file_a8909d19_u_ke791b547();
t_112 = k_strata_kernel_holds_file_a8909d19_u_kcd049a68();
t_113 = __nm_bofs(((x_106.f_0.clone()) as i128));
t_114 = __nm_bdec(t_113);
t_115 = __nm_cat(t_112, &*{t_114});
t_116 = __nm_cat(a5.f_0.clone(), &*{t_115});
t_117 = __nm_cat(t_111, &*{t_116});
t_118 = __nm_cat(t_110, &*{t_117});
t_119 = __nm_cat(t_109, &*{t_118});
t_120 = __nm_cat(v_13.f_0.clone(), &*{t_119});
t_121 = __nm_cat(t_108, &*{t_120});
t_122 = __nm_cat(x_92.f_0.clone(), &*{t_121});
t_123 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_107, t_122);
x_124 = { let mut __t = x_41; let __v = t_123; __nm_push("strata.kernel.holds.file", &mut __t, __v); __t };
{ let __nm_s = a7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_126 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_125 = __f0.clone();
r_126 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_13.clone())) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_126;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_127 = __f0;
r_128 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_127)) };
}
_ => {
__nm_trap();
}
}
}
x_129 = r_128;
t_130 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_131 = k_strata_kernel_holds_file_a8909d19_u_k5e1bf241();
t_132 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
t_133 = k_strata_kernel_holds_file_a8909d19_u_k701dabcd();
t_134 = k_strata_kernel_holds_file_a8909d19_u_k1a3b3189();
t_135 = Tstrata_types_HeldOperation { f_0: x_92.clone(), f_1: a6, f_2: a5.clone(), f_3: a4, f_4: v_13, f_5: x_129, f_6: a2.f_3, f_7: x_106.clone(), f_8: v_44, f_9: 1u64, f_10: t_131, f_11: t_132, f_12: t_133, f_13: t_134, f_14: x_2 };
t_136 = k_std_map_insert_391452eb_u(t_130, x_81, x_92.clone(), t_135);
t_137 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_136)) };
t_138 = Tstrata_types_TenantSchema { f_23: t_137, ..a1.f_5.clone() };
t_139 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C11(x_92, a5, x_106)) };
t_140 = k_strata_kernel_holds_schema_transition_47fcf75e_u(a1, t_138, x_124, t_139);
r_142 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_140)) };
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_141 = __f0;
r_142 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_141)) };
}
_ => {
__nm_trap();
}
}
}
r_144 = r_142;
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_143 = __f0;
r_144 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_143)) };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_144;
}
r_150 = r_145;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_146 = __f0;
t_147 = k_strata_kernel_holds_file_a8909d19_u_kff279ff7();
t_148 = k_strata_kernel_holds_file_a8909d19_u_k6b1e9161();
t_149 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_17, t_147, t_148, v_146);
r_150 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_149)) };
}
_ => {
__nm_trap();
}
}
}
r_151 = r_150;
}
_ => {
__nm_trap();
}
}
}
return r_151;
}

pub fn k_strata_kernel_summary_DAY_MS_f8ff4cff(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_summary_Recount_add_60caf3e1_u(mut a0: Tstrata_kernel_summary_Recount, mut a1: Arc<Vec<Tstrata_types_Record>>) -> Tstrata_kernel_summary_Recount {
let mut t_0: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
let mut t_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut x_5: u64 = 0u64;
let mut t_6: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut x_9: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: i128 = 0i128;
let mut x_15: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut r_16: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.summary.Recount.add");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
x_5 = (t_0.f_3).wrapping_add(1u64);
t_6 = t_0.f_0.f_0.clone();
t_7 = k_strata_kernel_summary_selected_935e2e75_u(t_6, t_1.clone());
if (t_7) != 0 {
t_8 = t_0.f_0.f_1.clone();
x_9 = k_strata_kernel_summary_group_keys_9c9ebc17_u(t_1.clone(), t_8, t_0.f_1.clone());
t_10 = __nm_bofu((((x_9.len() as u64)) as u128));
x_11 = k_std_int_max_e3d80f03_u(t_0.f_4, t_10);
t_12 = t_0.f_0.f_1.clone();
t_13 = Big::S(1i64);
if (((__nm_blt(t_13.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Recount.add", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_14 = ((__nm_btos(t_13)) as i128);
x_15 = k_strata_kernel_summary_count_in_f7b5c95d_u(t_0.f_2, t_12, t_0.f_1.clone(), t_1, x_9, t_14);
r_16 = Tstrata_kernel_summary_Recount { f_0: t_0.f_0, f_1: t_0.f_1, f_2: x_15, f_3: x_5, f_4: x_11 };
} else {
r_16 = Tstrata_kernel_summary_Recount { f_0: t_0.f_0, f_1: t_0.f_1, f_2: t_0.f_2, f_3: x_5, f_4: t_0.f_4 };
}
t_0 = r_16;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_strata_kernel_summary_Recount_finish_1792b553_u(mut a0: Tstrata_kernel_summary_Recount, mut a1: Tstrata_types_SchemaVersion) -> Tstrata_types_SummaryState {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut t_4: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Tstd_Tuple2_2dbfe524 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524>);
let mut t_5: Arc<Vec<Tstd_Tuple2_2dbfe524>> = Arc::new(Vec::new());
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_summary_to_groups_9e5814fd(a0.f_2);
t_4 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstd_Tuple2_2dbfe524 { k_strata_kernel_summary_Recount_finish_1792b553_u_l_2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524>) };
t_5 = Arc::new(Vec::<Tstd_Tuple2_2dbfe524>::new());
t_6 = 0u64;
t_7 = (t_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.summary.Recount.finish");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
{ let __v = (&*(t_4.clone()))(t_1[__nm_ix(t_6)].clone()); __nm_push("strata.kernel.summary.Recount.finish", &mut t_5, __v); }
t_6 = (t_6).wrapping_add(1u64);
}
t_9 = k_std_map_of_entries_850b5aae_u(t_0, t_5);
return Tstrata_types_SummaryState { f_0: a1, f_1: 1u8, f_2: t_9 };
}

pub fn k_strata_kernel_summary_Recount_finish_1792b553_u_l_2(mut a0: Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524 {
let mut t_3: Arc<String> = Arc::new(String::new());
t_3 = k_strata_kernel_summary_group_id_cddc7b72(a0.f_0.clone());
return Tstd_Tuple2_2dbfe524 { f_0: t_3, f_1: a0 };
}

pub fn k_strata_kernel_summary_Recount_new_607fe1ea_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_35bbee93 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_2: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_3: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_4: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_5: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
let mut r_8: Tstd_Option_35bbee93 = Tstd_Option_35bbee93::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_summary_declared_36903441(a0.clone());
t_2 = k_std_map_get_fde456ee_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_8 = k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1();
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_summary_types_of_0fb3112a_u(a0, v_3.f_0.clone(), v_3.f_1.clone());
t_5 = k_std_map_empty_dce0a4cc();
t_6 = Big::S(0i64);
t_7 = Tstrata_kernel_summary_Recount { f_0: v_3, f_1: t_4, f_2: t_5, f_3: 0u64, f_4: t_6 };
r_8 = Tstd_Option_35bbee93 { v: Arc::new(__nm_Tstd_Option_35bbee93::C1(t_7)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

fn k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1__nm_init() -> Tstd_Option_35bbee93 {
return Tstd_Option_35bbee93 { v: Arc::new(__nm_Tstd_Option_35bbee93::C0) };
}

pub fn k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1() -> Tstd_Option_35bbee93 { __nm_konst(6695528457530964536u64, "k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1", k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1__nm_init) }

pub fn k_strata_kernel_summary_admitted_626bdf3f_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_FieldId, mut a2: Tstd_Map_a09e0c29) -> Tstd_Option_c822ccc5 {
let mut x_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Option_265ff280 = Tstd_Option_265ff280::__nm_zero();
let mut v_4: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_5: u8 = 0u8;
let mut r_6: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_7: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_8: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
x_0 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, a1.clone());
t_1 = k_strata_kernel_types_Value_is_null_1f043704(x_0.clone());
if (t_1) != 0 {
r_8 = k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1();
} else {
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_3a4410c1_u(t_2, a2, a1);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_265ff280::C0 => {
r_7 = k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1();
}
__nm_Tstd_Option_265ff280::C1(__f0) => {
v_4 = __f0;
t_5 = k_strata_kernel_types_FieldType_admits_1f78a871_u(v_4, x_0.clone());
if (t_5) != 0 {
r_6 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(x_0)) };
} else {
r_6 = k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1();
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
}
return r_8;
}

fn k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1() -> Tstd_Option_c822ccc5 { __nm_konst(14076517635014201496u64, "k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1", k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1__nm_init) }

pub fn k_strata_kernel_summary_bucket_start_55f19d9c_u(mut a0: Tstrata_types_TimeBucket, mut a1: i64) -> i64 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut v_3: i64 = 0i64;
let mut r_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut x_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut x_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut x_14: Big = Big::default();
let mut x_15: i64 = 0i64;
let mut t_16: i64 = 0i64;
let mut x_17: i64 = 0i64;
let mut x_18: Big = Big::default();
let mut v_19: u32 = 0u32;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut r_22: Big = Big::default();
let mut x_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut x_30: Tstd_Tuple2_ebe226a8 = Tstd_Tuple2_ebe226a8::__nm_zero();
let mut r_31: i64 = 0i64;
let mut x_32: i64 = 0i64;
let mut x_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut x_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut x_44: Big = Big::default();
t_0 = Big::S(1440i64);
t_1 = __nm_bneg(t_0);
t_2 = Big::S(1440i64);
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_3 = __f0;
r_4 = __nm_bofs(((v_3) as i128));
}
_ => {
__nm_trap();
}
}
}
t_5 = k_std_int_min_dc475d91_u(t_2, r_4);
x_6 = k_std_int_max_e3d80f03_u(t_1, t_5);
t_7 = Big::S(60000i64);
x_8 = __nm_bmul(x_6, t_7);
t_9 = k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c();
t_10 = Big::S(9223372036854775807i64);
t_11 = __nm_bofs(((a1) as i128));
t_12 = __nm_badd(t_11, x_8.clone());
t_13 = k_std_int_min_dc475d91_u(t_10, t_12);
x_14 = k_std_int_max_e3d80f03_u(t_9, t_13);
if (((__nm_blt(x_14.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_14.clone())))) != 0 {
__nm_fail("strata.kernel.summary.bucket_start", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
x_15 = ((__nm_btos(x_14)) as i64);
t_16 = k_strata_kernel_summary_DAY_MS_f8ff4cff(0u8);
x_17 = k_strata_kernel_summary_floor_div_dc1e7331_u(x_15, t_16);
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TimeBucketUnit::C0 => {
r_31 = x_17;
}
__nm_Tstrata_types_TimeBucketUnit::C1 => {
x_18 = __nm_bofs(((x_17) as i128));
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_22 = Big::S(0i64);
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_19 = __f0;
t_20 = __nm_bofu(((v_19) as u128));
t_21 = Big::S(6i64);
r_22 = k_std_int_min_dc475d91_u(t_20, t_21);
}
_ => {
__nm_trap();
}
}
}
x_23 = r_22;
t_24 = Big::S(3i64);
t_25 = __nm_badd(x_18.clone(), t_24);
t_26 = __nm_bsub(t_25, x_23);
t_27 = Big::S(7i64);
t_28 = k_std_int_rem_euclid_cb15806e_u(t_26, t_27);
t_29 = __nm_bsub(x_18, t_28);
if (((__nm_blt(t_29.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_29.clone())))) != 0 {
__nm_fail("strata.kernel.summary.bucket_start", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_31 = ((__nm_btos(t_29)) as i64);
}
__nm_Tstrata_types_TimeBucketUnit::C2 => {
x_30 = k_strata_kernel_summary_civil_from_days_7537ac48(x_17);
r_31 = k_strata_kernel_summary_days_from_civil_f9583f43_u(x_30.f_0, x_30.f_1, (1u64 as i64));
}
_ => {
__nm_trap();
}
}
}
x_32 = r_31;
x_33 = __nm_bofs(((x_32) as i128));
t_34 = k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c();
t_35 = Big::S(9223372036854775807i64);
t_36 = Big::S(86400000i64);
t_37 = __nm_bmul(x_33, t_36);
t_38 = k_std_int_min_dc475d91_u(t_35, t_37);
x_39 = k_std_int_max_e3d80f03_u(t_34, t_38);
t_40 = k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c();
t_41 = Big::S(9223372036854775807i64);
t_42 = __nm_bsub(x_39, x_8);
t_43 = k_std_int_min_dc475d91_u(t_41, t_42);
x_44 = k_std_int_max_e3d80f03_u(t_40, t_43);
if (((__nm_blt(x_44.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_44.clone())))) != 0 {
__nm_fail("strata.kernel.summary.bucket_start", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
return ((__nm_btos(x_44)) as i64);
}

fn k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c__nm_init() -> Big {
let mut t_0: Big = Big::default();
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c() -> Big { __nm_konst(11730057974536793129u64, "k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c", k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c__nm_init) }

pub fn k_strata_kernel_summary_build_in_commit_be172949_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<String>, mut a3: Tstd_Map_3aa39e81) -> Tstd_Option_00c91c4d {
let mut t_0: Tstd_Option_35bbee93 = Tstd_Option_35bbee93::__nm_zero();
let mut v_1: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
let mut x_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_4: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_15: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstd_Tuple2_ad008f3c>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_19: Tstd_Tuple2_ad008f3c = Tstd_Tuple2_ad008f3c::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_24: u8 = 0u8;
let mut v_25: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_26: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut r_27: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_30: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
let mut t_31: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_32: Tstd_Tuple2_0451acd2 = Tstd_Tuple2_0451acd2::__nm_zero();
let mut v_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_34: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
let mut r_35: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
t_0 = k_strata_kernel_summary_Recount_new_607fe1ea_u(a1.clone(), a2);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_35bbee93::C0 => {
r_35 = k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a();
}
__nm_Tstd_Option_35bbee93::C1(__f0) => {
v_1 = __f0;
x_2 = k_strata_kernel_summary_Recount_object_9e8c453a(v_1.clone());
t_3 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0, x_2.clone());
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_4 = __f0;
t_14 = { let __c0 = a3.clone(); let __c1 = x_2.clone(); (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_summary_build_in_commit_be172949_u_l_5(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_15 = k_std_array_filter_7cea53a3_u(t_14, v_4);
t_16 = k_std_map_entries_cec10773(a3);
t_17 = k_strata_kernel_summary_build_in_commit_be172949_u_k587a07d6();
t_18 = t_17;
t_20 = 0u64;
t_21 = (t_16.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.summary.build_in_commit");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_16[__nm_ix(t_20)].clone();
t_23 = t_19.f_0.f_0;
t_24 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_23, x_2.clone());
if (t_24) != 0 {
{ let __nm_s = t_19.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_26 = t_18;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_25 = __f0;
r_26 = { let mut __t = t_18; let __v = v_25; __nm_push("strata.kernel.summary.build_in_commit", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
} else {
r_27 = t_18;
}
t_18 = r_27;
t_20 = (t_20).wrapping_add(1u64);
}
x_28 = t_18;
t_29 = k_std_array_concat_4edfa6b5_u(x_15, x_28);
x_30 = k_strata_kernel_summary_Recount_add_60caf3e1_u(v_1, t_29);
t_31 = k_strata_kernel_summary_Recount_finish_1792b553_u(x_30.clone(), a1.f_0);
t_32 = Tstd_Tuple2_0451acd2 { f_0: t_31, f_1: x_30.f_4 };
r_34 = Tstd_Option_00c91c4d { v: Arc::new(__nm_Tstd_Option_00c91c4d::C1(t_32)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_33 = __f0;
r_34 = k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a();
}
_ => {
__nm_trap();
}
}
}
r_35 = r_34;
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

pub fn k_strata_kernel_summary_civil_from_days_7537ac48(mut a0: i64) -> Tstd_Tuple2_ebe226a8 {
let mut t_0: i64 = 0i64;
let mut x_1: i64 = 0i64;
let mut x_2: i64 = 0i64;
let mut t_3: i64 = 0i64;
let mut t_4: i64 = 0i64;
let mut x_5: i64 = 0i64;
let mut t_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_9: i64 = 0i64;
let mut t_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut x_12: i64 = 0i64;
let mut t_13: i64 = 0i64;
let mut t_14: i64 = 0i64;
let mut t_15: i64 = 0i64;
let mut t_16: i64 = 0i64;
let mut t_17: i64 = 0i64;
let mut t_18: i64 = 0i64;
let mut x_19: i64 = 0i64;
let mut t_20: i64 = 0i64;
let mut t_21: i64 = 0i64;
let mut x_22: i64 = 0i64;
let mut t_23: u8 = 0u8;
let mut t_24: i64 = 0i64;
let mut t_25: i64 = 0i64;
let mut r_26: i64 = 0i64;
let mut x_27: i64 = 0i64;
let mut t_28: i64 = 0i64;
let mut t_29: i64 = 0i64;
let mut t_30: u8 = 0u8;
let mut r_31: i64 = 0i64;
let mut t_32: i64 = 0i64;
let mut x_33: i64 = 0i64;
t_0 = (a0).wrapping_add((719468u64 as i64));
if ((((((((a0) ^ (t_0))) & ((((719468u64 as i64)) ^ (t_0))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_1 = t_0;
x_2 = k_strata_kernel_summary_floor_div_dc1e7331_u(x_1, (146097u64 as i64));
t_3 = (x_2).wrapping_mul((146097u64 as i64));
if ((((((x_2) == ((18446744073709551615u64 as i64))) as u8)) & (((((146097u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
if ((((x_2) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_3) / (x_2))) != ((146097u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
t_4 = (x_1).wrapping_sub(t_3);
if ((((((((x_1) ^ (t_3))) & (((x_1) ^ (t_4))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_5 = t_4;
if (((((1460u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_5) == ((9223372036854775808u64 as i64))) as u8)) & (((((1460u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_6 = ((x_5) / ((1460u64 as i64)));
t_7 = (x_5).wrapping_sub(t_6);
if ((((((((x_5) ^ (t_6))) & (((x_5) ^ (t_7))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((36524u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_5) == ((9223372036854775808u64 as i64))) as u8)) & (((((36524u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_8 = ((x_5) / ((36524u64 as i64)));
t_9 = (t_7).wrapping_add(t_8);
if ((((((((t_7) ^ (t_9))) & (((t_8) ^ (t_9))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((146096u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_5) == ((9223372036854775808u64 as i64))) as u8)) & (((((146096u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_10 = ((x_5) / ((146096u64 as i64)));
t_11 = (t_9).wrapping_sub(t_10);
if ((((((((t_9) ^ (t_10))) & (((t_9) ^ (t_11))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((365u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((t_11) == ((9223372036854775808u64 as i64))) as u8)) & (((((365u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
x_12 = ((t_11) / ((365u64 as i64)));
t_13 = ((365u64 as i64)).wrapping_mul(x_12);
if (((((((365u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)) & ((((x_12) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
if (((((365u64 as i64)) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_13) / ((365u64 as i64)))) != (x_12)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_14 = ((x_12) / ((4u64 as i64)));
t_15 = (t_13).wrapping_add(t_14);
if ((((((((t_13) ^ (t_15))) & (((t_14) ^ (t_15))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_16 = ((x_12) / ((100u64 as i64)));
t_17 = (t_15).wrapping_sub(t_16);
if ((((((((t_15) ^ (t_16))) & (((t_15) ^ (t_17))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
t_18 = (x_5).wrapping_sub(t_17);
if ((((((((x_5) ^ (t_17))) & (((x_5) ^ (t_18))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_19 = t_18;
t_20 = ((5u64 as i64)).wrapping_mul(x_19);
if (((((((5u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)) & ((((x_19) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
if (((((5u64 as i64)) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_20) / ((5u64 as i64)))) != (x_19)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
t_21 = (t_20).wrapping_add((2u64 as i64));
if ((((((((t_20) ^ (t_21))) & ((((2u64 as i64)) ^ (t_21))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((153u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((t_21) == ((9223372036854775808u64 as i64))) as u8)) & (((((153u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
x_22 = ((t_21) / ((153u64 as i64)));
t_23 = (((x_22) < ((10u64 as i64))) as u8);
if (t_23) != 0 {
t_24 = (x_22).wrapping_add((3u64 as i64));
if ((((((((x_22) ^ (t_24))) & ((((3u64 as i64)) ^ (t_24))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
r_26 = t_24;
} else {
t_25 = (x_22).wrapping_sub((9u64 as i64));
if ((((((((x_22) ^ ((9u64 as i64)))) & (((x_22) ^ (t_25))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
r_26 = t_25;
}
x_27 = r_26;
t_28 = (x_2).wrapping_mul((400u64 as i64));
if ((((((x_2) == ((18446744073709551615u64 as i64))) as u8)) & (((((400u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
if ((((x_2) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_28) / (x_2))) != ((400u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
t_29 = (x_12).wrapping_add(t_28);
if ((((((((x_12) ^ (t_29))) & (((t_28) ^ (t_29))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
t_30 = (((x_27) <= ((2u64 as i64))) as u8);
if (t_30) != 0 {
r_31 = (1u64 as i64);
} else {
r_31 = (0u64 as i64);
}
t_32 = (t_29).wrapping_add(r_31);
if ((((((((t_29) ^ (t_32))) & (((r_31) ^ (t_32))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_33 = t_32;
return Tstd_Tuple2_ebe226a8 { f_0: x_33, f_1: x_27 };
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u(mut a0: Tstd_Map_70813393, mut a1: Tstrata_kernel_summary_Declared, mut a2: Tstd_Map_a09e0c29, mut a3: Tstrata_types_Record, mut a4: i128, mut a5: Big) -> Tstd_Tuple2_5c771781 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut x_3: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_5: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_6: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut v_7: u32 = 0u32;
let mut t_8: Big = Big::default();
let mut t_9: i128 = 0i128;
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: u64 = 0u64;
let mut t_22: Big = Big::default();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Big = Big::default();
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Big = Big::default();
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_40: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_41: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_42: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut r_43: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut r_44: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut r_45: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
t_0 = k_strata_kernel_summary_selected_935e2e75_u(a1.f_0.clone(), a3.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
t_2 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
r_45 = Tstd_Tuple2_5c771781 { f_0: t_2, f_1: a0 };
} else {
x_3 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a3.clone(), a1.f_1.clone(), a2.clone());
t_4 = a1.f_2.f_1.clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
t_5 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
t_6 = k_strata_kernel_summary_count_in_f7b5c95d_u(a0, a1.f_1, a2, a3, x_3, a4);
r_44 = Tstd_Tuple2_5c771781 { f_0: t_5, f_1: t_6 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_7 = __f0;
t_8 = Big::S(0i64);
if (((__nm_blt(t_8.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_8.clone())))) != 0 {
__nm_fail("strata.kernel.summary.contribute", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_9 = ((__nm_btos(t_8)) as i128);
t_10 = (((t_9) < (a4)) as u8);
t_11 = __nm_bofu(((v_7) as u128));
t_12 = __nm_bofu((((x_3.len() as u64)) as u128));
t_13 = __nm_blt(t_11, t_12);
t_14 = __nm_bofu((((x_3.len() as u64)) as u128));
t_15 = __nm_blt(a5, t_14);
t_16 = ((t_13) & (t_15));
t_17 = ((t_10) & (t_16));
if (t_17) != 0 {
t_18 = k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf();
t_19 = k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(0u8);
t_20 = k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e();
t_21 = a3.f_0.f_0;
t_22 = __nm_bofu(((t_21) as u128));
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(t_20, &*{t_23});
t_25 = k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = __nm_bofu(((({x_3}.len() as u64)) as u128));
t_28 = __nm_bdec(t_27);
t_29 = __nm_cat(t_26, &*{t_28});
t_30 = k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_summary_Declared_key_486709be(a1);
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_summary_contribute_d04267b6_u_k319e413b();
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = __nm_bofu(((v_7) as u128));
t_37 = __nm_bdec(t_36);
t_38 = __nm_cat(t_35, &*{t_37});
t_39 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_18, t_19, t_38);
t_40 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_39)) };
r_43 = Tstd_Tuple2_5c771781 { f_0: t_40, f_1: a0 };
} else {
t_41 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
t_42 = k_strata_kernel_summary_count_in_f7b5c95d_u(a0, a1.f_1, a2, a3, x_3, a4);
r_43 = Tstd_Tuple2_5c771781 { f_0: t_41, f_1: t_42 };
}
r_44 = r_43;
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

fn k_strata_kernel_summary_contribute_d04267b6_u_k319e413b__nm_init() -> Arc<String> {
return Arc::new(String::from(", more than its fan-out cap of "));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k319e413b() -> Arc<String> { __nm_konst(14632563812126011526u64, "k_strata_kernel_summary_contribute_d04267b6_u_k319e413b", k_strata_kernel_summary_contribute_d04267b6_u_k319e413b__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf() -> Tstrata_types_ErrorKind { __nm_konst(11431179507459793742u64, "k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf", k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0__nm_init() -> Arc<String> {
return Arc::new(String::from(" counts toward "));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0() -> Arc<String> { __nm_konst(14171447011653846089u64, "k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0", k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3__nm_init() -> Arc<String> {
return Arc::new(String::from(" groups of summary "));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3() -> Arc<String> { __nm_konst(12165030086020196353u64, "k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3", k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(6146112222984316056u64, "k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d", k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e__nm_init() -> Arc<String> {
return Arc::new(String::from("record "));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e() -> Arc<String> { __nm_konst(7650768918793057512u64, "k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e", k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e__nm_init) }

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u(mut a0: Tstd_Map_70813393, mut a1: Tstrata_types_AggregateDef, mut a2: Tstd_Map_a09e0c29, mut a3: Tstrata_types_Record, mut a4: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>, mut a5: i128) -> Tstd_Map_70813393 {
let mut x_0: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_2: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut x_3: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut x_4: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_5: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut t_12: Tstd_Option_f4e30456 = Tstd_Option_f4e30456::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: i128 = 0i128;
let mut t_15: Big = Big::default();
let mut t_16: i128 = 0i128;
let mut t_17: Big = Big::default();
let mut t_18: i128 = 0i128;
let mut t_19: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut v_20: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut r_21: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_22: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_23: i128 = 0i128;
let mut x_24: i128 = 0i128;
let mut v_25: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_26: i128 = 0i128;
let mut r_27: i128 = 0i128;
let mut x_28: i128 = 0i128;
let mut v_29: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_30: u8 = 0u8;
let mut v_31: i64 = 0i64;
let mut t_32: i128 = 0i128;
let mut t_33: i128 = 0i128;
let mut t_34: i128 = 0i128;
let mut v_35: Arc<String> = Arc::new(String::new());
let mut v_36: i64 = 0i64;
let mut v_37: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_38: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_39: i128 = 0i128;
let mut v_40: u8 = 0u8;
let mut v_41: i64 = 0i64;
let mut t_42: i128 = 0i128;
let mut t_43: i128 = 0i128;
let mut t_44: i128 = 0i128;
let mut v_45: Arc<String> = Arc::new(String::new());
let mut v_46: i64 = 0i64;
let mut v_47: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_48: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_49: i128 = 0i128;
let mut r_50: i128 = 0i128;
let mut r_51: i128 = 0i128;
let mut x_52: i128 = 0i128;
let mut v_53: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_55: Tstd_Option_187c1f22 = Tstd_Option_187c1f22::__nm_zero();
let mut t_56: Big = Big::default();
let mut v_57: i128 = 0i128;
let mut r_58: i128 = 0i128;
let mut x_59: i128 = 0i128;
let mut t_60: i128 = 0i128;
let mut x_61: i128 = 0i128;
let mut t_62: Big = Big::default();
let mut t_63: i128 = 0i128;
let mut t_64: u8 = 0u8;
let mut t_65: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_66: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut r_67: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_68: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_69: Tstd_Option_187c1f22 = Tstd_Option_187c1f22::__nm_zero();
let mut t_70: Big = Big::default();
let mut v_71: i128 = 0i128;
let mut r_72: i128 = 0i128;
let mut x_73: i128 = 0i128;
let mut t_74: i128 = 0i128;
let mut x_75: i128 = 0i128;
let mut t_76: Big = Big::default();
let mut t_77: i128 = 0i128;
let mut t_78: u8 = 0u8;
let mut t_79: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_80: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut r_81: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut r_82: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut r_83: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut x_84: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut x_85: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_86: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_87: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
x_0 = a1.f_2;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_2 = k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_1 = __f0;
r_2 = k_strata_kernel_summary_admitted_626bdf3f_u(a3, v_1, a2);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
x_4 = a1.f_1;
t_5 = a0;
t_7 = 0u64;
t_8 = (a4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.summary.count_in");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a4[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_11 = k_std_cmp_array_d35884dd(t_10);
t_12 = k_std_map_get_22c543c1_u(t_11, t_5.clone(), t_6.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f4e30456::C0 => {
t_13 = Big::S(0i64);
if (((__nm_blt(t_13.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_14 = ((__nm_btos(t_13)) as i128);
t_15 = Big::S(0i64);
if (((__nm_blt(t_15.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_15.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_16 = ((__nm_btos(t_15)) as i128);
t_17 = Big::S(0i64);
if (((__nm_blt(t_17.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_18 = ((__nm_btos(t_17)) as i128);
t_19 = k_std_map_empty_7a2b7f79();
r_21 = Tstrata_kernel_summary_Acc { f_0: t_14, f_1: t_16, f_2: t_18, f_3: t_19 };
}
__nm_Tstd_Option_f4e30456::C1(__f0) => {
v_20 = __f0;
r_21 = v_20;
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
t_23 = (x_22.f_0.clone()).wrapping_add(a5);
if ((((((((x_22.f_0) ^ (t_23))) & (((a5) ^ (t_23))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
x_24 = t_23;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_27 = x_22.f_1;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_25 = __f0.clone();
t_26 = (x_22.f_1.clone()).wrapping_add(a5);
if ((((((((x_22.f_1) ^ (t_26))) & (((a5) ^ (t_26))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
r_27 = t_26;
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_51 = x_22.f_2;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_29 = __f0.clone();
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_50 = x_22.f_2;
}
__nm_Tstrata_types_AggregateKind::C1 => {
{ let __nm_s = v_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_39 = x_22.f_2;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_30 = __f0;
r_39 = x_22.f_2;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_31 = __f0;
t_32 = ((v_31) as i128);
t_33 = (a5).wrapping_mul(t_32);
if ((((((a5) == ((340282366920938463463374607431768211455u128 as i128))) as u8)) & ((((t_32) == ((170141183460469231731687303715884105728u128 as i128))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
if ((((a5) != ((0u128 as i128))) as u8)) != 0 {
if ((((((t_33) / (a5))) != (t_32)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
} else {
}
}
t_34 = (x_22.f_2.clone()).wrapping_add(t_33);
if ((((((((x_22.f_2) ^ (t_34))) & (((t_33) ^ (t_34))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
r_39 = t_34;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_35 = __f0;
r_39 = x_22.f_2;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_36 = __f0;
r_39 = x_22.f_2;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_37 = __f0;
r_39 = x_22.f_2;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_38 = __f0;
r_39 = x_22.f_2;
}
_ => {
__nm_trap();
}
}
}
r_50 = r_39;
}
__nm_Tstrata_types_AggregateKind::C2 => {
{ let __nm_s = v_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_49 = x_22.f_2;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_40 = __f0;
r_49 = x_22.f_2;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_41 = __f0;
t_42 = ((v_41) as i128);
t_43 = (a5).wrapping_mul(t_42);
if ((((((a5) == ((340282366920938463463374607431768211455u128 as i128))) as u8)) & ((((t_42) == ((170141183460469231731687303715884105728u128 as i128))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
if ((((a5) != ((0u128 as i128))) as u8)) != 0 {
if ((((((t_43) / (a5))) != (t_42)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
} else {
}
}
t_44 = (x_22.f_2.clone()).wrapping_add(t_43);
if ((((((((x_22.f_2) ^ (t_44))) & (((t_43) ^ (t_44))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
r_49 = t_44;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_45 = __f0;
r_49 = x_22.f_2;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_46 = __f0;
r_49 = x_22.f_2;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_47 = __f0;
r_49 = x_22.f_2;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_48 = __f0;
r_49 = x_22.f_2;
}
_ => {
__nm_trap();
}
}
}
r_50 = r_49;
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_50 = x_22.f_2;
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_50 = x_22.f_2;
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_50 = x_22.f_2;
}
_ => {
__nm_trap();
}
}
}
r_51 = r_50;
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_83 = x_22.f_3;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_53 = __f0.clone();
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_82 = x_22.f_3;
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_82 = x_22.f_3;
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_82 = x_22.f_3;
}
__nm_Tstrata_types_AggregateKind::C3 => {
t_54 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_55 = k_std_map_get_ad644dec_u(t_54, x_22.f_3.clone(), v_53.clone());
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_187c1f22::C0 => {
t_56 = Big::S(0i64);
if (((__nm_blt(t_56.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_56.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
r_58 = ((__nm_btos(t_56)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
v_57 = __f0;
r_58 = v_57;
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = (x_59).wrapping_add(a5);
if ((((((((x_59) ^ (t_60))) & (((a5) ^ (t_60))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
x_61 = t_60;
t_62 = Big::S(0i64);
if (((__nm_blt(t_62.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_62.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_63 = ((__nm_btos(t_62)) as i128);
t_64 = (((x_61) == (t_63)) as u8);
if (t_64) != 0 {
t_65 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_67 = k_std_map_remove_a2a9cecd_u(t_65, x_22.f_3, v_53);
} else {
t_66 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_67 = k_std_map_insert_a1f5ebd0_u(t_66, x_22.f_3, v_53, x_61);
}
r_82 = r_67;
}
__nm_Tstrata_types_AggregateKind::C4 => {
t_68 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_69 = k_std_map_get_ad644dec_u(t_68, x_22.f_3.clone(), v_53.clone());
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_187c1f22::C0 => {
t_70 = Big::S(0i64);
if (((__nm_blt(t_70.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_70.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
r_72 = ((__nm_btos(t_70)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
v_71 = __f0;
r_72 = v_71;
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
t_74 = (x_73).wrapping_add(a5);
if ((((((((x_73) ^ (t_74))) & (((a5) ^ (t_74))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
x_75 = t_74;
t_76 = Big::S(0i64);
if (((__nm_blt(t_76.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_76.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_77 = ((__nm_btos(t_76)) as i128);
t_78 = (((x_75) == (t_77)) as u8);
if (t_78) != 0 {
t_79 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_81 = k_std_map_remove_a2a9cecd_u(t_79, x_22.f_3, v_53);
} else {
t_80 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_81 = k_std_map_insert_a1f5ebd0_u(t_80, x_22.f_3, v_53, x_75);
}
r_82 = r_81;
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_82 = x_22.f_3;
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
}
_ => {
__nm_trap();
}
}
}
x_84 = r_83;
x_85 = Tstrata_kernel_summary_Acc { f_0: x_24, f_1: x_28, f_2: x_52, f_3: x_84 };
t_86 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_87 = k_std_cmp_array_d35884dd(t_86);
t_5 = k_std_map_insert_0cc4fda7_u(t_87, t_5, t_6, x_85);
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

fn k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee() -> Tstd_Option_c822ccc5 { __nm_konst(1043459583269723149u64, "k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee", k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee__nm_init) }

pub fn k_strata_kernel_summary_days_from_civil_f9583f43_u(mut a0: i64, mut a1: i64, mut a2: i64) -> i64 {
let mut t_0: u8 = 0u8;
let mut t_1: i64 = 0i64;
let mut r_2: i64 = 0i64;
let mut x_3: i64 = 0i64;
let mut x_4: i64 = 0i64;
let mut t_5: i64 = 0i64;
let mut t_6: i64 = 0i64;
let mut x_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut x_9: i64 = 0i64;
let mut t_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut t_12: i64 = 0i64;
let mut t_13: i64 = 0i64;
let mut t_14: i64 = 0i64;
let mut x_15: i64 = 0i64;
let mut t_16: i64 = 0i64;
let mut t_17: i64 = 0i64;
let mut t_18: i64 = 0i64;
let mut t_19: i64 = 0i64;
let mut t_20: i64 = 0i64;
let mut t_21: i64 = 0i64;
let mut x_22: i64 = 0i64;
let mut t_23: i64 = 0i64;
let mut t_24: i64 = 0i64;
let mut t_25: i64 = 0i64;
t_0 = (((a1) <= ((2u64 as i64))) as u8);
if (t_0) != 0 {
t_1 = (a0).wrapping_sub((1u64 as i64));
if ((((((((a0) ^ ((1u64 as i64)))) & (((a0) ^ (t_1))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
r_2 = t_1;
} else {
r_2 = a0;
}
x_3 = r_2;
x_4 = k_strata_kernel_summary_floor_div_dc1e7331_u(x_3, (400u64 as i64));
t_5 = (x_4).wrapping_mul((400u64 as i64));
if ((((((x_4) == ((18446744073709551615u64 as i64))) as u8)) & (((((400u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
if ((((x_4) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_5) / (x_4))) != ((400u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
t_6 = (x_3).wrapping_sub(t_5);
if ((((((((x_3) ^ (t_5))) & (((x_3) ^ (t_6))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_7 = t_6;
t_8 = (a1).wrapping_add((9u64 as i64));
if ((((((((a1) ^ (t_8))) & ((((9u64 as i64)) ^ (t_8))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((12u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((t_8) == ((9223372036854775808u64 as i64))) as u8)) & (((((12u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
x_9 = ((t_8) % ((12u64 as i64)));
t_10 = ((153u64 as i64)).wrapping_mul(x_9);
if (((((((153u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)) & ((((x_9) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
if (((((153u64 as i64)) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_10) / ((153u64 as i64)))) != (x_9)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
t_11 = (t_10).wrapping_add((2u64 as i64));
if ((((((((t_10) ^ (t_11))) & ((((2u64 as i64)) ^ (t_11))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((5u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((t_11) == ((9223372036854775808u64 as i64))) as u8)) & (((((5u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_12 = ((t_11) / ((5u64 as i64)));
t_13 = (t_12).wrapping_add(a2);
if ((((((((t_12) ^ (t_13))) & (((a2) ^ (t_13))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
t_14 = (t_13).wrapping_sub((1u64 as i64));
if ((((((((t_13) ^ ((1u64 as i64)))) & (((t_13) ^ (t_14))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_15 = t_14;
t_16 = (x_7).wrapping_mul((365u64 as i64));
if ((((((x_7) == ((18446744073709551615u64 as i64))) as u8)) & (((((365u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
if ((((x_7) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_16) / (x_7))) != ((365u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_7) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_17 = ((x_7) / ((4u64 as i64)));
t_18 = (t_16).wrapping_add(t_17);
if ((((((((t_16) ^ (t_18))) & (((t_17) ^ (t_18))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_7) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_19 = ((x_7) / ((100u64 as i64)));
t_20 = (t_18).wrapping_sub(t_19);
if ((((((((t_18) ^ (t_19))) & (((t_18) ^ (t_20))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
t_21 = (t_20).wrapping_add(x_15);
if ((((((((t_20) ^ (t_21))) & (((x_15) ^ (t_21))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_22 = t_21;
t_23 = (x_4).wrapping_mul((146097u64 as i64));
if ((((((x_4) == ((18446744073709551615u64 as i64))) as u8)) & (((((146097u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
if ((((x_4) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_23) / (x_4))) != ((146097u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
t_24 = (t_23).wrapping_add(x_22);
if ((((((((t_23) ^ (t_24))) & (((x_22) ^ (t_24))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
t_25 = (t_24).wrapping_sub((719468u64 as i64));
if ((((((((t_24) ^ ((719468u64 as i64)))) & (((t_24) ^ (t_25))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
return t_25;
}

pub fn k_strata_kernel_summary_drop_op_5e834778_u(mut a0: Arc<String>, mut a1: Tstrata_types_SchemaVersion) -> Tstrata_types_DeltaOp {
let mut t_0: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_1: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
t_0 = k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1();
t_1 = Tstrata_types_SummaryDelta { f_0: a0, f_1: a1, f_2: t_0 };
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_1)) };
}

fn k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1__nm_init() -> Tstrata_types_SummaryChange {
return Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C2) };
}

pub fn k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1() -> Tstrata_types_SummaryChange { __nm_konst(8457680777546065777u64, "k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1", k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1__nm_init) }

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared) -> Tstrata_types_Result_6525f067 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_7: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_8: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_9: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_23: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_27: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_28: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_29: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_32: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_35: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_37: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_38: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_40: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_41: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut r_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_47: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_49: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_51: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_52: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_54: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_55: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_57: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_58: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_60: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_61: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_62: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_66: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_68: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_69: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut r_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_74: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_75: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_76: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut r_84: Tstrata_types_Result_8ab5c1dc = Tstrata_types_Result_8ab5c1dc::__nm_zero();
let mut r_85: Tstrata_types_Result_8ab5c1dc = Tstrata_types_Result_8ab5c1dc::__nm_zero();
let mut v_86: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_87: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_88: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_89: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: u64 = 0u64;
let mut t_92: u64 = 0u64;
let mut v_94: u8 = 0u8;
let mut t_95: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_96: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_97: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_98: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_99: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_102: u8 = 0u8;
let mut t_103: u8 = 0u8;
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut r_108: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_109: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_110: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_111: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_112: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_113: Arc<String> = Arc::new(String::new());
let mut r_114: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut x_115: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_116: u8 = 0u8;
let mut t_117: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_118: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_119: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_120: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_121: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_122: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_124: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_125: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_126: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_127: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_128: u8 = 0u8;
let mut t_129: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_130: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_131: u8 = 0u8;
let mut t_132: u8 = 0u8;
let mut t_133: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_135: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_136: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_137: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_138: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_139: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_140: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_141: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_142: u64 = 0u64;
let mut t_143: u64 = 0u64;
let mut v_145: u8 = 0u8;
let mut t_146: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_147: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_148: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_149: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut r_154: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_155: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_156: Arc<String> = Arc::new(String::new());
let mut r_157: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut x_158: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_159: u8 = 0u8;
let mut t_160: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_161: Big = Big::default();
let mut t_162: Big = Big::default();
let mut t_163: u8 = 0u8;
let mut t_164: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_165: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_166: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_167: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_168: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_169: u64 = 0u64;
let mut t_170: u64 = 0u64;
let mut v_172: u8 = 0u8;
let mut t_173: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_174: u8 = 0u8;
let mut t_175: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_176: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_178: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_179: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_180: u8 = 0u8;
let mut x_181: u8 = 0u8;
let mut t_182: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_183: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut t_184: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut t_185: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_186: u64 = 0u64;
let mut t_187: u64 = 0u64;
let mut v_189: u8 = 0u8;
let mut t_190: u8 = 0u8;
let mut t_191: u8 = 0u8;
let mut v_192: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_193: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_194: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_195: u8 = 0u8;
let mut t_196: u8 = 0u8;
let mut t_197: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_198: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_199: u8 = 0u8;
let mut t_200: u8 = 0u8;
let mut t_201: u8 = 0u8;
let mut t_202: u8 = 0u8;
let mut v_203: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<String> = Arc::new(String::new());
let mut r_212: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut r_213: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut v_214: Arc<String> = Arc::new(String::new());
let mut r_215: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut v_216: u8 = 0u8;
let mut t_217: u8 = 0u8;
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_223: Arc<String> = Arc::new(String::new());
let mut r_224: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_225: Arc<String> = Arc::new(String::new());
let mut r_226: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_227: Arc<String> = Arc::new(String::new());
let mut r_228: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_229: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_230: Arc<String> = Arc::new(String::new());
let mut r_231: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_232: Arc<String> = Arc::new(String::new());
let mut r_233: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_234: Arc<String> = Arc::new(String::new());
let mut r_235: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_236: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_237: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_238: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a1.f_0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), t_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_3 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k555dfc9e();
t_4 = a1.f_0.f_1;
t_5 = __nm_cat(t_3, &*{t_4.f_0});
r_238 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_5)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_6 = __f0;
x_7 = v_6.f_2;
t_8 = a1.f_1.f_1.clone();
t_9 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k87c70a01();
t_10 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_8, t_9);
if (t_10) != 0 {
r_237 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kddbd3c96();
} else {
t_11 = a1.f_0.f_3.clone();
t_12 = k_std_set_size_09cafd70(t_11);
t_13 = Big::S(0i64);
t_14 = __nm_beq(t_12, t_13);
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
t_16 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k7e238cf9();
t_17 = a1.f_0.f_0;
t_18 = __nm_cat(t_16, &*{t_17.f_0});
t_19 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kcf946128();
t_20 = __nm_cat(t_18, &*{t_19});
r_236 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_20)) };
} else {
t_21 = a1.f_0.f_2.clone();
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = a1.f_1.f_2.clone();
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_26 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_24 = __f0;
t_25 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
r_26 = { let mut __t = t_25; let __v = v_24.f_0; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_27 = a1.f_1.f_3.clone();
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_30 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_28 = __f0;
t_29 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
r_30 = { let mut __t = t_29; let __v = v_28.f_0; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_31 = k_std_array_concat_2da9cacc_u(r_26, r_30);
t_32 = a1.f_1.f_4.clone();
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_35 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_33 = __f0;
t_34 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
r_35 = { let mut __t = t_34; let __v = v_33.f_0; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_36 = k_std_array_concat_2da9cacc_u(t_31, r_35);
t_37 = a1.f_0.f_7.clone();
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_45 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_38 = __f0;
t_40 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_summary_eligibility_aee1c6dd_u_l_39(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_41 = Arc::new(Vec::<Arc<String>>::new());
t_42 = 0u64;
t_43 = (v_38.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
{ let __v = (&*(t_40.clone()))(v_38[__nm_ix(t_42)].clone()); __nm_push("strata.kernel.summary.eligibility", &mut t_41, __v); }
t_42 = (t_42).wrapping_add(1u64);
}
r_45 = t_41;
}
_ => {
__nm_trap();
}
}
}
t_46 = k_std_array_concat_2da9cacc_u(t_36, r_45);
t_47 = k_std_set_of_array_7ceb5b19_u(t_22, t_46);
r_85 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C0(t_47)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_48 = __f0;
t_49 = k_strata_kernel_summary_non_local_28e81b01(v_48.clone());
{ let __nm_s = t_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = a1.f_1.f_2.clone();
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_54 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_52 = __f0;
t_53 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
r_54 = { let mut __t = t_53; let __v = v_52.f_0; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_55 = a1.f_1.f_3.clone();
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_58 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_56 = __f0;
t_57 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
r_58 = { let mut __t = t_57; let __v = v_56.f_0; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_59 = k_std_array_concat_2da9cacc_u(r_54, r_58);
t_60 = a1.f_1.f_4.clone();
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_63 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_61 = __f0;
t_62 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
r_63 = { let mut __t = t_62; let __v = v_61.f_0; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_64 = k_std_array_concat_2da9cacc_u(t_59, r_63);
t_65 = a1.f_0.f_7.clone();
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_73 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_66 = __f0;
t_68 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_summary_eligibility_aee1c6dd_u_l_67(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_69 = Arc::new(Vec::<Arc<String>>::new());
t_70 = 0u64;
t_71 = (v_66.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
{ let __v = (&*(t_68.clone()))(v_66[__nm_ix(t_70)].clone()); __nm_push("strata.kernel.summary.eligibility", &mut t_69, __v); }
t_70 = (t_70).wrapping_add(1u64);
}
r_73 = t_69;
}
_ => {
__nm_trap();
}
}
}
t_74 = k_std_array_concat_2da9cacc_u(t_64, r_73);
t_75 = k_std_set_of_array_7ceb5b19_u(t_50, t_74);
t_76 = k_strata_kernel_summary_fields_read_70f95827_u(v_48, t_75);
r_84 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C0(t_76)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_77 = __f0;
t_78 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k0e5dc7f3();
t_79 = a1.f_0.f_0.clone();
t_80 = __nm_cat(t_78, &*{t_79.f_0});
t_81 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k65fba1d7();
t_82 = __nm_cat(t_80, &*{t_81});
t_83 = __nm_cat(t_82, &*{v_77});
r_84 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(t_83)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_84;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
v_86 = __f0;
t_87 = k_std_set_elements_d9bfcab4(v_86);
t_88 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
t_89 = t_88;
t_91 = 0u64;
t_92 = (t_87.len() as u64);
'l_L_93: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_91) >= (t_92)) as u8)) != 0 {
break 'l_L_93;
} else {
}
t_90 = t_87[__nm_ix(t_91)].clone();
{ let __nm_s = t_89.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_94 = __f0.clone();
t_95 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_90.clone());
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_96 = __f0;
t_97 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_98 = k_std_map_get_57f6cd71_u(t_97, x_7.clone(), v_96);
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_110 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_99 = __f0;
{ let __nm_s = v_99.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_109 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_100 = __f0;
t_101 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k77b30842();
t_102 = k_strata_types_Expr_eq_d8adcf0d_u(v_100, t_101);
t_103 = ((t_102) ^ (1u8));
if (t_103) != 0 {
t_104 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kd24ea001();
t_105 = __nm_cat(t_104, &*{t_90});
t_106 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k1ff6a275();
t_107 = __nm_cat(t_105, &*{t_106});
r_108 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_107)) };
} else {
r_108 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
r_109 = r_108;
}
_ => {
__nm_trap();
}
}
}
r_110 = r_109;
}
_ => {
__nm_trap();
}
}
}
r_112 = r_110;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_111 = __f0;
r_112 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
_ => {
__nm_trap();
}
}
}
r_114 = r_112;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_113 = __f0.clone();
r_114 = t_89;
}
_ => {
__nm_trap();
}
}
}
t_89 = r_114;
t_91 = (t_91).wrapping_add(1u64);
}
x_115 = t_89;
{ let __nm_s = x_115.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_116 = __f0.clone();
t_117 = a1.f_1.f_3.clone();
{ let __nm_s = t_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_120 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_118 = __f0;
t_119 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
r_120 = { let mut __t = t_119; let __v = v_118; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_121 = a1.f_1.f_4.clone();
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_124 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_122 = __f0;
t_123 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
r_124 = { let mut __t = t_123; let __v = v_122; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_125 = k_std_array_concat_02eb6597_u(r_120, r_124);
t_126 = a1.f_1.f_1.clone();
t_127 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k6b85b849();
t_128 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_126, t_127);
t_129 = a1.f_1.f_1.clone();
t_130 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k5f3b425a();
t_131 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_129, t_130);
t_132 = ((t_128) | (t_131));
if (t_132) != 0 {
t_133 = a1.f_1.f_2;
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_136 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_134 = __f0;
t_135 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
r_136 = { let mut __t = t_135; let __v = v_134; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_137 = r_136;
} else {
r_137 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
}
t_138 = k_std_array_concat_02eb6597_u(t_125, r_137);
t_139 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
t_140 = t_139;
t_142 = 0u64;
t_143 = (t_138.len() as u64);
'l_L_144: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_142) >= (t_143)) as u8)) != 0 {
break 'l_L_144;
} else {
}
t_141 = t_138[__nm_ix(t_142)].clone();
{ let __nm_s = t_140.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_145 = __f0.clone();
t_146 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_147 = k_std_map_get_57f6cd71_u(t_146, x_7.clone(), t_141.clone());
{ let __nm_s = t_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_155 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_148 = __f0;
{ let __nm_s = v_148.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_154 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_149 = __f0;
t_150 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kd24ea001();
t_151 = __nm_cat(t_150, &*{t_141.f_0});
t_152 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k58a7bc94();
t_153 = __nm_cat(t_151, &*{t_152});
r_154 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_153)) };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_154;
}
_ => {
__nm_trap();
}
}
}
r_157 = r_155;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_156 = __f0.clone();
r_157 = t_140;
}
_ => {
__nm_trap();
}
}
}
t_140 = r_157;
t_142 = (t_142).wrapping_add(1u64);
}
x_158 = t_140;
{ let __nm_s = x_158.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_159 = __f0.clone();
t_160 = a1.f_2.f_0.clone();
t_161 = k_std_set_size_906a4d9b(t_160);
t_162 = Big::S(0i64);
t_163 = __nm_beq(t_161, t_162);
if (t_163) != 0 {
r_229 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k02a33454();
} else {
t_164 = a1.f_2.f_0;
t_165 = k_std_set_elements_7ed4fff1(t_164);
t_166 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
t_167 = t_166;
t_169 = 0u64;
t_170 = (t_165.len() as u64);
'l_L_171: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_169) >= (t_170)) as u8)) != 0 {
break 'l_L_171;
} else {
}
t_168 = t_165[__nm_ix(t_169)].clone();
{ let __nm_s = t_167.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_172 = __f0.clone();
t_173 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_174 = k_strata_types_RoleId_eq_72a603d0_u(t_168.clone(), t_173);
t_175 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_176 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0.clone(), t_168.clone());
t_177 = a1.f_0.f_1.clone();
t_178 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kd882eef2();
t_179 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(t_177, t_178)) };
t_180 = k_std_set_has_81408bc7_u(t_175, t_176, t_179);
x_181 = ((t_174) | (t_180));
t_182 = k_std_map_values_8f64977d(a0.f_6.clone());
t_183 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C0(x_181)) };
t_184 = t_183;
t_186 = 0u64;
t_187 = (t_182.len() as u64);
'l_L_188: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_186) >= (t_187)) as u8)) != 0 {
break 'l_L_188;
} else {
}
t_185 = t_182[__nm_ix(t_186)].clone();
{ let __nm_s = t_184.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
v_189 = __f0.clone();
t_190 = k_strata_types_RoleId_eq_72a603d0_u(t_185.f_1, t_168.clone());
t_191 = ((t_190) ^ (1u8));
{ let __nm_s = t_185.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_192 = __f0;
t_193 = a1.f_0.f_1.clone();
r_195 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_192, t_193);
}
__nm_Tstrata_types_Resource::C1 => {
r_195 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_195 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_195 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_194 = __f0;
r_195 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_196 = ((r_195) ^ (1u8));
t_197 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_198 = k_strata_kernel_summary_eligibility_aee1c6dd_u_ke4d0ff38();
t_199 = k_std_set_has_996aac9e_u(t_197, t_185.f_3, t_198);
t_200 = ((t_199) ^ (1u8));
t_201 = ((t_196) | (t_200));
t_202 = ((t_191) | (t_201));
if (t_202) != 0 {
r_213 = t_184;
} else {
{ let __nm_s = t_185.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_212 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kf7ef4371();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_203 = __f0;
t_204 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kebede9b6();
t_205 = t_185.f_0.f_0;
t_206 = __nm_cat(t_204, &*{t_205});
t_207 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k573fd4f0();
t_208 = __nm_cat(t_206, &*{t_207});
t_209 = __nm_cat(t_208, &*{t_168.f_0.clone()});
t_210 = k_strata_kernel_summary_eligibility_aee1c6dd_u_ke2bd7c74();
t_211 = __nm_cat(t_209, &*{t_210});
r_212 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(t_211)) };
}
_ => {
__nm_trap();
}
}
}
r_213 = r_212;
}
r_215 = r_213;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
v_214 = __f0.clone();
r_215 = t_184;
}
_ => {
__nm_trap();
}
}
}
t_184 = r_215;
t_186 = (t_186).wrapping_add(1u64);
}
{ let __nm_s = t_184;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
v_216 = __f0;
t_217 = ((v_216) ^ (1u8));
if (t_217) != 0 {
t_218 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k86f15ee5();
t_219 = __nm_cat(t_218, &*{t_168.f_0});
t_220 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k78875b06();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = a1.f_0.f_1.clone();
t_223 = __nm_cat(t_221, &*{t_222.f_0});
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_223)) };
} else {
r_224 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
r_226 = r_224;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
v_225 = __f0;
r_226 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_225)) };
}
_ => {
__nm_trap();
}
}
}
r_228 = r_226;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_227 = __f0.clone();
r_228 = t_167;
}
_ => {
__nm_trap();
}
}
}
t_167 = r_228;
t_169 = (t_169).wrapping_add(1u64);
}
r_229 = t_167;
}
r_231 = r_229;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_230 = __f0.clone();
r_231 = x_158;
}
_ => {
__nm_trap();
}
}
}
r_233 = r_231;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_232 = __f0.clone();
r_233 = x_115;
}
_ => {
__nm_trap();
}
}
}
r_235 = r_233;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
v_234 = __f0;
r_235 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_234)) };
}
_ => {
__nm_trap();
}
}
}
r_236 = r_235;
}
r_237 = r_236;
}
r_238 = r_237;
}
_ => {
__nm_trap();
}
}
}
return r_238;
}

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k02a33454__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(Arc::new(String::from("the audience names no role")))) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k02a33454() -> Tstrata_types_Result_6525f067 { __nm_konst(6124305979303595206u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k02a33454", k_strata_kernel_summary_eligibility_aee1c6dd_u_k02a33454__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k0e5dc7f3__nm_init() -> Arc<String> {
return Arc::new(String::from("the filter of query "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k0e5dc7f3() -> Arc<String> { __nm_konst(13090348066582984396u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k0e5dc7f3", k_strata_kernel_summary_eligibility_aee1c6dd_u_k0e5dc7f3__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k1ff6a275__nm_init() -> Arc<String> {
return Arc::new(String::from(" has a read rule, so readers of the class may see different records"));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k1ff6a275() -> Arc<String> { __nm_konst(15689176708394577390u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k1ff6a275", k_strata_kernel_summary_eligibility_aee1c6dd_u_k1ff6a275__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(2685743263970586778u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf", k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k555dfc9e__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k555dfc9e() -> Arc<String> { __nm_konst(11555141618790113393u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k555dfc9e", k_strata_kernel_summary_eligibility_aee1c6dd_u_k555dfc9e__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k573fd4f0__nm_init() -> Arc<String> {
return Arc::new(String::from(" of role "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k573fd4f0() -> Arc<String> { __nm_konst(13573871533972939510u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k573fd4f0", k_strata_kernel_summary_eligibility_aee1c6dd_u_k573fd4f0__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k58a7bc94__nm_init() -> Arc<String> {
return Arc::new(String::from(" is personal, and a summary keeps its group keys and its minimum or maximum as plain values that cannot be sealed to one subject"));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k58a7bc94() -> Arc<String> { __nm_konst(7183346802819938223u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k58a7bc94", k_strata_kernel_summary_eligibility_aee1c6dd_u_k58a7bc94__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k5f3b425a__nm_init() -> Tstrata_types_AggregateKind {
return Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C4) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k5f3b425a() -> Tstrata_types_AggregateKind { __nm_konst(17553939510292134042u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k5f3b425a", k_strata_kernel_summary_eligibility_aee1c6dd_u_k5f3b425a__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k65fba1d7__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k65fba1d7() -> Arc<String> { __nm_konst(1612364978694149570u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k65fba1d7", k_strata_kernel_summary_eligibility_aee1c6dd_u_k65fba1d7__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k6b85b849__nm_init() -> Tstrata_types_AggregateKind {
return Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C3) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k6b85b849() -> Tstrata_types_AggregateKind { __nm_konst(1941663749398396378u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k6b85b849", k_strata_kernel_summary_eligibility_aee1c6dd_u_k6b85b849__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k77b30842__nm_init() -> Tstrata_types_Expr {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k77b30842() -> Tstrata_types_Expr { __nm_konst(16479404265083913297u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k77b30842", k_strata_kernel_summary_eligibility_aee1c6dd_u_k77b30842__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k78875b06__nm_init() -> Arc<String> {
return Arc::new(String::from(" may not read every record of "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k78875b06() -> Arc<String> { __nm_konst(1564926269473373280u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k78875b06", k_strata_kernel_summary_eligibility_aee1c6dd_u_k78875b06__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k7e238cf9__nm_init() -> Arc<String> {
return Arc::new(String::from("query "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k7e238cf9() -> Arc<String> { __nm_konst(3876560024286008978u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k7e238cf9", k_strata_kernel_summary_eligibility_aee1c6dd_u_k7e238cf9__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k86f15ee5__nm_init() -> Arc<String> {
return Arc::new(String::from("role "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k86f15ee5() -> Arc<String> { __nm_konst(6933792105459069169u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k86f15ee5", k_strata_kernel_summary_eligibility_aee1c6dd_u_k86f15ee5__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k87c70a01__nm_init() -> Tstrata_types_AggregateKind {
return Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C5) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k87c70a01() -> Tstrata_types_AggregateKind { __nm_konst(18120942812581229680u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k87c70a01", k_strata_kernel_summary_eligibility_aee1c6dd_u_k87c70a01__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3() -> Arc<Vec<Arc<String>>> { __nm_konst(13075883016051858572u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3", k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8() -> Tstrata_types_Result_6525f067 { __nm_konst(3332152495816683893u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8", k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kcf946128__nm_init() -> Arc<String> {
return Arc::new(String::from(" takes parameters"));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kcf946128() -> Arc<String> { __nm_konst(5706638940847526477u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kcf946128", k_strata_kernel_summary_eligibility_aee1c6dd_u_kcf946128__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kd24ea001__nm_init() -> Arc<String> {
return Arc::new(String::from("field "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kd24ea001() -> Arc<String> { __nm_konst(2305382862375470762u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kd24ea001", k_strata_kernel_summary_eligibility_aee1c6dd_u_kd24ea001__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kd882eef2__nm_init() -> Tstrata_types_ObjectAction {
return Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kd882eef2() -> Tstrata_types_ObjectAction { __nm_konst(8530304294416358319u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kd882eef2", k_strata_kernel_summary_eligibility_aee1c6dd_u_kd882eef2__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kddbd3c96__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(Arc::new(String::from("a top list is not maintained")))) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kddbd3c96() -> Tstrata_types_Result_6525f067 { __nm_konst(3579159301458497680u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kddbd3c96", k_strata_kernel_summary_eligibility_aee1c6dd_u_kddbd3c96__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_ke2bd7c74__nm_init() -> Arc<String> {
return Arc::new(String::from(" has a condition"));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_ke2bd7c74() -> Arc<String> { __nm_konst(7705313847280525491u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_ke2bd7c74", k_strata_kernel_summary_eligibility_aee1c6dd_u_ke2bd7c74__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_ke4d0ff38__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_ke4d0ff38() -> Tstrata_types_Action { __nm_konst(4755438100064096028u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_ke4d0ff38", k_strata_kernel_summary_eligibility_aee1c6dd_u_ke4d0ff38__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kebede9b6__nm_init() -> Arc<String> {
return Arc::new(String::from("read policy "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kebede9b6() -> Arc<String> { __nm_konst(9748541459922148188u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kebede9b6", k_strata_kernel_summary_eligibility_aee1c6dd_u_kebede9b6__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kf7ef4371__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C0(1u8)) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kf7ef4371() -> Tstrata_types_Result_f41683d1 { __nm_konst(9450308066987863953u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kf7ef4371", k_strata_kernel_summary_eligibility_aee1c6dd_u_kf7ef4371__nm_init) }

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_l_39(mut a0: Tstrata_types_FieldId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_l_67(mut a0: Tstrata_types_FieldId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_summary_fan_out_of_39fb5deb_u(mut a0: Tstrata_kernel_summary_Declared, mut a1: Tstd_Map_a09e0c29, mut a2: Tstrata_types_Record) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut r_2: Big = Big::default();
t_0 = k_strata_kernel_summary_selected_935e2e75_u(a0.f_0, a2.clone());
if (t_0) != 0 {
t_1 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a2, a0.f_1, a1);
r_2 = __nm_bofu(((({t_1}.len() as u64)) as u128));
} else {
r_2 = Big::S(0i64);
}
return r_2;
}

pub fn k_strata_kernel_summary_fields_read_70f95827_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_284063f7) -> Tstd_Set_284063f7 {
let mut t_49: Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>> = (Arc::new(|_p0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>);
t_49 = { (Arc::new(move |_a0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { k_strata_kernel_summary_fields_read_70f95827_u_l_0(_a0) }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>) };
return k_strata_kernel_aggregates_walk_312ba010_u(a0, t_49, a1);
}

pub fn k_strata_kernel_summary_fields_read_70f95827_u_l_0(mut a0: Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Set_284063f7 { k_strata_kernel_summary_fields_read_70f95827_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_summary_fields_read_70f95827_u_l_1(mut cp_3: Tstd_Set_284063f7, mut a0: Tstrata_types_Expr) -> Tstd_Set_284063f7 {
let mut v_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_7: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_15: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_16: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_48: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_2 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_48 = k_std_set_insert_9d1a40e7_u(t_6, cp_3, v_5);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_48 = k_std_set_insert_9d1a40e7_u(t_10, cp_3, v_8);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_11 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C4 => {
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C5 => {
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_12 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_13 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_14 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_15 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_21 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_22 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_23 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_26 = __f0;
v_27 = __f1;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_28 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_29 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_30 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_35 = __f0;
v_36 = __f1;
v_37 = __f2;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_41 = __f0;
v_42 = __f1;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_45 = __f0;
v_46 = __f1;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_47 = __f0;
r_48 = cp_3;
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_kernel_summary_fingerprint_b7fb0d1c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared) -> Arc<String> {
let mut t_0: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_1: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_2: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_3: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_4: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_5: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: u32 = 0u32;
let mut t_8: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_9: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut v_10: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_12: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut r_13: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut x_14: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut x_15: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>);
let mut t_17: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_18: Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Option_28e54c83| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json>);
let mut t_19: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>);
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_21: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>| -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>>);
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldType| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>);
let mut t_23: Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Tuple2_51a06575| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>);
let mut t_24: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_51a06575>>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json>);
let mut t_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_26: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_27: Arc<Vec<Tstd_Tuple2_51a06575>> = Arc::new(Vec::new());
let mut t_28: Tstd_Tuple4_c8c9642c = Tstd_Tuple4_c8c9642c::__nm_zero();
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = a1.f_1.f_0.clone();
t_1 = a1.f_1.f_1.clone();
t_2 = a1.f_1.f_2.clone();
t_3 = a1.f_1.f_3.clone();
t_4 = a1.f_1.f_4.clone();
t_5 = a1.f_1.f_5.clone();
t_6 = a1.f_1.f_6.clone();
t_7 = a1.f_1.f_7.clone();
t_8 = a1.f_1.f_8.clone();
t_9 = a1.f_1.f_9.clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_13 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc();
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_10 = __f0;
t_11 = k_std_set_empty_1c7e9b02();
t_12 = Tstrata_types_SummaryDecl { f_0: t_11, f_1: v_10.f_1 };
r_13 = Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
x_14 = Tstrata_types_AggregateDef { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: r_13 };
x_15 = k_strata_kernel_summary_types_of_0fb3112a_u(a0, a1.f_0.clone(), a1.f_1);
t_16 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_18 = k_strata_kernel_json_option_267e642b(t_17);
t_19 = { (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> Tstrata_types_Json { k_strata_kernel_json_types_AggregateDef_b87d28b2(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>) };
t_20 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_21 = k_strata_kernel_json_tuple2_0a2ec1e0(t_20);
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldType_82f7fbc6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) };
t_23 = (&*(t_21))(t_22);
t_24 = k_strata_kernel_json_array_77b9ccd3(t_23);
t_25 = a1.f_0.f_1.clone();
t_26 = a1.f_0.f_2;
t_27 = k_std_map_entries_1368d713(x_15);
t_28 = Tstd_Tuple4_c8c9642c { f_0: t_25, f_1: t_26, f_2: x_14, f_3: t_27 };
t_29 = k_strata_kernel_json_tuple4_ec23b125_u(t_16, t_18, t_19, t_24, t_28);
return k_strata_kernel_canon_canonical_json_57023ca2(t_29);
}

fn k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc__nm_init() -> Tstd_Option_2ff8609c {
return Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) };
}

pub fn k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc() -> Tstd_Option_2ff8609c { __nm_konst(5553376993742851336u64, "k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc", k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc__nm_init) }

pub fn k_strata_kernel_summary_floor_div_dc1e7331_u(mut a0: i64, mut a1: i64) -> i64 {
let mut t_0: u8 = 0u8;
let mut r_1: i64 = 0i64;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut r_7: i64 = 0i64;
let mut r_8: i64 = 0i64;
let mut r_9: i64 = 0i64;
t_0 = (((a1) == ((0u64 as i64))) as u8);
if (t_0) != 0 {
__nm_fail("strata.kernel.summary.floor_div", &*{Arc::new(String::from("attempt to divide by zero"))});
r_9 = r_1;
} else {
t_2 = __nm_bofs(((a0) as i128));
t_3 = __nm_bofs(((a1) as i128));
x_4 = k_std_int_div_euclid_e279a2e8_u(t_2, t_3);
t_5 = Big::S(9223372036854775807i64);
t_6 = __nm_ble(x_4.clone(), t_5);
if (t_6) != 0 {
if (((__nm_blt(x_4.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_4.clone())))) != 0 {
__nm_fail("strata.kernel.summary.floor_div", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_8 = ((__nm_btos(x_4)) as i64);
} else {
__nm_fail("strata.kernel.summary.floor_div", &*{Arc::new(String::from("attempt to divide with overflow"))});
r_8 = r_7;
}
r_9 = r_8;
}
return r_9;
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_AggregateDef, mut a2: Tstd_Map_a09e0c29) -> Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> {
let mut t_0: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut x_2: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut x_3: Tstd_Tuple2_4c82d59a = Tstd_Tuple2_4c82d59a::__nm_zero();
let mut t_4: Tstd_Tuple2_4c82d59a = Tstd_Tuple2_4c82d59a::__nm_zero();
let mut t_5: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_10: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_13: u8 = 0u8;
let mut t_14: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_15: i64 = 0i64;
let mut t_16: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_19: i64 = 0i64;
let mut t_20: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_25: i64 = 0i64;
let mut t_26: i64 = 0i64;
let mut t_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_29: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_30: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_33: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_36: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut x_37: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_39: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut x_40: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut r_44: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_45: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_46: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_47: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut t_54: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_55: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_56: u64 = 0u64;
let mut t_57: u64 = 0u64;
let mut t_59: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_60: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut r_63: Tstd_Tuple2_4c82d59a = Tstd_Tuple2_4c82d59a::__nm_zero();
t_0 = k_strata_kernel_summary_group_keys_9c9ebc17_u_k59838735();
t_1 = { let mut __t = t_0; let __v = a1.f_3; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
x_2 = { let mut __t = t_1; let __v = a1.f_4; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
x_3 = k_strata_kernel_summary_group_keys_9c9ebc17_u_k405fab33();
t_4 = x_3;
t_6 = 0u64;
t_7 = (x_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.summary.group_keys");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = x_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_63 = t_4;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_9 = __f0;
x_10 = k_strata_kernel_summary_admitted_626bdf3f_u(a0.clone(), v_9, a2.clone());
{ let __nm_s = x_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_46 = k_strata_kernel_summary_group_keys_9c9ebc17_u_k6e2a0a93();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_11 = __f0;
{ let __nm_s = v_11.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_12 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_45 = { let mut __t = t_12; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_13 = __f0.clone();
t_14 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_45 = { let mut __t = t_14; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_15 = __f0.clone();
t_16 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_45 = { let mut __t = t_16; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_45 = { let mut __t = t_18; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_19 = __f0.clone();
{ let __nm_s = a1.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
t_20 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_30 = { let mut __t = t_20; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_21 = __f0.clone();
t_22 = Big::S(0i64);
t_23 = __nm_beq(t_4.f_0.clone(), t_22);
if (t_23) != 0 {
t_24 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
t_25 = k_strata_kernel_summary_keyed_time_500fbdd5(v_19);
t_26 = k_strata_kernel_summary_bucket_start_55f19d9c_u(v_21, t_25);
t_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_26)) };
r_29 = { let mut __t = t_24; let __v = t_27; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
} else {
t_28 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_29 = { let mut __t = t_28; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
r_45 = r_30;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_31 = __f0.clone();
t_32 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_45 = { let mut __t = t_32; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_33 = __f0.clone();
t_36 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_summary_group_keys_9c9ebc17_u_l_34(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_37 = k_std_array_filter_f017a75d_u(t_36, v_33);
t_38 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_39 = k_std_set_of_array_d383da05_u(t_38, x_37);
x_40 = k_std_set_elements_3363022d(x_39);
t_41 = __nm_bofu((((x_40.len() as u64)) as u128));
t_42 = Big::S(0i64);
t_43 = __nm_beq(t_41, t_42);
if (t_43) != 0 {
r_44 = k_strata_kernel_summary_group_keys_9c9ebc17_u_k6e2a0a93();
} else {
r_44 = x_40;
}
r_45 = r_44;
}
_ => {
__nm_trap();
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
t_48 = k_strata_kernel_summary_group_keys_9c9ebc17_u_ka488b8f9();
t_49 = t_48;
t_51 = 0u64;
t_52 = (t_4.f_1.len() as u64);
'l_L_53: loop {
__nm_tick("strata.kernel.summary.group_keys");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = t_4.f_1[__nm_ix(t_51)].clone();
t_54 = t_49;
t_56 = 0u64;
t_57 = (x_47.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.summary.group_keys");
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = x_47[__nm_ix(t_56)].clone();
t_59 = { let mut __t = t_50.clone(); let __v = t_55; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
{ let __v = t_59; __nm_push("strata.kernel.summary.group_keys", &mut t_54, __v); }
t_56 = (t_56).wrapping_add(1u64);
}
t_49 = t_54;
t_51 = (t_51).wrapping_add(1u64);
}
x_60 = t_49;
t_61 = Big::S(1i64);
t_62 = __nm_badd(t_4.f_0, t_61);
r_63 = Tstd_Tuple2_4c82d59a { f_0: t_62, f_1: x_60 };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_63;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4.f_1;
}

fn k_strata_kernel_summary_group_keys_9c9ebc17_u_k405fab33__nm_init() -> Tstd_Tuple2_4c82d59a {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = Arc::new(Vec::<Arc<Vec<Tstrata_types_Value>>>::new());
t_2 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
return Tstd_Tuple2_4c82d59a { f_0: t_0, f_1: t_3 };
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_k405fab33() -> Tstd_Tuple2_4c82d59a { __nm_konst(13880471306580988508u64, "k_strata_kernel_summary_group_keys_9c9ebc17_u_k405fab33", k_strata_kernel_summary_group_keys_9c9ebc17_u_k405fab33__nm_init) }

fn k_strata_kernel_summary_group_keys_9c9ebc17_u_k59838735__nm_init() -> Arc<Vec<Tstd_Option_e67dac91>> {
return Arc::new(Vec::<Tstd_Option_e67dac91>::new());
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_k59838735() -> Arc<Vec<Tstd_Option_e67dac91>> { __nm_konst(15947724554454333599u64, "k_strata_kernel_summary_group_keys_9c9ebc17_u_k59838735", k_strata_kernel_summary_group_keys_9c9ebc17_u_k59838735__nm_init) }

fn k_strata_kernel_summary_group_keys_9c9ebc17_u_k6e2a0a93__nm_init() -> Arc<Vec<Tstrata_types_Value>> {
let mut t_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_k6e2a0a93() -> Arc<Vec<Tstrata_types_Value>> { __nm_konst(16991917098541537290u64, "k_strata_kernel_summary_group_keys_9c9ebc17_u_k6e2a0a93", k_strata_kernel_summary_group_keys_9c9ebc17_u_k6e2a0a93__nm_init) }

fn k_strata_kernel_summary_group_keys_9c9ebc17_u_ka488b8f9__nm_init() -> Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> {
return Arc::new(Vec::<Arc<Vec<Tstrata_types_Value>>>::new());
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_ka488b8f9() -> Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> { __nm_konst(6717761163846940482u64, "k_strata_kernel_summary_group_keys_9c9ebc17_u_ka488b8f9", k_strata_kernel_summary_group_keys_9c9ebc17_u_ka488b8f9__nm_init) }

fn k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d__nm_init() -> Arc<Vec<Tstrata_types_Value>> {
return Arc::new(Vec::<Tstrata_types_Value>::new());
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d() -> Arc<Vec<Tstrata_types_Value>> { __nm_konst(14334665387027935867u64, "k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d", k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d__nm_init) }

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_l_34(mut a0: Tstrata_types_Value) -> u8 {
let mut t_35: u8 = 0u8;
t_35 = k_strata_kernel_types_Value_is_null_1f043704(a0);
return ((t_35) ^ (1u8));
}

pub fn k_strata_kernel_summary_keyed_time_500fbdd5(mut a0: i64) -> i64 {
return a0;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut t_0: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_2: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_4: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_5: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_6: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_7: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_14: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_15: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_18: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_19: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_20: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut v_22: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_23: u64 = 0u64;
let mut v_24: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_25: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_26: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut x_27: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut x_28: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut v_29: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_30: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_31: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_32: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut r_38: u8 = 0u8;
let mut t_39: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_40: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut t_41: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut t_42: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut v_46: Arc<String> = Arc::new(String::new());
let mut v_47: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_48: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_49: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_50: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_52: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_53: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_54: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_55: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_56: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_59: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_60: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_61: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_62: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_63: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_64: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_65: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_66: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_67: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_68: Arc<String> = Arc::new(String::new());
let mut v_69: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_70: u64 = 0u64;
let mut v_71: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_72: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_73: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut x_74: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_76: Arc<Vec<Tstd_Tuple2_da862ef4>> = Arc::new(Vec::new());
let mut t_78: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Tstrata_types_ObjectTypeId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId>);
let mut t_79: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut x_83: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut x_84: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_85: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_86: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut t_87: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut t_88: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_89: u64 = 0u64;
let mut t_90: u64 = 0u64;
let mut v_92: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_93: u8 = 0u8;
let mut r_94: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
let mut x_95: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
let mut t_96: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_97: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut x_98: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_99: Arc<Vec<Tstd_Tuple2_ad008f3c>> = Arc::new(Vec::new());
let mut t_100: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut t_101: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut t_102: Tstd_Tuple2_ad008f3c = Tstd_Tuple2_ad008f3c::__nm_zero();
let mut t_103: u64 = 0u64;
let mut t_104: u64 = 0u64;
let mut v_106: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_108: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_109: u8 = 0u8;
let mut t_110: u8 = 0u8;
let mut v_111: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_112: u8 = 0u8;
let mut x_113: u8 = 0u8;
let mut t_114: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_115: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_116: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_117: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_118: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_119: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut r_120: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_121: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_122: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_123: Big = Big::default();
let mut x_124: Big = Big::default();
let mut v_125: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_126: Big = Big::default();
let mut t_127: i128 = 0i128;
let mut t_128: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut v_129: u8 = 0u8;
let mut v_130: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_131: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut r_132: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_133: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_134: Big = Big::default();
let mut t_135: i128 = 0i128;
let mut t_136: i128 = 0i128;
let mut t_137: Big = Big::default();
let mut t_138: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut v_139: u8 = 0u8;
let mut v_140: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_141: Big = Big::default();
let mut t_142: i128 = 0i128;
let mut t_143: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut v_144: u8 = 0u8;
let mut v_145: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_146: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut r_147: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_148: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_149: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut r_150: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_151: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_152: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut r_153: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_154: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_155: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_156: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut x_157: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut t_158: Big = Big::default();
let mut t_159: Big = Big::default();
let mut t_160: u8 = 0u8;
let mut t_161: u8 = 0u8;
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_164: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_165: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_166: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_167: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_168: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_169: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_170: Tstd_Tuple2_0451acd2 = Tstd_Tuple2_0451acd2::__nm_zero();
let mut t_171: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_172: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_173: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_174: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_175: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_176: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_177: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_178: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_179: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_180: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_181: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_182: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_183: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut v_184: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_185: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_186: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_187: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_188: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: u64 = 0u64;
let mut t_191: u64 = 0u64;
let mut t_193: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_194: u8 = 0u8;
let mut t_195: u8 = 0u8;
let mut t_196: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_197: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_198: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_199: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_200: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut t_201: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut t_202: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_203: u64 = 0u64;
let mut t_204: u64 = 0u64;
let mut v_206: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_207: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_208: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_209: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_210: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_211: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut r_214: u8 = 0u8;
let mut x_215: u8 = 0u8;
let mut v_216: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_217: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_218: u8 = 0u8;
let mut r_219: u8 = 0u8;
let mut r_220: u8 = 0u8;
let mut x_221: u8 = 0u8;
let mut t_222: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_223: u8 = 0u8;
let mut v_224: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_225: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_226: u8 = 0u8;
let mut v_227: Arc<String> = Arc::new(String::new());
let mut r_228: u8 = 0u8;
let mut r_229: u8 = 0u8;
let mut x_230: u8 = 0u8;
let mut t_231: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_232: u8 = 0u8;
let mut x_233: u8 = 0u8;
let mut t_234: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_235: u8 = 0u8;
let mut r_236: u8 = 0u8;
let mut t_237: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_238: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_239: u8 = 0u8;
let mut t_240: u8 = 0u8;
let mut t_241: u8 = 0u8;
let mut t_242: u8 = 0u8;
let mut t_243: u8 = 0u8;
let mut t_244: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
let mut t_245: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_246: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_247: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_248: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut v_249: Tstd_Tuple2_0451acd2 = Tstd_Tuple2_0451acd2::__nm_zero();
let mut t_250: u8 = 0u8;
let mut t_251: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut v_252: u32 = 0u32;
let mut t_253: Big = Big::default();
let mut r_254: u8 = 0u8;
let mut r_255: u8 = 0u8;
let mut t_256: Arc<String> = Arc::new(String::new());
let mut t_257: Arc<String> = Arc::new(String::new());
let mut t_258: Arc<String> = Arc::new(String::new());
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut v_261: u32 = 0u32;
let mut r_262: u32 = 0u32;
let mut t_263: Big = Big::default();
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut x_271: Arc<String> = Arc::new(String::new());
let mut t_272: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_273: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_274: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_275: Arc<String> = Arc::new(String::new());
let mut t_276: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_277: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_278: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_279: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_280: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_281: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_282: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_283: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut r_284: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut r_285: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut r_286: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_287: Arc<String> = Arc::new(String::new());
let mut t_288: u8 = 0u8;
let mut t_289: Arc<String> = Arc::new(String::new());
let mut t_290: Arc<String> = Arc::new(String::new());
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Arc<String> = Arc::new(String::new());
let mut x_293: Arc<String> = Arc::new(String::new());
let mut t_294: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_295: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_296: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_299: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_300: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_301: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_302: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_303: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut r_304: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_305: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_306: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_307: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_308: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_309: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_310: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_311: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_312: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_313: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_314: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut r_315: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut r_316: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut r_317: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_0 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
r_317 = Tstd_Tuple2_e69f42ba { f_0: t_0, f_1: a1 };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
x_2 = Tstrata_kernel_rules_Lookup { f_0: v_1.clone(), f_1: a0.f_2.clone() };
x_3 = v_1.f_5.clone();
x_4 = a1.f_0.f_5.clone();
t_5 = k_strata_kernel_summary_maintain_32b32b98_u_k1d34798b();
t_6 = t_5;
t_8 = 0u64;
t_9 = (x_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = x_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_11 = __f0;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_12 = __f0;
r_26 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_12)) };
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_15 = __f0;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_18 = __f0;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_19 = __f0;
v_20 = __f1;
v_21 = __f2;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_22 = __f0;
v_23 = __f1;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_24 = __f0;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_25 = __f0;
r_26 = t_6;
}
_ => {
__nm_trap();
}
}
}
t_6 = r_26;
t_8 = (t_8).wrapping_add(1u64);
}
x_27 = t_6;
x_28 = k_strata_kernel_summary_declared_36903441(x_3.clone());
{ let __nm_s = x_27.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
r_30 = x_3.clone();
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_29 = __f0.clone();
r_30 = v_29;
}
_ => {
__nm_trap();
}
}
}
x_31 = r_30;
x_32 = k_strata_kernel_summary_declared_36903441(x_31.clone());
t_33 = k_std_map_size_69493af4(x_28.clone());
t_34 = Big::S(0i64);
t_35 = __nm_beq(t_33, t_34);
if (t_35) != 0 {
t_36 = k_std_map_size_69493af4(x_32.clone());
t_37 = Big::S(0i64);
r_38 = __nm_beq(t_36, t_37);
} else {
r_38 = 0u8;
}
if (r_38) != 0 {
t_39 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
r_316 = Tstd_Tuple2_e69f42ba { f_0: t_39, f_1: a1 };
} else {
t_40 = k_std_map_empty_8dff5603();
t_41 = t_40;
t_43 = 0u64;
t_44 = (x_4.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = x_4[__nm_ix(t_43)].clone();
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_46 = __f0;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_47 = __f0;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_48 = __f0;
v_49 = __f1;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_50 = __f0;
t_51 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_52 = k_std_Tuple2_cmp_5f72b2af(t_51);
t_53 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_54 = (&*(t_52))(t_53);
t_55 = Tstd_Tuple2_da862ef4 { f_0: v_50.f_1.clone(), f_1: v_50.f_0.clone() };
t_56 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_50)) };
r_73 = k_std_map_insert_29d0893e_u(t_54, t_41, t_55, t_56);
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
t_59 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_60 = k_std_Tuple2_cmp_5f72b2af(t_59);
t_61 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_62 = (&*(t_60))(t_61);
t_63 = Tstd_Tuple2_da862ef4 { f_0: v_57, f_1: v_58 };
t_64 = k_strata_kernel_summary_maintain_32b32b98_u_k8c986cf8();
r_73 = k_std_map_insert_29d0893e_u(t_62, t_41, t_63, t_64);
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_65 = __f0;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_66 = __f0;
v_67 = __f1;
v_68 = __f2;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_69 = __f0;
v_70 = __f1;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_71 = __f0;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_72 = __f0;
r_73 = t_41;
}
_ => {
__nm_trap();
}
}
}
t_41 = r_73;
t_43 = (t_43).wrapping_add(1u64);
}
x_74 = t_41;
t_75 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_76 = k_std_map_keys_df7e4cb9(x_74.clone());
t_78 = { (Arc::new(move |_a0: Tstd_Tuple2_da862ef4| -> Tstrata_types_ObjectTypeId { k_strata_kernel_summary_maintain_32b32b98_u_l_77(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId>) };
t_79 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_80 = 0u64;
t_81 = (t_76.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
{ let __v = (&*(t_78.clone()))(t_76[__nm_ix(t_80)].clone()); __nm_push("strata.kernel.summary.maintain", &mut t_79, __v); }
t_80 = (t_80).wrapping_add(1u64);
}
x_83 = k_std_set_of_array_d9fc5f50_u(t_75, t_79);
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
x_84 = x_3.f_0;
t_85 = k_std_map_entries_0733fae9(x_32);
t_86 = k_strata_kernel_summary_maintain_32b32b98_u_k56122e69();
t_87 = t_86;
t_89 = 0u64;
t_90 = (t_85.len() as u64);
'l_L_91: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_89) >= (t_90)) as u8)) != 0 {
break 'l_L_91;
} else {
}
t_88 = t_85[__nm_ix(t_89)].clone();
{ let __nm_s = t_87.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
v_92 = __f0.clone();
t_93 = k_strata_kernel_summary_unready_e9dcae5c_u(a0.clone(), v_1.clone(), t_88.f_0.clone());
if (t_93) != 0 {
r_94 = k_strata_kernel_summary_build_in_commit_be172949_u(x_2.clone(), x_31.clone(), t_88.f_0.clone(), x_74.clone());
} else {
r_94 = k_strata_kernel_summary_maintain_32b32b98_u_kd8bb1d88();
}
x_95 = r_94;
{ let __nm_s = x_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_00c91c4d::C0 => {
t_96 = t_88.f_1.f_0.clone();
t_97 = t_88.f_1.f_1.clone();
x_98 = k_strata_kernel_summary_types_of_0fb3112a_u(x_31.clone(), t_96, t_97);
t_99 = k_std_map_entries_cec10773(x_74.clone());
t_100 = k_strata_kernel_summary_maintain_32b32b98_u_k1e19d28b();
t_101 = t_100;
t_103 = 0u64;
t_104 = (t_99.len() as u64);
'l_L_105: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_103) >= (t_104)) as u8)) != 0 {
break 'l_L_105;
} else {
}
t_102 = t_99[__nm_ix(t_103)].clone();
{ let __nm_s = t_101.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_b549d27f::C0(__f0) => {
v_106 = __f0.clone();
t_107 = t_102.f_0.f_0.clone();
t_108 = t_88.f_1.f_0.clone();
t_109 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_107, t_108.f_1);
t_110 = ((t_109) ^ (1u8));
if (t_110) != 0 {
r_153 = t_101;
} else {
{ let __nm_s = t_102.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_112 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_111 = __f0.clone();
r_112 = (((v_111.f_2) == (1u64)) as u8);
}
_ => {
__nm_trap();
}
}
}
x_113 = r_112;
t_114 = t_102.f_0.f_0.clone();
t_115 = t_102.f_0.f_1;
t_116 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(x_2.clone(), t_114, t_115);
{ let __nm_s = t_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_117 = __f0;
r_120 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_117)) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_118 = __f0;
if (x_113) != 0 {
r_119 = k_strata_kernel_summary_maintain_32b32b98_u_k5bd3e22c();
} else {
r_119 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_118)) };
}
r_120 = r_119;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_121 = __f0;
{ let __nm_s = v_121.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_123 = Big::S(0i64);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_122 = __f0.clone();
r_123 = k_strata_kernel_summary_fan_out_of_39fb5deb_u(t_88.f_1.clone(), x_98.clone(), v_122);
}
_ => {
__nm_trap();
}
}
}
x_124 = r_123;
{ let __nm_s = v_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
{ let __nm_s = t_102.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_132 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(v_106)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_125 = __f0;
t_126 = Big::S(1i64);
if (((__nm_blt(t_126.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_126.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_127 = ((__nm_btos(t_126)) as i128);
t_128 = k_strata_kernel_summary_contribute_d04267b6_u(v_106, t_88.f_1.clone(), x_98.clone(), v_125, t_127, x_124);
{ let __nm_s = t_128.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_129 = __f0;
r_131 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_128.f_1)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_130 = __f0;
r_131 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_130)) };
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
r_150 = r_132;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_133 = __f0;
t_134 = Big::S(1i64);
if (((__nm_blt(t_134.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_134.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_135 = ((__nm_btos(t_134)) as i128);
t_136 = ((0u128 as i128)).wrapping_sub(t_135);
t_137 = Big::S(0i64);
t_138 = k_strata_kernel_summary_contribute_d04267b6_u(v_106, t_88.f_1.clone(), x_98.clone(), v_133, t_136, t_137);
{ let __nm_s = t_138.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_139 = __f0;
{ let __nm_s = t_102.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_147 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_138.f_1)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_140 = __f0;
t_141 = Big::S(1i64);
if (((__nm_blt(t_141.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_141.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_142 = ((__nm_btos(t_141)) as i128);
t_143 = k_strata_kernel_summary_contribute_d04267b6_u(t_138.f_1, t_88.f_1.clone(), x_98.clone(), v_140, t_142, x_124);
{ let __nm_s = t_143.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_144 = __f0;
r_146 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_143.f_1)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_145 = __f0;
r_146 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_145)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_146;
}
_ => {
__nm_trap();
}
}
}
r_149 = r_147;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_148 = __f0;
r_149 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_148)) };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_149;
}
_ => {
__nm_trap();
}
}
}
r_152 = r_150;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_151 = __f0;
r_152 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_151)) };
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
}
r_155 = r_153;
}
__nm_Tstrata_types_Result_b549d27f::C1(__f0) => {
v_154 = __f0.clone();
r_155 = t_101;
}
_ => {
__nm_trap();
}
}
}
t_101 = r_155;
t_103 = (t_103).wrapping_add(1u64);
}
{ let __nm_s = t_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b549d27f::C0(__f0) => {
v_156 = __f0;
x_157 = k_strata_kernel_summary_to_groups_9e5814fd(v_156);
t_158 = __nm_bofu((((x_157.len() as u64)) as u128));
t_159 = Big::S(0i64);
t_160 = __nm_beq(t_158, t_159);
t_161 = ((t_160) ^ (1u8));
if (t_161) != 0 {
t_162 = k_strata_kernel_summary_Declared_key_486709be(t_88.f_1);
t_163 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C0(x_157)) };
t_164 = Tstrata_types_SummaryDelta { f_0: t_162, f_1: x_84.clone(), f_2: t_163 };
t_165 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_164)) };
t_166 = { let mut __t = v_92; let __v = t_165; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_167 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_166)) };
} else {
r_167 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(v_92)) };
}
r_169 = r_167;
}
__nm_Tstrata_types_Result_b549d27f::C1(__f0) => {
v_168 = __f0;
r_169 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(v_168)) };
}
_ => {
__nm_trap();
}
}
}
r_173 = r_169;
}
__nm_Tstd_Option_00c91c4d::C1(__f0) => {
v_170 = __f0;
t_171 = k_strata_kernel_summary_rebuild_op_bf4eba31_u(t_88.f_0, v_170.f_0);
t_172 = { let mut __t = v_92; let __v = t_171; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_173 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_172)) };
}
_ => {
__nm_trap();
}
}
}
r_175 = r_173;
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
v_174 = __f0.clone();
r_175 = t_87;
}
_ => {
__nm_trap();
}
}
}
t_87 = r_175;
t_89 = (t_89).wrapping_add(1u64);
}
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
v_176 = __f0;
t_177 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
t_178 = k_std_array_concat_a6e108f0_u(x_4, v_176);
t_179 = Tstrata_types_StateDelta { f_5: t_178, ..a1.f_0 };
t_180 = Tstrata_types_TransitionResult { f_0: t_179, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_183 = Tstd_Tuple2_e69f42ba { f_0: t_177, f_1: t_180 };
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
v_181 = __f0;
t_182 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_181)) };
r_183 = Tstd_Tuple2_e69f42ba { f_0: t_182, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_183;
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_184 = __f0;
x_185 = v_184.f_0.clone();
t_186 = k_std_map_keys_de534487(x_28.clone());
t_187 = k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed();
t_188 = t_187;
t_190 = 0u64;
t_191 = (t_186.len() as u64);
'l_L_192: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_190) >= (t_191)) as u8)) != 0 {
break 'l_L_192;
} else {
}
t_189 = t_186[__nm_ix(t_190)].clone();
t_193 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_194 = k_std_map_has_0cafb61a_u(t_193, x_32.clone(), t_189.clone());
t_195 = ((t_194) ^ (1u8));
if (t_195) != 0 {
t_196 = k_strata_kernel_summary_drop_op_5e834778_u(t_189, x_185.clone());
r_197 = { let mut __t = t_188; let __v = t_196; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
} else {
r_197 = t_188;
}
t_188 = r_197;
t_190 = (t_190).wrapping_add(1u64);
}
x_198 = t_188;
t_199 = k_std_map_entries_0733fae9(x_32);
t_200 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(x_198)) };
t_201 = t_200;
t_203 = 0u64;
t_204 = (t_199.len() as u64);
'l_L_205: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_203) >= (t_204)) as u8)) != 0 {
break 'l_L_205;
} else {
}
t_202 = t_199[__nm_ix(t_203)].clone();
{ let __nm_s = t_201.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
v_206 = __f0.clone();
t_207 = t_202.f_1.f_0.clone();
x_208 = t_207.f_1;
t_209 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_210 = k_std_map_get_fde456ee_u(t_209, x_28.clone(), t_202.f_0.clone());
{ let __nm_s = x_210.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_214 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_211 = __f0.clone();
t_212 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(x_3.clone(), v_211);
t_213 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(v_184.clone(), t_202.f_1.clone());
r_214 = k_std_eq_str_3d2bf7a2_u(t_212, t_213);
}
_ => {
__nm_trap();
}
}
}
x_215 = r_214;
{ let __nm_s = x_210.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_220 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_216 = __f0.clone();
t_217 = t_202.f_1.f_2.clone();
t_218 = k_strata_types_SummaryDecl_eq_3a8cb45e_u(v_216.f_2, t_217);
if (t_218) != 0 {
r_219 = x_215;
} else {
r_219 = 0u8;
}
r_220 = r_219;
}
_ => {
__nm_trap();
}
}
}
x_221 = r_220;
t_222 = k_strata_kernel_summary_eligibility_aee1c6dd_u(v_184.clone(), t_202.f_1.clone());
{ let __nm_s = t_222;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_223 = __f0;
{ let __nm_s = x_210;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_229 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_224 = __f0;
t_225 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_3.clone(), v_224);
{ let __nm_s = t_225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_226 = __f0;
r_228 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_227 = __f0;
r_228 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_229 = r_228;
}
_ => {
__nm_trap();
}
}
}
x_230 = r_229;
t_231 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_232 = k_std_set_has_8a7a6b7d_u(t_231, x_83.clone(), x_208.clone());
x_233 = k_strata_kernel_summary_unready_e9dcae5c_u(a0.clone(), v_1.clone(), t_202.f_0.clone());
if (x_233) != 0 {
t_234 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(x_208.clone())) };
t_235 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_2.clone(), t_234);
r_236 = ((t_235) ^ (1u8));
} else {
r_236 = 0u8;
}
if (r_236) != 0 {
t_237 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(x_208)) };
t_238 = k_strata_kernel_rules_insufficient_f1fa08ec(t_237);
r_286 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_238)) };
} else {
t_239 = ((x_215) ^ (1u8));
t_240 = ((x_230) ^ (1u8));
t_241 = ((t_239) | (t_240));
t_242 = ((t_241) | (x_232));
t_243 = ((t_242) | (x_233));
if (t_243) != 0 {
t_244 = k_strata_kernel_summary_build_in_commit_be172949_u(x_2.clone(), v_184.clone(), t_202.f_0.clone(), x_74.clone());
{ let __nm_s = t_244;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_00c91c4d::C0 => {
t_245 = k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7();
t_246 = Tstrata_types_SummaryDelta { f_0: t_202.f_0, f_1: x_185.clone(), f_2: t_245 };
t_247 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_246)) };
t_248 = { let mut __t = v_206; let __v = t_247; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_284 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_248)) };
}
__nm_Tstd_Option_00c91c4d::C1(__f0) => {
v_249 = __f0;
t_250 = ((x_215) ^ (1u8));
if (t_250) != 0 {
t_251 = t_202.f_1.f_2.clone();
{ let __nm_s = t_251.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_254 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_252 = __f0;
t_253 = __nm_bofu(((v_252) as u128));
r_254 = __nm_blt(t_253, v_249.f_1.clone());
}
_ => {
__nm_trap();
}
}
}
r_255 = r_254;
} else {
r_255 = 0u8;
}
if (r_255) != 0 {
t_256 = k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a();
t_257 = __nm_cat(t_256, &*{t_202.f_0});
t_258 = k_strata_kernel_summary_maintain_32b32b98_u_k0207b766();
t_259 = __nm_cat(t_257, &*{t_258});
t_260 = t_202.f_1.f_2;
{ let __nm_s = t_260.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_262 = 0u32;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_261 = __f0;
r_262 = v_261;
}
_ => {
__nm_trap();
}
}
}
t_263 = __nm_bofu(((r_262) as u128));
t_264 = __nm_bdec(t_263);
t_265 = __nm_cat(t_259, &*{t_264});
t_266 = k_strata_kernel_summary_maintain_32b32b98_u_k37293767();
t_267 = __nm_cat(t_265, &*{t_266});
t_268 = __nm_bdec(v_249.f_1);
t_269 = __nm_cat(t_267, &*{t_268});
t_270 = k_strata_kernel_summary_maintain_32b32b98_u_k3edbd054();
x_271 = __nm_cat(t_269, &*{t_270});
t_272 = k_strata_kernel_summary_maintain_32b32b98_u_k4d4e8f4a();
t_273 = k_strata_kernel_intent_DomainError_new_996df661_u(t_272, x_271.clone());
t_274 = k_strata_kernel_summary_maintain_32b32b98_u_k15b30178();
t_275 = k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(0u8);
t_276 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_275, x_271);
t_277 = { let mut __t = t_274; let __v = t_276; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
t_278 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_273, t_277);
r_283 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_278)) };
} else {
t_279 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C3(v_249.f_0)) };
t_280 = Tstrata_types_SummaryDelta { f_0: t_202.f_0, f_1: x_185.clone(), f_2: t_279 };
t_281 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_280)) };
t_282 = { let mut __t = v_206; let __v = t_281; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_283 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_282)) };
}
r_284 = r_283;
}
_ => {
__nm_trap();
}
}
}
r_285 = r_284;
} else {
r_285 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(v_206)) };
}
r_286 = r_285;
}
r_304 = r_286;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_287 = __f0;
t_288 = ((x_221) ^ (1u8));
if (t_288) != 0 {
t_289 = k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a();
t_290 = __nm_cat(t_289, &*{t_202.f_0});
t_291 = k_strata_kernel_summary_maintain_32b32b98_u_k1ae6301b();
t_292 = __nm_cat(t_290, &*{t_291});
x_293 = __nm_cat(t_292, &*{v_287});
t_294 = k_strata_kernel_summary_maintain_32b32b98_u_k6ec855f0();
t_295 = k_strata_kernel_intent_DomainError_new_996df661_u(t_294, x_293.clone());
t_296 = k_strata_kernel_summary_maintain_32b32b98_u_k15b30178();
t_297 = k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc(0u8);
t_298 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_297, x_293);
t_299 = { let mut __t = t_296; let __v = t_298; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
t_300 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_295, t_299);
r_303 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_300)) };
} else {
t_301 = k_strata_kernel_summary_drop_op_5e834778_u(t_202.f_0, x_185.clone());
t_302 = { let mut __t = v_206; let __v = t_301; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_303 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_302)) };
}
r_304 = r_303;
}
_ => {
__nm_trap();
}
}
}
r_306 = r_304;
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
v_305 = __f0.clone();
r_306 = t_201;
}
_ => {
__nm_trap();
}
}
}
t_201 = r_306;
t_203 = (t_203).wrapping_add(1u64);
}
{ let __nm_s = t_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
v_307 = __f0;
t_308 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
t_309 = k_std_array_concat_a6e108f0_u(x_4, v_307);
t_310 = Tstrata_types_StateDelta { f_5: t_309, ..a1.f_0 };
t_311 = Tstrata_types_TransitionResult { f_0: t_310, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_314 = Tstd_Tuple2_e69f42ba { f_0: t_308, f_1: t_311 };
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
v_312 = __f0;
t_313 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_312)) };
r_314 = Tstd_Tuple2_e69f42ba { f_0: t_313, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_314;
}
_ => {
__nm_trap();
}
}
}
r_316 = r_315;
}
r_317 = r_316;
}
_ => {
__nm_trap();
}
}
}
return r_317;
}

pub fn k_strata_kernel_summary_non_local_28e81b01(mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut t_49: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>> = (Arc::new(|_p0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a> { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>>);
let mut t_50: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_49 = { (Arc::new(move |_a0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a> { k_strata_kernel_summary_non_local_28e81b01_l_0(_a0) }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>>) };
t_50 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
return k_strata_kernel_aggregates_walk_712a9519_u(a0, t_49, t_50);
}

fn k_strata_kernel_summary_non_local_28e81b01_k45754173__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("it names the principal")))) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_k45754173() -> Tstd_Option_ac72a09a { __nm_konst(13949654390032521357u64, "k_strata_kernel_summary_non_local_28e81b01_k45754173", k_strata_kernel_summary_non_local_28e81b01_k45754173__nm_init) }

fn k_strata_kernel_summary_non_local_28e81b01_k6213920d__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("it names a parameter")))) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_k6213920d() -> Tstd_Option_ac72a09a { __nm_konst(13340625196187429900u64, "k_strata_kernel_summary_non_local_28e81b01_k6213920d", k_strata_kernel_summary_non_local_28e81b01_k6213920d__nm_init) }

fn k_strata_kernel_summary_non_local_28e81b01_k80c2a4cf__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("it names the clock")))) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_k80c2a4cf() -> Tstd_Option_ac72a09a { __nm_konst(3539372540098667095u64, "k_strata_kernel_summary_non_local_28e81b01_k80c2a4cf", k_strata_kernel_summary_non_local_28e81b01_k80c2a4cf__nm_init) }

fn k_strata_kernel_summary_non_local_28e81b01_k90483994__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("it follows a reference")))) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_k90483994() -> Tstd_Option_ac72a09a { __nm_konst(2971063946151862442u64, "k_strata_kernel_summary_non_local_28e81b01_k90483994", k_strata_kernel_summary_non_local_28e81b01_k90483994__nm_init) }

fn k_strata_kernel_summary_non_local_28e81b01_kef1a59f0__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_kef1a59f0() -> Tstd_Option_ac72a09a { __nm_konst(5996891009856787504u64, "k_strata_kernel_summary_non_local_28e81b01_kef1a59f0", k_strata_kernel_summary_non_local_28e81b01_kef1a59f0__nm_init) }

fn k_strata_kernel_summary_non_local_28e81b01_kfed505d9__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("it tests a role of the reader")))) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_kfed505d9() -> Tstd_Option_ac72a09a { __nm_konst(6488408058890870877u64, "k_strata_kernel_summary_non_local_28e81b01_kfed505d9", k_strata_kernel_summary_non_local_28e81b01_kfed505d9__nm_init) }

pub fn k_strata_kernel_summary_non_local_28e81b01_l_0(mut a0: Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Option_ac72a09a { k_strata_kernel_summary_non_local_28e81b01_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_l_1(mut cp_2: Tstd_Option_ac72a09a, mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut v_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_13: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_14: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_47: Arc<String> = Arc::new(String::new());
let mut r_48: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = cp_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_3 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
r_46 = k_strata_kernel_summary_non_local_28e81b01_k90483994();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_k6213920d();
}
__nm_Tstrata_types_Expr::C4 => {
r_46 = k_strata_kernel_summary_non_local_28e81b01_k80c2a4cf();
}
__nm_Tstrata_types_Expr::C5 => {
r_46 = k_strata_kernel_summary_non_local_28e81b01_k45754173();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_10 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kfed505d9();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_11 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_12 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_13 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_14 = __f0;
v_15 = __f1;
v_16 = __f2;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_19 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_20 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_21 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_22 = __f0;
v_23 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_26 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_27 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_28 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
v_32 = __f3;
r_46 = k_strata_kernel_summary_non_local_28e81b01_k90483994();
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_36 = __f0;
v_37 = __f1;
v_38 = __f2;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_39 = __f0;
v_40 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_41 = __f0;
v_42 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_45 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
_ => {
__nm_trap();
}
}
}
r_48 = r_46;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_47 = __f0.clone();
r_48 = cp_2;
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_kernel_summary_rebuild_op_bf4eba31_u(mut a0: Arc<String>, mut a1: Tstrata_types_SummaryState) -> Tstrata_types_DeltaOp {
let mut t_0: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_1: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
t_0 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C3(a1.clone())) };
t_1 = Tstrata_types_SummaryDelta { f_0: a0, f_1: a1.f_0, f_2: t_0 };
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_1)) };
}

pub fn k_strata_kernel_summary_selected_935e2e75_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstrata_types_Record) -> u8 {
let mut v_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_5: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_8: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_9: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_10: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_11: u8 = 0u8;
let mut v_12: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_14 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_0 = __f0;
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1.clone())) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1.clone())) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1)) };
t_4 = k_std_map_empty_a5915e25();
t_5 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_6 = k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a();
t_7 = k_std_set_empty_1c7e9b02();
t_8 = k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5();
t_9 = Tstrata_kernel_expr_Env { f_0: t_1, f_1: t_2, f_2: t_3, f_3: t_4, f_4: t_5, f_5: t_6, f_6: t_7, f_7: t_8 };
t_10 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_0, t_9);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_11 = __f0;
r_13 = v_11;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_12 = __f0;
r_13 = 0u8;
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

fn k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a__nm_init() -> Tstrata_types_Principal {
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
}

pub fn k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a() -> Tstrata_types_Principal { __nm_konst(13641059266990649953u64, "k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a", k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a__nm_init) }

fn k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5() -> Tstd_Option_af2ab5ca { __nm_konst(14329778248157898027u64, "k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5", k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5__nm_init) }

pub fn k_strata_kernel_summary_types_of_0fb3112a_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_AggregateDef) -> Tstd_Map_a09e0c29 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut x_6: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_7: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_8: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_9: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_16: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_18: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut r_19: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut r_20: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1.f_1);
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_20 = k_std_map_empty_7d07b3a5();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_summary_types_of_0fb3112a_u_kb293908f();
t_4 = { let mut __t = t_3; let __v = a2.f_2; __nm_push("strata.kernel.summary.types_of", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = a2.f_3; __nm_push("strata.kernel.summary.types_of", &mut __t, __v); __t };
x_6 = { let mut __t = t_5; let __v = a2.f_4; __nm_push("strata.kernel.summary.types_of", &mut __t, __v); __t };
t_7 = k_std_map_empty_7d07b3a5();
t_8 = t_7;
t_10 = 0u64;
t_11 = (x_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.summary.types_of");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = x_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_19 = t_8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_57f6cd71_u(t_14, v_2.f_2.clone(), v_13.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_18 = t_8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_16 = __f0;
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_18 = k_std_map_insert_2ccd6ed1_u(t_17, t_8, v_13, v_16.f_2);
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
t_8 = r_19;
t_10 = (t_10).wrapping_add(1u64);
}
r_20 = t_8;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

pub fn k_strata_kernel_transition_decide_intent_e70eb5f4_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_0: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_1: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut t_2: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut v_5: u8 = 0u8;
let mut t_6: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_8: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_10: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_12: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
t_0 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u(a0.clone(), a1.clone(), a2, a3, a4);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_append_only_guard_35a2ce08_u(a0.clone(), a1, v_1.f_0.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_summary_maintain_32b32b98_u(a0, v_1.f_0);
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_5 = __f0;
t_6 = Tstd_Tuple2_4c634254 { f_0: t_4.f_1, f_1: v_1.f_1 };
r_8 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_6)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_7 = __f0;
r_8 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_7)) };
}
_ => {
__nm_trap();
}
}
}
r_10 = r_8;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_9 = __f0;
r_10 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_9)) };
}
_ => {
__nm_trap();
}
}
}
r_12 = r_10;
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
v_11 = __f0;
r_12 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_11)) };
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_12: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_13: u8 = 0u8;
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_16: Tstd_Tuple2_5c9deaf4 = Tstd_Tuple2_5c9deaf4::__nm_zero();
let mut v_17: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_18: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_19: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_26: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_27: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_28: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_31: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_32: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_33: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_34: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_36: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_37: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_38: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_39: Arc<String> = Arc::new(String::new());
let mut v_40: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_41: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_42: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_43: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_44: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_47: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_48: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_51: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_52: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_53: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_54: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_55: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_56: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_57: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_58: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_59: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_60: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_61: u64 = 0u64;
let mut v_62: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_63: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_64: Arc<String> = Arc::new(String::new());
let mut v_65: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_66: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_67: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_68: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_73: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_74: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_75: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_76: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_77: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_78: u64 = 0u64;
let mut v_79: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_80: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_81: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_83: Tstd_Option_5aae9829 = Tstd_Option_5aae9829::__nm_zero();
let mut x_84: Tstd_Option_5aae9829 = Tstd_Option_5aae9829::__nm_zero();
let mut v_85: Tstd_Tuple2_5c9deaf4 = Tstd_Tuple2_5c9deaf4::__nm_zero();
let mut t_86: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_87: Arc<String> = Arc::new(String::new());
let mut r_88: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut r_89: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_90: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_94: Tstd_Tuple2_5c9deaf4 = Tstd_Tuple2_5c9deaf4::__nm_zero();
let mut t_95: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_96: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_97: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_98: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_99: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_100: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_101: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_102: u8 = 0u8;
let mut t_103: u8 = 0u8;
let mut t_104: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_108: Tstrata_types_AgentCall = Tstrata_types_AgentCall::__nm_zero();
let mut t_109: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut v_110: Tstrata_kernel_agents_Gate = Tstrata_kernel_agents_Gate::__nm_zero();
let mut v_111: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_112: Tstd_Option_78041ebc = Tstd_Option_78041ebc::__nm_zero();
let mut r_113: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_114: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_115: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut v_116: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_117: Tstd_Option_f944c8a9 = Tstd_Option_f944c8a9::__nm_zero();
let mut t_118: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_119: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_120: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_121: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_122: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_123: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_124: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_125: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut v_126: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_127: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_128: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut r_129: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut r_130: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut t_131: Tstd_Option_78041ebc = Tstd_Option_78041ebc::__nm_zero();
let mut v_132: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_133: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut v_134: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_135: Tstd_Option_f944c8a9 = Tstd_Option_f944c8a9::__nm_zero();
let mut t_136: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_137: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_138: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_139: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_140: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_141: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_142: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut r_143: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut r_144: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut x_145: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_146: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_147: Arc<String> = Arc::new(String::new());
let mut v_148: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_149: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_150: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_151: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_152: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_153: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_154: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_155: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_156: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_157: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_158: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_159: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_160: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_161: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_162: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_163: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_164: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_165: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_166: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_167: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_168: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_169: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_170: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_171: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_172: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_173: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_174: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_175: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_176: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_178: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_179: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_180: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_181: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_182: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_183: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_184: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_185: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_186: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_187: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_188: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_189: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_190: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_191: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_192: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_193: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_194: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_195: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_196: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_197: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_198: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_199: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_200: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_201: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_202: Arc<String> = Arc::new(String::new());
let mut t_203: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_204: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_205: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_206: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_207: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_208: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_209: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_210: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_211: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_212: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_213: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_214: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_215: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_216: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_217: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_218: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_219: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_220: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_221: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_222: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_223: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_224: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_225: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_226: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_227: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_228: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_229: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_230: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_231: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_232: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_233: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_234: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_235: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_236: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_237: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_238: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_239: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_240: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_241: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_242: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_243: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_244: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_245: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_246: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_247: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_248: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_249: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_250: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_251: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_252: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_253: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_254: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_255: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_256: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_257: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_258: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_259: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_260: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_261: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_262: Arc<String> = Arc::new(String::new());
let mut v_263: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_264: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_265: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_266: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_267: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_268: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_269: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_270: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_271: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_272: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_273: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_274: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_275: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_276: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_277: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_278: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_279: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_280: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_281: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_282: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_283: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_284: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_285: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_286: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_287: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_288: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_289: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_290: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_291: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_292: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_293: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_294: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_295: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_296: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_297: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_298: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_299: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_300: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_301: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_302: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_303: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_304: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_305: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_306: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_307: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_308: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_309: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_310: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_311: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_312: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_313: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_314: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_315: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_316: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_317: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_318: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_319: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_320: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_321: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_322: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_323: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_324: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_325: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_326: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_327: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_328: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_329: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_330: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_331: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_332: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_333: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_334: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_335: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_336: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_337: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_338: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_339: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_340: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_341: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_342: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_343: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_344: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_345: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_346: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_347: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_348: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_349: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_350: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_351: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_352: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_353: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_354: u64 = 0u64;
let mut t_355: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut v_356: Tstrata_kernel_settings_SettingDecision = Tstrata_kernel_settings_SettingDecision::__nm_zero();
let mut t_357: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_358: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_359: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_360: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_361: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_362: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_363: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_364: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_365: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_366: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_367: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_368: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_369: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_370: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_371: Arc<String> = Arc::new(String::new());
let mut x_372: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_373: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_374: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_375: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_376: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_377: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_378: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_379: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_380: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut t_381: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_382: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_383: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_384: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_385: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_386: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_387: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_388: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_389: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_390: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_391: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_392: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_393: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_394: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_395: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_396: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_397: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_398: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_399: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_400: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_401: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_402: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_403: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_404: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_405: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_406: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_407: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_408: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_409: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_410: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_411: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_412: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_413: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_414: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_415: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_416: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_417: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_418: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_419: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_420: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_421: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_422: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_423: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_424: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_425: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_426: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_427: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_428: Tstrata_types_Result_8e5aa5ab = Tstrata_types_Result_8e5aa5ab::__nm_zero();
let mut v_429: Tstrata_kernel_retention_Expiry = Tstrata_kernel_retention_Expiry::__nm_zero();
let mut t_430: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_431: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_432: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_433: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_434: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_435: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_436: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_437: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_438: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_439: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_440: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_441: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_442: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_443: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_444: Tstrata_types_Result_c341a8c7 = Tstrata_types_Result_c341a8c7::__nm_zero();
let mut v_445: Tstrata_kernel_computed_Refresh = Tstrata_kernel_computed_Refresh::__nm_zero();
let mut t_446: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_447: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_448: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_449: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_450: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_451: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_452: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_453: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_454: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_455: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_456: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_457: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_458: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_459: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_460: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_461: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_462: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_463: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_464: Tstd_Option_f944c8a9 = Tstd_Option_f944c8a9::__nm_zero();
let mut t_465: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_466: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_467: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_468: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_469: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_470: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_471: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_472: u64 = 0u64;
let mut v_473: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_474: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_475: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_476: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_477: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_478: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_479: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_480: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_481: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_482: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_483: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_484: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_485: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_486: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_487: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_488: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_489: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_490: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_491: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_492: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_493: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_494: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_495: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_496: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_497: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_498: Tstd_Tuple2_5c9deaf4 = Tstd_Tuple2_5c9deaf4::__nm_zero();
let mut t_499: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_500: Arc<String> = Arc::new(String::new());
let mut t_501: Arc<String> = Arc::new(String::new());
let mut t_502: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_503: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_504: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_505: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_506: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_507: Arc<String> = Arc::new(String::new());
let mut t_508: Arc<String> = Arc::new(String::new());
let mut t_509: Arc<String> = Arc::new(String::new());
let mut t_510: Arc<String> = Arc::new(String::new());
let mut t_511: Arc<String> = Arc::new(String::new());
let mut t_512: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_513: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_514: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_515: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_516: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
t_0 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0.clone(), a2.f_0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
t_2 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0a9b27af();
t_3 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k697ef80c();
t_4 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k82e6bbfa();
t_5 = a0.f_0.f_0;
t_6 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k6dacb3dd();
t_7 = a2.f_0.f_0;
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_5, &*{t_8});
t_10 = __nm_cat(t_4, &*{t_9});
t_11 = k_strata_kernel_transition_refuse_021db25a_u(t_2, t_3, t_10);
r_516 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_11)) };
} else {
t_12 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u(a1.clone(), a2.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_13 = __f0;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
t_16 = Tstd_Tuple2_5c9deaf4 { f_0: v_14, f_1: v_15 };
r_83 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C1(t_16)) };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
v_24 = __f2.clone();
v_25 = __f3.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_41 = __f0.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_42 = __f0.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
v_47 = __f2.clone();
v_48 = __f3.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
v_54 = __f2.clone();
v_55 = __f3.clone();
v_56 = __f4.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
v_59 = __f2.clone();
v_60 = __f3.clone();
v_61 = __f4.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
v_64 = __f2.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_65 = __f0.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_66 = __f0.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
v_75 = __f2.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
v_78 = __f2.clone();
v_79 = __f3.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
v_82 = __f2.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
_ => {
__nm_trap();
}
}
}
x_84 = r_83;
{ let __nm_s = x_84.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5aae9829::C0 => {
r_89 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
v_85 = __f0.clone();
t_86 = k_strata_kernel_agents_agent_named_60dd6bb0(v_85.f_1.clone());
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_88 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_87 = __f0;
r_88 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_85.f_1)) };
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
{ let __nm_s = r_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
{ let __nm_s = x_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5aae9829::C0 => {
t_90 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7a3a1348();
t_91 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kd354d551();
t_92 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k26066b7c();
t_93 = k_strata_kernel_transition_refuse_021db25a_u(t_90, t_91, t_92);
r_100 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_93)) };
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
v_94 = __f0;
t_95 = k_strata_kernel_transition_create_tenant_f30c5cb9_u(a2, v_94.f_0, v_94.f_1);
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_96 = __f0;
t_97 = Tstd_Tuple2_4c634254 { f_0: v_96, f_1: a3 };
r_99 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_97)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_98 = __f0;
r_99 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_99;
}
_ => {
__nm_trap();
}
}
}
r_504 = r_100;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_101 = __f0.clone();
{ let __nm_s = x_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5aae9829::C0 => {
t_102 = k_strata_types_TenantId_eq_dc38ce95_u(v_101.f_0.clone(), a2.f_0.clone());
t_103 = ((t_102) ^ (1u8));
if (t_103) != 0 {
t_104 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0a9b27af();
t_105 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k697ef80c();
t_106 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb39595ce();
t_107 = k_strata_kernel_transition_refuse_021db25a_u(t_104, t_105, t_106);
r_497 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_107)) };
} else {
if (a4) != 0 {
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_129 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
v_108 = __f0.clone();
t_109 = k_strata_kernel_agents_gate_3956e953_u(v_101.clone(), a2.clone(), v_108, a1.clone());
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_43d5a869::C0(__f0) => {
v_110 = __f0;
{ let __nm_s = v_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_agents_Gate::C0 => {
r_125 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstrata_kernel_agents_Gate::C1(__f0) => {
v_111 = __f0;
t_112 = k_strata_kernel_holds_change_of_433a459d(a1.clone());
{ let __nm_s = t_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
__nm_fail("strata.kernel.transition.decide_unguarded", &*{Arc::new(String::from("the gate holds a holdable change"))});
r_124 = r_113;
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
v_114 = __f0;
t_115 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_101.clone(), a2.clone(), v_114.clone());
{ let __nm_s = t_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
r_117 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02();
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
v_116 = __f0;
r_117 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(v_116.f_0)) };
}
_ => {
__nm_trap();
}
}
}
t_118 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
t_119 = k_strata_kernel_holds_file_a8909d19_u(a0.clone(), v_101.clone(), a2.clone(), a3.clone(), v_114, v_111, r_117, t_118);
{ let __nm_s = t_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_120 = __f0;
t_121 = Tstd_Tuple2_4c634254 { f_0: v_120, f_1: a3.clone() };
r_123 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_121)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_122 = __f0;
r_123 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_122)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_123;
}
_ => {
__nm_trap();
}
}
}
r_125 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(r_124)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_125;
}
__nm_Tstrata_types_Result_43d5a869::C1(__f0) => {
v_126 = __f0;
t_127 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_126)) };
r_128 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(t_127)) };
}
_ => {
__nm_trap();
}
}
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
r_130 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
{ let __nm_s = r_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_db2de815::C0 => {
if (a4) != 0 {
t_131 = k_strata_kernel_holds_change_of_433a459d(a1.clone());
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
r_143 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
v_132 = __f0;
t_133 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_101.clone(), a2.clone(), v_132.clone());
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
r_142 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
v_134 = __f0;
t_135 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(v_134.f_0)) };
t_136 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
t_137 = k_strata_kernel_holds_file_a8909d19_u(a0.clone(), v_101.clone(), a2.clone(), a3.clone(), v_132, v_134.f_4, t_135, t_136);
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_138 = __f0;
t_139 = Tstd_Tuple2_4c634254 { f_0: v_138, f_1: a3.clone() };
r_141 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_139)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_140 = __f0;
r_141 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_140)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(r_141)) };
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
} else {
r_144 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
{ let __nm_s = r_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_db2de815::C0 => {
x_145 = Tstrata_kernel_rules_Lookup { f_0: v_101.clone(), f_1: a0.f_2.clone() };
x_146 = k_strata_kernel_transition_Draft_new_92826f61_u(v_101.clone(), a2.clone(), x_145.clone());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_147 = __f0;
v_148 = __f1;
__nm_fail("strata.kernel.transition.decide_unguarded", &*{Arc::new(String::from("handled above"))});
r_492 = r_149;
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_150 = __f0;
v_151 = __f1;
v_152 = __f2;
t_153 = k_strata_kernel_transition_change_schema_546d09e2_u(x_146, x_145.clone(), v_150, v_151, v_152, a3);
{ let __nm_s = t_153.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_154 = __f0;
t_155 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_153.f_1, v_154);
t_156 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_155);
{ let __nm_s = t_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_157 = __f0;
t_158 = Tstd_Tuple2_4c634254 { f_0: v_157, f_1: t_153.f_2 };
r_160 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_158)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_159 = __f0;
r_160 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_159)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_160;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_161 = __f0;
r_162 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_161)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_162;
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_163 = __f0;
v_164 = __f1;
t_165 = k_strata_kernel_transition_change_member_0a3a873d_u(x_146, v_163, v_164, 1u8);
{ let __nm_s = t_165.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_166 = __f0;
t_167 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_165.f_1, v_166);
t_168 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_167);
{ let __nm_s = t_168;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_169 = __f0;
t_170 = Tstd_Tuple2_4c634254 { f_0: v_169, f_1: a3 };
r_172 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_170)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_171 = __f0;
r_172 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_171)) };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_172;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_173 = __f0;
r_174 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_173)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_174;
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_175 = __f0;
v_176 = __f1;
v_177 = __f2;
v_178 = __f3;
t_179 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u(x_146, v_175, v_176, v_177, v_178);
{ let __nm_s = t_179.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_180 = __f0;
t_181 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_179.f_1, v_180);
t_182 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_181);
{ let __nm_s = t_182;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_183 = __f0;
t_184 = Tstd_Tuple2_4c634254 { f_0: v_183, f_1: a3 };
r_186 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_184)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_185 = __f0;
r_186 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_185)) };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_186;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_187 = __f0;
r_188 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_187)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_188;
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_189 = __f0;
v_190 = __f1;
t_191 = k_strata_kernel_transition_change_member_0a3a873d_u(x_146, v_189, v_190, 0u8);
{ let __nm_s = t_191.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_192 = __f0;
t_193 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_191.f_1, v_192);
t_194 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_193);
{ let __nm_s = t_194;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_195 = __f0;
t_196 = Tstd_Tuple2_4c634254 { f_0: v_195, f_1: a3 };
r_198 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_196)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_197 = __f0;
r_198 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_197)) };
}
_ => {
__nm_trap();
}
}
}
r_200 = r_198;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_199 = __f0;
r_200 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_199)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_200;
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_201 = __f0;
v_202 = __f1;
t_203 = k_strata_kernel_transition_define_team_7857f300_u(x_146, v_201, v_202);
{ let __nm_s = t_203.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_204 = __f0;
t_205 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_203.f_1, v_204);
t_206 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_205);
{ let __nm_s = t_206;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_207 = __f0;
t_208 = Tstd_Tuple2_4c634254 { f_0: v_207, f_1: a3 };
r_210 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_208)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_209 = __f0;
r_210 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_209)) };
}
_ => {
__nm_trap();
}
}
}
r_212 = r_210;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_211 = __f0;
r_212 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_211)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_212;
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_213 = __f0;
v_214 = __f1;
t_215 = k_strata_kernel_transition_team_role_b7431923_u(x_146, v_213, v_214, 1u8);
{ let __nm_s = t_215.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_216 = __f0;
t_217 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_215.f_1, v_216);
t_218 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_217);
{ let __nm_s = t_218;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_219 = __f0;
t_220 = Tstd_Tuple2_4c634254 { f_0: v_219, f_1: a3 };
r_222 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_220)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_221 = __f0;
r_222 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_221)) };
}
_ => {
__nm_trap();
}
}
}
r_224 = r_222;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_223 = __f0;
r_224 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_223)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_224;
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_225 = __f0;
v_226 = __f1;
t_227 = k_strata_kernel_transition_team_role_b7431923_u(x_146, v_225, v_226, 0u8);
{ let __nm_s = t_227.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_228 = __f0;
t_229 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_227.f_1, v_228);
t_230 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_229);
{ let __nm_s = t_230;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_231 = __f0;
t_232 = Tstd_Tuple2_4c634254 { f_0: v_231, f_1: a3 };
r_234 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_232)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_233 = __f0;
r_234 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_233)) };
}
_ => {
__nm_trap();
}
}
}
r_236 = r_234;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_235 = __f0;
r_236 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_235)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_236;
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_237 = __f0;
v_238 = __f1;
t_239 = k_strata_kernel_transition_team_member_9506b316_u(x_146, v_237, v_238, 1u8);
{ let __nm_s = t_239.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_240 = __f0;
t_241 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_239.f_1, v_240);
t_242 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_241);
{ let __nm_s = t_242;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_243 = __f0;
t_244 = Tstd_Tuple2_4c634254 { f_0: v_243, f_1: a3 };
r_246 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_244)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_245 = __f0;
r_246 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_245)) };
}
_ => {
__nm_trap();
}
}
}
r_248 = r_246;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_247 = __f0;
r_248 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_247)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_248;
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_249 = __f0;
v_250 = __f1;
t_251 = k_strata_kernel_transition_team_member_9506b316_u(x_146, v_249, v_250, 0u8);
{ let __nm_s = t_251.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_252 = __f0;
t_253 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_251.f_1, v_252);
t_254 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_253);
{ let __nm_s = t_254;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_255 = __f0;
t_256 = Tstd_Tuple2_4c634254 { f_0: v_255, f_1: a3 };
r_258 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_256)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_257 = __f0;
r_258 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_257)) };
}
_ => {
__nm_trap();
}
}
}
r_260 = r_258;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_259 = __f0;
r_260 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_259)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_260;
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_261 = __f0;
v_262 = __f1;
v_263 = __f2;
t_264 = k_strata_kernel_transition_create_invitati_32d39bbc_u(x_146, v_261, v_262, v_263);
{ let __nm_s = t_264.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_265 = __f0;
t_266 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_264.f_1, v_265);
t_267 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_266);
{ let __nm_s = t_267;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_268 = __f0;
t_269 = Tstd_Tuple2_4c634254 { f_0: v_268, f_1: a3 };
r_271 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_269)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_270 = __f0;
r_271 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_270)) };
}
_ => {
__nm_trap();
}
}
}
r_273 = r_271;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_272 = __f0;
r_273 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_272)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_273;
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_274 = __f0;
t_275 = k_strata_kernel_transition_redeem_invitati_c8abee67_u(x_146, v_274);
{ let __nm_s = t_275.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_276 = __f0;
t_277 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_275.f_1, v_276);
t_278 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_277);
{ let __nm_s = t_278;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_279 = __f0;
t_280 = Tstd_Tuple2_4c634254 { f_0: v_279, f_1: a3 };
r_282 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_280)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_281 = __f0;
r_282 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_281)) };
}
_ => {
__nm_trap();
}
}
}
r_284 = r_282;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_283 = __f0;
r_284 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_283)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_284;
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_285 = __f0;
t_286 = k_strata_kernel_transition_revoke_invitati_de52533c_u(x_146, v_285);
{ let __nm_s = t_286.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_287 = __f0;
t_288 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_286.f_1, v_287);
t_289 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_288);
{ let __nm_s = t_289;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_290 = __f0;
t_291 = Tstd_Tuple2_4c634254 { f_0: v_290, f_1: a3 };
r_293 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_291)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_292 = __f0;
r_293 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_292)) };
}
_ => {
__nm_trap();
}
}
}
r_295 = r_293;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_294 = __f0;
r_295 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_294)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_295;
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_296 = __f0;
v_297 = __f1;
t_298 = k_strata_kernel_transition_create_record_3fbdbfd9_u(x_146, x_145.clone(), v_296, v_297);
{ let __nm_s = t_298.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_299 = __f0;
t_300 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_298.f_1, v_299);
t_301 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_300);
{ let __nm_s = t_301;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_302 = __f0;
t_303 = Tstd_Tuple2_4c634254 { f_0: v_302, f_1: a3 };
r_305 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_303)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_304 = __f0;
r_305 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_304)) };
}
_ => {
__nm_trap();
}
}
}
r_307 = r_305;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_306 = __f0;
r_307 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_306)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_307;
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_308 = __f0;
v_309 = __f1;
v_310 = __f2;
v_311 = __f3;
t_312 = k_strata_kernel_transition_update_record_207d0249_u(x_146, x_145.clone(), v_308, v_309, v_310, v_311);
{ let __nm_s = t_312.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_313 = __f0;
t_314 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_312.f_1, v_313);
t_315 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_314);
{ let __nm_s = t_315;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_316 = __f0;
t_317 = Tstd_Tuple2_4c634254 { f_0: v_316, f_1: a3 };
r_319 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_317)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_318 = __f0;
r_319 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_318)) };
}
_ => {
__nm_trap();
}
}
}
r_321 = r_319;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_320 = __f0;
r_321 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_320)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_321;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_322 = __f0;
v_323 = __f1;
v_324 = __f2;
t_325 = k_strata_kernel_transition_delete_record_a6b4552d_u(x_146, x_145.clone(), v_322, v_323, v_324);
{ let __nm_s = t_325.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_326 = __f0;
t_327 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_325.f_1, v_326);
t_328 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_327);
{ let __nm_s = t_328;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_329 = __f0;
t_330 = Tstd_Tuple2_4c634254 { f_0: v_329, f_1: a3 };
r_332 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_330)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_331 = __f0;
r_332 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_331)) };
}
_ => {
__nm_trap();
}
}
}
r_334 = r_332;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_333 = __f0;
r_334 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_333)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_334;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_335 = __f0;
v_336 = __f1;
v_337 = __f2;
v_338 = __f3;
v_339 = __f4;
t_340 = k_strata_kernel_transition_erase_subject_394e9604_u(x_146, x_145.clone(), v_335, v_336, v_337, v_338, v_339);
{ let __nm_s = t_340.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_341 = __f0;
t_342 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_340.f_1, v_341);
t_343 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_342);
{ let __nm_s = t_343;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_344 = __f0;
t_345 = Tstd_Tuple2_4c634254 { f_0: v_344, f_1: a3 };
r_347 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_345)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_346 = __f0;
r_347 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_346)) };
}
_ => {
__nm_trap();
}
}
}
r_349 = r_347;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_348 = __f0;
r_349 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_348)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_349;
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_350 = __f0;
v_351 = __f1;
v_352 = __f2;
v_353 = __f3;
v_354 = __f4;
t_355 = k_strata_kernel_settings_write_setting_0e5ebbcf_u(v_101, a2.clone(), v_350, v_351, v_352, v_353, v_354);
{ let __nm_s = t_355;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f661cfd8::C0(__f0) => {
v_356 = __f0;
t_357 = k_std_array_concat_a6e108f0_u(x_146.f_3, v_356.f_0);
t_358 = k_std_array_concat_9aadabf5_u(x_146.f_4, v_356.f_1);
t_359 = k_std_array_concat_a022c4f7_u(x_146.f_6, v_356.f_2);
t_360 = Tstrata_kernel_transition_Draft { f_0: x_146.f_0, f_1: x_146.f_1, f_2: x_146.f_2, f_3: t_357, f_4: t_358, f_5: x_146.f_5, f_6: t_359, f_7: x_146.f_7 };
t_361 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_360, v_356.f_3);
t_362 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_361);
{ let __nm_s = t_362;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_363 = __f0;
t_364 = Tstd_Tuple2_4c634254 { f_0: v_363, f_1: a3 };
r_366 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_364)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_365 = __f0;
r_366 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_365)) };
}
_ => {
__nm_trap();
}
}
}
r_368 = r_366;
}
__nm_Tstrata_types_Result_f661cfd8::C1(__f0) => {
v_367 = __f0;
r_368 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_367)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_368;
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_369 = __f0;
v_370 = __f1;
v_371 = __f2;
x_372 = k_strata_kernel_operations_invoke_e24596bf_u(v_101, a0.f_2, a2.clone(), v_369, v_370, v_371);
{ let __nm_s = x_372;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_373 = __f0;
r_375 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, v_373);
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_374 = __f0;
r_375 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_374)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_375;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_376 = __f0;
t_377 = Tstd_Tuple2_4c634254 { f_0: v_376, f_1: a3 };
r_379 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_377)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_378 = __f0;
r_379 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_378)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_379;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_380 = __f0;
t_381 = k_strata_kernel_ledger_decide_intent_5ed19a96_u(a0, v_380, a2.clone());
{ let __nm_s = t_381;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
v_382 = __f0;
t_383 = k_std_array_concat_a6e108f0_u(x_146.f_3, v_382.f_0);
t_384 = k_std_array_concat_9aadabf5_u(x_146.f_4, v_382.f_1);
t_385 = k_std_array_concat_a022c4f7_u(x_146.f_6, v_382.f_2);
t_386 = Tstrata_kernel_transition_Draft { f_0: x_146.f_0, f_1: x_146.f_1, f_2: x_146.f_2, f_3: t_383, f_4: t_384, f_5: x_146.f_5, f_6: t_385, f_7: x_146.f_7 };
t_387 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_386, v_382.f_3);
t_388 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_387);
{ let __nm_s = t_388;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_389 = __f0;
t_390 = Tstd_Tuple2_4c634254 { f_0: v_389, f_1: a3 };
r_392 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_390)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_391 = __f0;
r_392 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_391)) };
}
_ => {
__nm_trap();
}
}
}
r_394 = r_392;
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
v_393 = __f0;
r_394 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_393)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_394;
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_395 = __f0;
t_396 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u(a0, v_395, a2.clone());
{ let __nm_s = t_396;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
v_397 = __f0;
t_398 = k_std_array_concat_a6e108f0_u(x_146.f_3, v_397.f_0);
t_399 = k_std_array_concat_9aadabf5_u(x_146.f_4, v_397.f_1);
t_400 = k_std_array_concat_a022c4f7_u(x_146.f_6, v_397.f_2);
t_401 = Tstrata_kernel_transition_Draft { f_0: x_146.f_0, f_1: x_146.f_1, f_2: x_146.f_2, f_3: t_398, f_4: t_399, f_5: x_146.f_5, f_6: t_400, f_7: x_146.f_7 };
t_402 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_401, v_397.f_3);
t_403 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_402);
{ let __nm_s = t_403;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_404 = __f0;
t_405 = Tstd_Tuple2_4c634254 { f_0: v_404, f_1: a3 };
r_407 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_405)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_406 = __f0;
r_407 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_406)) };
}
_ => {
__nm_trap();
}
}
}
r_409 = r_407;
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
v_408 = __f0;
r_409 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_408)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_409;
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_410 = __f0;
v_411 = __f1;
t_412 = k_strata_kernel_ledger_expiry_decide_3899c10b_u(a0, v_410, v_411, a2.clone());
{ let __nm_s = t_412;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
v_413 = __f0;
t_414 = k_std_array_concat_a6e108f0_u(x_146.f_3, v_413.f_0);
t_415 = k_std_array_concat_9aadabf5_u(x_146.f_4, v_413.f_1);
t_416 = k_std_array_concat_a022c4f7_u(x_146.f_6, v_413.f_2);
t_417 = Tstrata_kernel_transition_Draft { f_0: x_146.f_0, f_1: x_146.f_1, f_2: x_146.f_2, f_3: t_414, f_4: t_415, f_5: x_146.f_5, f_6: t_416, f_7: x_146.f_7 };
t_418 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_417, v_413.f_3);
t_419 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_418);
{ let __nm_s = t_419;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_420 = __f0;
t_421 = Tstd_Tuple2_4c634254 { f_0: v_420, f_1: a3 };
r_423 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_421)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_422 = __f0;
r_423 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_422)) };
}
_ => {
__nm_trap();
}
}
}
r_425 = r_423;
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
v_424 = __f0;
r_425 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_424)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_425;
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_426 = __f0;
v_427 = __f1;
t_428 = k_strata_kernel_retention_decide_ed997a8e_u(x_145.clone(), a2.clone(), v_426, v_427);
{ let __nm_s = t_428;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e5aa5ab::C0(__f0) => {
v_429 = __f0;
t_430 = k_std_array_concat_a6e108f0_u(x_146.f_3, v_429.f_0);
t_431 = k_std_array_concat_9aadabf5_u(x_146.f_4, v_429.f_1);
t_432 = k_std_array_concat_a022c4f7_u(x_146.f_6, v_429.f_2);
t_433 = Tstrata_kernel_transition_Draft { f_0: x_146.f_0, f_1: x_146.f_1, f_2: x_146.f_2, f_3: t_430, f_4: t_431, f_5: x_146.f_5, f_6: t_432, f_7: x_146.f_7 };
t_434 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_433, v_429.f_3);
t_435 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_434);
{ let __nm_s = t_435;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_436 = __f0;
t_437 = Tstd_Tuple2_4c634254 { f_0: v_436, f_1: a3 };
r_439 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_437)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_438 = __f0;
r_439 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_438)) };
}
_ => {
__nm_trap();
}
}
}
r_441 = r_439;
}
__nm_Tstrata_types_Result_8e5aa5ab::C1(__f0) => {
v_440 = __f0;
r_441 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_440)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_441;
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_442 = __f0;
v_443 = __f1;
t_444 = k_strata_kernel_computed_decide_refresh_04657cd8_u(x_145.clone(), v_101.f_5, a2.clone(), v_442, v_443);
{ let __nm_s = t_444;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c341a8c7::C0(__f0) => {
v_445 = __f0;
t_446 = v_445.f_0.f_0.clone();
t_447 = k_std_array_concat_a6e108f0_u(x_146.f_3, t_446);
t_448 = v_445.f_0.f_1.clone();
t_449 = k_std_array_concat_9aadabf5_u(x_146.f_4, t_448);
t_450 = v_445.f_0.f_2;
t_451 = k_std_array_concat_a022c4f7_u(x_146.f_6, t_450);
t_452 = Tstrata_kernel_transition_Draft { f_0: x_146.f_0, f_1: x_146.f_1, f_2: x_146.f_2, f_3: t_447, f_4: t_449, f_5: x_146.f_5, f_6: t_451, f_7: x_146.f_7 };
t_453 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_452, v_445.f_1);
t_454 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_453);
{ let __nm_s = t_454;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_455 = __f0;
t_456 = Tstd_Tuple2_4c634254 { f_0: v_455, f_1: a3 };
r_458 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_456)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_457 = __f0;
r_458 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_457)) };
}
_ => {
__nm_trap();
}
}
}
r_460 = r_458;
}
__nm_Tstrata_types_Result_c341a8c7::C1(__f0) => {
v_459 = __f0;
r_460 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_459)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_460;
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_461 = __f0;
v_462 = __f1;
v_463 = __f2;
t_464 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02();
t_465 = k_strata_kernel_holds_file_a8909d19_u(a0, v_101, a2, a3.clone(), v_461, v_462, t_464, v_463);
{ let __nm_s = t_465;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_466 = __f0;
t_467 = Tstd_Tuple2_4c634254 { f_0: v_466, f_1: a3 };
r_469 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_467)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_468 = __f0;
r_469 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_468)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_469;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_470 = __f0;
v_471 = __f1;
v_472 = __f2;
v_473 = __f3;
t_474 = k_strata_kernel_holds_decide_2123c8c5_u(a0, v_101, a2, a3.clone(), v_470, v_471, v_472, v_473);
{ let __nm_s = t_474;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_475 = __f0;
t_476 = Tstd_Tuple2_4c634254 { f_0: v_475, f_1: a3 };
r_478 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_476)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_477 = __f0;
r_478 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_477)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_478;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_479 = __f0;
v_480 = __f1;
v_481 = __f2;
t_482 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u(x_146, v_479, v_480, v_481);
{ let __nm_s = t_482.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_483 = __f0;
t_484 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_482.f_1, v_483);
t_485 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_484);
{ let __nm_s = t_485;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_486 = __f0;
t_487 = Tstd_Tuple2_4c634254 { f_0: v_486, f_1: a3 };
r_489 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_487)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_488 = __f0;
r_489 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_488)) };
}
_ => {
__nm_trap();
}
}
}
r_491 = r_489;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_490 = __f0;
r_491 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_490)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_491;
}
_ => {
__nm_trap();
}
}
}
r_494 = r_492;
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
v_493 = __f0;
r_494 = v_493;
}
_ => {
__nm_trap();
}
}
}
r_496 = r_494;
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
v_495 = __f0;
r_496 = v_495;
}
_ => {
__nm_trap();
}
}
}
r_497 = r_496;
}
r_503 = r_497;
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
v_498 = __f0;
t_499 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7d67a22f();
t_500 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k591bfde1();
t_501 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke03e263b();
t_502 = k_strata_kernel_transition_refuse_021db25a_u(t_499, t_500, t_501);
r_503 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_502)) };
}
_ => {
__nm_trap();
}
}
}
r_504 = r_503;
}
_ => {
__nm_trap();
}
}
}
r_513 = r_504;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_505 = __f0;
t_506 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke1d7f392();
t_507 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k937f09b2();
t_508 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb2b872a9();
t_509 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kadfc43c2();
t_510 = __nm_cat(v_505.f_0, &*{t_509});
t_511 = __nm_cat(t_508, &*{t_510});
t_512 = k_strata_kernel_transition_refuse_021db25a_u(t_506, t_507, t_511);
r_513 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_512)) };
}
_ => {
__nm_trap();
}
}
}
r_515 = r_513;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_514 = __f0;
r_515 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_514)) };
}
_ => {
__nm_trap();
}
}
}
r_516 = r_515;
}
return r_516;
}

pub fn k_strata_kernel_transition_transition_3bc2a4c6_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_1: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_2: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut t_3: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_4: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_5: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_6: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_7: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
t_0 = k_std_map_empty_8547e1e9();
t_1 = k_std_map_empty_1508a53d();
t_2 = k_std_map_empty_4822490b();
t_3 = Tstrata_kernel_evolution_PinBook { f_0: t_0, f_1: t_1, f_2: t_2 };
t_4 = k_strata_kernel_transition_transition_pinn_cb4d19b3_u(a0, a1, a2, t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
v_5 = __f0;
r_7 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(v_5.f_0)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
v_6 = __f0;
r_7 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_transition_transition_pinn_cb4d19b3_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
return k_strata_kernel_transition_decide_intent_e70eb5f4_u(a0, a1, a2, a3, 1u8);
}

pub fn k_strata_kernel_transition_transition_unhe_f2afef14_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_1: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_3: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
t_0 = k_strata_kernel_transition_decide_intent_e70eb5f4_u(a0, a1, a2, a3, 0u8);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
v_1 = __f0;
r_3 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(v_1.f_0)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
v_2 = __f0;
r_3 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

