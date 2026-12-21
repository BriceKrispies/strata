#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_2::*;
use nmkp_std_char_cyc_3::*;
use nmkp_std_cmp::*;
use nmkp_std_crypto::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_fn::*;
use nmkp_strata_kernel_activation::*;
use nmkp_strata_kernel_agents_cyc_1::*;
use nmkp_strata_kernel_agents_cyc_2::*;
use nmkp_strata_kernel_agents_cyc_3::*;
use nmkp_strata_kernel_agents_cyc_4::*;
use nmkp_strata_kernel_append_only::*;
use nmkp_strata_kernel_approvals::*;
use nmkp_strata_kernel_automation::*;
use nmkp_strata_kernel_blocks::*;
use nmkp_strata_kernel_canon::*;
use nmkp_strata_kernel_capabilities::*;
use nmkp_strata_kernel_debug_cyc::*;
use nmkp_strata_kernel_declared_types::*;
use nmkp_strata_kernel_intent::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_ledger_chain::*;
use nmkp_strata_kernel_ledger_policy::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_kernel_normalise::*;
use nmkp_strata_kernel_products::*;
use nmkp_strata_kernel_query_plan::*;
use nmkp_strata_kernel_search::*;
use nmkp_strata_kernel_segments::*;
use nmkp_strata_kernel_state::*;
use nmkp_strata_kernel_templates::*;
use nmkp_strata_kernel_types::*;
use nmkp_strata_kernel_ui::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_f4e30456 {
C0,
C1(Tstrata_kernel_summary_Acc),
}
#[derive(Clone)]
pub struct Tstd_Option_f4e30456 { pub v: Arc<__nm_Tstd_Option_f4e30456> }

impl Tstd_Option_f4e30456 {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c54422ccdf824ebca() }
}

pub fn k_std_array_bsearch_5987092e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>, mut a2: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a3: Arc<Vec<Tstrata_types_Value>>) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_ec0dc7fe_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_ec0dc7fe_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>, mut a2: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a3: Arc<Vec<Tstrata_types_Value>>, mut a4: Big, mut a5: Big) -> Big {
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
let mut t_7: Tstd_Tuple2_5136176b;
let mut t_8: Arc<Vec<Tstrata_types_Value>>;
let mut t_9: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut tcp_a3: Arc<Vec<Tstrata_types_Value>>;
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

pub fn k_std_array_concat_f118d8b3_u(mut a0: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a1: Arc<Vec<Tstd_Tuple2_5136176b>>) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_5136176b;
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
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_5136176b>>;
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
return k_std_array_concat_f118d8b3_u(t_3, t_7);
}

pub fn k_std_fst_bbfb9977(mut a0: Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>> {
return a0.f_0;
}

pub fn k_std_map_get_22c543c1_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>) -> Tstd_Option_f4e30456 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_f4e30456;
x_0 = k_std_map_search_1e9c4c68_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_5136176b;
t_3 = k_std_map_entries_3d74ce94(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{"array: out of bounds"});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_f4e30456 { v: Arc::new(__nm_Tstd_Option_f4e30456::C1(t_5.f_1)) };
} else {
r_6 = __nm_c54422ccdf824ebca();
}
return r_6;
}

pub fn k_std_map_has_0cafb61a_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<String>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = k_std_map_search_a86fbae0_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_0cc4fda7_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>, mut a3: Tstrata_kernel_summary_Acc) -> Tstd_Map_70813393 {
let mut x_0: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_5136176b>>;
x_0 = k_std_map_entries_3d74ce94(a1.clone());
x_1 = k_std_map_search_1e9c4c68_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_5136176b;
let mut t_5: Big;
t_4 = Tstd_Tuple2_5136176b { f_0: a2, f_1: a3 };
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
let mut t_9: Tstd_Tuple2_5136176b;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_5136176b { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_3af9d128_u(x_0, t_8, t_9);
}
return Tstd_Map_70813393 { f_0: r_10 };
}

pub fn k_std_map_keys_de534487(mut a0: Tstd_Map_e838bb02) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_entries_0733fae9(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_adeac801| -> Arc<String> { k_std_fst_0cc6cba2(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>) };
t_2 = Arc::new(Vec::<Arc<String>>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.keys");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.keys", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_search_1e9c4c68_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_5136176b>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_5136176b| -> Arc<Vec<Tstrata_types_Value>> { k_std_fst_bbfb9977(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>) };
t_1 = k_std_map_entries_3d74ce94(a1);
return k_std_array_bsearch_5987092e_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_size_69493af4(mut a0: Tstd_Map_e838bb02) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>>;
t_0 = k_std_map_entries_0733fae9(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_strata_kernel_aggregates_run_aae142fb(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> { k_strata_kernel_aggregates_run_aae142fb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>>) };
}

fn k_strata_kernel_aggregates_run_aae142fb_k9518fa16__nm_init() -> Tstrata_types_Result_ead41353 {
let mut t_0: Arc<Vec<Tstrata_types_Record>>;
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
return Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_0)) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_k9518fa16() -> Tstrata_types_Result_ead41353 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_aggregates_run_aae142fb_k9518fa16, k_strata_kernel_aggregates_run_aae142fb_k9518fa16__nm_init)) }

fn k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0() -> Arc<Vec<Tstrata_types_Record>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0, k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0__nm_init)) }

fn k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b() -> Arc<Vec<Tstrata_types_FieldId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b, k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b__nm_init)) }

fn k_strata_kernel_aggregates_run_aae142fb_kecc9fb94__nm_init() -> Tstrata_types_Result_dc975978 {
let mut t_0: Tstd_Map_a09e0c29;
let mut t_1: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_2: Tstd_Tuple2_a62a8eea;
t_0 = k_std_map_empty_7d07b3a5();
t_1 = Arc::new(Vec::<Tstd_Tuple2_a2ca5eaf>::new());
t_2 = Tstd_Tuple2_a62a8eea { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_2)) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_kecc9fb94() -> Tstrata_types_Result_dc975978 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_aggregates_run_aae142fb_kecc9fb94, k_strata_kernel_aggregates_run_aae142fb_kecc9fb94__nm_init)) }

pub fn k_strata_kernel_aggregates_run_aae142fb_l_0(mut cp_267: Tstrata_types_State, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> {
return { let __c0 = cp_267; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3a3c1d24 { k_strata_kernel_aggregates_run_aae142fb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1(mut cp_2: Tstrata_types_State, mut cp_13: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut t_3: u8;
let mut t_4: u8;
let mut r_266: Tstrata_types_Result_3a3c1d24;
t_3 = k_strata_types_TenantId_eq_dc38ce95_u(cp_2.f_0.clone(), a0.f_0.clone());
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
let mut t_5: Tstrata_types_ErrorKind;
let mut t_6: Tstrata_types_DomainError;
t_5 = __nm_c1a0de76569eee8d8();
t_6 = k_strata_kernel_intent_DomainError_new_996df661_u(t_5, __nm_tdaf9fa8b04c447a4());
r_266 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_6)) };
} else {
r_266 = k_strata_kernel_aggregates_run_aae142fb_l_1_o0(cp_2, a0, cp_13);
}
return r_266;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o0(mut cp_2: Tstrata_types_State, mut a0: Tstrata_types_Context, mut cp_13: Tstrata_types_AggregateRequest) -> Tstrata_types_Result_3a3c1d24 {
let mut r_265: Tstrata_types_Result_3a3c1d24;
let mut r_266: Tstrata_types_Result_3a3c1d24;
{ let __nm_s = cp_2.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_7: Tstrata_types_ErrorKind;
let mut t_8: Tstrata_types_DomainError;
t_7 = __nm_cf0c71234f1891674();
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, __nm_t76cd6a221d564827());
r_265 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_9: Tstrata_types_TenantState;
v_9 = __f0.clone();
r_265 = k_strata_kernel_aggregates_run_aae142fb_l_1_o1(v_9, a0, cp_2, cp_13);
}
_ => {
__nm_trap();
}
}
}
r_266 = r_265;
return r_266;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o1(mut v_9: Tstrata_types_TenantState, mut a0: Tstrata_types_Context, mut cp_2: Tstrata_types_State, mut cp_13: Tstrata_types_AggregateRequest) -> Tstrata_types_Result_3a3c1d24 {
let mut t_10: u8;
let mut r_264: Tstrata_types_Result_3a3c1d24;
let mut r_265: Tstrata_types_Result_3a3c1d24;
t_10 = k_strata_types_TenantId_eq_dc38ce95_u(v_9.f_0.clone(), a0.f_0.clone());
if (t_10) != 0 {
r_264 = k_strata_kernel_aggregates_run_aae142fb_l_1_o2(v_9, cp_2, cp_13, a0);
} else {
let mut t_262: Tstrata_types_ErrorKind;
let mut t_263: Tstrata_types_DomainError;
t_262 = __nm_cf0c71234f1891674();
t_263 = k_strata_kernel_intent_DomainError_new_996df661_u(t_262, __nm_t76cd6a221d564827());
r_264 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_263)) };
}
r_265 = r_264;
return r_265;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o10(mut v_62: Tstrata_types_ObjectTypeDef, mut t_105: Tstrata_types_FieldId, mut v_109: Tstd_Tuple2_a62a8eea) -> Tstrata_types_Result_dc975978 {
let mut t_110: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_111: Tstd_Option_0e9265c3;
let mut r_126: Tstrata_types_Result_dc975978;
let mut r_128: Tstrata_types_Result_dc975978;
t_110 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_111 = k_std_map_get_57f6cd71_u(t_110, v_62.f_2, t_105.clone());
{ let __nm_s = t_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_112: Tstrata_types_ErrorKind;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Tstrata_types_DomainError;
t_112 = __nm_c132f7de09da6820e();
t_113 = v_62.f_0.f_0;
t_114 = __nm_cat(t_113, &*{" has no field "});
t_115 = __nm_cat(t_114, &*{t_105.f_0});
t_116 = k_strata_kernel_intent_DomainError_new_996df661_u(t_112, t_115);
r_126 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C1(t_116)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_117: Tstrata_types_FieldDef;
let mut x_118: Tstrata_types_FieldType;
let mut x_119: Tstd_Option_28e54c83;
let mut t_120: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_121: Tstd_Map_a09e0c29;
let mut r_124: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_125: Tstd_Tuple2_a62a8eea;
v_117 = __f0;
x_118 = v_117.f_2;
x_119 = v_117.f_6;
t_120 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_121 = k_std_map_insert_2ccd6ed1_u(t_120, v_109.f_0, t_105.clone(), x_118);
{ let __nm_s = x_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_124 = v_109.f_1;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_122: Tstrata_types_Expr;
let mut t_123: Tstd_Tuple2_a2ca5eaf;
v_122 = __f0;
t_123 = Tstd_Tuple2_a2ca5eaf { f_0: t_105, f_1: v_122 };
r_124 = { let mut __t = v_109.f_1; let __v = t_123; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_125 = Tstd_Tuple2_a62a8eea { f_0: t_121, f_1: r_124 };
r_126 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_125)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_126;
return r_128;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o11(mut v_42: Tstrata_types_AggregateDef, mut x_15: Tstrata_types_Principal, mut x_12: Tstrata_types_TenantSchema, mut v_24: Tstrata_types_QueryDef, mut x_17: Tstd_Map_7ba94ddd, mut x_11: Tstrata_kernel_rules_Lookup, mut x_14: Tstrata_types_QueryId, mut v_129: Tstd_Tuple2_a62a8eea, mut x_18: Tstd_Set_a4e5261e, mut x_16: Tstrata_types_Timestamp, mut v_9: Tstrata_types_TenantState, mut cp_13: Tstrata_types_AggregateRequest) -> Tstrata_types_Result_3a3c1d24 {
let mut t_130: Big;
let mut t_131: u32;
let mut t_132: Big;
let mut t_133: u8;
let mut r_135: Big;
let mut x_136: Big;
let mut t_137: Tstd_Option_661ee55f;
let mut t_138: Tstrata_kernel_query_plan_FilterAccess;
let mut r_240: Tstrata_types_Result_ead41353;
let mut r_245: Tstrata_types_Result_3a3c1d24;
let mut r_247: Tstrata_types_Result_3a3c1d24;
t_130 = __nm_bofu(((v_42.f_7.clone()) as u128));
t_131 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_132 = __nm_bofu(((t_131) as u128));
t_133 = __nm_blt(t_130, t_132);
if (t_133) != 0 {
r_135 = __nm_bofu(((v_42.f_7.clone()) as u128));
} else {
let mut t_134: u32;
t_134 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
r_135 = __nm_bofu(((t_134) as u128));
}
x_136 = r_135;
t_137 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_15.clone())) };
t_138 = k_strata_kernel_query_plan_filter_access_441a7a56_u(x_12.clone(), v_24.clone(), x_17.clone(), t_137);
{ let __nm_s = t_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
let mut v_193: Tstrata_types_FieldId;
let mut v_194: Arc<Vec<Tstrata_types_Value>>;
let mut t_195: Tstrata_types_Result_ead41353;
let mut t_196: Tstrata_types_Result_ead41353;
let mut t_198: u64;
let mut t_199: u64;
let mut r_239: Tstrata_types_Result_ead41353;
v_193 = __f0;
v_194 = __f1;
t_195 = k_strata_kernel_aggregates_run_aae142fb_k9518fa16();
t_196 = t_195;
t_198 = 0u64;
t_199 = (v_194.len() as u64);
'l_L_200: loop {
__nm_tick("strata.kernel.aggregates.run");
let mut t_197: Tstrata_types_Value;
let mut r_208: Tstrata_types_Result_ead41353;
if ((((t_198) >= (t_199)) as u8)) != 0 {
break 'l_L_200;
} else {
}
t_197 = v_194[__nm_ix(t_198)].clone();
{ let __nm_s = t_196.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_201: Arc<Vec<Tstrata_types_Record>>;
let mut t_202: Tstrata_types_Result_ead41353;
let mut r_206: Tstrata_types_Result_ead41353;
v_201 = __f0.clone();
t_202 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(x_11.clone(), v_24.f_1.clone(), v_193.clone(), t_197);
{ let __nm_s = t_202;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_203: Arc<Vec<Tstrata_types_Record>>;
let mut t_204: Arc<Vec<Tstrata_types_Record>>;
v_203 = __f0;
t_204 = k_std_array_concat_4edfa6b5_u(v_201, v_203);
r_206 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_204)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_205: Tstrata_types_DomainError;
v_205 = __f0;
r_206 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_205)) };
}
_ => {
__nm_trap();
}
}
}
r_208 = r_206;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
r_208 = t_196;
}
_ => {
__nm_trap();
}
}
}
t_196 = r_208;
t_198 = (t_198).wrapping_add(1u64);
}
{ let __nm_s = t_196;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_209: Arc<Vec<Tstrata_types_Record>>;
let mut t_210: u32;
let mut t_211: Big;
let mut t_212: Big;
let mut t_213: u8;
let mut r_237: Tstrata_types_Result_ead41353;
v_209 = __f0;
t_210 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_211 = __nm_bofu(((t_210) as u128));
t_212 = __nm_bofu((((v_209.len() as u64)) as u128));
t_213 = __nm_blt(t_211, t_212);
if (t_213) != 0 {
let mut t_214: Tstrata_types_ErrorKind;
let mut t_215: Arc<String>;
let mut t_216: Arc<String>;
let mut t_217: Arc<String>;
let mut t_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Arc<String>;
let mut t_221: Big;
let mut t_222: Arc<String>;
let mut t_223: Arc<String>;
let mut t_224: Arc<String>;
let mut t_225: Arc<String>;
let mut t_226: Arc<String>;
let mut t_227: u32;
let mut t_228: Big;
let mut t_229: Arc<String>;
let mut t_230: Arc<String>;
let mut t_231: Tstrata_types_DomainError;
t_214 = __nm_cfa2c4bd5bbabe6f5();
t_215 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_216 = v_42.f_0.f_0.clone();
t_217 = __nm_cat(__nm_t82d83819389c851b(), &*{t_216});
t_218 = __nm_cat(t_217, &*{" of query "});
t_219 = __nm_cat(t_218, &*{x_14.f_0.clone()});
t_220 = __nm_cat(t_219, &*{" matches "});
t_221 = __nm_bofu(((({v_209}.len() as u64)) as u128));
t_222 = __nm_bdec(t_221);
t_223 = __nm_cat(t_220, &*{t_222});
t_224 = __nm_cat(t_223, &*{" records through the index of "});
t_225 = __nm_cat(t_224, &*{v_193.f_0});
t_226 = __nm_cat(t_225, &*{", more than the scan window of "});
t_227 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_228 = __nm_bofu(((t_227) as u128));
t_229 = __nm_bdec(t_228);
t_230 = __nm_cat(t_226, &*{t_229});
t_231 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_214, t_215, t_230);
r_237 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_231)) };
} else {
let mut t_235: Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>;
let mut t_236: Arc<Vec<Tstrata_types_Record>>;
t_235 = { (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { k_strata_kernel_aggregates_run_aae142fb_l_232(_a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>) };
t_236 = k_std_array_sort_35bf9234_u(t_235, v_209);
r_237 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_236)) };
}
r_239 = r_237;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_238: Tstrata_types_DomainError;
v_238 = __f0;
r_239 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_238)) };
}
_ => {
__nm_trap();
}
}
}
r_240 = r_239;
}
_ => {
let mut t_139: Tstd_Option_9c2dd50d;
let mut t_140: u32;
let mut t_141: u32;
let mut t_142: Tstrata_types_Result_ead41353;
let mut r_165: Tstrata_types_Result_ead41353;
t_139 = __nm_c0dea5eb309ec0d97();
t_140 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_141 = (t_140).wrapping_add(1u32);
t_142 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_11.clone(), v_24.f_1.clone(), t_139, t_141);
{ let __nm_s = t_142;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_143: Arc<Vec<Tstrata_types_Record>>;
let mut t_144: u32;
let mut t_145: Big;
let mut t_146: Big;
let mut t_147: u8;
let mut r_163: Tstrata_types_Result_ead41353;
v_143 = __f0;
t_144 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_145 = __nm_bofu(((t_144) as u128));
t_146 = __nm_bofu((((v_143.len() as u64)) as u128));
t_147 = __nm_blt(t_145, t_146);
if (t_147) != 0 {
let mut t_148: Tstrata_types_ErrorKind;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
let mut t_158: u32;
let mut t_159: Big;
let mut t_160: Arc<String>;
let mut t_161: Arc<String>;
let mut t_162: Tstrata_types_DomainError;
t_148 = __nm_cfa2c4bd5bbabe6f5();
t_149 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_150 = v_42.f_0.f_0.clone();
t_151 = __nm_cat(__nm_t82d83819389c851b(), &*{t_150});
t_152 = __nm_cat(t_151, &*{" of query "});
t_153 = __nm_cat(t_152, &*{x_14.f_0.clone()});
t_154 = __nm_cat(t_153, &*{" reads "});
t_155 = v_24.f_1.f_0.clone();
t_156 = __nm_cat(t_154, &*{t_155});
t_157 = __nm_cat(t_156, &*{", which holds more records than the scan window of "});
t_158 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_159 = __nm_bofu(((t_158) as u128));
t_160 = __nm_bdec(t_159);
t_161 = __nm_cat(t_157, &*{t_160});
t_162 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_148, t_149, t_161);
r_163 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_162)) };
} else {
r_163 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_143)) };
}
r_165 = r_163;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_164: Tstrata_types_DomainError;
v_164 = __f0;
r_165 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_164)) };
}
_ => {
__nm_trap();
}
}
}
r_240 = r_165;
}
}
}
{ let __nm_s = r_240;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_241: Arc<Vec<Tstrata_types_Record>>;
let mut t_242: Big;
let mut t_243: Arc<Vec<Tstrata_types_Record>>;
v_241 = __f0;
t_242 = Big::S(0i64);
t_243 = k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0();
r_245 = k_strata_kernel_aggregates_run_loop0_16b6b066_u(v_241, x_136, v_129.f_1, v_129.f_0, v_42, v_24, x_18, x_17, x_16, x_15, x_14, x_12, x_11, v_9, cp_13, t_242, t_243);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_244: Tstrata_types_DomainError;
v_244 = __f0;
r_245 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_244)) };
}
_ => {
__nm_trap();
}
}
}
r_247 = r_245;
return r_247;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o2(mut v_9: Tstrata_types_TenantState, mut cp_2: Tstrata_types_State, mut cp_13: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut x_11: Tstrata_kernel_rules_Lookup;
let mut x_12: Tstrata_types_TenantSchema;
let mut x_14: Tstrata_types_QueryId;
let mut x_15: Tstrata_types_Principal;
let mut x_16: Tstrata_types_Timestamp;
let mut x_17: Tstd_Map_7ba94ddd;
let mut x_18: Tstd_Set_a4e5261e;
let mut t_19: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_20: Tstd_Option_deb6976a;
let mut r_261: Tstrata_types_Result_3a3c1d24;
let mut r_264: Tstrata_types_Result_3a3c1d24;
x_11 = Tstrata_kernel_rules_Lookup { f_0: v_9.clone(), f_1: cp_2.f_2.clone() };
x_12 = v_9.f_5.clone();
x_14 = cp_13.f_0.clone();
x_15 = a0.f_1.clone();
x_16 = a0.f_3.clone();
x_17 = cp_13.f_2.clone();
x_18 = k_strata_kernel_rules_roles_of_b70b3808_u(v_9.clone(), a0.f_1.clone());
t_19 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_20 = k_std_map_get_44a7418e_u(t_19, x_12.f_8.clone(), x_14.clone());
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
let mut t_21: Tstrata_types_ErrorKind;
let mut t_22: Arc<String>;
let mut t_23: Tstrata_types_DomainError;
t_21 = __nm_cb2c5fbf66129cd23();
t_22 = __nm_cat(__nm_t27b2cf6447c93c30(), &*{x_14.f_0});
t_23 = k_strata_kernel_intent_DomainError_new_996df661_u(t_21, t_22);
r_261 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_23)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_24: Tstrata_types_QueryDef;
v_24 = __f0;
r_261 = k_strata_kernel_aggregates_run_aae142fb_l_1_o3(v_24, cp_13, x_14, x_12, cp_2, a0, x_15, x_17, x_11, x_18, x_16, v_9);
}
_ => {
__nm_trap();
}
}
}
r_264 = r_261;
return r_264;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o3(mut v_24: Tstrata_types_QueryDef, mut cp_13: Tstrata_types_AggregateRequest, mut x_14: Tstrata_types_QueryId, mut x_12: Tstrata_types_TenantSchema, mut cp_2: Tstrata_types_State, mut a0: Tstrata_types_Context, mut x_15: Tstrata_types_Principal, mut x_17: Tstd_Map_7ba94ddd, mut x_11: Tstrata_kernel_rules_Lookup, mut x_18: Tstd_Set_a4e5261e, mut x_16: Tstrata_types_Timestamp, mut v_9: Tstrata_types_TenantState) -> Tstrata_types_Result_3a3c1d24 {
let mut t_25: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_26: Tstd_Option_414b82b7;
let mut t_27: Tstd_Option_414b82b7;
let mut t_29: u64;
let mut t_30: u64;
let mut r_260: Tstrata_types_Result_3a3c1d24;
let mut r_261: Tstrata_types_Result_3a3c1d24;
t_25 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_24.clone());
t_26 = __nm_c809350a0c7113943();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.aggregates.run");
let mut t_28: Tstrata_types_AggregateDef;
let mut r_35: Tstd_Option_414b82b7;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
let mut t_32: u8;
let mut r_33: Tstd_Option_414b82b7;
t_32 = k_strata_types_AggregateId_eq_ff20ac64_u(t_28.f_0.clone(), cp_13.f_1.clone());
if (t_32) != 0 {
r_33 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_28)) };
} else {
r_33 = __nm_c809350a0c7113943();
}
r_35 = r_33;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
r_35 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_35;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_414b82b7::C0 => {
let mut t_36: Tstrata_types_ErrorKind;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Tstrata_types_DomainError;
t_36 = __nm_cb2c5fbf66129cd23();
t_37 = __nm_cat(__nm_t1a8ecd217493c0a3(), &*{x_14.f_0});
t_38 = __nm_cat(t_37, &*{" declares no aggregate "});
t_39 = cp_13.f_1.f_0;
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = k_strata_kernel_intent_DomainError_new_996df661_u(t_36, t_40);
r_260 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_41)) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
let mut v_42: Tstrata_types_AggregateDef;
v_42 = __f0;
r_260 = k_strata_kernel_aggregates_run_aae142fb_l_1_o4(cp_13, v_24, x_12, x_14, cp_2, a0, v_42, x_15, x_17, x_11, x_18, x_16, v_9);
}
_ => {
__nm_trap();
}
}
}
r_261 = r_260;
return r_261;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o4(mut cp_13: Tstrata_types_AggregateRequest, mut v_24: Tstrata_types_QueryDef, mut x_12: Tstrata_types_TenantSchema, mut x_14: Tstrata_types_QueryId, mut cp_2: Tstrata_types_State, mut a0: Tstrata_types_Context, mut v_42: Tstrata_types_AggregateDef, mut x_15: Tstrata_types_Principal, mut x_17: Tstd_Map_7ba94ddd, mut x_11: Tstrata_kernel_rules_Lookup, mut x_18: Tstd_Set_a4e5261e, mut x_16: Tstrata_types_Timestamp, mut v_9: Tstrata_types_TenantState) -> Tstrata_types_Result_3a3c1d24 {
let mut t_43: Arc<Vec<Arc<String>>>;
let mut t_44: Tstd_Option_ac72a09a;
let mut t_45: Tstd_Option_ac72a09a;
let mut t_47: u64;
let mut t_48: u64;
let mut r_259: Tstrata_types_Result_3a3c1d24;
let mut r_260: Tstrata_types_Result_3a3c1d24;
t_43 = k_std_map_keys_28cb092c(cp_13.f_2.clone());
t_44 = __nm_ce976b50b3a22bcf2();
t_45 = t_44;
t_47 = 0u64;
t_48 = (t_43.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.aggregates.run");
let mut t_46: Arc<String>;
let mut r_55: Tstd_Option_ac72a09a;
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = t_43[__nm_ix(t_47)].clone();
{ let __nm_s = t_45.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_51: u8;
let mut t_52: u8;
let mut r_53: Tstd_Option_ac72a09a;
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = k_std_set_has_d3ea80de_u(t_50, v_24.f_3.clone(), t_46.clone());
t_52 = ((t_51) ^ (1u8));
if (t_52) != 0 {
r_53 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_46)) };
} else {
r_53 = __nm_ce976b50b3a22bcf2();
}
r_55 = r_53;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_55 = t_45;
}
_ => {
__nm_trap();
}
}
}
t_45 = r_55;
t_47 = (t_47).wrapping_add(1u64);
}
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_259 = k_strata_kernel_aggregates_run_aae142fb_l_1_o5(x_12, v_24, cp_13, x_14, cp_2, a0, v_42, x_15, x_17, x_11, x_18, x_16, v_9);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_253: Arc<String>;
let mut t_254: Tstrata_types_ErrorKind;
let mut t_255: Arc<String>;
let mut t_256: Arc<String>;
let mut t_257: Arc<String>;
let mut t_258: Tstrata_types_DomainError;
v_253 = __f0;
t_254 = __nm_cbc40585e8246c5b5();
t_255 = __nm_cat(__nm_t1a8ecd217493c0a3(), &*{x_14.f_0});
t_256 = __nm_cat(t_255, &*{" has no parameter "});
t_257 = __nm_cat(t_256, &*{v_253});
t_258 = k_strata_kernel_intent_DomainError_new_996df661_u(t_254, t_257);
r_259 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_258)) };
}
_ => {
__nm_trap();
}
}
}
r_260 = r_259;
return r_260;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o5(mut x_12: Tstrata_types_TenantSchema, mut v_24: Tstrata_types_QueryDef, mut cp_13: Tstrata_types_AggregateRequest, mut x_14: Tstrata_types_QueryId, mut cp_2: Tstrata_types_State, mut a0: Tstrata_types_Context, mut v_42: Tstrata_types_AggregateDef, mut x_15: Tstrata_types_Principal, mut x_17: Tstd_Map_7ba94ddd, mut x_11: Tstrata_kernel_rules_Lookup, mut x_18: Tstd_Set_a4e5261e, mut x_16: Tstrata_types_Timestamp, mut v_9: Tstrata_types_TenantState) -> Tstrata_types_Result_3a3c1d24 {
let mut t_56: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_57: Tstd_Option_c840c1c2;
let mut r_252: Tstrata_types_Result_3a3c1d24;
let mut r_259: Tstrata_types_Result_3a3c1d24;
t_56 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_57 = k_std_map_get_72d7be2b_u(t_56, x_12.f_1.clone(), v_24.f_1.clone());
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_58: Tstrata_types_ErrorKind;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Tstrata_types_DomainError;
t_58 = __nm_cfff64f15c99268f9();
t_59 = v_24.f_1.f_0;
t_60 = __nm_cat(__nm_t9880ae915aa7ed53(), &*{t_59});
t_61 = k_strata_kernel_intent_DomainError_new_996df661_u(t_58, t_60);
r_252 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_61)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_62: Tstrata_types_ObjectTypeDef;
v_62 = __f0;
r_252 = k_strata_kernel_aggregates_run_aae142fb_l_1_o6(cp_13, v_24, x_14, cp_2, a0, v_42, v_62, x_15, x_12, x_17, x_11, x_18, x_16, v_9);
}
_ => {
__nm_trap();
}
}
}
r_259 = r_252;
return r_259;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o6(mut cp_13: Tstrata_types_AggregateRequest, mut v_24: Tstrata_types_QueryDef, mut x_14: Tstrata_types_QueryId, mut cp_2: Tstrata_types_State, mut a0: Tstrata_types_Context, mut v_42: Tstrata_types_AggregateDef, mut v_62: Tstrata_types_ObjectTypeDef, mut x_15: Tstrata_types_Principal, mut x_12: Tstrata_types_TenantSchema, mut x_17: Tstd_Map_7ba94ddd, mut x_11: Tstrata_kernel_rules_Lookup, mut x_18: Tstd_Set_a4e5261e, mut x_16: Tstrata_types_Timestamp, mut v_9: Tstrata_types_TenantState) -> Tstrata_types_Result_3a3c1d24 {
let mut t_63: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_64: Tstd_Option_6699705b;
let mut t_65: Tstd_Option_6699705b;
let mut t_67: u64;
let mut t_68: u64;
let mut r_251: Tstrata_types_Result_3a3c1d24;
let mut r_252: Tstrata_types_Result_3a3c1d24;
t_63 = k_std_map_keys_4df52101(cp_13.f_3.clone());
t_64 = __nm_cf1311f71696000e6();
t_65 = t_64;
t_67 = 0u64;
t_68 = (t_63.len() as u64);
'l_L_69: loop {
__nm_tick("strata.kernel.aggregates.run");
let mut t_66: Tstrata_types_FieldId;
let mut r_85: Tstd_Option_6699705b;
if ((((t_67) >= (t_68)) as u8)) != 0 {
break 'l_L_69;
} else {
}
t_66 = t_63[__nm_ix(t_67)].clone();
{ let __nm_s = t_65.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_85 = k_strata_kernel_aggregates_run_aae142fb_l_1_o7(t_66, v_24.clone(), x_14.clone());
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
r_85 = t_65;
}
_ => {
__nm_trap();
}
}
}
t_65 = r_85;
t_67 = (t_67).wrapping_add(1u64);
}
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_251 = k_strata_kernel_aggregates_run_aae142fb_l_1_o8(cp_2, cp_13, a0, v_42, v_62, x_15, x_12, v_24, x_17, x_11, x_14, x_18, x_16, v_9);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_250: Tstrata_types_DomainError;
v_250 = __f0;
r_251 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_250)) };
}
_ => {
__nm_trap();
}
}
}
r_252 = r_251;
return r_252;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o7(mut t_66: Tstrata_types_FieldId, mut v_24: Tstrata_types_QueryDef, mut x_14: Tstrata_types_QueryId) -> Tstd_Option_6699705b {
let mut t_70: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_71: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_72: u8;
let mut t_73: u8;
let mut r_83: Tstd_Option_6699705b;
let mut r_85: Tstd_Option_6699705b;
t_70 = k_strata_types_FieldId_eq_929a38f5(t_66.clone());
t_71 = k_strata_kernel_aggregates_declared_of_bb9a615b(v_24);
t_72 = k_std_array_any_5fb98682_u(t_70, t_71);
t_73 = ((t_72) ^ (1u8));
if (t_73) != 0 {
let mut t_74: Tstrata_types_ErrorKind;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Tstrata_types_DomainError;
t_74 = __nm_cbc40585e8246c5b5();
t_75 = __nm_cat(__nm_td626e0f5c3c9b741(), &*{x_14.f_0.clone()});
t_76 = __nm_cat(t_75, &*{"."});
t_77 = __nm_cat(t_76, &*{t_66.f_0.clone()});
t_78 = __nm_cat(__nm_t1a8ecd217493c0a3(), &*{x_14.f_0});
t_79 = __nm_cat(t_78, &*{" does not declare "});
t_80 = __nm_cat(t_79, &*{t_66.f_0});
t_81 = __nm_cat(t_80, &*{" as a field to filter on"});
t_82 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_74, t_77, t_81);
r_83 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_82)) };
} else {
r_83 = __nm_cf1311f71696000e6();
}
r_85 = r_83;
return r_85;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o8(mut cp_2: Tstrata_types_State, mut cp_13: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context, mut v_42: Tstrata_types_AggregateDef, mut v_62: Tstrata_types_ObjectTypeDef, mut x_15: Tstrata_types_Principal, mut x_12: Tstrata_types_TenantSchema, mut v_24: Tstrata_types_QueryDef, mut x_17: Tstd_Map_7ba94ddd, mut x_11: Tstrata_kernel_rules_Lookup, mut x_14: Tstrata_types_QueryId, mut x_18: Tstd_Set_a4e5261e, mut x_16: Tstrata_types_Timestamp, mut v_9: Tstrata_types_TenantState) -> Tstrata_types_Result_3a3c1d24 {
let mut t_86: Tstd_Option_a43afa2c;
let mut r_249: Tstrata_types_Result_3a3c1d24;
let mut r_251: Tstrata_types_Result_3a3c1d24;
t_86 = k_strata_kernel_summary_answer_94a35133_u(cp_2, cp_13.clone(), a0);
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a43afa2c::C0 => {
r_249 = k_strata_kernel_aggregates_run_aae142fb_l_1_o9(cp_13, v_42, v_62, x_15, x_12, v_24, x_17, x_11, x_14, x_18, x_16, v_9);
}
__nm_Tstd_Option_a43afa2c::C1(__f0) => {
let mut v_248: Tstrata_types_Result_3a3c1d24;
v_248 = __f0;
r_249 = v_248;
}
_ => {
__nm_trap();
}
}
}
r_251 = r_249;
return r_251;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_1_o9(mut cp_13: Tstrata_types_AggregateRequest, mut v_42: Tstrata_types_AggregateDef, mut v_62: Tstrata_types_ObjectTypeDef, mut x_15: Tstrata_types_Principal, mut x_12: Tstrata_types_TenantSchema, mut v_24: Tstrata_types_QueryDef, mut x_17: Tstd_Map_7ba94ddd, mut x_11: Tstrata_kernel_rules_Lookup, mut x_14: Tstrata_types_QueryId, mut x_18: Tstd_Set_a4e5261e, mut x_16: Tstrata_types_Timestamp, mut v_9: Tstrata_types_TenantState) -> Tstrata_types_Result_3a3c1d24 {
let mut t_87: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_88: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_91: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_92: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_95: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_96: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_99: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_100: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_101: Tstd_Set_9f8c6afd;
let mut t_102: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_103: Tstrata_types_Result_dc975978;
let mut t_104: Tstrata_types_Result_dc975978;
let mut t_106: u64;
let mut t_107: u64;
let mut r_247: Tstrata_types_Result_3a3c1d24;
let mut r_249: Tstrata_types_Result_3a3c1d24;
t_87 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_88 = k_std_map_keys_4df52101(cp_13.f_3.clone());
{ let __nm_s = v_42.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_91 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_89: Tstrata_types_FieldId;
let mut t_90: Arc<Vec<Tstrata_types_FieldId>>;
v_89 = __f0.clone();
t_90 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
r_91 = { let mut __t = t_90; let __v = v_89; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_92 = k_std_array_concat_02eb6597_u(t_88, r_91);
{ let __nm_s = v_42.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_95 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_93: Tstrata_types_FieldId;
let mut t_94: Arc<Vec<Tstrata_types_FieldId>>;
v_93 = __f0.clone();
t_94 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
r_95 = { let mut __t = t_94; let __v = v_93; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_96 = k_std_array_concat_02eb6597_u(t_92, r_95);
{ let __nm_s = v_42.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_99 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_97: Tstrata_types_FieldId;
let mut t_98: Arc<Vec<Tstrata_types_FieldId>>;
v_97 = __f0.clone();
t_98 = k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b();
r_99 = { let mut __t = t_98; let __v = v_97; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_100 = k_std_array_concat_02eb6597_u(t_96, r_99);
t_101 = k_std_set_of_array_9490bc44_u(t_87, t_100);
t_102 = k_std_set_elements_78e553b6(t_101);
t_103 = k_strata_kernel_aggregates_run_aae142fb_kecc9fb94();
t_104 = t_103;
t_106 = 0u64;
t_107 = (t_102.len() as u64);
'l_L_108: loop {
__nm_tick("strata.kernel.aggregates.run");
let mut t_105: Tstrata_types_FieldId;
let mut r_128: Tstrata_types_Result_dc975978;
if ((((t_106) >= (t_107)) as u8)) != 0 {
break 'l_L_108;
} else {
}
t_105 = t_102[__nm_ix(t_106)].clone();
{ let __nm_s = t_104.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
let mut v_109: Tstd_Tuple2_a62a8eea;
v_109 = __f0.clone();
r_128 = k_strata_kernel_aggregates_run_aae142fb_l_1_o10(v_62.clone(), t_105, v_109);
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
r_128 = t_104;
}
_ => {
__nm_trap();
}
}
}
t_104 = r_128;
t_106 = (t_106).wrapping_add(1u64);
}
{ let __nm_s = t_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
let mut v_129: Tstd_Tuple2_a62a8eea;
v_129 = __f0;
r_247 = k_strata_kernel_aggregates_run_aae142fb_l_1_o11(v_42, x_15, x_12, v_24, x_17, x_11, x_14, v_129, x_18, x_16, v_9, cp_13);
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
let mut v_246: Tstrata_types_DomainError;
v_246 = __f0;
r_247 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_246)) };
}
_ => {
__nm_trap();
}
}
}
r_249 = r_247;
return r_249;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_232(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Ordering { k_strata_kernel_aggregates_run_aae142fb_l_233(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_l_233(mut cp_234: Tstrata_types_Record, mut a0: Tstrata_types_Record) -> Tstd_Ordering {
return k_strata_types_RecordId_cmp_56318dd7_u(cp_234.f_0, a0.f_0);
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldOperationId, mut a5: Tstrata_types_HoldDecision, mut a6: u64, mut a7: Tstd_Option_ac72a09a) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Option_8d0e0e39;
let mut r_3: Tstd_Option_e85340a8;
let mut x_4: Tstd_Option_e85340a8;
let mut r_277: Tstrata_types_Result_738e0f60;
t_0 = a1.f_5.f_23.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_3 = __nm_cf39d222e598eafae();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_1: Tstd_Map_1df81b76;
let mut t_2: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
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
let mut t_5: Arc<Vec<Tstrata_types_Check>>;
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_DomainError;
t_5 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_6 = __nm_c97035f51633705e8();
t_7 = __nm_cat(__nm_te1ab8e84b6daca92(), &*{a4.f_0});
t_8 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_5, t_6, __nm_t6592ab568dcb4e48(), t_7);
r_277 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_8)) };
}
__nm_Tstd_Option_e85340a8::C1(__f0) => {
let mut v_9: Tstrata_types_HeldOperation;
v_9 = __f0;
r_277 = k_strata_kernel_holds_decide_2123c8c5_u_o0(a2, v_9, a1, a4, a6, a5, a7, a0, a3);
}
_ => {
__nm_trap();
}
}
}
return r_277;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o0(mut a2: Tstrata_types_Context, mut v_9: Tstrata_types_HeldOperation, mut a1: Tstrata_types_TenantState, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut r_276: Tstrata_types_Result_738e0f60;
let mut r_277: Tstrata_types_Result_738e0f60;
{ let __nm_s = a2.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_16: Tstrata_types_PrincipalId;
v_16 = __f0.clone();
r_276 = k_strata_kernel_holds_decide_2123c8c5_u_o1(v_16, a2, v_9, a1, a4, a6, a5, a7, a0, a3);
}
_ => {
let mut t_10: Arc<Vec<Tstrata_types_Check>>;
let mut t_11: Tstrata_types_ErrorKind;
let mut t_12: Tstrata_types_DomainError;
t_10 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_11 = __nm_c3b5b027ceecca8d2();
t_12 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_10, t_11, __nm_t881a057adbfe71fa(), __nm_t6a973dccb7993537());
r_276 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_12)) };
}
}
}
r_277 = r_276;
return r_277;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o1(mut v_16: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut v_9: Tstrata_types_HeldOperation, mut a1: Tstrata_types_TenantState, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_17: Tstd_Option_ac72a09a;
let mut r_19: u8;
let mut t_20: Tstd_Option_ac72a09a;
let mut r_22: u8;
let mut r_24: u8;
let mut t_25: u8;
let mut t_26: u8;
let mut r_275: Tstrata_types_Result_738e0f60;
let mut r_276: Tstrata_types_Result_738e0f60;
t_17 = k_strata_kernel_automation_automation_name_41922c09(v_16.clone());
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_19 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_19 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_20 = k_strata_kernel_agents_agent_named_60dd6bb0(v_16.clone());
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_22 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_22 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_24 = 1u8;
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
r_24 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_25 = ((r_22) & (r_24));
t_26 = ((r_19) & (t_25));
if (t_26) != 0 {
r_275 = k_strata_kernel_holds_decide_2123c8c5_u_o2(v_16, v_9, a1, a2, a4, a6, a5, a7, a0, a3);
} else {
let mut t_272: Arc<Vec<Tstrata_types_Check>>;
let mut t_273: Tstrata_types_ErrorKind;
let mut t_274: Tstrata_types_DomainError;
t_272 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_273 = __nm_c3b5b027ceecca8d2();
t_274 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_272, t_273, __nm_t881a057adbfe71fa(), __nm_t6a973dccb7993537());
r_275 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_274)) };
}
r_276 = r_275;
return r_276;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o11(mut a1: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut v_9: Tstrata_types_HeldOperation, mut a4: Tstrata_types_HeldOperationId, mut x_108: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut v_16: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a) -> Tstrata_types_Result_738e0f60 {
let mut t_127: Tstrata_kernel_rules_Lookup;
let mut t_128: Tstrata_types_Result_e830d00b;
let mut r_250: Tstrata_types_Result_738e0f60;
let mut r_251: Tstrata_types_Result_738e0f60;
t_127 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: a0.f_2.clone() };
t_128 = k_strata_kernel_holds_input_hash_829adf54_u(t_127, v_9.f_3.clone());
{ let __nm_s = t_128;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_129: Arc<String>;
v_129 = __f0;
r_250 = k_strata_kernel_holds_decide_2123c8c5_u_o12(v_129, v_9, a4, x_108, a2, a0, a3, v_16, a7, a1);
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_249: Tstrata_types_DomainError;
v_249 = __f0;
r_250 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_249)) };
}
_ => {
__nm_trap();
}
}
}
r_251 = r_250;
return r_251;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o12(mut v_129: Arc<String>, mut v_9: Tstrata_types_HeldOperation, mut a4: Tstrata_types_HeldOperationId, mut x_108: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook, mut v_16: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a, mut a1: Tstrata_types_TenantState) -> Tstrata_types_Result_738e0f60 {
let mut t_130: u8;
let mut t_131: u8;
let mut r_248: Tstrata_types_Result_738e0f60;
let mut r_250: Tstrata_types_Result_738e0f60;
t_130 = __nm_seq(&*{v_129}, &*{v_9.f_8.clone()});
t_131 = ((t_130) ^ (1u8));
if (t_131) != 0 {
let mut t_132: Tstrata_types_ErrorKind;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Tstrata_types_DomainError;
t_132 = __nm_ce07048f770b0559a();
t_133 = __nm_cat(a4.f_0, &*{" read has changed since it was filed"});
t_134 = __nm_cat(__nm_te89d3e1396486b8d(), &*{t_133});
t_135 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_108, t_132, __nm_t8da2191c49ce83ce(), t_134);
r_248 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_135)) };
} else {
let mut t_136: Tstrata_types_Check;
let mut x_137: Arc<Vec<Tstrata_types_Check>>;
let mut t_138: Tstrata_types_Principal;
let mut t_139: Tstd_Option_a1cfebd0;
let mut x_140: Tstrata_types_Context;
let mut t_141: Tstrata_types_Intent;
let mut x_142: Tstrata_types_Result_738e0f60;
let mut r_247: Tstrata_types_Result_738e0f60;
t_136 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t8da2191c49ce83ce(), v_9.f_8.clone());
x_137 = { let mut __t = x_108; let __v = t_136; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_138 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_9.f_4.clone())) };
t_139 = __nm_cdc2766b90a6f8085();
x_140 = Tstrata_types_Context { f_0: a2.f_0, f_1: t_138, f_2: t_139, f_3: a2.f_3.clone(), f_4: a2.f_4, f_5: a2.f_5, f_6: a2.f_6, f_7: a2.f_7, f_8: a2.f_8, f_9: a2.f_9 };
t_141 = k_strata_kernel_holds_intent_of_c57e0e9d(v_9.f_3.clone());
x_142 = k_strata_kernel_transition_transition_unhe_f2afef14_u(a0, t_141, x_140, a3);
{ let __nm_s = x_142;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_143: Tstrata_types_TransitionResult;
let mut t_144: u64;
let mut t_145: Tstrata_types_HoldState;
let mut t_146: Tstd_Option_1e1b3699;
let mut t_147: Tstd_Option_b2614e51;
let mut x_148: Tstrata_types_HeldOperation;
let mut x_149: Tstrata_types_StateDelta;
let mut x_150: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_151: Big;
let mut t_152: Big;
let mut t_153: Arc<Vec<Big>>;
let mut t_154: Tstd_Option_fe180200;
let mut t_155: Tstd_Option_fe180200;
let mut t_157: u64;
let mut t_158: u64;
let mut x_179: Tstd_Option_fe180200;
let mut r_223: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_224: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_225: Tstrata_types_StateDelta;
let mut t_226: Arc<Vec<Tstrata_types_Check>>;
let mut t_227: Tstrata_types_HoldState;
let mut t_228: u64;
let mut t_229: Tstrata_types_Output;
let mut t_230: Tstrata_types_TransitionResult;
v_143 = __f0;
t_144 = (v_9.f_9.clone()).wrapping_add(1u64);
if ((((t_144) < (v_9.f_9.clone())) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{"u64 overflow"});
} else {
}
t_145 = __nm_cd7092df7cefa6f16();
t_146 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_16)) };
t_147 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a2.f_3)) };
x_148 = Tstrata_types_HeldOperation { f_0: v_9.f_0.clone(), f_1: v_9.f_1, f_2: v_9.f_2, f_3: v_9.f_3, f_4: v_9.f_4, f_5: v_9.f_5, f_6: v_9.f_6, f_7: v_9.f_7, f_8: v_9.f_8, f_9: t_144, f_10: t_145, f_11: t_146, f_12: t_147, f_13: a7, f_14: v_9.f_14 };
x_149 = v_143.f_0;
x_150 = x_149.f_5;
t_151 = Big::S(0i64);
t_152 = __nm_bofu((((x_150.len() as u64)) as u128));
t_153 = k_std_array_range_b5e8a0dd_u(t_151, t_152);
t_154 = __nm_c9f673f5a2a69a1cd();
t_155 = t_154;
t_157 = 0u64;
t_158 = (t_153.len() as u64);
'l_L_159: loop {
__nm_tick("strata.kernel.holds.decide");
let mut t_156: Big;
let mut t_160: Big;
let mut t_161: Tstrata_types_DeltaOp;
let mut r_177: u8;
let mut r_178: Tstd_Option_fe180200;
if ((((t_157) >= (t_158)) as u8)) != 0 {
break 'l_L_159;
} else {
}
t_156 = t_153[__nm_ix(t_157)].clone();
t_160 = __nm_bofu((((x_150.len() as u64)) as u128));
if (((__nm_blt(t_156.clone(), Big::S(0i64))) | (__nm_ble(t_160, t_156.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{"array: out of bounds"});
} else {
}
t_161 = x_150[__nm_ix(((__nm_btos(t_156.clone())) as u64))].clone();
{ let __nm_s = t_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
r_177 = 1u8;
}
_ => {
r_177 = 0u8;
}
}
}
if (r_177) != 0 {
r_178 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_156)) };
} else {
r_178 = t_155;
}
t_155 = r_178;
t_157 = (t_157).wrapping_add(1u64);
}
x_179 = t_155;
{ let __nm_s = x_179;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
let mut t_180: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_181: Tstd_Option_8d0e0e39;
let mut r_183: Tstd_Map_1df81b76;
let mut t_184: Tstd_Map_1df81b76;
let mut t_185: Tstd_Option_8d0e0e39;
let mut t_186: Tstrata_types_TenantSchema;
let mut t_187: Tstrata_types_DeltaOp;
t_180 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_181 = a1.f_5.f_23.clone();
{ let __nm_s = t_181;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_183 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_182: Tstd_Map_1df81b76;
v_182 = __f0;
r_183 = v_182;
}
_ => {
__nm_trap();
}
}
}
t_184 = k_std_map_insert_391452eb_u(t_180, r_183, v_9.f_0.clone(), x_148);
t_185 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_184)) };
t_186 = Tstrata_types_TenantSchema { f_23: t_185, ..a1.f_5 };
t_187 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_186)) };
r_223 = { let mut __t = x_150; let __v = t_187; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_188: Big;
let mut t_189: Big;
let mut t_190: Tstrata_types_DeltaOp;
let mut r_221: Tstrata_types_DeltaOp;
let mut t_222: Big;
v_188 = __f0;
t_189 = __nm_bofu((((x_150.len() as u64)) as u128));
if (((__nm_blt(v_188.clone(), Big::S(0i64))) | (__nm_ble(t_189, v_188.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{"array: out of bounds"});
} else {
}
t_190 = x_150[__nm_ix(((__nm_btos(v_188.clone())) as u64))].clone();
{ let __nm_s = t_190;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
let mut v_193: Tstrata_types_TenantSchema;
let mut t_194: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut r_196: Tstd_Map_1df81b76;
let mut t_197: Tstd_Map_1df81b76;
let mut t_198: Tstd_Option_8d0e0e39;
let mut t_199: Tstrata_types_TenantSchema;
v_193 = __f0;
t_194 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
{ let __nm_s = v_193.f_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_196 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_195: Tstd_Map_1df81b76;
v_195 = __f0;
r_196 = v_195;
}
_ => {
__nm_trap();
}
}
}
t_197 = k_std_map_insert_391452eb_u(t_194, r_196, v_9.f_0.clone(), x_148);
t_198 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_197)) };
t_199 = Tstrata_types_TenantSchema { f_0: v_193.f_0, f_1: v_193.f_1, f_2: v_193.f_2, f_3: v_193.f_3, f_4: v_193.f_4, f_5: v_193.f_5, f_6: v_193.f_6, f_7: v_193.f_7, f_8: v_193.f_8, f_9: v_193.f_9, f_10: v_193.f_10, f_11: v_193.f_11, f_12: v_193.f_12, f_13: v_193.f_13, f_14: v_193.f_14, f_15: v_193.f_15, f_16: v_193.f_16, f_17: v_193.f_17, f_18: v_193.f_18, f_19: v_193.f_19, f_20: v_193.f_20, f_21: v_193.f_21, f_22: v_193.f_22, f_23: t_198, f_24: v_193.f_24 };
r_221 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_199)) };
}
_ => {
let mut t_192: Big;
t_192 = __nm_bofu((((x_150.len() as u64)) as u128));
if (((__nm_blt(v_188.clone(), Big::S(0i64))) | (__nm_ble(t_192, v_188.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{"array: out of bounds"});
} else {
}
r_221 = x_150[__nm_ix(((__nm_btos(v_188.clone())) as u64))].clone();
}
}
}
t_222 = __nm_bofu((((x_150.len() as u64)) as u128));
if (((__nm_blt(v_188.clone(), Big::S(0i64))) | (__nm_ble(t_222, v_188.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{"array: out of bounds"});
} else {
}
r_223 = { let mut __t = x_150; let __i = __nm_ix(((__nm_btos(v_188)) as u64)); let __v = r_221; __nm_set("strata.kernel.holds.decide", &mut __t, __i, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_224 = r_223;
t_225 = Tstrata_types_StateDelta { f_0: x_149.f_0, f_1: x_149.f_1, f_2: x_149.f_2, f_3: x_149.f_3, f_4: x_149.f_4, f_5: x_224 };
t_226 = k_std_array_concat_a022c4f7_u(x_137, v_143.f_3);
t_227 = __nm_cd7092df7cefa6f16();
t_228 = (v_9.f_9.clone()).wrapping_add(1u64);
if ((((t_228) < (v_9.f_9)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{"u64 overflow"});
} else {
}
t_229 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C12(v_9.f_0, t_227, t_228)) };
t_230 = Tstrata_types_TransitionResult { f_0: t_225, f_1: v_143.f_1, f_2: v_143.f_2, f_3: t_226, f_4: t_229 };
r_247 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_230)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_231: Tstrata_types_DomainError;
let mut t_232: Tstrata_types_ErrorKind;
let mut t_233: u8;
let mut r_246: Tstrata_types_Result_738e0f60;
v_231 = __f0;
t_232 = __nm_c565af3e4c61071da();
t_233 = k_strata_types_ErrorKind_eq_2f326402_u(v_231.f_0.clone(), t_232);
if (t_233) != 0 {
r_246 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_231)) };
} else {
let mut t_234: Tstrata_types_ErrorKind;
let mut t_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Tstrata_types_DomainError;
let mut t_238: Arc<Vec<Tstrata_types_Check>>;
let mut t_239: Arc<String>;
let mut t_240: Arc<String>;
let mut t_241: Arc<String>;
let mut t_242: Arc<String>;
let mut t_243: Tstrata_types_Check;
let mut t_244: Arc<Vec<Tstrata_types_Check>>;
let mut t_245: Tstrata_types_DomainError;
t_234 = __nm_ce07048f770b0559a();
t_235 = __nm_cat(__nm_tca550499791e4448(), &*{v_231.f_1.clone()});
t_236 = __nm_cat(a4.f_0, &*{t_235});
t_237 = k_strata_kernel_intent_DomainError_new_996df661_u(t_234, t_236);
t_238 = k_std_array_concat_a022c4f7_u(x_137, v_231.f_2);
t_239 = v_9.f_4.f_0;
t_240 = __nm_cat(__nm_t845cbaf71d78daef(), &*{v_231.f_1});
t_241 = __nm_cat(t_239, &*{t_240});
t_242 = __nm_cat(__nm_t2daf2429a4b7b85d(), &*{t_241});
t_243 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_te86d2b84e7d7b44e(), t_242);
t_244 = { let mut __t = t_238; let __v = t_243; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_245 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_237, t_244);
r_246 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_245)) };
}
r_247 = r_246;
}
_ => {
__nm_trap();
}
}
}
r_248 = r_247;
}
r_250 = r_248;
return r_250;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o2(mut v_16: Tstrata_types_PrincipalId, mut v_9: Tstrata_types_HeldOperation, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_27: Arc<Vec<Tstrata_types_Check>>;
let mut t_28: Tstrata_types_Check;
let mut x_29: Arc<Vec<Tstrata_types_Check>>;
let mut t_30: Arc<String>;
let mut t_31: Tstrata_types_Grant;
let mut t_32: Tstd_Set_1aa56dfa;
let mut t_33: u8;
let mut r_271: Tstrata_types_Result_738e0f60;
let mut r_275: Tstrata_types_Result_738e0f60;
t_27 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_28 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t881a057adbfe71fa(), v_16.f_0.clone());
x_29 = { let mut __t = t_27; let __v = t_28; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_30 = v_9.f_2.f_0.clone();
t_31 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_30)) };
t_32 = k_std_set_singleton_448112f6(t_31);
t_33 = k_strata_kernel_rules_holds_any_eacfda35_u(a1.clone(), a2.f_1.clone(), t_32);
if (t_33) != 0 {
r_271 = k_strata_kernel_holds_decide_2123c8c5_u_o3(v_9, x_29, a1, a2, v_16, a4, a6, a5, a7, a0, a3);
} else {
let mut t_265: Tstrata_types_ErrorKind;
let mut t_266: Arc<String>;
let mut t_267: Arc<String>;
let mut t_268: Arc<String>;
let mut t_269: Arc<String>;
let mut t_270: Tstrata_types_DomainError;
t_265 = __nm_c3b5b027ceecca8d2();
t_266 = v_9.f_2.f_0;
t_267 = __nm_cat(__nm_t5dedb319318ea7b8(), &*{t_266});
t_268 = __nm_cat(a4.f_0, &*{t_267});
t_269 = __nm_cat(__nm_t1fd606687d2f00f6(), &*{t_268});
t_270 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_29, t_265, __nm_tff0151798e87c2b2(), t_269);
r_271 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_270)) };
}
r_275 = r_271;
return r_275;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o3(mut v_9: Tstrata_types_HeldOperation, mut x_29: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut v_16: Tstrata_types_PrincipalId, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_34: Arc<String>;
let mut t_35: Tstrata_types_Check;
let mut x_36: Arc<Vec<Tstrata_types_Check>>;
let mut t_37: u8;
let mut r_38: Tstd_Option_6699705b;
let mut x_39: Tstd_Option_6699705b;
let mut r_264: Tstrata_types_Result_738e0f60;
let mut r_271: Tstrata_types_Result_738e0f60;
t_34 = v_9.f_2.f_0.clone();
t_35 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_tff0151798e87c2b2(), t_34);
x_36 = { let mut __t = x_29; let __v = t_35; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_37 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), v_9.f_3.clone());
if (t_37) != 0 {
r_38 = k_strata_kernel_ledger_transaction_approva_8343325b_u(a2.f_1.clone(), v_9.f_4.clone(), v_9.f_5.clone());
} else {
r_38 = __nm_cf1311f71696000e6();
}
x_39 = r_38;
{ let __nm_s = x_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_264 = k_strata_kernel_holds_decide_2123c8c5_u_o4(a1, v_9, x_36, v_16, a4, a6, a2, a5, a7, a0, a3);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_261: Tstrata_types_DomainError;
let mut t_262: Arc<Vec<Tstrata_types_Check>>;
let mut t_263: Tstrata_types_DomainError;
v_261 = __f0;
t_262 = k_std_array_concat_a022c4f7_u(x_36, v_261.f_2);
t_263 = Tstrata_types_DomainError { f_0: v_261.f_0, f_1: v_261.f_1, f_2: t_262, f_3: v_261.f_3 };
r_264 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_263)) };
}
_ => {
__nm_trap();
}
}
}
r_271 = r_264;
return r_271;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o4(mut a1: Tstrata_types_TenantState, mut v_9: Tstrata_types_HeldOperation, mut x_36: Arc<Vec<Tstrata_types_Check>>, mut v_16: Tstrata_types_PrincipalId, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a2: Tstrata_types_Context, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_40: u8;
let mut r_42: Arc<Vec<Tstrata_types_Check>>;
let mut x_43: Arc<Vec<Tstrata_types_Check>>;
let mut t_44: u8;
let mut r_46: u8;
let mut t_47: u8;
let mut r_260: Tstrata_types_Result_738e0f60;
let mut r_264: Tstrata_types_Result_738e0f60;
t_40 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), v_9.f_3.clone());
if (t_40) != 0 {
let mut t_41: Tstrata_types_Check;
t_41 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t5fc0b6e3adbfd188(), __nm_tf2268176909485d4());
r_42 = { let mut __t = x_36; let __v = t_41; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
} else {
r_42 = x_36;
}
x_43 = r_42;
t_44 = k_strata_types_PrincipalId_eq_f32e258b_u(v_16.clone(), v_9.f_4.clone());
{ let __nm_s = v_9.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_46 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_45: Tstrata_types_PrincipalId;
v_45 = __f0.clone();
r_46 = k_strata_types_PrincipalId_eq_f32e258b_u(v_45, v_16.clone());
}
_ => {
__nm_trap();
}
}
}
t_47 = ((t_44) | (r_46));
if (t_47) != 0 {
let mut t_48: Tstrata_types_ErrorKind;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Tstrata_types_DomainError;
t_48 = __nm_ca1762f5ce0ae1b8d();
t_49 = __nm_cat(a4.f_0, &*{" or is the person it acts for"});
t_50 = __nm_cat(__nm_t2e61033032fde915(), &*{t_49});
t_51 = __nm_cat(v_16.f_0, &*{t_50});
t_52 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_43, t_48, __nm_t39a79c73a2388a42(), t_51);
r_260 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_52)) };
} else {
r_260 = k_strata_kernel_holds_decide_2123c8c5_u_o5(v_16, x_43, v_9, a6, a4, a2, a5, a1, a7, a0, a3);
}
r_264 = r_260;
return r_264;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o5(mut v_16: Tstrata_types_PrincipalId, mut x_43: Arc<Vec<Tstrata_types_Check>>, mut v_9: Tstrata_types_HeldOperation, mut a6: u64, mut a4: Tstrata_types_HeldOperationId, mut a2: Tstrata_types_Context, mut a5: Tstrata_types_HoldDecision, mut a1: Tstrata_types_TenantState, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_53: Tstrata_types_Check;
let mut x_54: Arc<Vec<Tstrata_types_Check>>;
let mut t_55: Tstrata_types_HoldState;
let mut t_56: u8;
let mut t_57: u8;
let mut t_58: u8;
let mut t_59: u8;
let mut t_60: u8;
let mut r_259: Tstrata_types_Result_738e0f60;
let mut r_260: Tstrata_types_Result_738e0f60;
t_53 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t39a79c73a2388a42(), v_16.f_0.clone());
x_54 = { let mut __t = x_43; let __v = t_53; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_55 = __nm_c12ff9c9f6935d2ee();
t_56 = k_strata_types_HoldState_eq_953db6cf_u(v_9.f_10.clone(), t_55);
t_57 = ((t_56) ^ (1u8));
t_58 = (((v_9.f_9.clone()) == (a6)) as u8);
t_59 = ((t_58) ^ (1u8));
t_60 = ((t_57) | (t_59));
if (t_60) != 0 {
r_259 = k_strata_kernel_holds_decide_2123c8c5_u_o6(v_9, a6, a4, x_54);
} else {
r_259 = k_strata_kernel_holds_decide_2123c8c5_u_o7(a6, x_54, v_9, a2, a4, a5, a1, v_16, a7, a0, a3);
}
r_260 = r_259;
return r_260;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o7(mut a6: u64, mut x_54: Arc<Vec<Tstrata_types_Check>>, mut v_9: Tstrata_types_HeldOperation, mut a2: Tstrata_types_Context, mut a4: Tstrata_types_HeldOperationId, mut a5: Tstrata_types_HoldDecision, mut a1: Tstrata_types_TenantState, mut v_16: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_74: Big;
let mut t_75: Arc<String>;
let mut t_76: Tstrata_types_Check;
let mut x_77: Arc<Vec<Tstrata_types_Check>>;
let mut t_78: i64;
let mut t_79: Big;
let mut t_80: i64;
let mut t_81: Big;
let mut t_82: u8;
let mut r_258: Tstrata_types_Result_738e0f60;
let mut r_259: Tstrata_types_Result_738e0f60;
t_74 = __nm_bofu(((a6) as u128));
t_75 = __nm_bdec(t_74);
t_76 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t2bd5aede6cf5ac5e(), t_75);
x_77 = { let mut __t = x_54; let __v = t_76; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_78 = v_9.f_7.f_0.clone();
t_79 = __nm_bofs(((t_78) as i128));
t_80 = a2.f_3.f_0.clone();
t_81 = __nm_bofs(((t_80) as i128));
t_82 = __nm_blt(t_79, t_81);
if (t_82) != 0 {
let mut t_83: Tstrata_types_ErrorKind;
let mut t_84: i64;
let mut t_85: Big;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Tstrata_types_DomainError;
t_83 = __nm_cd41f3db322116db7();
t_84 = v_9.f_7.f_0;
t_85 = __nm_bofs(((t_84) as i128));
t_86 = __nm_bdec(t_85);
t_87 = __nm_cat(__nm_t77c0d341fc4e5175(), &*{t_86});
t_88 = __nm_cat(a4.f_0, &*{t_87});
t_89 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_77, t_83, __nm_t28b3afe4e9930f25(), t_88);
r_258 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_89)) };
} else {
r_258 = k_strata_kernel_holds_decide_2123c8c5_u_o8(v_9, x_77, a5, a1, v_16, a2, a7, a0, a4, a3);
}
r_259 = r_258;
return r_259;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o8(mut v_9: Tstrata_types_HeldOperation, mut x_77: Arc<Vec<Tstrata_types_Check>>, mut a5: Tstrata_types_HoldDecision, mut a1: Tstrata_types_TenantState, mut v_16: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a4: Tstrata_types_HeldOperationId, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_90: i64;
let mut t_91: Big;
let mut t_92: Arc<String>;
let mut t_93: Tstrata_types_Check;
let mut x_94: Arc<Vec<Tstrata_types_Check>>;
let mut t_95: Tstrata_types_HoldDecision;
let mut t_96: u8;
let mut r_100: Tstd_Option_ac72a09a;
let mut x_101: Tstd_Option_ac72a09a;
let mut r_257: Tstrata_types_Result_738e0f60;
let mut r_258: Tstrata_types_Result_738e0f60;
t_90 = v_9.f_7.f_0.clone();
t_91 = __nm_bofs(((t_90) as i128));
t_92 = __nm_bdec(t_91);
t_93 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t28b3afe4e9930f25(), t_92);
x_94 = { let mut __t = x_77; let __v = t_93; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_95 = __nm_cd7bbc4fbf5e9fd47();
t_96 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_95);
if (t_96) != 0 {
let mut r_99: Tstd_Option_ac72a09a;
{ let __nm_s = v_9.f_14.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_99 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_97: Tstrata_types_PrincipalId;
let mut t_98: Tstrata_types_Intent;
v_97 = __f0.clone();
t_98 = k_strata_kernel_holds_intent_of_c57e0e9d(v_9.f_3.clone());
r_99 = k_strata_kernel_agents_recheck_7d5b1f0e_u(a1.clone(), v_97, t_98);
}
_ => {
__nm_trap();
}
}
}
r_100 = r_99;
} else {
r_100 = __nm_ce976b50b3a22bcf2();
}
x_101 = r_100;
{ let __nm_s = x_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_257 = k_strata_kernel_holds_decide_2123c8c5_u_o9(a5, v_9, x_94, v_16, a2, a7, a1, a0, a4, a3);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_252: Arc<String>;
let mut t_253: Tstrata_types_ErrorKind;
let mut t_254: Arc<String>;
let mut t_255: Arc<String>;
let mut t_256: Tstrata_types_DomainError;
v_252 = __f0;
t_253 = __nm_ce07048f770b0559a();
t_254 = __nm_cat(__nm_tca550499791e4448(), &*{v_252});
t_255 = __nm_cat(a4.f_0, &*{t_254});
t_256 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_94, t_253, __nm_t3863f5117c082ce1(), t_255);
r_257 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_256)) };
}
_ => {
__nm_trap();
}
}
}
r_258 = r_257;
return r_258;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o9(mut a5: Tstrata_types_HoldDecision, mut v_9: Tstrata_types_HeldOperation, mut x_94: Arc<Vec<Tstrata_types_Check>>, mut v_16: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut a7: Tstd_Option_ac72a09a, mut a1: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut a4: Tstrata_types_HeldOperationId, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_102: Tstrata_types_HoldDecision;
let mut t_103: u8;
let mut r_107: Arc<Vec<Tstrata_types_Check>>;
let mut x_108: Arc<Vec<Tstrata_types_Check>>;
let mut t_109: Tstrata_types_HoldDecision;
let mut t_110: u8;
let mut r_251: Tstrata_types_Result_738e0f60;
let mut r_257: Tstrata_types_Result_738e0f60;
t_102 = __nm_cd7bbc4fbf5e9fd47();
t_103 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_102);
if (t_103) != 0 {
let mut r_106: Arc<Vec<Tstrata_types_Check>>;
{ let __nm_s = v_9.f_14.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_106 = x_94;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_104: Tstrata_types_PrincipalId;
let mut t_105: Tstrata_types_Check;
v_104 = __f0.clone();
t_105 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t3863f5117c082ce1(), v_104.f_0);
r_106 = { let mut __t = x_94; let __v = t_105; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_106;
} else {
r_107 = x_94;
}
x_108 = r_107;
t_109 = __nm_c6f2d7f44b6b80bef();
t_110 = k_strata_types_HoldDecision_eq_7f08681b_u(a5, t_109);
if (t_110) != 0 {
r_251 = k_strata_kernel_holds_decide_2123c8c5_u_o10(v_9, v_16, a2, a7, a1, x_108);
} else {
r_251 = k_strata_kernel_holds_decide_2123c8c5_u_o11(a1, a0, v_9, a4, x_108, a2, a3, v_16, a7);
}
r_257 = r_251;
return r_257;
}

pub fn k_strata_kernel_holds_file_a8909d19_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldChange, mut a5: Tstrata_types_CapabilityName, mut a6: Tstd_Option_f944c8a9, mut a7: Tstd_Option_1e1b3699) -> Tstrata_types_Result_738e0f60 {
let mut r_1: Tstd_Option_1e1b3699;
let mut x_2: Tstd_Option_1e1b3699;
let mut r_137: Tstrata_types_Result_738e0f60;
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_1 = __nm_c641457c101064e06();
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
let mut v_0: Tstrata_types_AgentCall;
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
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_9: Tstrata_types_PrincipalId;
v_9 = __f0.clone();
r_137 = k_strata_kernel_holds_file_a8909d19_u_o0(v_9, a6, a1, a5, a4, a0, a2, a3, a7, x_2);
}
_ => {
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
let mut t_4: Tstrata_types_ErrorKind;
let mut t_5: Tstrata_types_DomainError;
t_3 = k_strata_kernel_holds_file_a8909d19_u_k08b76974();
t_4 = __nm_cbc40585e8246c5b5();
t_5 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_3, t_4, __nm_t72a16d7fe911596f(), __nm_tbea32abdc5252542());
r_137 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_5)) };
}
}
}
return r_137;
}

pub fn k_strata_kernel_holds_file_a8909d19_u_o0(mut v_9: Tstrata_types_PrincipalId, mut a6: Tstd_Option_f944c8a9, mut a1: Tstrata_types_TenantState, mut a5: Tstrata_types_CapabilityName, mut a4: Tstrata_types_HeldChange, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a7: Tstd_Option_1e1b3699, mut x_2: Tstd_Option_1e1b3699) -> Tstrata_types_Result_738e0f60 {
let mut t_10: Arc<Vec<Tstrata_types_Check>>;
let mut t_11: Tstrata_types_Check;
let mut x_12: Arc<Vec<Tstrata_types_Check>>;
let mut r_14: Tstd_Option_ac72a09a;
let mut x_15: Tstd_Option_ac72a09a;
let mut r_136: Tstrata_types_Result_738e0f60;
let mut r_137: Tstrata_types_Result_738e0f60;
t_10 = k_strata_kernel_holds_file_a8909d19_u_k08b76974();
t_11 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t72a16d7fe911596f(), v_9.f_0.clone());
x_12 = { let mut __t = t_10; let __v = t_11; __nm_push("strata.kernel.holds.file", &mut __t, __v); __t };
{ let __nm_s = a6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f944c8a9::C0 => {
r_14 = k_strata_kernel_holds_approver_problem_c6c0a820_u(a1.f_5.clone(), a5.f_0.clone());
}
__nm_Tstd_Option_f944c8a9::C1(__f0) => {
r_14 = __nm_ce976b50b3a22bcf2();
}
_ => {
__nm_trap();
}
}
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_136 = k_strata_kernel_holds_file_a8909d19_u_o1(a1, x_12, a4, a0, a2, a3, a5, v_9, a7, x_2, a6);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_133: Arc<String>;
let mut t_134: Tstrata_types_ErrorKind;
let mut t_135: Tstrata_types_DomainError;
v_133 = __f0;
t_134 = __nm_cbc40585e8246c5b5();
t_135 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_12, t_134, __nm_t7c443be34c0b05f6(), v_133);
r_136 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_135)) };
}
_ => {
__nm_trap();
}
}
}
r_137 = r_136;
return r_137;
}

pub fn k_strata_kernel_holds_file_a8909d19_u_o1(mut a1: Tstrata_types_TenantState, mut x_12: Arc<Vec<Tstrata_types_Check>>, mut a4: Tstrata_types_HeldChange, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a5: Tstrata_types_CapabilityName, mut v_9: Tstrata_types_PrincipalId, mut a7: Tstd_Option_1e1b3699, mut x_2: Tstd_Option_1e1b3699, mut a6: Tstd_Option_f944c8a9) -> Tstrata_types_Result_738e0f60 {
let mut t_16: Tstd_Option_8d0e0e39;
let mut r_18: Arc<Vec<Tstrata_types_HeldOperation>>;
let mut x_19: Arc<Vec<Tstrata_types_HeldOperation>>;
let mut t_22: Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>;
let mut t_23: Arc<Vec<Tstrata_types_HeldOperation>>;
let mut x_24: Big;
let mut t_25: Big;
let mut t_26: u8;
let mut r_132: Tstrata_types_Result_738e0f60;
let mut r_136: Tstrata_types_Result_738e0f60;
t_16 = a1.f_5.f_23.clone();
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_18 = k_strata_kernel_holds_file_a8909d19_u_ke3d7f03e();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_17: Tstd_Map_1df81b76;
v_17 = __f0;
r_18 = k_std_map_values_074bcf29(v_17);
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
t_22 = { (Arc::new(move |_a0: Tstrata_types_HeldOperation| -> u8 { k_strata_kernel_holds_file_a8909d19_u_l_20(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>) };
t_23 = k_std_array_filter_006e2f36_u(t_22, x_19);
x_24 = __nm_bofu(((({t_23}.len() as u64)) as u128));
t_25 = k_strata_kernel_holds_MAX_PENDING_HOLDS_9b3aa698(0u8);
t_26 = __nm_ble(t_25, x_24.clone());
if (t_26) != 0 {
let mut t_27: Tstrata_types_ErrorKind;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Tstrata_types_DomainError;
t_27 = __nm_cfa2c4bd5bbabe6f5();
t_28 = __nm_bdec(x_24);
t_29 = __nm_cat(t_28, &*{" holds wait for a decision, the most a tenant keeps"});
t_30 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_12, t_27, __nm_tcb791d50719aa295(), t_29);
r_132 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_30)) };
} else {
r_132 = k_strata_kernel_holds_file_a8909d19_u_o2(a4, a0, a2, a3, x_12, a1, a5, v_9, a7, x_2, a6);
}
r_136 = r_132;
return r_136;
}

pub fn k_strata_kernel_holds_file_a8909d19_u_o2(mut a4: Tstrata_types_HeldChange, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut x_12: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_TenantState, mut a5: Tstrata_types_CapabilityName, mut v_9: Tstrata_types_PrincipalId, mut a7: Tstd_Option_1e1b3699, mut x_2: Tstd_Option_1e1b3699, mut a6: Tstd_Option_f944c8a9) -> Tstrata_types_Result_738e0f60 {
let mut t_31: Tstrata_types_Intent;
let mut t_32: Tstrata_types_Result_738e0f60;
let mut r_131: Tstrata_types_Result_738e0f60;
let mut r_132: Tstrata_types_Result_738e0f60;
t_31 = k_strata_kernel_holds_intent_of_c57e0e9d(a4.clone());
t_32 = k_strata_kernel_transition_transition_unhe_f2afef14_u(a0.clone(), t_31, a2.clone(), a3);
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_33: Tstrata_types_TransitionResult;
let mut x_34: Arc<Vec<Tstrata_types_Check>>;
let mut t_35: Tstrata_kernel_rules_Lookup;
let mut t_36: Tstrata_types_Result_e830d00b;
let mut r_129: Tstrata_types_Result_738e0f60;
v_33 = __f0;
x_34 = k_std_array_concat_a022c4f7_u(x_12, v_33.f_3);
t_35 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: a0.f_2 };
t_36 = k_strata_kernel_holds_input_hash_829adf54_u(t_35, a4.clone());
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_37: Arc<String>;
let mut t_38: Tstd_Option_8d0e0e39;
let mut r_40: Tstd_Map_1df81b76;
let mut x_41: Tstd_Map_1df81b76;
let mut t_42: Arc<Vec<Tstrata_types_HeldOperationId>>;
let mut t_43: u64;
let mut t_45: u64;
let mut t_46: u64;
let mut x_51: u64;
let mut t_52: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_71: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>;
let mut t_72: Arc<Vec<Tstd_Tuple2_e6fda874>>;
let mut t_73: Arc<Vec<Tstd_Tuple2_e6fda874>>;
let mut x_74: Tstd_Map_1df81b76;
let mut t_75: u64;
let mut t_76: Big;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_types_Result_07e2054f;
let mut r_83: Tstrata_types_HeldOperationId;
let mut x_84: Tstrata_types_HeldOperationId;
let mut t_85: i64;
let mut t_86: Big;
let mut t_87: i64;
let mut t_88: Big;
let mut x_89: Big;
let mut t_90: Big;
let mut t_91: u8;
let mut r_95: Big;
let mut x_96: Big;
let mut t_97: i64;
let mut x_98: Tstrata_types_Timestamp;
let mut t_99: Arc<String>;
let mut t_100: Big;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Tstrata_types_Check;
let mut x_111: Arc<Vec<Tstrata_types_Check>>;
let mut r_115: Tstd_Option_1e1b3699;
let mut x_116: Tstd_Option_1e1b3699;
let mut t_117: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_118: Tstrata_types_HoldState;
let mut t_119: Tstd_Option_1e1b3699;
let mut t_120: Tstd_Option_b2614e51;
let mut t_121: Tstd_Option_ac72a09a;
let mut t_122: Tstrata_types_HeldOperation;
let mut t_123: Tstd_Map_1df81b76;
let mut t_124: Tstd_Option_8d0e0e39;
let mut t_125: Tstrata_types_TenantSchema;
let mut t_126: Tstrata_types_Output;
let mut t_127: Tstrata_types_TransitionResult;
v_37 = __f0;
t_38 = a1.f_5.f_23.clone();
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_40 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_39: Tstd_Map_1df81b76;
v_39 = __f0;
r_40 = v_39;
}
_ => {
__nm_trap();
}
}
}
x_41 = r_40;
t_42 = k_std_map_keys_5249b320(x_41.clone());
t_43 = 0u64;
t_45 = 0u64;
t_46 = (t_42.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.holds.file");
let mut t_44: Tstrata_types_HeldOperationId;
let mut x_48: u64;
let mut t_49: u8;
let mut r_50: u64;
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = t_42[__nm_ix(t_45)].clone();
x_48 = k_strata_kernel_holds_number_of_8700ed1c(t_44);
t_49 = (((t_43) < (x_48)) as u8);
if (t_49) != 0 {
r_50 = x_48;
} else {
r_50 = t_43;
}
t_43 = r_50;
t_45 = (t_45).wrapping_add(1u64);
}
x_51 = t_43;
t_52 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_71 = { let __c0 = x_51; let __c1 = a2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_e6fda874| -> u8 { k_strata_kernel_holds_file_a8909d19_u_l_53(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>) };
t_72 = k_std_map_entries_8e3646ce(x_41);
t_73 = k_std_array_filter_3eb33eb5_u(t_71, t_72);
x_74 = k_std_map_of_entries_752415e7_u(t_52, t_73);
t_75 = (x_51).wrapping_add(1u64);
if ((((t_75) < (x_51)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.file", &*{"u64 overflow"});
} else {
}
t_76 = __nm_bofu(((t_75) as u128));
t_77 = __nm_bdec(t_76);
t_78 = __nm_cat(__nm_tae14f95ef1e200a3(), &*{t_77});
t_79 = k_strata_kernel_model_HeldOperationId_new_11c7084d(t_78);
{ let __nm_s = t_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_07e2054f::C0(__f0) => {
let mut v_80: Tstrata_types_HeldOperationId;
v_80 = __f0;
r_83 = v_80;
}
__nm_Tstrata_types_Result_07e2054f::C1(__f0) => {
let mut r_82: Tstrata_types_HeldOperationId;
__nm_fail("strata.kernel.holds.file", &*{"h-<n> is a hold id"});
r_83 = r_82;
}
_ => {
__nm_trap();
}
}
}
x_84 = r_83;
t_85 = a2.f_3.f_0.clone();
t_86 = __nm_bofs(((t_85) as i128));
t_87 = k_strata_kernel_holds_HOLD_LIFETIME_MS_9701f018(0u8);
t_88 = __nm_bofs(((t_87) as i128));
x_89 = __nm_badd(t_86, t_88);
t_90 = Big::S(9223372036854775807i64);
t_91 = __nm_blt(t_90, x_89.clone());
if (t_91) != 0 {
r_95 = Big::S(9223372036854775807i64);
} else {
let mut t_92: Big;
let mut t_93: u8;
let mut r_94: Big;
t_92 = k_strata_kernel_holds_file_a8909d19_u_k458e5e7d();
t_93 = __nm_blt(x_89.clone(), t_92);
if (t_93) != 0 {
r_94 = k_strata_kernel_holds_file_a8909d19_u_k458e5e7d();
} else {
r_94 = x_89;
}
r_95 = r_94;
}
x_96 = r_95;
if (((__nm_blt(x_96.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_96.clone())))) != 0 {
__nm_fail("strata.kernel.holds.file", &*{"i64 out of range"});
} else {
}
t_97 = ((__nm_btos(x_96)) as i64);
x_98 = Tstrata_types_Timestamp { f_0: t_97 };
t_99 = k_strata_kernel_holds_intent_name_02dcf8c8(a4.clone());
t_100 = __nm_bofs(((x_98.f_0.clone()) as i128));
t_101 = __nm_bdec(t_100);
t_102 = __nm_cat(__nm_t9c9381d9b589e7d5(), &*{t_101});
t_103 = __nm_cat(a5.f_0.clone(), &*{t_102});
t_104 = __nm_cat(__nm_t7d6594d8c52f183e(), &*{t_103});
t_105 = __nm_cat(t_99, &*{t_104});
t_106 = __nm_cat(__nm_t1e8a7e7236218ab0(), &*{t_105});
t_107 = __nm_cat(v_9.f_0.clone(), &*{t_106});
t_108 = __nm_cat(__nm_t845cbaf71d78daef(), &*{t_107});
t_109 = __nm_cat(x_84.f_0.clone(), &*{t_108});
t_110 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_tf8add3114588624c(), t_109);
x_111 = { let mut __t = x_34; let __v = t_110; __nm_push("strata.kernel.holds.file", &mut __t, __v); __t };
{ let __nm_s = a7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
let mut r_113: Tstd_Option_1e1b3699;
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_113 = __nm_c641457c101064e06();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_113 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_9.clone())) };
}
_ => {
__nm_trap();
}
}
}
r_115 = r_113;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_114: Tstrata_types_PrincipalId;
v_114 = __f0;
r_115 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_114)) };
}
_ => {
__nm_trap();
}
}
}
x_116 = r_115;
t_117 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_118 = __nm_c12ff9c9f6935d2ee();
t_119 = __nm_c641457c101064e06();
t_120 = __nm_c1fc3093bbf8bbf02();
t_121 = __nm_ce976b50b3a22bcf2();
t_122 = Tstrata_types_HeldOperation { f_0: x_84.clone(), f_1: a6, f_2: a5.clone(), f_3: a4, f_4: v_9, f_5: x_116, f_6: a2.f_3, f_7: x_98.clone(), f_8: v_37, f_9: 1u64, f_10: t_118, f_11: t_119, f_12: t_120, f_13: t_121, f_14: x_2 };
t_123 = k_std_map_insert_391452eb_u(t_117, x_74, x_84.clone(), t_122);
t_124 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_123)) };
t_125 = Tstrata_types_TenantSchema { f_23: t_124, ..a1.f_5.clone() };
t_126 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C11(x_84, a5, x_98)) };
t_127 = k_strata_kernel_holds_schema_transition_47fcf75e_u(a1, t_125, x_111, t_126);
r_129 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_127)) };
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_128: Tstrata_types_DomainError;
v_128 = __f0;
r_129 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_128)) };
}
_ => {
__nm_trap();
}
}
}
r_131 = r_129;
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_130: Tstrata_types_DomainError;
v_130 = __f0;
r_131 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_130)) };
}
_ => {
__nm_trap();
}
}
}
r_132 = r_131;
return r_132;
}

pub fn k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(mut a0: u8) -> Arc<String> {
return __nm_t5faeb39bbbb64e58();
}

pub fn k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc(mut a0: u8) -> Arc<String> {
return __nm_t33385edeb2260352();
}

pub fn k_strata_kernel_summary_Recount_add_60caf3e1_u(mut a0: Tstrata_kernel_summary_Recount, mut a1: Arc<Vec<Tstrata_types_Record>>) -> Tstrata_kernel_summary_Recount {
let mut t_0: Tstrata_kernel_summary_Recount;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.summary.Recount.add");
let mut t_1: Tstrata_types_Record;
let mut x_5: u64;
let mut t_6: Tstrata_types_QueryDef;
let mut t_7: u8;
let mut r_16: Tstrata_kernel_summary_Recount;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
x_5 = (t_0.f_3).wrapping_add(1u64);
t_6 = t_0.f_0.f_0.clone();
t_7 = k_strata_kernel_summary_selected_935e2e75_u(t_6, t_1.clone());
if (t_7) != 0 {
let mut t_8: Tstrata_types_AggregateDef;
let mut x_9: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
let mut t_10: Big;
let mut x_11: Big;
let mut t_12: Tstrata_types_AggregateDef;
let mut t_13: Big;
let mut t_14: i128;
let mut x_15: Tstd_Map_70813393;
t_8 = t_0.f_0.f_1.clone();
x_9 = k_strata_kernel_summary_group_keys_9c9ebc17_u(t_1.clone(), t_8, t_0.f_1.clone());
t_10 = __nm_bofu((((x_9.len() as u64)) as u128));
x_11 = k_std_int_max_e3d80f03_u(t_0.f_4, t_10);
t_12 = t_0.f_0.f_1.clone();
t_13 = Big::S(1i64);
if (((__nm_blt(t_13.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Recount.add", &*{"i128 out of range"});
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
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstrata_types_SummaryGroup>>;
let mut t_4: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524>;
let mut t_5: Arc<Vec<Tstd_Tuple2_2dbfe524>>;
let mut t_6: u64;
let mut t_7: u64;
let mut t_9: Tstd_Map_37b1562c;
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
let mut t_3: Arc<String>;
t_3 = k_strata_kernel_summary_group_id_cddc7b72(a0.f_0.clone());
return Tstd_Tuple2_2dbfe524 { f_0: t_3, f_1: a0 };
}

pub fn k_strata_kernel_summary_build_in_commit_be172949_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<String>, mut a3: Tstd_Map_3aa39e81) -> Tstd_Option_00c91c4d {
let mut t_0: Tstd_Option_35bbee93;
let mut r_35: Tstd_Option_00c91c4d;
t_0 = k_strata_kernel_summary_Recount_new_607fe1ea_u(a1.clone(), a2);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_35bbee93::C0 => {
r_35 = __nm_c70eee0b48a4d70a7();
}
__nm_Tstd_Option_35bbee93::C1(__f0) => {
let mut v_1: Tstrata_kernel_summary_Recount;
let mut x_2: Tstrata_types_ObjectTypeId;
let mut t_3: Tstrata_types_Result_ead41353;
let mut r_34: Tstd_Option_00c91c4d;
v_1 = __f0;
x_2 = k_strata_kernel_summary_Recount_object_9e8c453a(v_1.clone());
t_3 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0, x_2.clone());
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_4: Arc<Vec<Tstrata_types_Record>>;
let mut t_14: Arc<dyn Fn(Tstrata_types_Record) -> u8>;
let mut x_15: Arc<Vec<Tstrata_types_Record>>;
let mut t_16: Arc<Vec<Tstd_Tuple2_ad008f3c>>;
let mut t_17: Arc<Vec<Tstrata_types_Record>>;
let mut t_18: Arc<Vec<Tstrata_types_Record>>;
let mut t_20: u64;
let mut t_21: u64;
let mut x_28: Arc<Vec<Tstrata_types_Record>>;
let mut t_29: Arc<Vec<Tstrata_types_Record>>;
let mut x_30: Tstrata_kernel_summary_Recount;
let mut t_31: Tstrata_types_SummaryState;
let mut t_32: Tstd_Tuple2_0451acd2;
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
let mut t_19: Tstd_Tuple2_ad008f3c;
let mut t_23: Tstrata_types_ObjectTypeId;
let mut t_24: u8;
let mut r_27: Arc<Vec<Tstrata_types_Record>>;
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_16[__nm_ix(t_20)].clone();
t_23 = t_19.f_0.f_0;
t_24 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_23, x_2.clone());
if (t_24) != 0 {
let mut r_26: Arc<Vec<Tstrata_types_Record>>;
{ let __nm_s = t_19.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_26 = t_18;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_25: Tstrata_types_Record;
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
r_34 = __nm_c70eee0b48a4d70a7();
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

pub fn k_strata_kernel_summary_contribute_d04267b6_u(mut a0: Tstd_Map_70813393, mut a1: Tstrata_kernel_summary_Declared, mut a2: Tstd_Map_a09e0c29, mut a3: Tstrata_types_Record, mut a4: i128, mut a5: Big) -> Tstd_Tuple2_5c771781 {
let mut t_0: u8;
let mut t_1: u8;
let mut r_41: Tstd_Tuple2_5c771781;
t_0 = k_strata_kernel_summary_selected_935e2e75_u(a1.f_0.clone(), a3.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
let mut t_2: Tstrata_types_Result_bf6b37d9;
t_2 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
r_41 = Tstd_Tuple2_5c771781 { f_0: t_2, f_1: a0 };
} else {
let mut x_3: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
let mut t_4: Tstd_Option_e029f5cd;
let mut r_40: Tstd_Tuple2_5c771781;
x_3 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a3.clone(), a1.f_1.clone(), a2.clone());
t_4 = a1.f_2.f_1.clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
let mut t_5: Tstrata_types_Result_bf6b37d9;
let mut t_6: Tstd_Map_70813393;
t_5 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
t_6 = k_strata_kernel_summary_count_in_f7b5c95d_u(a0, a1.f_1, a2, a3, x_3, a4);
r_40 = Tstd_Tuple2_5c771781 { f_0: t_5, f_1: t_6 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_7: u32;
let mut t_8: Big;
let mut t_9: i128;
let mut t_10: u8;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: Big;
let mut t_15: u8;
let mut t_16: u8;
let mut t_17: u8;
let mut r_39: Tstd_Tuple2_5c771781;
v_7 = __f0;
t_8 = Big::S(0i64);
if (((__nm_blt(t_8.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_8.clone())))) != 0 {
__nm_fail("strata.kernel.summary.contribute", &*{"i128 out of range"});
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
let mut t_18: Tstrata_types_ErrorKind;
let mut t_19: Arc<String>;
let mut t_20: u64;
let mut t_21: Big;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Big;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Big;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Tstrata_types_DomainError;
let mut t_36: Tstrata_types_Result_bf6b37d9;
t_18 = __nm_cfa2c4bd5bbabe6f5();
t_19 = k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(0u8);
t_20 = a3.f_0.f_0;
t_21 = __nm_bofu(((t_20) as u128));
t_22 = __nm_bdec(t_21);
t_23 = __nm_cat(__nm_tb17a16d5e0362068(), &*{t_22});
t_24 = __nm_cat(t_23, &*{" counts toward "});
t_25 = __nm_bofu(((({x_3}.len() as u64)) as u128));
t_26 = __nm_bdec(t_25);
t_27 = __nm_cat(t_24, &*{t_26});
t_28 = __nm_cat(t_27, &*{" groups of summary "});
t_29 = k_strata_kernel_summary_Declared_key_486709be(a1);
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = __nm_cat(t_30, &*{", more than its fan-out cap of "});
t_32 = __nm_bofu(((v_7) as u128));
t_33 = __nm_bdec(t_32);
t_34 = __nm_cat(t_31, &*{t_33});
t_35 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_18, t_19, t_34);
t_36 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_35)) };
r_39 = Tstd_Tuple2_5c771781 { f_0: t_36, f_1: a0 };
} else {
let mut t_37: Tstrata_types_Result_bf6b37d9;
let mut t_38: Tstd_Map_70813393;
t_37 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
t_38 = k_strata_kernel_summary_count_in_f7b5c95d_u(a0, a1.f_1, a2, a3, x_3, a4);
r_39 = Tstd_Tuple2_5c771781 { f_0: t_37, f_1: t_38 };
}
r_40 = r_39;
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

fn k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d() -> Tstrata_types_Result_bf6b37d9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d, k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d__nm_init)) }

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u(mut a0: Tstd_Map_70813393, mut a1: Tstrata_types_AggregateDef, mut a2: Tstd_Map_a09e0c29, mut a3: Tstrata_types_Record, mut a4: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>, mut a5: i128) -> Tstd_Map_70813393 {
let mut x_0: Tstd_Option_e67dac91;
let mut r_2: Tstd_Option_c822ccc5;
let mut x_3: Tstd_Option_c822ccc5;
let mut x_4: Tstrata_types_AggregateKind;
let mut t_5: Tstd_Map_70813393;
let mut t_7: u64;
let mut t_8: u64;
x_0 = a1.f_2;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_2 = __nm_c12b78aca4344a45f();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_1: Tstrata_types_FieldId;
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
let mut t_6: Arc<Vec<Tstrata_types_Value>>;
let mut t_10: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut t_11: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>;
let mut t_12: Tstd_Option_f4e30456;
let mut r_21: Tstrata_kernel_summary_Acc;
let mut x_22: Tstrata_kernel_summary_Acc;
let mut t_23: i128;
let mut x_24: i128;
let mut r_27: i128;
let mut x_28: i128;
let mut r_51: i128;
let mut x_52: i128;
let mut r_83: Tstd_Map_787012b6;
let mut x_84: Tstd_Map_787012b6;
let mut x_85: Tstrata_kernel_summary_Acc;
let mut t_86: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut t_87: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>;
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
let mut t_13: Big;
let mut t_14: i128;
let mut t_15: Big;
let mut t_16: i128;
let mut t_17: Big;
let mut t_18: i128;
let mut t_19: Tstd_Map_787012b6;
t_13 = Big::S(0i64);
if (((__nm_blt(t_13.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 out of range"});
} else {
}
t_14 = ((__nm_btos(t_13)) as i128);
t_15 = Big::S(0i64);
if (((__nm_blt(t_15.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_15.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 out of range"});
} else {
}
t_16 = ((__nm_btos(t_15)) as i128);
t_17 = Big::S(0i64);
if (((__nm_blt(t_17.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 out of range"});
} else {
}
t_18 = ((__nm_btos(t_17)) as i128);
t_19 = k_std_map_empty_7a2b7f79();
r_21 = Tstrata_kernel_summary_Acc { f_0: t_14, f_1: t_16, f_2: t_18, f_3: t_19 };
}
__nm_Tstd_Option_f4e30456::C1(__f0) => {
let mut v_20: Tstrata_kernel_summary_Acc;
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
if ((((((((x_22.f_0.clone()) ^ (t_23))) & (((a5) ^ (t_23))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 overflow"});
} else {
}
x_24 = t_23;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_27 = x_22.f_1.clone();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut t_26: i128;
t_26 = (x_22.f_1.clone()).wrapping_add(a5);
if ((((((((x_22.f_1.clone()) ^ (t_26))) & (((a5) ^ (t_26))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 overflow"});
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
r_51 = x_22.f_2.clone();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_29: Tstrata_types_Value;
v_29 = __f0.clone();
r_51 = k_strata_kernel_summary_count_in_f7b5c95d_u_o0(x_4.clone(), v_29, a5, x_22.clone());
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
let mut v_53: Tstrata_types_Value;
v_53 = __f0.clone();
r_83 = k_strata_kernel_summary_count_in_f7b5c95d_u_o1(x_4.clone(), x_22, v_53, a5);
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

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u_o0(mut x_4: Tstrata_types_AggregateKind, mut v_29: Tstrata_types_Value, mut a5: i128, mut x_22: Tstrata_kernel_summary_Acc) -> i128 {
let mut r_50: i128;
let mut r_51: i128;
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C1 => {
let mut r_39: i128;
{ let __nm_s = v_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_31: i64;
let mut t_32: i128;
let mut t_33: i128;
let mut t_34: i128;
v_31 = __f0;
t_32 = ((v_31) as i128);
t_33 = (a5).wrapping_mul(t_32);
if ((((((a5) == ((340282366920938463463374607431768211455u128 as i128))) as u8)) & ((((t_32) == ((170141183460469231731687303715884105728u128 as i128))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 overflow"});
} else {
if ((((a5) != ((0u128 as i128))) as u8)) != 0 {
if ((((((t_33) / (a5))) != (t_32)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 overflow"});
} else {
}
} else {
}
}
t_34 = (x_22.f_2.clone()).wrapping_add(t_33);
if ((((((((x_22.f_2) ^ (t_34))) & (((t_33) ^ (t_34))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 overflow"});
} else {
}
r_39 = t_34;
}
_ => {
r_39 = x_22.f_2;
}
}
}
r_50 = r_39;
}
__nm_Tstrata_types_AggregateKind::C2 => {
let mut r_49: i128;
{ let __nm_s = v_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_41: i64;
let mut t_42: i128;
let mut t_43: i128;
let mut t_44: i128;
v_41 = __f0;
t_42 = ((v_41) as i128);
t_43 = (a5).wrapping_mul(t_42);
if ((((((a5) == ((340282366920938463463374607431768211455u128 as i128))) as u8)) & ((((t_42) == ((170141183460469231731687303715884105728u128 as i128))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 overflow"});
} else {
if ((((a5) != ((0u128 as i128))) as u8)) != 0 {
if ((((((t_43) / (a5))) != (t_42)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 overflow"});
} else {
}
} else {
}
}
t_44 = (x_22.f_2.clone()).wrapping_add(t_43);
if ((((((((x_22.f_2) ^ (t_44))) & (((t_43) ^ (t_44))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 overflow"});
} else {
}
r_49 = t_44;
}
_ => {
r_49 = x_22.f_2;
}
}
}
r_50 = r_49;
}
_ => {
r_50 = x_22.f_2;
}
}
}
r_51 = r_50;
return r_51;
}

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u_o1(mut x_4: Tstrata_types_AggregateKind, mut x_22: Tstrata_kernel_summary_Acc, mut v_53: Tstrata_types_Value, mut a5: i128) -> Tstd_Map_787012b6 {
let mut r_82: Tstd_Map_787012b6;
let mut r_83: Tstd_Map_787012b6;
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C3 => {
let mut t_54: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut t_55: Tstd_Option_187c1f22;
let mut r_58: i128;
let mut x_59: i128;
let mut t_60: i128;
let mut x_61: i128;
let mut t_62: Big;
let mut t_63: i128;
let mut t_64: u8;
let mut r_67: Tstd_Map_787012b6;
t_54 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_55 = k_std_map_get_ad644dec_u(t_54, x_22.f_3.clone(), v_53.clone());
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_187c1f22::C0 => {
let mut t_56: Big;
t_56 = Big::S(0i64);
if (((__nm_blt(t_56.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_56.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 out of range"});
} else {
}
r_58 = ((__nm_btos(t_56)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
let mut v_57: i128;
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
__nm_fail("strata.kernel.summary.count_in", &*{"i128 overflow"});
} else {
}
x_61 = t_60;
t_62 = Big::S(0i64);
if (((__nm_blt(t_62.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_62.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 out of range"});
} else {
}
t_63 = ((__nm_btos(t_62)) as i128);
t_64 = (((x_61) == (t_63)) as u8);
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
t_65 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_67 = k_std_map_remove_a2a9cecd_u(t_65, x_22.f_3, v_53);
} else {
let mut t_66: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
t_66 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_67 = k_std_map_insert_a1f5ebd0_u(t_66, x_22.f_3, v_53, x_61);
}
r_82 = r_67;
}
__nm_Tstrata_types_AggregateKind::C4 => {
let mut t_68: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut t_69: Tstd_Option_187c1f22;
let mut r_72: i128;
let mut x_73: i128;
let mut t_74: i128;
let mut x_75: i128;
let mut t_76: Big;
let mut t_77: i128;
let mut t_78: u8;
let mut r_81: Tstd_Map_787012b6;
t_68 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_69 = k_std_map_get_ad644dec_u(t_68, x_22.f_3.clone(), v_53.clone());
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_187c1f22::C0 => {
let mut t_70: Big;
t_70 = Big::S(0i64);
if (((__nm_blt(t_70.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_70.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 out of range"});
} else {
}
r_72 = ((__nm_btos(t_70)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
let mut v_71: i128;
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
__nm_fail("strata.kernel.summary.count_in", &*{"i128 overflow"});
} else {
}
x_75 = t_74;
t_76 = Big::S(0i64);
if (((__nm_blt(t_76.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_76.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{"i128 out of range"});
} else {
}
t_77 = ((__nm_btos(t_76)) as i128);
t_78 = (((x_75) == (t_77)) as u8);
if (t_78) != 0 {
let mut t_79: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
t_79 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_81 = k_std_map_remove_a2a9cecd_u(t_79, x_22.f_3, v_53);
} else {
let mut t_80: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
t_80 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_81 = k_std_map_insert_a1f5ebd0_u(t_80, x_22.f_3, v_53, x_75);
}
r_82 = r_81;
}
_ => {
r_82 = x_22.f_3;
}
}
}
r_83 = r_82;
return r_83;
}

pub fn k_strata_kernel_summary_drop_op_5e834778_u(mut a0: Arc<String>, mut a1: Tstrata_types_SchemaVersion) -> Tstrata_types_DeltaOp {
let mut t_0: Tstrata_types_SummaryChange;
let mut t_1: Tstrata_types_SummaryDelta;
t_0 = __nm_ce754c02a93e4278f();
t_1 = Tstrata_types_SummaryDelta { f_0: a0, f_1: a1, f_2: t_0 };
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_1)) };
}

pub fn k_strata_kernel_summary_fan_out_of_39fb5deb_u(mut a0: Tstrata_kernel_summary_Declared, mut a1: Tstd_Map_a09e0c29, mut a2: Tstrata_types_Record) -> Big {
let mut t_0: u8;
let mut r_2: Big;
t_0 = k_strata_kernel_summary_selected_935e2e75_u(a0.f_0, a2.clone());
if (t_0) != 0 {
let mut t_1: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
t_1 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a2, a0.f_1, a1);
r_2 = __nm_bofu(((({t_1}.len() as u64)) as u128));
} else {
r_2 = Big::S(0i64);
}
return r_2;
}

pub fn k_strata_kernel_summary_fingerprint_b7fb0d1c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared) -> Arc<String> {
let mut t_0: Tstrata_types_AggregateId;
let mut t_1: Tstrata_types_AggregateKind;
let mut t_2: Tstd_Option_e67dac91;
let mut t_3: Tstd_Option_e67dac91;
let mut t_4: Tstd_Option_e67dac91;
let mut t_5: Tstd_Option_e029f5cd;
let mut t_6: u8;
let mut t_7: u32;
let mut t_8: Tstd_Option_d2b846bf;
let mut t_9: Tstd_Option_2ff8609c;
let mut r_13: Tstd_Option_2ff8609c;
let mut x_14: Tstrata_types_AggregateDef;
let mut x_15: Tstd_Map_a09e0c29;
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>;
let mut t_17: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_18: Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json>;
let mut t_19: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>;
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>;
let mut t_21: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>>;
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>;
let mut t_23: Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>;
let mut t_24: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json>;
let mut t_25: Tstrata_types_ObjectTypeId;
let mut t_26: Tstd_Option_28e54c83;
let mut t_27: Arc<Vec<Tstd_Tuple2_51a06575>>;
let mut t_28: Tstd_Tuple4_c8c9642c;
let mut t_29: Tstrata_types_Json;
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
r_13 = __nm_c25ed20748078e4a5();
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
let mut v_10: Tstrata_types_SummaryDecl;
let mut t_11: Tstd_Set_a4e5261e;
let mut t_12: Tstrata_types_SummaryDecl;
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

pub fn k_strata_kernel_summary_maintain_32b32b98_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut r_311: Tstd_Tuple2_e69f42ba;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_0: Tstrata_types_Result_bf6b37d9;
t_0 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
r_311 = Tstd_Tuple2_e69f42ba { f_0: t_0, f_1: a1 };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_1: Tstrata_types_TenantState;
v_1 = __f0.clone();
r_311 = k_strata_kernel_summary_maintain_32b32b98_u_o0(v_1, a0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_311;
}

fn k_strata_kernel_summary_maintain_32b32b98_u_k15b30178__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k15b30178() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_summary_maintain_32b32b98_u_k15b30178, k_strata_kernel_summary_maintain_32b32b98_u_k15b30178__nm_init)) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7__nm_init() -> Tstrata_types_SummaryChange {
return Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C1(0u8)) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7() -> Tstrata_types_SummaryChange { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7, k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7__nm_init)) }

fn k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed() -> Arc<Vec<Tstrata_types_DeltaOp>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed, k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed__nm_init)) }

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o0(mut v_1: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut x_2: Tstrata_kernel_rules_Lookup;
let mut x_3: Tstrata_types_TenantSchema;
let mut x_4: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_5: Tstd_Option_7beab53f;
let mut t_6: Tstd_Option_7beab53f;
let mut t_8: u64;
let mut t_9: u64;
let mut x_27: Tstd_Option_7beab53f;
let mut x_28: Tstd_Map_e838bb02;
let mut r_30: Tstrata_types_TenantSchema;
let mut x_31: Tstrata_types_TenantSchema;
let mut x_32: Tstd_Map_e838bb02;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: u8;
let mut r_38: u8;
let mut r_310: Tstd_Tuple2_e69f42ba;
let mut r_311: Tstd_Tuple2_e69f42ba;
x_2 = Tstrata_kernel_rules_Lookup { f_0: v_1.clone(), f_1: a0.f_2.clone() };
x_3 = v_1.f_5.clone();
x_4 = a1.f_0.f_5.clone();
t_5 = __nm_ce4a2a5031b2af0f3();
t_6 = t_5;
t_8 = 0u64;
t_9 = (x_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_7: Tstrata_types_DeltaOp;
let mut r_26: Tstd_Option_7beab53f;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = x_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
let mut v_12: Tstrata_types_TenantSchema;
v_12 = __f0;
r_26 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_12)) };
}
_ => {
r_26 = t_6;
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
let mut v_29: Tstrata_types_TenantSchema;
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
let mut t_36: Big;
let mut t_37: Big;
t_36 = k_std_map_size_69493af4(x_32.clone());
t_37 = Big::S(0i64);
r_38 = __nm_beq(t_36, t_37);
} else {
r_38 = 0u8;
}
if (r_38) != 0 {
let mut t_39: Tstrata_types_Result_bf6b37d9;
t_39 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
r_310 = Tstd_Tuple2_e69f42ba { f_0: t_39, f_1: a1 };
} else {
r_310 = k_strata_kernel_summary_maintain_32b32b98_u_o1(x_4, x_27, x_3, x_32, a0, v_1, x_2, x_31, a1, x_28);
}
r_311 = r_310;
return r_311;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o1(mut x_4: Arc<Vec<Tstrata_types_DeltaOp>>, mut x_27: Tstd_Option_7beab53f, mut x_3: Tstrata_types_TenantSchema, mut x_32: Tstd_Map_e838bb02, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut x_2: Tstrata_kernel_rules_Lookup, mut x_31: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TransitionResult, mut x_28: Tstd_Map_e838bb02) -> Tstd_Tuple2_e69f42ba {
let mut t_40: Tstd_Map_3aa39e81;
let mut t_41: Tstd_Map_3aa39e81;
let mut t_43: u64;
let mut t_44: u64;
let mut x_74: Tstd_Map_3aa39e81;
let mut t_75: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_76: Arc<Vec<Tstd_Tuple2_da862ef4>>;
let mut t_78: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId>;
let mut t_79: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_80: u64;
let mut t_81: u64;
let mut x_83: Tstd_Set_ea0251ef;
let mut r_309: Tstd_Tuple2_e69f42ba;
let mut r_310: Tstd_Tuple2_e69f42ba;
t_40 = k_std_map_empty_8dff5603();
t_41 = t_40;
t_43 = 0u64;
t_44 = (x_4.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_42: Tstrata_types_DeltaOp;
let mut r_73: Tstd_Map_3aa39e81;
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = x_4[__nm_ix(t_43)].clone();
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
let mut v_50: Tstrata_types_Record;
let mut t_51: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_52: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_53: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_54: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_55: Tstd_Tuple2_da862ef4;
let mut t_56: Tstd_Option_f8e46209;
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
let mut v_57: Tstrata_types_ObjectTypeId;
let mut v_58: Tstrata_types_RecordId;
let mut t_59: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_60: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_61: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_62: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_63: Tstd_Tuple2_da862ef4;
let mut t_64: Tstd_Option_f8e46209;
v_57 = __f0;
v_58 = __f1;
t_59 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_60 = k_std_Tuple2_cmp_5f72b2af(t_59);
t_61 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_62 = (&*(t_60))(t_61);
t_63 = Tstd_Tuple2_da862ef4 { f_0: v_57, f_1: v_58 };
t_64 = __nm_c2ad431bdd3230290();
r_73 = k_std_map_insert_29d0893e_u(t_62, t_41, t_63, t_64);
}
_ => {
r_73 = t_41;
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
r_309 = k_strata_kernel_summary_maintain_32b32b98_u_o2(x_3, x_32, a0, v_1, x_2, x_31, x_74, x_4, a1);
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
let mut v_184: Tstrata_types_TenantSchema;
v_184 = __f0;
r_309 = k_strata_kernel_summary_maintain_32b32b98_u_o4(v_184, x_28, x_32, x_3, x_83, a0, v_1, x_2, x_74, x_4, a1);
}
_ => {
__nm_trap();
}
}
}
r_310 = r_309;
return r_310;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o2(mut x_3: Tstrata_types_TenantSchema, mut x_32: Tstd_Map_e838bb02, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut x_2: Tstrata_kernel_rules_Lookup, mut x_31: Tstrata_types_TenantSchema, mut x_74: Tstd_Map_3aa39e81, mut x_4: Arc<Vec<Tstrata_types_DeltaOp>>, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut x_84: Tstrata_types_SchemaVersion;
let mut t_85: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_86: Tstrata_types_Result_96164c01;
let mut t_87: Tstrata_types_Result_96164c01;
let mut t_89: u64;
let mut t_90: u64;
let mut r_183: Tstd_Tuple2_e69f42ba;
let mut r_309: Tstd_Tuple2_e69f42ba;
x_84 = x_3.f_0;
t_85 = k_std_map_entries_0733fae9(x_32);
t_86 = k_strata_kernel_summary_maintain_32b32b98_u_k56122e69();
t_87 = t_86;
t_89 = 0u64;
t_90 = (t_85.len() as u64);
'l_L_91: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_88: Tstd_Tuple2_adeac801;
let mut r_175: Tstrata_types_Result_96164c01;
if ((((t_89) >= (t_90)) as u8)) != 0 {
break 'l_L_91;
} else {
}
t_88 = t_85[__nm_ix(t_89)].clone();
{ let __nm_s = t_87.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
let mut v_92: Arc<Vec<Tstrata_types_DeltaOp>>;
v_92 = __f0.clone();
r_175 = k_strata_kernel_summary_maintain_32b32b98_u_o3(a0.clone(), v_1.clone(), t_88, x_2.clone(), x_31.clone(), x_74.clone(), x_84.clone(), v_92);
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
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
let mut v_176: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_177: Tstrata_types_Result_bf6b37d9;
let mut t_178: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_179: Tstrata_types_StateDelta;
let mut t_180: Tstrata_types_TransitionResult;
v_176 = __f0;
t_177 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
t_178 = k_std_array_concat_a6e108f0_u(x_4, v_176);
t_179 = Tstrata_types_StateDelta { f_5: t_178, ..a1.f_0 };
t_180 = Tstrata_types_TransitionResult { f_0: t_179, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_183 = Tstd_Tuple2_e69f42ba { f_0: t_177, f_1: t_180 };
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
let mut v_181: Tstrata_types_DomainError;
let mut t_182: Tstrata_types_Result_bf6b37d9;
v_181 = __f0;
t_182 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_181)) };
r_183 = Tstd_Tuple2_e69f42ba { f_0: t_182, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_183;
return r_309;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o3(mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut t_88: Tstd_Tuple2_adeac801, mut x_2: Tstrata_kernel_rules_Lookup, mut x_31: Tstrata_types_TenantSchema, mut x_74: Tstd_Map_3aa39e81, mut x_84: Tstrata_types_SchemaVersion, mut v_92: Arc<Vec<Tstrata_types_DeltaOp>>) -> Tstrata_types_Result_96164c01 {
let mut t_93: u8;
let mut r_94: Tstd_Option_00c91c4d;
let mut x_95: Tstd_Option_00c91c4d;
let mut r_173: Tstrata_types_Result_96164c01;
let mut r_175: Tstrata_types_Result_96164c01;
t_93 = k_strata_kernel_summary_unready_e9dcae5c_u(a0, v_1, t_88.f_0.clone());
if (t_93) != 0 {
r_94 = k_strata_kernel_summary_build_in_commit_be172949_u(x_2.clone(), x_31.clone(), t_88.f_0.clone(), x_74.clone());
} else {
r_94 = __nm_c70eee0b48a4d70a7();
}
x_95 = r_94;
{ let __nm_s = x_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_00c91c4d::C0 => {
let mut t_96: Tstrata_types_QueryDef;
let mut t_97: Tstrata_types_AggregateDef;
let mut x_98: Tstd_Map_a09e0c29;
let mut t_99: Arc<Vec<Tstd_Tuple2_ad008f3c>>;
let mut t_100: Tstrata_types_Result_b549d27f;
let mut t_101: Tstrata_types_Result_b549d27f;
let mut t_103: u64;
let mut t_104: u64;
let mut r_169: Tstrata_types_Result_96164c01;
t_96 = t_88.f_1.f_0.clone();
t_97 = t_88.f_1.f_1.clone();
x_98 = k_strata_kernel_summary_types_of_0fb3112a_u(x_31, t_96, t_97);
t_99 = k_std_map_entries_cec10773(x_74);
t_100 = k_strata_kernel_summary_maintain_32b32b98_u_k1e19d28b();
t_101 = t_100;
t_103 = 0u64;
t_104 = (t_99.len() as u64);
'l_L_105: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_102: Tstd_Tuple2_ad008f3c;
let mut r_155: Tstrata_types_Result_b549d27f;
if ((((t_103) >= (t_104)) as u8)) != 0 {
break 'l_L_105;
} else {
}
t_102 = t_99[__nm_ix(t_103)].clone();
{ let __nm_s = t_101.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_b549d27f::C0(__f0) => {
let mut v_106: Tstd_Map_70813393;
let mut t_107: Tstrata_types_ObjectTypeId;
let mut t_108: Tstrata_types_QueryDef;
let mut t_109: u8;
let mut t_110: u8;
let mut r_153: Tstrata_types_Result_b549d27f;
v_106 = __f0.clone();
t_107 = t_102.f_0.f_0.clone();
t_108 = t_88.f_1.f_0.clone();
t_109 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_107, t_108.f_1);
t_110 = ((t_109) ^ (1u8));
if (t_110) != 0 {
r_153 = t_101;
} else {
let mut r_112: u8;
let mut x_113: u8;
let mut t_114: Tstrata_types_ObjectTypeId;
let mut t_115: Tstrata_types_RecordId;
let mut t_116: Tstrata_types_Result_0fb4ac60;
let mut r_120: Tstrata_types_Result_0fb4ac60;
let mut r_152: Tstrata_types_Result_b549d27f;
{ let __nm_s = t_102.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_112 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_111: Tstrata_types_Record;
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
let mut v_117: Tstd_Option_f8e46209;
v_117 = __f0;
r_120 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_117)) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_118: Tstrata_types_DomainError;
let mut r_119: Tstrata_types_Result_0fb4ac60;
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
let mut v_121: Tstd_Option_f8e46209;
let mut r_123: Big;
let mut x_124: Big;
let mut r_150: Tstrata_types_Result_b549d27f;
v_121 = __f0;
{ let __nm_s = v_121.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_123 = Big::S(0i64);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_122: Tstrata_types_Record;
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
let mut r_132: Tstrata_types_Result_b549d27f;
{ let __nm_s = t_102.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_132 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(v_106)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_125: Tstrata_types_Record;
let mut t_126: Big;
let mut t_127: i128;
let mut t_128: Tstd_Tuple2_5c771781;
let mut r_131: Tstrata_types_Result_b549d27f;
v_125 = __f0;
t_126 = Big::S(1i64);
if (((__nm_blt(t_126.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_126.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*{"i128 out of range"});
} else {
}
t_127 = ((__nm_btos(t_126)) as i128);
t_128 = k_strata_kernel_summary_contribute_d04267b6_u(v_106, t_88.f_1.clone(), x_98.clone(), v_125, t_127, x_124);
{ let __nm_s = t_128.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_131 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_128.f_1)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_130: Tstrata_types_DomainError;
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
let mut v_133: Tstrata_types_Record;
let mut t_134: Big;
let mut t_135: i128;
let mut t_136: i128;
let mut t_137: Big;
let mut t_138: Tstd_Tuple2_5c771781;
let mut r_149: Tstrata_types_Result_b549d27f;
v_133 = __f0;
t_134 = Big::S(1i64);
if (((__nm_blt(t_134.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_134.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*{"i128 out of range"});
} else {
}
t_135 = ((__nm_btos(t_134)) as i128);
t_136 = ((0u128 as i128)).wrapping_sub(t_135);
t_137 = Big::S(0i64);
t_138 = k_strata_kernel_summary_contribute_d04267b6_u(v_106, t_88.f_1.clone(), x_98.clone(), v_133, t_136, t_137);
{ let __nm_s = t_138.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut r_147: Tstrata_types_Result_b549d27f;
{ let __nm_s = t_102.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_147 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_138.f_1)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_140: Tstrata_types_Record;
let mut t_141: Big;
let mut t_142: i128;
let mut t_143: Tstd_Tuple2_5c771781;
let mut r_146: Tstrata_types_Result_b549d27f;
v_140 = __f0;
t_141 = Big::S(1i64);
if (((__nm_blt(t_141.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_141.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*{"i128 out of range"});
} else {
}
t_142 = ((__nm_btos(t_141)) as i128);
t_143 = k_strata_kernel_summary_contribute_d04267b6_u(t_138.f_1, t_88.f_1.clone(), x_98.clone(), v_140, t_142, x_124);
{ let __nm_s = t_143.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_146 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_143.f_1)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_145: Tstrata_types_DomainError;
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
let mut v_148: Tstrata_types_DomainError;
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
let mut v_151: Tstrata_types_DomainError;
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
let mut v_156: Tstd_Map_70813393;
let mut x_157: Arc<Vec<Tstrata_types_SummaryGroup>>;
let mut t_158: Big;
let mut t_159: Big;
let mut t_160: u8;
let mut t_161: u8;
let mut r_167: Tstrata_types_Result_96164c01;
v_156 = __f0;
x_157 = k_strata_kernel_summary_to_groups_9e5814fd(v_156);
t_158 = __nm_bofu((((x_157.len() as u64)) as u128));
t_159 = Big::S(0i64);
t_160 = __nm_beq(t_158, t_159);
t_161 = ((t_160) ^ (1u8));
if (t_161) != 0 {
let mut t_162: Arc<String>;
let mut t_163: Tstrata_types_SummaryChange;
let mut t_164: Tstrata_types_SummaryDelta;
let mut t_165: Tstrata_types_DeltaOp;
let mut t_166: Arc<Vec<Tstrata_types_DeltaOp>>;
t_162 = k_strata_kernel_summary_Declared_key_486709be(t_88.f_1);
t_163 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C0(x_157)) };
t_164 = Tstrata_types_SummaryDelta { f_0: t_162, f_1: x_84, f_2: t_163 };
t_165 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_164)) };
t_166 = { let mut __t = v_92; let __v = t_165; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_167 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_166)) };
} else {
r_167 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(v_92)) };
}
r_169 = r_167;
}
__nm_Tstrata_types_Result_b549d27f::C1(__f0) => {
let mut v_168: Tstrata_types_DomainError;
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
let mut v_170: Tstd_Tuple2_0451acd2;
let mut t_171: Tstrata_types_DeltaOp;
let mut t_172: Arc<Vec<Tstrata_types_DeltaOp>>;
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
return r_175;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o4(mut v_184: Tstrata_types_TenantSchema, mut x_28: Tstd_Map_e838bb02, mut x_32: Tstd_Map_e838bb02, mut x_3: Tstrata_types_TenantSchema, mut x_83: Tstd_Set_ea0251ef, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut x_2: Tstrata_kernel_rules_Lookup, mut x_74: Tstd_Map_3aa39e81, mut x_4: Arc<Vec<Tstrata_types_DeltaOp>>, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut x_185: Tstrata_types_SchemaVersion;
let mut t_186: Arc<Vec<Arc<String>>>;
let mut t_187: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_188: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_190: u64;
let mut t_191: u64;
let mut x_198: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_199: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_200: Tstrata_types_Result_96164c01;
let mut t_201: Tstrata_types_Result_96164c01;
let mut t_203: u64;
let mut t_204: u64;
let mut r_308: Tstd_Tuple2_e69f42ba;
let mut r_309: Tstd_Tuple2_e69f42ba;
x_185 = v_184.f_0.clone();
t_186 = k_std_map_keys_de534487(x_28.clone());
t_187 = k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed();
t_188 = t_187;
t_190 = 0u64;
t_191 = (t_186.len() as u64);
'l_L_192: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_189: Arc<String>;
let mut t_193: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_194: u8;
let mut t_195: u8;
let mut r_197: Arc<Vec<Tstrata_types_DeltaOp>>;
if ((((t_190) >= (t_191)) as u8)) != 0 {
break 'l_L_192;
} else {
}
t_189 = t_186[__nm_ix(t_190)].clone();
t_193 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_194 = k_std_map_has_0cafb61a_u(t_193, x_32.clone(), t_189.clone());
t_195 = ((t_194) ^ (1u8));
if (t_195) != 0 {
let mut t_196: Tstrata_types_DeltaOp;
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
let mut t_202: Tstd_Tuple2_adeac801;
let mut r_300: Tstrata_types_Result_96164c01;
if ((((t_203) >= (t_204)) as u8)) != 0 {
break 'l_L_205;
} else {
}
t_202 = t_199[__nm_ix(t_203)].clone();
{ let __nm_s = t_201.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
let mut v_206: Arc<Vec<Tstrata_types_DeltaOp>>;
v_206 = __f0.clone();
r_300 = k_strata_kernel_summary_maintain_32b32b98_u_o5(t_202, x_28.clone(), x_3.clone(), v_184.clone(), x_83.clone(), a0.clone(), v_1.clone(), x_2.clone(), x_74.clone(), x_185.clone(), v_206);
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
r_300 = t_201;
}
_ => {
__nm_trap();
}
}
}
t_201 = r_300;
t_203 = (t_203).wrapping_add(1u64);
}
{ let __nm_s = t_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
let mut v_301: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_302: Tstrata_types_Result_bf6b37d9;
let mut t_303: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_304: Tstrata_types_StateDelta;
let mut t_305: Tstrata_types_TransitionResult;
v_301 = __f0;
t_302 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
t_303 = k_std_array_concat_a6e108f0_u(x_4, v_301);
t_304 = Tstrata_types_StateDelta { f_5: t_303, ..a1.f_0 };
t_305 = Tstrata_types_TransitionResult { f_0: t_304, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_308 = Tstd_Tuple2_e69f42ba { f_0: t_302, f_1: t_305 };
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
let mut v_306: Tstrata_types_DomainError;
let mut t_307: Tstrata_types_Result_bf6b37d9;
v_306 = __f0;
t_307 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_306)) };
r_308 = Tstd_Tuple2_e69f42ba { f_0: t_307, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_308;
return r_309;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o5(mut t_202: Tstd_Tuple2_adeac801, mut x_28: Tstd_Map_e838bb02, mut x_3: Tstrata_types_TenantSchema, mut v_184: Tstrata_types_TenantSchema, mut x_83: Tstd_Set_ea0251ef, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut x_2: Tstrata_kernel_rules_Lookup, mut x_74: Tstd_Map_3aa39e81, mut x_185: Tstrata_types_SchemaVersion, mut v_206: Arc<Vec<Tstrata_types_DeltaOp>>) -> Tstrata_types_Result_96164c01 {
let mut t_207: Tstrata_types_QueryDef;
let mut x_208: Tstrata_types_ObjectTypeId;
let mut t_209: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_210: Tstd_Option_0802e22f;
let mut r_214: u8;
let mut x_215: u8;
let mut r_220: u8;
let mut x_221: u8;
let mut t_222: Tstrata_types_Result_6525f067;
let mut r_298: Tstrata_types_Result_96164c01;
let mut r_300: Tstrata_types_Result_96164c01;
t_207 = t_202.f_1.f_0.clone();
x_208 = t_207.f_1;
t_209 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_210 = k_std_map_get_fde456ee_u(t_209, x_28, t_202.f_0.clone());
{ let __nm_s = x_210.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_214 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_211: Tstrata_kernel_summary_Declared;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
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
let mut v_216: Tstrata_kernel_summary_Declared;
let mut t_217: Tstrata_types_SummaryDecl;
let mut t_218: u8;
let mut r_219: u8;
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
r_298 = k_strata_kernel_summary_maintain_32b32b98_u_o6(x_210, x_3, x_83, x_208, a0, v_1, t_202, x_215, x_2, v_184, x_74, x_185, v_206);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_283: Arc<String>;
v_283 = __f0;
r_298 = k_strata_kernel_summary_maintain_32b32b98_u_o7(x_221, t_202, v_283, x_185, v_206);
}
_ => {
__nm_trap();
}
}
}
r_300 = r_298;
return r_300;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o6(mut x_210: Tstd_Option_0802e22f, mut x_3: Tstrata_types_TenantSchema, mut x_83: Tstd_Set_ea0251ef, mut x_208: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut t_202: Tstd_Tuple2_adeac801, mut x_215: u8, mut x_2: Tstrata_kernel_rules_Lookup, mut v_184: Tstrata_types_TenantSchema, mut x_74: Tstd_Map_3aa39e81, mut x_185: Tstrata_types_SchemaVersion, mut v_206: Arc<Vec<Tstrata_types_DeltaOp>>) -> Tstrata_types_Result_96164c01 {
let mut r_229: u8;
let mut x_230: u8;
let mut t_231: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_232: u8;
let mut x_233: u8;
let mut r_236: u8;
let mut r_282: Tstrata_types_Result_96164c01;
let mut r_298: Tstrata_types_Result_96164c01;
{ let __nm_s = x_210;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_229 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_224: Tstrata_kernel_summary_Declared;
let mut t_225: Tstrata_types_Result_6525f067;
let mut r_228: u8;
v_224 = __f0;
t_225 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_3, v_224);
{ let __nm_s = t_225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_228 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
x_232 = k_std_set_has_8a7a6b7d_u(t_231, x_83, x_208.clone());
x_233 = k_strata_kernel_summary_unready_e9dcae5c_u(a0.clone(), v_1, t_202.f_0.clone());
if (x_233) != 0 {
let mut t_234: Tstrata_types_StateNeed;
let mut t_235: u8;
t_234 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(x_208.clone())) };
t_235 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_2, t_234);
r_236 = ((t_235) ^ (1u8));
} else {
r_236 = 0u8;
}
if (r_236) != 0 {
let mut t_237: Tstrata_types_StateNeed;
let mut t_238: Tstrata_types_DomainError;
t_237 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(x_208)) };
t_238 = k_strata_kernel_rules_insufficient_f1fa08ec(t_237);
r_282 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_238)) };
} else {
let mut t_239: u8;
let mut t_240: u8;
let mut t_241: u8;
let mut t_242: u8;
let mut t_243: u8;
let mut r_281: Tstrata_types_Result_96164c01;
t_239 = ((x_215) ^ (1u8));
t_240 = ((x_230) ^ (1u8));
t_241 = ((t_239) | (t_240));
t_242 = ((t_241) | (x_232));
t_243 = ((t_242) | (x_233));
if (t_243) != 0 {
let mut t_244: Tstd_Option_00c91c4d;
let mut r_280: Tstrata_types_Result_96164c01;
t_244 = k_strata_kernel_summary_build_in_commit_be172949_u(x_2, v_184, t_202.f_0.clone(), x_74);
{ let __nm_s = t_244;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_00c91c4d::C0 => {
let mut t_245: Tstrata_types_SummaryChange;
let mut t_246: Tstrata_types_SummaryDelta;
let mut t_247: Tstrata_types_DeltaOp;
let mut t_248: Arc<Vec<Tstrata_types_DeltaOp>>;
t_245 = k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7();
t_246 = Tstrata_types_SummaryDelta { f_0: t_202.f_0, f_1: x_185, f_2: t_245 };
t_247 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_246)) };
t_248 = { let mut __t = v_206; let __v = t_247; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_280 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_248)) };
}
__nm_Tstd_Option_00c91c4d::C1(__f0) => {
let mut v_249: Tstd_Tuple2_0451acd2;
let mut t_250: u8;
let mut r_255: u8;
let mut r_279: Tstrata_types_Result_96164c01;
v_249 = __f0;
t_250 = ((x_215) ^ (1u8));
if (t_250) != 0 {
let mut t_251: Tstrata_types_SummaryDecl;
let mut r_254: u8;
t_251 = t_202.f_1.f_2.clone();
{ let __nm_s = t_251.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_254 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_252: u32;
let mut t_253: Big;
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
let mut t_256: Arc<String>;
let mut t_257: Arc<String>;
let mut t_258: Tstrata_types_SummaryDecl;
let mut r_260: u32;
let mut t_261: Big;
let mut t_262: Arc<String>;
let mut t_263: Arc<String>;
let mut t_264: Arc<String>;
let mut t_265: Arc<String>;
let mut t_266: Arc<String>;
let mut x_267: Arc<String>;
let mut t_268: Tstrata_types_ErrorKind;
let mut t_269: Tstrata_types_DomainError;
let mut t_270: Arc<Vec<Tstrata_types_Check>>;
let mut t_271: Arc<String>;
let mut t_272: Tstrata_types_Check;
let mut t_273: Arc<Vec<Tstrata_types_Check>>;
let mut t_274: Tstrata_types_DomainError;
t_256 = __nm_cat(__nm_t6fa455d318db8c00(), &*{t_202.f_0});
t_257 = __nm_cat(t_256, &*{" declares a fan-out cap of "});
t_258 = t_202.f_1.f_2;
{ let __nm_s = t_258.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_260 = 0u32;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_259: u32;
v_259 = __f0;
r_260 = v_259;
}
_ => {
__nm_trap();
}
}
}
t_261 = __nm_bofu(((r_260) as u128));
t_262 = __nm_bdec(t_261);
t_263 = __nm_cat(t_257, &*{t_262});
t_264 = __nm_cat(t_263, &*{", but a record counts toward "});
t_265 = __nm_bdec(v_249.f_1);
t_266 = __nm_cat(t_264, &*{t_265});
x_267 = __nm_cat(t_266, &*{" of its groups"});
t_268 = __nm_cfa2c4bd5bbabe6f5();
t_269 = k_strata_kernel_intent_DomainError_new_996df661_u(t_268, x_267.clone());
t_270 = k_strata_kernel_summary_maintain_32b32b98_u_k15b30178();
t_271 = k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(0u8);
t_272 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_271, x_267);
t_273 = { let mut __t = t_270; let __v = t_272; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
t_274 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_269, t_273);
r_279 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_274)) };
} else {
let mut t_275: Tstrata_types_SummaryChange;
let mut t_276: Tstrata_types_SummaryDelta;
let mut t_277: Tstrata_types_DeltaOp;
let mut t_278: Arc<Vec<Tstrata_types_DeltaOp>>;
t_275 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C3(v_249.f_0)) };
t_276 = Tstrata_types_SummaryDelta { f_0: t_202.f_0, f_1: x_185, f_2: t_275 };
t_277 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_276)) };
t_278 = { let mut __t = v_206; let __v = t_277; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_279 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_278)) };
}
r_280 = r_279;
}
_ => {
__nm_trap();
}
}
}
r_281 = r_280;
} else {
r_281 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(v_206)) };
}
r_282 = r_281;
}
r_298 = r_282;
return r_298;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o7(mut x_221: u8, mut t_202: Tstd_Tuple2_adeac801, mut v_283: Arc<String>, mut x_185: Tstrata_types_SchemaVersion, mut v_206: Arc<Vec<Tstrata_types_DeltaOp>>) -> Tstrata_types_Result_96164c01 {
let mut t_284: u8;
let mut r_297: Tstrata_types_Result_96164c01;
let mut r_298: Tstrata_types_Result_96164c01;
t_284 = ((x_221) ^ (1u8));
if (t_284) != 0 {
let mut t_285: Arc<String>;
let mut t_286: Arc<String>;
let mut x_287: Arc<String>;
let mut t_288: Tstrata_types_ErrorKind;
let mut t_289: Tstrata_types_DomainError;
let mut t_290: Arc<Vec<Tstrata_types_Check>>;
let mut t_291: Arc<String>;
let mut t_292: Tstrata_types_Check;
let mut t_293: Arc<Vec<Tstrata_types_Check>>;
let mut t_294: Tstrata_types_DomainError;
t_285 = __nm_cat(__nm_t6fa455d318db8c00(), &*{t_202.f_0});
t_286 = __nm_cat(t_285, &*{" cannot be maintained: "});
x_287 = __nm_cat(t_286, &*{v_283});
t_288 = __nm_c853eade1ec93ef20();
t_289 = k_strata_kernel_intent_DomainError_new_996df661_u(t_288, x_287.clone());
t_290 = k_strata_kernel_summary_maintain_32b32b98_u_k15b30178();
t_291 = k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc(0u8);
t_292 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_291, x_287);
t_293 = { let mut __t = t_290; let __v = t_292; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
t_294 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_289, t_293);
r_297 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_294)) };
} else {
let mut t_295: Tstrata_types_DeltaOp;
let mut t_296: Arc<Vec<Tstrata_types_DeltaOp>>;
t_295 = k_strata_kernel_summary_drop_op_5e834778_u(t_202.f_0, x_185);
t_296 = { let mut __t = v_206; let __v = t_295; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_297 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_296)) };
}
r_298 = r_297;
return r_298;
}

pub fn k_strata_kernel_summary_rebuild_op_bf4eba31_u(mut a0: Arc<String>, mut a1: Tstrata_types_SummaryState) -> Tstrata_types_DeltaOp {
let mut t_0: Tstrata_types_SummaryChange;
let mut t_1: Tstrata_types_SummaryDelta;
t_0 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C3(a1.clone())) };
t_1 = Tstrata_types_SummaryDelta { f_0: a0, f_1: a1.f_0, f_2: t_0 };
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_1)) };
}

pub fn k_strata_kernel_summary_selected_935e2e75_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstrata_types_Record) -> u8 {
let mut r_14: u8;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_14 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_0: Tstrata_types_Expr;
let mut t_1: Tstd_Option_f8e46209;
let mut t_2: Tstd_Option_f8e46209;
let mut t_3: Tstd_Option_f8e46209;
let mut t_4: Tstd_Map_7ba94ddd;
let mut t_5: Tstrata_types_Timestamp;
let mut t_6: Tstrata_types_Principal;
let mut t_7: Tstd_Set_a4e5261e;
let mut t_8: Tstd_Option_af2ab5ca;
let mut t_9: Tstrata_kernel_expr_Env;
let mut t_10: Tstrata_types_Result_f9bc265d;
let mut r_13: u8;
v_0 = __f0;
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1.clone())) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1.clone())) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1)) };
t_4 = k_std_map_empty_a5915e25();
t_5 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_6 = __nm_c77900374458a0d90();
t_7 = k_std_set_empty_1c7e9b02();
t_8 = __nm_c748d5846b8237367();
t_9 = Tstrata_kernel_expr_Env { f_0: t_1, f_1: t_2, f_2: t_3, f_3: t_4, f_4: t_5, f_5: t_6, f_6: t_7, f_7: t_8 };
t_10 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_0, t_9);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_11: u8;
v_11 = __f0;
r_13 = v_11;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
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

pub fn k_strata_kernel_transition_decide_intent_e70eb5f4_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_0: Tstrata_types_Result_0c0a3f10;
let mut r_12: Tstrata_types_Result_0c0a3f10;
t_0 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u(a0.clone(), a1.clone(), a2, a3, a4);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
let mut v_1: Tstd_Tuple2_4c634254;
let mut t_2: Tstrata_types_Result_bf6b37d9;
let mut r_10: Tstrata_types_Result_0c0a3f10;
v_1 = __f0;
t_2 = k_strata_kernel_append_only_guard_35a2ce08_u(a0.clone(), a1, v_1.f_0.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_4: Tstd_Tuple2_e69f42ba;
let mut r_8: Tstrata_types_Result_0c0a3f10;
t_4 = k_strata_kernel_summary_maintain_32b32b98_u(a0, v_1.f_0);
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_6: Tstd_Tuple2_4c634254;
t_6 = Tstd_Tuple2_4c634254 { f_0: t_4.f_1, f_1: v_1.f_1 };
r_8 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_6)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_7: Tstrata_types_DomainError;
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
let mut v_9: Tstrata_types_DomainError;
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
let mut v_11: Tstrata_types_DomainError;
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
let mut t_0: u8;
let mut t_1: u8;
let mut r_504: Tstrata_types_Result_0c0a3f10;
t_0 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0.clone(), a2.f_0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
let mut t_2: Tstrata_types_ErrorKind;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_DomainError;
t_2 = __nm_c1a0de76569eee8d8();
t_3 = a0.f_0.f_0;
t_4 = a2.f_0.f_0;
t_5 = __nm_cat(__nm_t8b2696dacef8ecf3(), &*{t_4});
t_6 = __nm_cat(t_3, &*{t_5});
t_7 = __nm_cat(__nm_tcea4348077386650(), &*{t_6});
t_8 = k_strata_kernel_transition_refuse_021db25a_u(t_2, __nm_t641163e23fa01822(), t_7);
r_504 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_8)) };
} else {
r_504 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o0(a1, a2, a0, a3, a4);
}
return r_504;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o0(mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_9: Tstrata_types_Result_bf6b37d9;
let mut r_503: Tstrata_types_Result_0c0a3f10;
let mut r_504: Tstrata_types_Result_0c0a3f10;
t_9 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u(a1.clone(), a2.clone());
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_503 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o1(a1, a0, a2, a3, a4);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_502: Tstrata_types_DomainError;
v_502 = __f0;
r_503 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_502)) };
}
_ => {
__nm_trap();
}
}
}
r_504 = r_503;
return r_504;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o1(mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut r_80: Tstd_Option_5aae9829;
let mut x_81: Tstd_Option_5aae9829;
let mut r_86: Tstd_Option_1e1b3699;
let mut r_501: Tstrata_types_Result_0c0a3f10;
let mut r_503: Tstrata_types_Result_0c0a3f10;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
let mut v_11: Arc<String>;
let mut v_12: Tstrata_types_PrincipalId;
let mut t_13: Tstd_Tuple2_5c9deaf4;
v_11 = __f0.clone();
v_12 = __f1.clone();
t_13 = Tstd_Tuple2_5c9deaf4 { f_0: v_11, f_1: v_12 };
r_80 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C1(t_13)) };
}
_ => {
r_80 = __nm_ca2baad46edc64bcc();
}
}
}
x_81 = r_80;
{ let __nm_s = x_81.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5aae9829::C0 => {
r_86 = __nm_c641457c101064e06();
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
let mut v_82: Tstd_Tuple2_5c9deaf4;
let mut t_83: Tstd_Option_ac72a09a;
let mut r_85: Tstd_Option_1e1b3699;
v_82 = __f0.clone();
t_83 = k_strata_kernel_agents_agent_named_60dd6bb0(v_82.f_1.clone());
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_85 = __nm_c641457c101064e06();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_85 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_82.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_85;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_501 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o2(a0, x_81, a2, a3, a4, a1);
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_496: Tstrata_types_PrincipalId;
let mut t_497: Tstrata_types_ErrorKind;
let mut t_498: Arc<String>;
let mut t_499: Arc<String>;
let mut t_500: Tstrata_types_DomainError;
v_496 = __f0;
t_497 = __nm_c842b15dceb7dd991();
t_498 = __nm_cat(v_496.f_0, &*{" cannot own a tenant"});
t_499 = __nm_cat(__nm_te506adacaec01a26(), &*{t_498});
t_500 = k_strata_kernel_transition_refuse_021db25a_u(t_497, __nm_t51881bbc2a1642d7(), t_499);
r_501 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_500)) };
}
_ => {
__nm_trap();
}
}
}
r_503 = r_501;
return r_503;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o10(mut v_96: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a1: Tstrata_types_Intent, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut x_138: Tstrata_kernel_rules_Lookup;
let mut x_139: Tstrata_kernel_transition_Draft;
let mut r_485: Tstrata_types_Result_0c0a3f10;
let mut r_487: Tstrata_types_Result_0c0a3f10;
x_138 = Tstrata_kernel_rules_Lookup { f_0: v_96.clone(), f_1: a0.f_2.clone() };
x_139 = k_strata_kernel_transition_Draft_new_92826f61_u(v_96.clone(), a2.clone(), x_138.clone());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
let mut r_142: Tstrata_types_Result_0c0a3f10;
__nm_fail("strata.kernel.transition.decide_unguarded", &*{"handled above"});
r_485 = r_142;
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
let mut v_143: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut v_144: Tstd_Option_5fb31810;
let mut v_145: Tstrata_types_ExistingData;
v_143 = __f0;
v_144 = __f1;
v_145 = __f2;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o11(x_139, x_138, v_143, v_144, v_145, a3, a2);
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
let mut v_156: Tstrata_types_PrincipalId;
let mut v_157: Tstrata_types_RoleId;
v_156 = __f0;
v_157 = __f1;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o12(x_139, v_156, v_157, x_138, a2, a3);
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
let mut v_168: Tstrata_types_PrincipalId;
let mut v_169: Tstrata_types_RoleId;
let mut v_170: Tstrata_types_ObjectTypeId;
let mut v_171: Tstrata_types_Expr;
v_168 = __f0;
v_169 = __f1;
v_170 = __f2;
v_171 = __f3;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o13(x_139, v_168, v_169, v_170, v_171, x_138, a2, a3);
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
let mut v_182: Tstrata_types_PrincipalId;
let mut v_183: Tstrata_types_RoleId;
v_182 = __f0;
v_183 = __f1;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o14(x_139, v_182, v_183, x_138, a2, a3);
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
let mut v_194: Tstrata_types_TeamId;
let mut v_195: Arc<String>;
v_194 = __f0;
v_195 = __f1;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o15(x_139, v_194, v_195, x_138, a2, a3);
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
let mut v_206: Tstrata_types_TeamId;
let mut v_207: Tstrata_types_RoleId;
v_206 = __f0;
v_207 = __f1;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o16(x_139, v_206, v_207, x_138, a2, a3);
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
let mut v_218: Tstrata_types_TeamId;
let mut v_219: Tstrata_types_RoleId;
v_218 = __f0;
v_219 = __f1;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o17(x_139, v_218, v_219, x_138, a2, a3);
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
let mut v_230: Tstrata_types_TeamId;
let mut v_231: Tstrata_types_PrincipalId;
v_230 = __f0;
v_231 = __f1;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o18(x_139, v_230, v_231, x_138, a2, a3);
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
let mut v_242: Tstrata_types_TeamId;
let mut v_243: Tstrata_types_PrincipalId;
v_242 = __f0;
v_243 = __f1;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o19(x_139, v_242, v_243, x_138, a2, a3);
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
let mut v_254: Tstrata_types_InvitationId;
let mut v_255: Arc<String>;
let mut v_256: Tstd_Set_a4e5261e;
v_254 = __f0;
v_255 = __f1;
v_256 = __f2;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o20(x_139, v_254, v_255, v_256, x_138, a2, a3);
}
__nm_Tstrata_types_Intent::C11(__f0) => {
let mut v_267: Tstrata_types_InvitationId;
v_267 = __f0;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o21(x_139, v_267, x_138, a2, a3);
}
__nm_Tstrata_types_Intent::C12(__f0) => {
let mut v_278: Tstrata_types_InvitationId;
v_278 = __f0;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o22(x_139, v_278, x_138, a2, a3);
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
let mut v_289: Tstrata_types_ObjectTypeId;
let mut v_290: Tstd_Map_53439446;
v_289 = __f0;
v_290 = __f1;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o23(x_139, x_138, v_289, v_290, a2, a3);
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
let mut v_301: Tstrata_types_ObjectTypeId;
let mut v_302: Tstrata_types_RecordId;
let mut v_303: Tstd_Map_53439446;
let mut v_304: Tstd_Option_dc91a3d8;
v_301 = __f0;
v_302 = __f1;
v_303 = __f2;
v_304 = __f3;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o24(x_139, x_138, v_301, v_302, v_303, v_304, a2, a3);
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
let mut v_315: Tstrata_types_ObjectTypeId;
let mut v_316: Tstrata_types_RecordId;
let mut v_317: Tstd_Option_dc91a3d8;
v_315 = __f0;
v_316 = __f1;
v_317 = __f2;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o25(x_139, x_138, v_315, v_316, v_317, a2, a3);
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
let mut v_328: Tstrata_types_PrincipalId;
let mut v_329: Tstd_Option_e247e6e2;
let mut v_330: Tstd_Option_9c2dd50d;
let mut v_331: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut v_332: Arc<Vec<Tstrata_types_InvitationId>>;
v_328 = __f0;
v_329 = __f1;
v_330 = __f2;
v_331 = __f3;
v_332 = __f4;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o26(x_139, x_138, v_328, v_329, v_330, v_331, v_332, a2, a3);
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
let mut v_343: Tstrata_types_SettingId;
let mut v_344: Tstrata_types_SettingLevel;
let mut v_345: Tstd_Option_55a4d743;
let mut v_346: Tstd_Option_c822ccc5;
let mut v_347: u64;
v_343 = __f0;
v_344 = __f1;
v_345 = __f2;
v_346 = __f3;
v_347 = __f4;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o27(v_96, a2, v_343, v_344, v_345, v_346, v_347, x_139, x_138, a3);
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
let mut v_362: Tstrata_types_TenantOperationId;
let mut v_363: Tstd_Map_7ba94ddd;
let mut v_364: Arc<String>;
let mut x_365: Tstrata_types_Result_738e0f60;
let mut r_368: Tstrata_types_Result_738e0f60;
let mut r_372: Tstrata_types_Result_0c0a3f10;
v_362 = __f0;
v_363 = __f1;
v_364 = __f2;
x_365 = k_strata_kernel_operations_invoke_e24596bf_u(v_96, a0.f_2, a2.clone(), v_362, v_363, v_364);
{ let __nm_s = x_365;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_366: Tstrata_types_TransitionResult;
v_366 = __f0;
r_368 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_138, a2, v_366);
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_367: Tstrata_types_DomainError;
v_367 = __f0;
r_368 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_367)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_368;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_369: Tstrata_types_TransitionResult;
let mut t_370: Tstd_Tuple2_4c634254;
v_369 = __f0;
t_370 = Tstd_Tuple2_4c634254 { f_0: v_369, f_1: a3 };
r_372 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_370)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_371: Tstrata_types_DomainError;
v_371 = __f0;
r_372 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_371)) };
}
_ => {
__nm_trap();
}
}
}
r_485 = r_372;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
let mut v_373: Arc<Vec<Tstrata_types_LedgerPostingRequest>>;
v_373 = __f0;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o28(a0, v_373, a2, x_139, x_138, a3);
}
__nm_Tstrata_types_Intent::C20(__f0) => {
let mut v_388: Tstrata_types_LedgerTransaction;
v_388 = __f0;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o29(a0, v_388, a2, x_139, x_138, a3);
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
let mut v_403: Tstrata_types_LedgerUnit;
let mut v_404: Tstrata_types_Timestamp;
v_403 = __f0;
v_404 = __f1;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o30(a0, v_403, v_404, a2, x_139, x_138, a3);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
let mut v_419: Tstrata_types_ObjectTypeId;
let mut v_420: Arc<Vec<Tstrata_types_RecordId>>;
v_419 = __f0;
v_420 = __f1;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o31(x_138, a2, v_419, v_420, x_139, a3);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
let mut v_435: Tstrata_types_ObjectTypeId;
let mut v_436: Tstd_Option_9c2dd50d;
v_435 = __f0;
v_436 = __f1;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o32(x_138, v_96, a2, v_435, v_436, x_139, a3);
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
let mut v_454: Tstrata_types_HeldChange;
let mut v_455: Tstrata_types_CapabilityName;
let mut v_456: Tstd_Option_1e1b3699;
let mut t_457: Tstd_Option_f944c8a9;
let mut t_458: Tstrata_types_Result_738e0f60;
let mut r_462: Tstrata_types_Result_0c0a3f10;
v_454 = __f0;
v_455 = __f1;
v_456 = __f2;
t_457 = __nm_c536dc1376ceff3d0();
t_458 = k_strata_kernel_holds_file_a8909d19_u(a0, v_96, a2, a3.clone(), v_454, v_455, t_457, v_456);
{ let __nm_s = t_458;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_459: Tstrata_types_TransitionResult;
let mut t_460: Tstd_Tuple2_4c634254;
v_459 = __f0;
t_460 = Tstd_Tuple2_4c634254 { f_0: v_459, f_1: a3 };
r_462 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_460)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_461: Tstrata_types_DomainError;
v_461 = __f0;
r_462 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_461)) };
}
_ => {
__nm_trap();
}
}
}
r_485 = r_462;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
let mut v_463: Tstrata_types_HeldOperationId;
let mut v_464: Tstrata_types_HoldDecision;
let mut v_465: u64;
let mut v_466: Tstd_Option_ac72a09a;
let mut t_467: Tstrata_types_Result_738e0f60;
let mut r_471: Tstrata_types_Result_0c0a3f10;
v_463 = __f0;
v_464 = __f1;
v_465 = __f2;
v_466 = __f3;
t_467 = k_strata_kernel_holds_decide_2123c8c5_u(a0, v_96, a2, a3.clone(), v_463, v_464, v_465, v_466);
{ let __nm_s = t_467;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_468: Tstrata_types_TransitionResult;
let mut t_469: Tstd_Tuple2_4c634254;
v_468 = __f0;
t_469 = Tstd_Tuple2_4c634254 { f_0: v_468, f_1: a3 };
r_471 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_469)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_470: Tstrata_types_DomainError;
v_470 = __f0;
r_471 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_470)) };
}
_ => {
__nm_trap();
}
}
}
r_485 = r_471;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
let mut v_472: Tstrata_types_PrincipalId;
let mut v_473: Tstrata_types_RoleId;
let mut v_474: Tstrata_types_ObjectTypeId;
v_472 = __f0;
v_473 = __f1;
v_474 = __f2;
r_485 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o33(x_139, v_472, v_473, v_474, x_138, a2, a3);
}
_ => {
__nm_trap();
}
}
}
r_487 = r_485;
return r_487;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o2(mut a0: Tstrata_types_State, mut x_81: Tstd_Option_5aae9829, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8, mut a1: Tstrata_types_Intent) -> Tstrata_types_Result_0c0a3f10 {
let mut r_495: Tstrata_types_Result_0c0a3f10;
let mut r_501: Tstrata_types_Result_0c0a3f10;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_495 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o3(x_81, a2, a3);
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_96: Tstrata_types_TenantState;
v_96 = __f0.clone();
r_495 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o4(x_81, v_96, a2, a4, a1, a0, a3);
}
_ => {
__nm_trap();
}
}
}
r_501 = r_495;
return r_501;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o4(mut x_81: Tstd_Option_5aae9829, mut v_96: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a4: u8, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut r_494: Tstrata_types_Result_0c0a3f10;
let mut r_495: Tstrata_types_Result_0c0a3f10;
{ let __nm_s = x_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5aae9829::C0 => {
r_494 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o5(v_96, a2, a4, a1, a0, a3);
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
let mut t_492: Tstrata_types_ErrorKind;
let mut t_493: Tstrata_types_DomainError;
t_492 = __nm_cb3a82cab7af9ab26();
t_493 = k_strata_kernel_transition_refuse_021db25a_u(t_492, __nm_t13a04b439bb9d0d2(), __nm_t974ea79aa2e9fe6f());
r_494 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_493)) };
}
_ => {
__nm_trap();
}
}
}
r_495 = r_494;
return r_495;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o5(mut v_96: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a4: u8, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_97: u8;
let mut t_98: u8;
let mut r_490: Tstrata_types_Result_0c0a3f10;
let mut r_494: Tstrata_types_Result_0c0a3f10;
t_97 = k_strata_types_TenantId_eq_dc38ce95_u(v_96.f_0.clone(), a2.f_0.clone());
t_98 = ((t_97) ^ (1u8));
if (t_98) != 0 {
let mut t_99: Tstrata_types_ErrorKind;
let mut t_100: Tstrata_types_DomainError;
t_99 = __nm_c1a0de76569eee8d8();
t_100 = k_strata_kernel_transition_refuse_021db25a_u(t_99, __nm_t641163e23fa01822(), __nm_t0c296ba2a2b043e4());
r_490 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_100)) };
} else {
r_490 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o6(a4, a2, v_96, a1, a0, a3);
}
r_494 = r_490;
return r_494;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o6(mut a4: u8, mut a2: Tstrata_types_Context, mut v_96: Tstrata_types_TenantState, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut r_123: Tstd_Option_db2de815;
let mut r_489: Tstrata_types_Result_0c0a3f10;
let mut r_490: Tstrata_types_Result_0c0a3f10;
if (a4) != 0 {
r_123 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o7(a2.clone(), v_96.clone(), a1.clone(), a0.clone(), a3.clone());
} else {
r_123 = __nm_c8c269bc21a381464();
}
{ let __nm_s = r_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_db2de815::C0 => {
r_489 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o8(a4, a1, v_96, a2, a0, a3);
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
let mut v_488: Tstrata_types_Result_0c0a3f10;
v_488 = __f0;
r_489 = v_488;
}
_ => {
__nm_trap();
}
}
}
r_490 = r_489;
return r_490;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o7(mut a2: Tstrata_types_Context, mut v_96: Tstrata_types_TenantState, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstd_Option_db2de815 {
let mut r_122: Tstd_Option_db2de815;
let mut r_123: Tstd_Option_db2de815;
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_122 = __nm_c8c269bc21a381464();
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
let mut v_101: Tstrata_types_AgentCall;
let mut t_102: Tstrata_types_Result_43d5a869;
let mut r_121: Tstd_Option_db2de815;
v_101 = __f0.clone();
t_102 = k_strata_kernel_agents_gate_3956e953_u(v_96.clone(), a2.clone(), v_101, a1.clone());
{ let __nm_s = t_102;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_43d5a869::C0(__f0) => {
let mut v_103: Tstrata_kernel_agents_Gate;
let mut r_118: Tstd_Option_db2de815;
v_103 = __f0;
{ let __nm_s = v_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_agents_Gate::C0 => {
r_118 = __nm_c8c269bc21a381464();
}
__nm_Tstrata_kernel_agents_Gate::C1(__f0) => {
let mut v_104: Tstrata_types_CapabilityName;
let mut t_105: Tstd_Option_78041ebc;
let mut r_117: Tstrata_types_Result_0c0a3f10;
v_104 = __f0;
t_105 = k_strata_kernel_holds_change_of_433a459d(a1);
{ let __nm_s = t_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
let mut r_106: Tstrata_types_Result_0c0a3f10;
__nm_fail("strata.kernel.transition.decide_unguarded", &*{"the gate holds a holdable change"});
r_117 = r_106;
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
let mut v_107: Tstrata_types_HeldChange;
let mut t_108: Tstd_Option_e1c79640;
let mut r_110: Tstd_Option_f944c8a9;
let mut t_111: Tstd_Option_1e1b3699;
let mut t_112: Tstrata_types_Result_738e0f60;
let mut r_116: Tstrata_types_Result_0c0a3f10;
v_107 = __f0;
t_108 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_96.clone(), a2.clone(), v_107.clone());
{ let __nm_s = t_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
r_110 = __nm_c536dc1376ceff3d0();
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
let mut v_109: Tstrata_types_HoldRule;
v_109 = __f0;
r_110 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(v_109.f_0)) };
}
_ => {
__nm_trap();
}
}
}
t_111 = __nm_c641457c101064e06();
t_112 = k_strata_kernel_holds_file_a8909d19_u(a0, v_96, a2, a3.clone(), v_107, v_104, r_110, t_111);
{ let __nm_s = t_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_113: Tstrata_types_TransitionResult;
let mut t_114: Tstd_Tuple2_4c634254;
v_113 = __f0;
t_114 = Tstd_Tuple2_4c634254 { f_0: v_113, f_1: a3 };
r_116 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_114)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_115: Tstrata_types_DomainError;
v_115 = __f0;
r_116 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_115)) };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_116;
}
_ => {
__nm_trap();
}
}
}
r_118 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(r_117)) };
}
_ => {
__nm_trap();
}
}
}
r_121 = r_118;
}
__nm_Tstrata_types_Result_43d5a869::C1(__f0) => {
let mut v_119: Tstrata_types_DomainError;
let mut t_120: Tstrata_types_Result_0c0a3f10;
v_119 = __f0;
t_120 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_119)) };
r_121 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(t_120)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
return r_123;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o8(mut a4: u8, mut a1: Tstrata_types_Intent, mut v_96: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut r_137: Tstd_Option_db2de815;
let mut r_487: Tstrata_types_Result_0c0a3f10;
let mut r_489: Tstrata_types_Result_0c0a3f10;
if (a4) != 0 {
r_137 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o9(a1.clone(), v_96.clone(), a2.clone(), a0.clone(), a3.clone());
} else {
r_137 = __nm_c8c269bc21a381464();
}
{ let __nm_s = r_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_db2de815::C0 => {
r_487 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o10(v_96, a0, a2, a1, a3);
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
let mut v_486: Tstrata_types_Result_0c0a3f10;
v_486 = __f0;
r_487 = v_486;
}
_ => {
__nm_trap();
}
}
}
r_489 = r_487;
return r_489;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o9(mut a1: Tstrata_types_Intent, mut v_96: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstd_Option_db2de815 {
let mut t_124: Tstd_Option_78041ebc;
let mut r_136: Tstd_Option_db2de815;
let mut r_137: Tstd_Option_db2de815;
t_124 = k_strata_kernel_holds_change_of_433a459d(a1);
{ let __nm_s = t_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
r_136 = __nm_c8c269bc21a381464();
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
let mut v_125: Tstrata_types_HeldChange;
let mut t_126: Tstd_Option_e1c79640;
let mut r_135: Tstd_Option_db2de815;
v_125 = __f0;
t_126 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_96.clone(), a2.clone(), v_125.clone());
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
r_135 = __nm_c8c269bc21a381464();
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
let mut v_127: Tstrata_types_HoldRule;
let mut t_128: Tstd_Option_f944c8a9;
let mut t_129: Tstd_Option_1e1b3699;
let mut t_130: Tstrata_types_Result_738e0f60;
let mut r_134: Tstrata_types_Result_0c0a3f10;
v_127 = __f0;
t_128 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(v_127.f_0)) };
t_129 = __nm_c641457c101064e06();
t_130 = k_strata_kernel_holds_file_a8909d19_u(a0, v_96, a2, a3.clone(), v_125, v_127.f_4, t_128, t_129);
{ let __nm_s = t_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_131: Tstrata_types_TransitionResult;
let mut t_132: Tstd_Tuple2_4c634254;
v_131 = __f0;
t_132 = Tstd_Tuple2_4c634254 { f_0: v_131, f_1: a3 };
r_134 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_132)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_133: Tstrata_types_DomainError;
v_133 = __f0;
r_134 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_133)) };
}
_ => {
__nm_trap();
}
}
}
r_135 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(r_134)) };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_135;
}
_ => {
__nm_trap();
}
}
}
r_137 = r_136;
return r_137;
}

pub fn k_strata_kernel_transition_transition_3bc2a4c6_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Map_59c400e5;
let mut t_1: Tstd_Map_3fb0a56e;
let mut t_2: Tstd_Map_f6f6da5f;
let mut t_3: Tstrata_kernel_evolution_PinBook;
let mut t_4: Tstrata_types_Result_0c0a3f10;
let mut r_7: Tstrata_types_Result_738e0f60;
t_0 = k_std_map_empty_8547e1e9();
t_1 = k_std_map_empty_1508a53d();
t_2 = k_std_map_empty_4822490b();
t_3 = Tstrata_kernel_evolution_PinBook { f_0: t_0, f_1: t_1, f_2: t_2 };
t_4 = k_strata_kernel_transition_transition_pinn_cb4d19b3_u(a0, a1, a2, t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
let mut v_5: Tstd_Tuple2_4c634254;
v_5 = __f0;
r_7 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(v_5.f_0)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
let mut v_6: Tstrata_types_DomainError;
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
let mut t_0: Tstrata_types_Result_0c0a3f10;
let mut r_3: Tstrata_types_Result_738e0f60;
t_0 = k_strata_kernel_transition_decide_intent_e70eb5f4_u(a0, a1, a2, a3, 0u8);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
let mut v_1: Tstd_Tuple2_4c634254;
v_1 = __f0;
r_3 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(v_1.f_0)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
let mut v_2: Tstrata_types_DomainError;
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

struct __nm_Ks {
__nm_c0dea5eb309ec0d97: std::cell::RefCell<Option<Tstd_Option_9c2dd50d>>,
__nm_c12b78aca4344a45f: std::cell::RefCell<Option<Tstd_Option_c822ccc5>>,
__nm_c12ff9c9f6935d2ee: std::cell::RefCell<Option<Tstrata_types_HoldState>>,
__nm_c132f7de09da6820e: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c1a0de76569eee8d8: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c1fc3093bbf8bbf02: std::cell::RefCell<Option<Tstd_Option_b2614e51>>,
__nm_c25ed20748078e4a5: std::cell::RefCell<Option<Tstd_Option_2ff8609c>>,
__nm_c2ad431bdd3230290: std::cell::RefCell<Option<Tstd_Option_f8e46209>>,
__nm_c3b5b027ceecca8d2: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c536dc1376ceff3d0: std::cell::RefCell<Option<Tstd_Option_f944c8a9>>,
__nm_c54422ccdf824ebca: std::cell::RefCell<Option<Tstd_Option_f4e30456>>,
__nm_c565af3e4c61071da: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c641457c101064e06: std::cell::RefCell<Option<Tstd_Option_1e1b3699>>,
__nm_c6f2d7f44b6b80bef: std::cell::RefCell<Option<Tstrata_types_HoldDecision>>,
__nm_c70eee0b48a4d70a7: std::cell::RefCell<Option<Tstd_Option_00c91c4d>>,
__nm_c748d5846b8237367: std::cell::RefCell<Option<Tstd_Option_af2ab5ca>>,
__nm_c77900374458a0d90: std::cell::RefCell<Option<Tstrata_types_Principal>>,
__nm_c809350a0c7113943: std::cell::RefCell<Option<Tstd_Option_414b82b7>>,
__nm_c842b15dceb7dd991: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c853eade1ec93ef20: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c8c269bc21a381464: std::cell::RefCell<Option<Tstd_Option_db2de815>>,
__nm_c97035f51633705e8: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c9f673f5a2a69a1cd: std::cell::RefCell<Option<Tstd_Option_fe180200>>,
__nm_ca1762f5ce0ae1b8d: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_ca2baad46edc64bcc: std::cell::RefCell<Option<Tstd_Option_5aae9829>>,
__nm_cb2c5fbf66129cd23: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cb3a82cab7af9ab26: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cbc40585e8246c5b5: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cd41f3db322116db7: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cd7092df7cefa6f16: std::cell::RefCell<Option<Tstrata_types_HoldState>>,
__nm_cd7bbc4fbf5e9fd47: std::cell::RefCell<Option<Tstrata_types_HoldDecision>>,
__nm_cdc2766b90a6f8085: std::cell::RefCell<Option<Tstd_Option_a1cfebd0>>,
__nm_ce07048f770b0559a: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_ce4a2a5031b2af0f3: std::cell::RefCell<Option<Tstd_Option_7beab53f>>,
__nm_ce754c02a93e4278f: std::cell::RefCell<Option<Tstrata_types_SummaryChange>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_cf0c71234f1891674: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cf1311f71696000e6: std::cell::RefCell<Option<Tstd_Option_6699705b>>,
__nm_cf39d222e598eafae: std::cell::RefCell<Option<Tstd_Option_e85340a8>>,
__nm_cfa2c4bd5bbabe6f5: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cfff64f15c99268f9: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_t0c296ba2a2b043e4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t13a04b439bb9d0d2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1a8ecd217493c0a3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1e8a7e7236218ab0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1fd606687d2f00f6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t27b2cf6447c93c30: std::cell::RefCell<Option<Arc<String>>>,
__nm_t28b3afe4e9930f25: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2bd5aede6cf5ac5e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2daf2429a4b7b85d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2e61033032fde915: std::cell::RefCell<Option<Arc<String>>>,
__nm_t33385edeb2260352: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3863f5117c082ce1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t39a79c73a2388a42: std::cell::RefCell<Option<Arc<String>>>,
__nm_t51881bbc2a1642d7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5dedb319318ea7b8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5faeb39bbbb64e58: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5fc0b6e3adbfd188: std::cell::RefCell<Option<Arc<String>>>,
__nm_t641163e23fa01822: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6592ab568dcb4e48: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6a973dccb7993537: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6fa455d318db8c00: std::cell::RefCell<Option<Arc<String>>>,
__nm_t72a16d7fe911596f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t76cd6a221d564827: std::cell::RefCell<Option<Arc<String>>>,
__nm_t77c0d341fc4e5175: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7c443be34c0b05f6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7d6594d8c52f183e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t82d83819389c851b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t845cbaf71d78daef: std::cell::RefCell<Option<Arc<String>>>,
__nm_t881a057adbfe71fa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8b2696dacef8ecf3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8da2191c49ce83ce: std::cell::RefCell<Option<Arc<String>>>,
__nm_t974ea79aa2e9fe6f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9880ae915aa7ed53: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9c9381d9b589e7d5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tae14f95ef1e200a3: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb17a16d5e0362068: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbea32abdc5252542: std::cell::RefCell<Option<Arc<String>>>,
__nm_tca550499791e4448: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcb791d50719aa295: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcea4348077386650: std::cell::RefCell<Option<Arc<String>>>,
__nm_td626e0f5c3c9b741: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdaf9fa8b04c447a4: std::cell::RefCell<Option<Arc<String>>>,
__nm_te1ab8e84b6daca92: std::cell::RefCell<Option<Arc<String>>>,
__nm_te506adacaec01a26: std::cell::RefCell<Option<Arc<String>>>,
__nm_te86d2b84e7d7b44e: std::cell::RefCell<Option<Arc<String>>>,
__nm_te89d3e1396486b8d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf2268176909485d4: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf8add3114588624c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tff0151798e87c2b2: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_aggregates_run_aae142fb_k9518fa16: std::cell::RefCell<Option<Tstrata_types_Result_ead41353>>,
k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Record>>>>,
k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_FieldId>>>>,
k_strata_kernel_aggregates_run_aae142fb_kecc9fb94: std::cell::RefCell<Option<Tstrata_types_Result_dc975978>>,
k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d: std::cell::RefCell<Option<Tstrata_types_Result_bf6b37d9>>,
k_strata_kernel_summary_maintain_32b32b98_u_k15b30178: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7: std::cell::RefCell<Option<Tstrata_types_SummaryChange>>,
k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_DeltaOp>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c0dea5eb309ec0d97: std::cell::RefCell::new(None), __nm_c12b78aca4344a45f: std::cell::RefCell::new(None), __nm_c12ff9c9f6935d2ee: std::cell::RefCell::new(None), __nm_c132f7de09da6820e: std::cell::RefCell::new(None), __nm_c1a0de76569eee8d8: std::cell::RefCell::new(None), __nm_c1fc3093bbf8bbf02: std::cell::RefCell::new(None), __nm_c25ed20748078e4a5: std::cell::RefCell::new(None), __nm_c2ad431bdd3230290: std::cell::RefCell::new(None), __nm_c3b5b027ceecca8d2: std::cell::RefCell::new(None), __nm_c536dc1376ceff3d0: std::cell::RefCell::new(None), __nm_c54422ccdf824ebca: std::cell::RefCell::new(None), __nm_c565af3e4c61071da: std::cell::RefCell::new(None), __nm_c641457c101064e06: std::cell::RefCell::new(None), __nm_c6f2d7f44b6b80bef: std::cell::RefCell::new(None), __nm_c70eee0b48a4d70a7: std::cell::RefCell::new(None), __nm_c748d5846b8237367: std::cell::RefCell::new(None), __nm_c77900374458a0d90: std::cell::RefCell::new(None), __nm_c809350a0c7113943: std::cell::RefCell::new(None), __nm_c842b15dceb7dd991: std::cell::RefCell::new(None), __nm_c853eade1ec93ef20: std::cell::RefCell::new(None), __nm_c8c269bc21a381464: std::cell::RefCell::new(None), __nm_c97035f51633705e8: std::cell::RefCell::new(None), __nm_c9f673f5a2a69a1cd: std::cell::RefCell::new(None), __nm_ca1762f5ce0ae1b8d: std::cell::RefCell::new(None), __nm_ca2baad46edc64bcc: std::cell::RefCell::new(None), __nm_cb2c5fbf66129cd23: std::cell::RefCell::new(None), __nm_cb3a82cab7af9ab26: std::cell::RefCell::new(None), __nm_cbc40585e8246c5b5: std::cell::RefCell::new(None), __nm_cd41f3db322116db7: std::cell::RefCell::new(None), __nm_cd7092df7cefa6f16: std::cell::RefCell::new(None), __nm_cd7bbc4fbf5e9fd47: std::cell::RefCell::new(None), __nm_cdc2766b90a6f8085: std::cell::RefCell::new(None), __nm_ce07048f770b0559a: std::cell::RefCell::new(None), __nm_ce4a2a5031b2af0f3: std::cell::RefCell::new(None), __nm_ce754c02a93e4278f: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_cf0c71234f1891674: std::cell::RefCell::new(None), __nm_cf1311f71696000e6: std::cell::RefCell::new(None), __nm_cf39d222e598eafae: std::cell::RefCell::new(None), __nm_cfa2c4bd5bbabe6f5: std::cell::RefCell::new(None), __nm_cfff64f15c99268f9: std::cell::RefCell::new(None), __nm_t0c296ba2a2b043e4: std::cell::RefCell::new(None), __nm_t13a04b439bb9d0d2: std::cell::RefCell::new(None), __nm_t1a8ecd217493c0a3: std::cell::RefCell::new(None), __nm_t1e8a7e7236218ab0: std::cell::RefCell::new(None), __nm_t1fd606687d2f00f6: std::cell::RefCell::new(None), __nm_t27b2cf6447c93c30: std::cell::RefCell::new(None), __nm_t28b3afe4e9930f25: std::cell::RefCell::new(None), __nm_t2bd5aede6cf5ac5e: std::cell::RefCell::new(None), __nm_t2daf2429a4b7b85d: std::cell::RefCell::new(None), __nm_t2e61033032fde915: std::cell::RefCell::new(None), __nm_t33385edeb2260352: std::cell::RefCell::new(None), __nm_t3863f5117c082ce1: std::cell::RefCell::new(None), __nm_t39a79c73a2388a42: std::cell::RefCell::new(None), __nm_t51881bbc2a1642d7: std::cell::RefCell::new(None), __nm_t5dedb319318ea7b8: std::cell::RefCell::new(None), __nm_t5faeb39bbbb64e58: std::cell::RefCell::new(None), __nm_t5fc0b6e3adbfd188: std::cell::RefCell::new(None), __nm_t641163e23fa01822: std::cell::RefCell::new(None), __nm_t6592ab568dcb4e48: std::cell::RefCell::new(None), __nm_t6a973dccb7993537: std::cell::RefCell::new(None), __nm_t6fa455d318db8c00: std::cell::RefCell::new(None), __nm_t72a16d7fe911596f: std::cell::RefCell::new(None), __nm_t76cd6a221d564827: std::cell::RefCell::new(None), __nm_t77c0d341fc4e5175: std::cell::RefCell::new(None), __nm_t7c443be34c0b05f6: std::cell::RefCell::new(None), __nm_t7d6594d8c52f183e: std::cell::RefCell::new(None), __nm_t82d83819389c851b: std::cell::RefCell::new(None), __nm_t845cbaf71d78daef: std::cell::RefCell::new(None), __nm_t881a057adbfe71fa: std::cell::RefCell::new(None), __nm_t8b2696dacef8ecf3: std::cell::RefCell::new(None), __nm_t8da2191c49ce83ce: std::cell::RefCell::new(None), __nm_t974ea79aa2e9fe6f: std::cell::RefCell::new(None), __nm_t9880ae915aa7ed53: std::cell::RefCell::new(None), __nm_t9c9381d9b589e7d5: std::cell::RefCell::new(None), __nm_tae14f95ef1e200a3: std::cell::RefCell::new(None), __nm_tb17a16d5e0362068: std::cell::RefCell::new(None), __nm_tbea32abdc5252542: std::cell::RefCell::new(None), __nm_tca550499791e4448: std::cell::RefCell::new(None), __nm_tcb791d50719aa295: std::cell::RefCell::new(None), __nm_tcea4348077386650: std::cell::RefCell::new(None), __nm_td626e0f5c3c9b741: std::cell::RefCell::new(None), __nm_tdaf9fa8b04c447a4: std::cell::RefCell::new(None), __nm_te1ab8e84b6daca92: std::cell::RefCell::new(None), __nm_te506adacaec01a26: std::cell::RefCell::new(None), __nm_te86d2b84e7d7b44e: std::cell::RefCell::new(None), __nm_te89d3e1396486b8d: std::cell::RefCell::new(None), __nm_tf2268176909485d4: std::cell::RefCell::new(None), __nm_tf8add3114588624c: std::cell::RefCell::new(None), __nm_tff0151798e87c2b2: std::cell::RefCell::new(None), k_strata_kernel_aggregates_run_aae142fb_k9518fa16: std::cell::RefCell::new(None), k_strata_kernel_aggregates_run_aae142fb_kc6f8f0a0: std::cell::RefCell::new(None), k_strata_kernel_aggregates_run_aae142fb_kd03dfb4b: std::cell::RefCell::new(None), k_strata_kernel_aggregates_run_aae142fb_kecc9fb94: std::cell::RefCell::new(None), k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d: std::cell::RefCell::new(None), k_strata_kernel_summary_maintain_32b32b98_u_k15b30178: std::cell::RefCell::new(None), k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7: std::cell::RefCell::new(None), k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c0dea5eb309ec0d97() -> Tstd_Option_9c2dd50d { __NM_KS.with(|k| __nm_kget(&k.__nm_c0dea5eb309ec0d97, || Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) })) }
#[inline]
fn __nm_c12b78aca4344a45f() -> Tstd_Option_c822ccc5 { __NM_KS.with(|k| __nm_kget(&k.__nm_c12b78aca4344a45f, || Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) })) }
#[inline]
fn __nm_c12ff9c9f6935d2ee() -> Tstrata_types_HoldState { __NM_KS.with(|k| __nm_kget(&k.__nm_c12ff9c9f6935d2ee, || Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C0) })) }
#[inline]
fn __nm_c132f7de09da6820e() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c132f7de09da6820e, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C5) })) }
#[inline]
fn __nm_c1a0de76569eee8d8() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c1a0de76569eee8d8, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) })) }
#[inline]
fn __nm_c1fc3093bbf8bbf02() -> Tstd_Option_b2614e51 { __NM_KS.with(|k| __nm_kget(&k.__nm_c1fc3093bbf8bbf02, || Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) })) }
#[inline]
fn __nm_c25ed20748078e4a5() -> Tstd_Option_2ff8609c { __NM_KS.with(|k| __nm_kget(&k.__nm_c25ed20748078e4a5, || Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) })) }
#[inline]
fn __nm_c2ad431bdd3230290() -> Tstd_Option_f8e46209 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2ad431bdd3230290, || Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) })) }
#[inline]
fn __nm_c3b5b027ceecca8d2() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c3b5b027ceecca8d2, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C31) })) }
#[inline]
fn __nm_c536dc1376ceff3d0() -> Tstd_Option_f944c8a9 { __NM_KS.with(|k| __nm_kget(&k.__nm_c536dc1376ceff3d0, || Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C0) })) }
#[inline]
fn __nm_c54422ccdf824ebca() -> Tstd_Option_f4e30456 { __NM_KS.with(|k| __nm_kget(&k.__nm_c54422ccdf824ebca, || Tstd_Option_f4e30456 { v: Arc::new(__nm_Tstd_Option_f4e30456::C0) })) }
#[inline]
fn __nm_c565af3e4c61071da() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c565af3e4c61071da, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) })) }
#[inline]
fn __nm_c641457c101064e06() -> Tstd_Option_1e1b3699 { __NM_KS.with(|k| __nm_kget(&k.__nm_c641457c101064e06, || Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) })) }
#[inline]
fn __nm_c6f2d7f44b6b80bef() -> Tstrata_types_HoldDecision { __NM_KS.with(|k| __nm_kget(&k.__nm_c6f2d7f44b6b80bef, || Tstrata_types_HoldDecision { v: Arc::new(__nm_Tstrata_types_HoldDecision::C1) })) }
#[inline]
fn __nm_c70eee0b48a4d70a7() -> Tstd_Option_00c91c4d { __NM_KS.with(|k| __nm_kget(&k.__nm_c70eee0b48a4d70a7, || Tstd_Option_00c91c4d { v: Arc::new(__nm_Tstd_Option_00c91c4d::C0) })) }
#[inline]
fn __nm_c748d5846b8237367() -> Tstd_Option_af2ab5ca { __NM_KS.with(|k| __nm_kget(&k.__nm_c748d5846b8237367, || Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) })) }
#[inline]
fn __nm_c77900374458a0d90() -> Tstrata_types_Principal { __NM_KS.with(|k| __nm_kget(&k.__nm_c77900374458a0d90, || Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) })) }
#[inline]
fn __nm_c809350a0c7113943() -> Tstd_Option_414b82b7 { __NM_KS.with(|k| __nm_kget(&k.__nm_c809350a0c7113943, || Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) })) }
#[inline]
fn __nm_c842b15dceb7dd991() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c842b15dceb7dd991, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C36) })) }
#[inline]
fn __nm_c853eade1ec93ef20() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c853eade1ec93ef20, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) })) }
#[inline]
fn __nm_c8c269bc21a381464() -> Tstd_Option_db2de815 { __NM_KS.with(|k| __nm_kget(&k.__nm_c8c269bc21a381464, || Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C0) })) }
#[inline]
fn __nm_c97035f51633705e8() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c97035f51633705e8, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) })) }
#[inline]
fn __nm_c9f673f5a2a69a1cd() -> Tstd_Option_fe180200 { __NM_KS.with(|k| __nm_kget(&k.__nm_c9f673f5a2a69a1cd, || Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) })) }
#[inline]
fn __nm_ca1762f5ce0ae1b8d() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_ca1762f5ce0ae1b8d, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C25) })) }
#[inline]
fn __nm_ca2baad46edc64bcc() -> Tstd_Option_5aae9829 { __NM_KS.with(|k| __nm_kget(&k.__nm_ca2baad46edc64bcc, || Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) })) }
#[inline]
fn __nm_cb2c5fbf66129cd23() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cb2c5fbf66129cd23, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) })) }
#[inline]
fn __nm_cb3a82cab7af9ab26() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cb3a82cab7af9ab26, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C1) })) }
#[inline]
fn __nm_cbc40585e8246c5b5() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cbc40585e8246c5b5, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) })) }
#[inline]
fn __nm_cd41f3db322116db7() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cd41f3db322116db7, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C32) })) }
#[inline]
fn __nm_cd7092df7cefa6f16() -> Tstrata_types_HoldState { __NM_KS.with(|k| __nm_kget(&k.__nm_cd7092df7cefa6f16, || Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C1) })) }
#[inline]
fn __nm_cd7bbc4fbf5e9fd47() -> Tstrata_types_HoldDecision { __NM_KS.with(|k| __nm_kget(&k.__nm_cd7bbc4fbf5e9fd47, || Tstrata_types_HoldDecision { v: Arc::new(__nm_Tstrata_types_HoldDecision::C0) })) }
#[inline]
fn __nm_cdc2766b90a6f8085() -> Tstd_Option_a1cfebd0 { __NM_KS.with(|k| __nm_kget(&k.__nm_cdc2766b90a6f8085, || Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) })) }
#[inline]
fn __nm_ce07048f770b0559a() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_ce07048f770b0559a, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C33) })) }
#[inline]
fn __nm_ce4a2a5031b2af0f3() -> Tstd_Option_7beab53f { __NM_KS.with(|k| __nm_kget(&k.__nm_ce4a2a5031b2af0f3, || Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C0) })) }
#[inline]
fn __nm_ce754c02a93e4278f() -> Tstrata_types_SummaryChange { __NM_KS.with(|k| __nm_kget(&k.__nm_ce754c02a93e4278f, || Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C2) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_cf0c71234f1891674() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cf0c71234f1891674, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) })) }
#[inline]
fn __nm_cf1311f71696000e6() -> Tstd_Option_6699705b { __NM_KS.with(|k| __nm_kget(&k.__nm_cf1311f71696000e6, || Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) })) }
#[inline]
fn __nm_cf39d222e598eafae() -> Tstd_Option_e85340a8 { __NM_KS.with(|k| __nm_kget(&k.__nm_cf39d222e598eafae, || Tstd_Option_e85340a8 { v: Arc::new(__nm_Tstd_Option_e85340a8::C0) })) }
#[inline]
fn __nm_cfa2c4bd5bbabe6f5() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cfa2c4bd5bbabe6f5, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) })) }
#[inline]
fn __nm_cfff64f15c99268f9() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cfff64f15c99268f9, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) })) }
#[inline]
fn __nm_t0c296ba2a2b043e4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0c296ba2a2b043e4, || Arc::new(String::from("snapshot holds another tenant")))) }
#[inline]
fn __nm_t13a04b439bb9d0d2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t13a04b439bb9d0d2, || Arc::new(String::from("tenant:does_not_exist")))) }
#[inline]
fn __nm_t1a8ecd217493c0a3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1a8ecd217493c0a3, || Arc::new(String::from("query ")))) }
#[inline]
fn __nm_t1e8a7e7236218ab0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1e8a7e7236218ab0, || Arc::new(String::from(" files ")))) }
#[inline]
fn __nm_t1fd606687d2f00f6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1fd606687d2f00f6, || Arc::new(String::from("deciding ")))) }
#[inline]
fn __nm_t27b2cf6447c93c30() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t27b2cf6447c93c30, || Arc::new(String::from("no query ")))) }
#[inline]
fn __nm_t28b3afe4e9930f25() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t28b3afe4e9930f25, || Arc::new(String::from("hold:expiry")))) }
#[inline]
fn __nm_t2bd5aede6cf5ac5e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2bd5aede6cf5ac5e, || Arc::new(String::from("hold:revision")))) }
#[inline]
fn __nm_t2daf2429a4b7b85d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2daf2429a4b7b85d, || Arc::new(String::from("the change no longer applies as ")))) }
#[inline]
fn __nm_t2e61033032fde915() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2e61033032fde915, || Arc::new(String::from(" filed ")))) }
#[inline]
fn __nm_t33385edeb2260352() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t33385edeb2260352, || Arc::new(String::from("summary-not-eligible")))) }
#[inline]
fn __nm_t3863f5117c082ce1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3863f5117c082ce1, || Arc::new(String::from("hold:agent_ceiling")))) }
#[inline]
fn __nm_t39a79c73a2388a42() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t39a79c73a2388a42, || Arc::new(String::from("hold:not_the_requester")))) }
#[inline]
fn __nm_t51881bbc2a1642d7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t51881bbc2a1642d7, || Arc::new(String::from("agent:no_admin_power")))) }
#[inline]
fn __nm_t5dedb319318ea7b8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5dedb319318ea7b8, || Arc::new(String::from(" needs the permission ")))) }
#[inline]
fn __nm_t5faeb39bbbb64e58() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5faeb39bbbb64e58, || Arc::new(String::from("summary-fan-out-exceeded")))) }
#[inline]
fn __nm_t5fc0b6e3adbfd188() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5fc0b6e3adbfd188, || Arc::new(String::from("ledger:self-approval")))) }
#[inline]
fn __nm_t641163e23fa01822() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t641163e23fa01822, || Arc::new(String::from("tenant:snapshot_matches_context")))) }
#[inline]
fn __nm_t6592ab568dcb4e48() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6592ab568dcb4e48, || Arc::new(String::from("hold:exists")))) }
#[inline]
fn __nm_t6a973dccb7993537() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6a973dccb7993537, || Arc::new(String::from("only a signed-in person decides a held operation")))) }
#[inline]
fn __nm_t6fa455d318db8c00() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6fa455d318db8c00, || Arc::new(String::from("summary ")))) }
#[inline]
fn __nm_t72a16d7fe911596f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t72a16d7fe911596f, || Arc::new(String::from("hold:requester_is_a_person")))) }
#[inline]
fn __nm_t76cd6a221d564827() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t76cd6a221d564827, || Arc::new(String::from("no such tenant")))) }
#[inline]
fn __nm_t77c0d341fc4e5175() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t77c0d341fc4e5175, || Arc::new(String::from(" expired at ")))) }
#[inline]
fn __nm_t7c443be34c0b05f6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7c443be34c0b05f6, || Arc::new(String::from("hold:approver_is_declared")))) }
#[inline]
fn __nm_t7d6594d8c52f183e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7d6594d8c52f183e, || Arc::new(String::from(", approver ")))) }
#[inline]
fn __nm_t82d83819389c851b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t82d83819389c851b, || Arc::new(String::from("aggregate ")))) }
#[inline]
fn __nm_t845cbaf71d78daef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t845cbaf71d78daef, || Arc::new(String::from(": ")))) }
#[inline]
fn __nm_t881a057adbfe71fa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t881a057adbfe71fa, || Arc::new(String::from("hold:decider_is_a_person")))) }
#[inline]
fn __nm_t8b2696dacef8ecf3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8b2696dacef8ecf3, || Arc::new(String::from(", context names ")))) }
#[inline]
fn __nm_t8da2191c49ce83ce() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8da2191c49ce83ce, || Arc::new(String::from("hold:input_hash")))) }
#[inline]
fn __nm_t974ea79aa2e9fe6f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t974ea79aa2e9fe6f, || Arc::new(String::from("the tenant already exists")))) }
#[inline]
fn __nm_t9880ae915aa7ed53() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9880ae915aa7ed53, || Arc::new(String::from("no object type ")))) }
#[inline]
fn __nm_t9c9381d9b589e7d5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9c9381d9b589e7d5, || Arc::new(String::from(", expires at ")))) }
#[inline]
fn __nm_tae14f95ef1e200a3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tae14f95ef1e200a3, || Arc::new(String::from("h-")))) }
#[inline]
fn __nm_tb17a16d5e0362068() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb17a16d5e0362068, || Arc::new(String::from("record ")))) }
#[inline]
fn __nm_tbea32abdc5252542() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbea32abdc5252542, || Arc::new(String::from("only a signed-in person files a change for approval")))) }
#[inline]
fn __nm_tca550499791e4448() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tca550499791e4448, || Arc::new(String::from(" no longer applies: ")))) }
#[inline]
fn __nm_tcb791d50719aa295() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcb791d50719aa295, || Arc::new(String::from("hold:limit")))) }
#[inline]
fn __nm_tcea4348077386650() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcea4348077386650, || Arc::new(String::from("snapshot is of ")))) }
#[inline]
fn __nm_td626e0f5c3c9b741() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td626e0f5c3c9b741, || Arc::new(String::from("aggregate-filter:")))) }
#[inline]
fn __nm_tdaf9fa8b04c447a4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdaf9fa8b04c447a4, || Arc::new(String::from("snapshot is of another tenant")))) }
#[inline]
fn __nm_te1ab8e84b6daca92() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te1ab8e84b6daca92, || Arc::new(String::from("no held operation ")))) }
#[inline]
fn __nm_te506adacaec01a26() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te506adacaec01a26, || Arc::new(String::from("the agent ")))) }
#[inline]
fn __nm_te86d2b84e7d7b44e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te86d2b84e7d7b44e, || Arc::new(String::from("hold:requester_authority")))) }
#[inline]
fn __nm_te89d3e1396486b8d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te89d3e1396486b8d, || Arc::new(String::from("the state ")))) }
#[inline]
fn __nm_tf2268176909485d4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf2268176909485d4, || Arc::new(String::from("the approver is neither the actor of the held transaction nor the person it was made for")))) }
#[inline]
fn __nm_tf8add3114588624c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf8add3114588624c, || Arc::new(String::from("hold:filed")))) }
#[inline]
fn __nm_tff0151798e87c2b2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tff0151798e87c2b2, || Arc::new(String::from("hold:approver_permission")))) }

