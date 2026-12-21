#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_f64::*;
use nmk_std_int::*;
use nmk_std_json::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_agents_cyc_3::*;
use nmk_strata_kernel_agents_cyc_4::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_blocks::*;
use nmk_strata_kernel_canon::*;
use nmk_strata_kernel_capabilities::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_declared_types::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_de::*;
use nmk_strata_kernel_json_decodes::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_query_plan::*;
use nmk_strata_kernel_search::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_templates::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_598fb299 {
C0,
C1(Tstrata_kernel_evolution_Projection),
}
#[derive(Clone)]
pub struct Tstd_Option_598fb299 { pub v: Arc<__nm_Tstd_Option_598fb299> }

impl Tstd_Option_598fb299 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_598fb299 { v: Arc::new(__nm_Tstd_Option_598fb299::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_866c813d {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstd_Tuple2_8f02d251,
}

impl Tstd_Tuple2_866c813d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_866c813d { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::new(String::new()) })) }, f_1: Tstd_Tuple2_8f02d251 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_FieldId { f_0: Arc::new(String::new()) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_8f05bd60 {
pub f_0: Arc<Vec<Tstd_Tuple2_2095af4f>>,
pub f_1: Arc<Vec<Tstrata_kernel_transition_Violation>>,
}

impl Tstd_Tuple2_8f05bd60 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8f05bd60 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_9e400f66 {
pub f_0: Big,
pub f_1: Arc<Vec<Tstd_Tuple2_2095af4f>>,
pub f_2: Arc<Vec<Tstrata_kernel_transition_Violation>>,
}

impl Tstd_Tuple3_9e400f66 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_9e400f66 { f_0: Big::default(), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_rules_Failure {
pub f_0: Tstrata_types_Check,
pub f_1: Tstrata_types_ErrorKind,
}

impl Tstrata_kernel_rules_Failure {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Failure { f_0: Tstrata_types_Check { f_0: Arc::new(String::new()), f_1: 0u8, f_2: Arc::new(String::new()) }, f_1: Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_rules_Validation {
pub f_0: Arc<Vec<Tstrata_types_Check>>,
pub f_1: Arc<Vec<Tstrata_kernel_rules_Failure>>,
}

impl Tstrata_kernel_rules_Validation {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Validation { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_54386b6a {
C0(Tstd_Tuple2_8f05bd60),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_54386b6a { pub v: Arc<__nm_Tstrata_types_Result_54386b6a> }

impl Tstrata_types_Result_54386b6a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C0(Tstd_Tuple2_8f05bd60 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_bdeb424f {
C0(Tstrata_kernel_rules_Validation),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_bdeb424f { pub v: Arc<__nm_Tstrata_types_Result_bdeb424f> }

impl Tstrata_types_Result_bdeb424f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(Tstrata_kernel_rules_Validation { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) })) } }
}

pub fn k_std_array_bsearch_a56c755a_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>, mut a2: Arc<Vec<Tstd_Tuple2_7892ccf0>>, mut a3: Tstd_Tuple2_8c5ecf16) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_f4f9f1e0_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_f4f9f1e0_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>, mut a2: Arc<Vec<Tstd_Tuple2_7892ccf0>>, mut a3: Tstd_Tuple2_8c5ecf16, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_7892ccf0 = Tstd_Tuple2_7892ccf0::__nm_zero();
let mut t_8: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16> = (Arc::new(|_p0: Tstd_Tuple2_7892ccf0| -> Tstd_Tuple2_8c5ecf16 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
let mut tcp_a3: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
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

pub fn k_std_array_concat_c79b5851_u(mut a0: Arc<Vec<Tstd_Tuple2_7892ccf0>>, mut a1: Arc<Vec<Tstd_Tuple2_7892ccf0>>) -> Arc<Vec<Tstd_Tuple2_7892ccf0>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_7892ccf0 = Tstd_Tuple2_7892ccf0::__nm_zero();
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

pub fn k_std_array_insert_at_a6eea98f_u(mut a0: Arc<Vec<Tstd_Tuple2_7892ccf0>>, mut a1: Big, mut a2: Tstd_Tuple2_7892ccf0) -> Arc<Vec<Tstd_Tuple2_7892ccf0>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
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
return k_std_array_concat_c79b5851_u(t_3, t_7);
}

pub fn k_std_array_remove_at_915c62e7_u(mut a0: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_023d3b52_u(t_2, t_10);
}

pub fn k_std_fst_29541ab1(mut a0: Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16 {
return a0.f_0;
}

pub fn k_std_map_entries_3287d3e9(mut a0: Tstd_Map_f6f6da5f) -> Arc<Vec<Tstd_Tuple2_7892ccf0>> {
return a0.f_0;
}

pub fn k_std_map_get_c5c3c554_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Tstd_Map_f6f6da5f, mut a2: Tstd_Tuple2_8c5ecf16) -> Tstd_Option_598fb299 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_7892ccf0 = Tstd_Tuple2_7892ccf0::__nm_zero();
let mut r_6: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
x_0 = k_std_map_search_07a28919_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_3287d3e9(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_598fb299 { v: Arc::new(__nm_Tstd_Option_598fb299::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_c5c3c554_u_k35b74474();
}
return r_6;
}

fn k_std_map_get_c5c3c554_u_k35b74474__nm_init() -> Tstd_Option_598fb299 {
return Tstd_Option_598fb299 { v: Arc::new(__nm_Tstd_Option_598fb299::C0) };
}

pub fn k_std_map_get_c5c3c554_u_k35b74474() -> Tstd_Option_598fb299 { __nm_konst(1933313276334137339u64, "k_std_map_get_c5c3c554_u_k35b74474", k_std_map_get_c5c3c554_u_k35b74474__nm_init) }

pub fn k_std_map_get_d32902ca_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Option_cc8b1a0a {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
let mut r_6: Tstd_Option_cc8b1a0a = Tstd_Option_cc8b1a0a::__nm_zero();
x_0 = k_std_map_search_da43d36e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_ea108baa(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_cc8b1a0a { v: Arc::new(__nm_Tstd_Option_cc8b1a0a::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_d32902ca_u_ke05758c6();
}
return r_6;
}

pub fn k_std_map_insert_6436cdb0_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Tstd_Map_f6f6da5f, mut a2: Tstd_Tuple2_8c5ecf16, mut a3: Tstrata_kernel_evolution_Projection) -> Tstd_Map_f6f6da5f {
let mut x_0: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_7892ccf0 = Tstd_Tuple2_7892ccf0::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_7892ccf0 = Tstd_Tuple2_7892ccf0::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_3287d3e9(a1.clone());
x_1 = k_std_map_search_07a28919_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_7892ccf0 { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_7892ccf0 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_a6eea98f_u(x_0, t_8, t_9);
}
return Tstd_Map_f6f6da5f { f_0: r_10 };
}

pub fn k_std_map_keys_6a130b9c(mut a0: Tstd_Map_3fb0a56e) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_ea108baa(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { k_std_fst_c149a84f(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>) };
t_2 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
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

pub fn k_std_map_remove_0b98dd3d_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Map_3fb0a56e {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
x_0 = k_std_map_search_da43d36e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_ea108baa(a1);
t_4 = k_std_array_remove_at_915c62e7_u(t_3, x_0);
r_5 = Tstd_Map_3fb0a56e { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_search_07a28919_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Tstd_Map_f6f6da5f, mut a2: Tstd_Tuple2_8c5ecf16) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16> = (Arc::new(|_p0: Tstd_Tuple2_7892ccf0| -> Tstd_Tuple2_8c5ecf16 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>);
let mut t_1: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_7892ccf0| -> Tstd_Tuple2_8c5ecf16 { k_std_fst_29541ab1(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>) };
t_1 = k_std_map_entries_3287d3e9(a1);
return k_std_array_bsearch_a56c755a_u(a0, t_0, t_1, a2);
}

pub fn k_strata_kernel_aggregates_groupable_a46a7dc0(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a2: Arc<Vec<Tstrata_types_FieldId>>, mut a3: Tstrata_types_ObjectTypeDef, mut a4: Arc<String>, mut a5: Tstrata_types_FieldId, mut a6: Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut x_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut r_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_13: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut v_26: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut r_41: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_42: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_types_FieldId_eq_929a38f5(a5.clone());
x_1 = k_std_array_any_5fb98682_u(t_0, a2);
if (x_1) != 0 {
r_10 = a0;
} else {
t_2 = k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1();
t_3 = __nm_cat(a1.clone(), &*{t_2});
t_4 = __nm_cat(t_3, &*{a4.clone()});
t_5 = k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = __nm_cat(t_6, &*{a5.f_0.clone()});
t_8 = k_strata_kernel_aggregates_named_field_bc1da15c_u_kc0706152();
t_9 = __nm_cat(t_7, &*{t_8});
r_10 = { let mut __t = a0; let __v = t_9; __nm_push("strata.kernel.aggregates.named_field", &mut __t, __v); __t };
}
x_11 = r_10;
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_13 = k_std_map_get_57f6cd71_u(t_12, a3.f_2, a5.clone());
{ let __nm_s = x_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_14 = k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1();
t_15 = __nm_cat(a1, &*{t_14});
t_16 = __nm_cat(t_15, &*{a4});
t_17 = k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = __nm_cat(t_18, &*{a5.f_0});
t_20 = k_strata_kernel_aggregates_named_field_bc1da15c_u_kcbb10b64();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = a3.f_0.f_0;
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_aggregates_named_field_bc1da15c_u_k2caad677();
t_25 = __nm_cat(t_23, &*{t_24});
r_42 = { let mut __t = x_11; let __v = t_25; __nm_push("strata.kernel.aggregates.named_field", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_26 = __f0;
t_27 = (&*(a6))(v_26.f_2.clone());
t_28 = ((t_27) ^ (1u8));
if (t_28) != 0 {
t_29 = k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1();
t_30 = __nm_cat(a1, &*{t_29});
t_31 = __nm_cat(t_30, &*{a4});
t_32 = k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2();
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = __nm_cat(t_33, &*{a5.f_0});
t_35 = k_strata_kernel_aggregates_named_field_bc1da15c_u_kb840a58e();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_types_FieldType_name_f8696b0f(v_26.f_2);
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_aggregates_named_field_bc1da15c_u_k2ce5b401();
t_40 = __nm_cat(t_38, &*{t_39});
r_41 = { let mut __t = x_11; let __v = t_40; __nm_push("strata.kernel.aggregates.named_field", &mut __t, __v); __t };
} else {
r_41 = x_11;
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1() -> Arc<String> { __nm_konst(9670319121722057948u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1", k_strata_kernel_aggregates_named_field_bc1da15c_u_k20d10ae1__nm_init) }

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_k2caad677__nm_init() -> Arc<String> {
return Arc::new(String::from(" lacks"));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_k2caad677() -> Arc<String> { __nm_konst(10079498580846779739u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_k2caad677", k_strata_kernel_aggregates_named_field_bc1da15c_u_k2caad677__nm_init) }

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_k2ce5b401__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not one this aggregate admits"));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_k2ce5b401() -> Arc<String> { __nm_konst(4172450349263560584u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_k2ce5b401", k_strata_kernel_aggregates_named_field_bc1da15c_u_k2ce5b401__nm_init) }

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kb840a58e__nm_init() -> Arc<String> {
return Arc::new(String::from(" of type "));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kb840a58e() -> Arc<String> { __nm_konst(6049600468713752842u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_kb840a58e", k_strata_kernel_aggregates_named_field_bc1da15c_u_kb840a58e__nm_init) }

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kc0706152__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a declared field"));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kc0706152() -> Arc<String> { __nm_konst(5464284303571181396u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_kc0706152", k_strata_kernel_aggregates_named_field_bc1da15c_u_kc0706152__nm_init) }

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kcbb10b64__nm_init() -> Arc<String> {
return Arc::new(String::from(", which "));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kcbb10b64() -> Arc<String> { __nm_konst(14203586121797087249u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_kcbb10b64", k_strata_kernel_aggregates_named_field_bc1da15c_u_kcbb10b64__nm_init) }

fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2() -> Arc<String> { __nm_konst(774447259904823515u64, "k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2", k_strata_kernel_aggregates_named_field_bc1da15c_u_kd63702e2__nm_init) }

pub fn k_strata_kernel_aggregates_orderable_bbc8a36a(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut x_7: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_16: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut x_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_22: Tstd_Tuple2_6ad711f0 = Tstd_Tuple2_6ad711f0::__nm_zero();
let mut t_23: Tstd_Tuple2_6ad711f0 = Tstd_Tuple2_6ad711f0::__nm_zero();
let mut t_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_29: u8 = 0u8;
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut r_39: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_42: u8 = 0u8;
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut r_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_50: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_51: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_52: Tstd_Tuple2_6ad711f0 = Tstd_Tuple2_6ad711f0::__nm_zero();
let mut x_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: u8 = 0u8;
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Big = Big::default();
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Big = Big::default();
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut r_69: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_70: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_71: Tstd_Set_5459b631 = Tstd_Set_5459b631::__nm_zero();
let mut t_72: Tstd_Tuple2_ed404424 = Tstd_Tuple2_ed404424::__nm_zero();
let mut t_73: Tstd_Tuple2_ed404424 = Tstd_Tuple2_ed404424::__nm_zero();
let mut t_74: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut x_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>);
let mut x_83: u8 = 0u8;
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut r_86: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_87: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_88: Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>);
let mut x_89: Tstd_Set_5459b631 = Tstd_Set_5459b631::__nm_zero();
let mut t_90: u8 = 0u8;
let mut t_91: u32 = 0u32;
let mut t_92: u8 = 0u8;
let mut t_93: u8 = 0u8;
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Big = Big::default();
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: u32 = 0u32;
let mut t_104: Big = Big::default();
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut r_107: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_109: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut r_113: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut v_116: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_127: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_141: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut v_144: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_147: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut v_150: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_153: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut v_156: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_159: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_160: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_161: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_162: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut r_165: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_166: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: u8 = 0u8;
let mut v_180: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut r_181: u8 = 0u8;
let mut r_190: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_191: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_192: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_193: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_194: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut r_195: u8 = 0u8;
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut r_198: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_199: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: u8 = 0u8;
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut r_205: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_206: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_207: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_208: u32 = 0u32;
let mut t_209: u8 = 0u8;
let mut t_210: u32 = 0u32;
let mut t_211: u8 = 0u8;
let mut t_212: u8 = 0u8;
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Big = Big::default();
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: u32 = 0u32;
let mut t_223: Big = Big::default();
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Arc<String> = Arc::new(String::new());
let mut v_226: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_227: u8 = 0u8;
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut r_230: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_231: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_232: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_233: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_234: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_235: u8 = 0u8;
let mut v_236: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut r_237: u8 = 0u8;
let mut t_238: u8 = 0u8;
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut r_241: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_242: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_243: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Arc<String> = Arc::new(String::new());
let mut v_246: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_247: u8 = 0u8;
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut r_251: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_252: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_253: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<dyn Fn(Tstrata_types_FieldType) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldType| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>);
let mut r_256: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_257: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_258: u32 = 0u32;
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Big = Big::default();
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut r_264: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_265: u32 = 0u32;
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Big = Big::default();
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut r_271: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_272: u32 = 0u32;
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Arc<String> = Arc::new(String::new());
let mut t_275: Big = Big::default();
let mut t_276: Arc<String> = Arc::new(String::new());
let mut t_277: Arc<String> = Arc::new(String::new());
let mut r_278: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_279: u32 = 0u32;
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Big = Big::default();
let mut t_283: Arc<String> = Arc::new(String::new());
let mut t_284: Arc<String> = Arc::new(String::new());
let mut r_285: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_286: u32 = 0u32;
let mut t_287: Arc<String> = Arc::new(String::new());
let mut t_288: Arc<String> = Arc::new(String::new());
let mut t_289: Big = Big::default();
let mut t_290: Arc<String> = Arc::new(String::new());
let mut t_291: Arc<String> = Arc::new(String::new());
let mut r_292: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Arc<String> = Arc::new(String::new());
let mut t_295: u32 = 0u32;
let mut t_296: Big = Big::default();
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Arc<String> = Arc::new(String::new());
let mut t_301: Arc<dyn Fn(u32) -> Arc<String>> = (Arc::new(|_p0: u32| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<String>>);
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut v_304: u32 = 0u32;
let mut t_305: u8 = 0u8;
let mut t_306: u32 = 0u32;
let mut t_307: u8 = 0u8;
let mut t_308: u8 = 0u8;
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Arc<String> = Arc::new(String::new());
let mut t_311: u32 = 0u32;
let mut t_312: Big = Big::default();
let mut t_313: Arc<String> = Arc::new(String::new());
let mut t_314: Arc<String> = Arc::new(String::new());
let mut t_315: Arc<String> = Arc::new(String::new());
let mut t_316: Arc<String> = Arc::new(String::new());
let mut t_317: Arc<dyn Fn(u32) -> Arc<String>> = (Arc::new(|_p0: u32| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(u32) -> Arc<String>>);
let mut t_318: Arc<String> = Arc::new(String::new());
let mut t_319: Arc<String> = Arc::new(String::new());
let mut r_320: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_321: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_322: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_323: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_324: Tstd_Tuple2_ed404424 = Tstd_Tuple2_ed404424::__nm_zero();
let mut r_325: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_326: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_327: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_328: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_329: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_330: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_331: u64 = 0u64;
let mut t_332: u64 = 0u64;
let mut t_334: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_335: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_336: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_337: u64 = 0u64;
let mut t_338: u64 = 0u64;
let mut t_340: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut v_341: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_342: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_343: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_344: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_345: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_348: Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>);
let mut t_349: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_350: u8 = 0u8;
let mut t_351: Arc<String> = Arc::new(String::new());
let mut t_352: Arc<String> = Arc::new(String::new());
let mut t_353: Arc<String> = Arc::new(String::new());
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut t_357: Arc<String> = Arc::new(String::new());
let mut t_358: Arc<String> = Arc::new(String::new());
let mut t_359: Arc<String> = Arc::new(String::new());
let mut t_360: Arc<String> = Arc::new(String::new());
let mut t_361: Arc<String> = Arc::new(String::new());
let mut t_362: Arc<String> = Arc::new(String::new());
let mut t_363: Arc<String> = Arc::new(String::new());
let mut r_364: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_365: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_366: Big = Big::default();
let mut t_367: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_368: Big = Big::default();
let mut t_369: u8 = 0u8;
let mut t_370: Big = Big::default();
let mut t_371: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_372: Big = Big::default();
let mut t_373: u8 = 0u8;
let mut t_374: u8 = 0u8;
let mut t_375: u8 = 0u8;
let mut t_376: u8 = 0u8;
let mut t_377: Arc<String> = Arc::new(String::new());
let mut t_378: Arc<String> = Arc::new(String::new());
let mut t_379: Arc<String> = Arc::new(String::new());
let mut t_380: Arc<String> = Arc::new(String::new());
let mut t_381: Arc<String> = Arc::new(String::new());
let mut t_382: Arc<String> = Arc::new(String::new());
let mut t_383: Arc<String> = Arc::new(String::new());
let mut t_384: Arc<String> = Arc::new(String::new());
let mut r_385: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_386: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_387: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_388: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_389: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_std_map_values_2725ca6a(a0.f_8.clone());
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
x_6 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(t_2.clone());
x_7 = k_strata_kernel_aggregates_declared_of_bb9a615b(t_2.clone());
t_8 = __nm_bofu((((x_6.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_beq(t_8, t_9);
t_11 = __nm_bofu((((x_7.len() as u64)) as u128));
t_12 = Big::S(0i64);
t_13 = __nm_beq(t_11, t_12);
t_14 = ((t_10) & (t_13));
if (t_14) != 0 {
r_326 = t_1;
} else {
t_15 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_16 = k_std_map_get_72d7be2b_u(t_15, a0.f_1.clone(), t_2.f_1);
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_325 = t_1;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_17 = __f0;
t_18 = k_strata_kernel_aggregates_problems_17b05020_u_k24c379cb();
t_19 = t_2.f_0.f_0;
x_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_std_set_empty_2e508217();
t_22 = Tstd_Tuple2_6ad711f0 { f_0: t_1, f_1: t_21 };
t_23 = t_22;
t_25 = 0u64;
t_26 = (x_7.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = x_7[__nm_ix(t_25)].clone();
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_29 = k_std_map_has_e02d1ba1_u(t_28, v_17.f_2.clone(), t_24.clone());
if (t_29) != 0 {
r_39 = t_23.f_0;
} else {
t_30 = k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166();
t_31 = __nm_cat(x_20.clone(), &*{t_30});
t_32 = __nm_cat(t_31, &*{t_24.f_0.clone()});
t_33 = k_strata_kernel_aggregates_problems_17b05020_u_kf642f233();
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = v_17.f_0.f_0.clone();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_aggregates_problems_17b05020_u_k91b8dceb();
t_38 = __nm_cat(t_36, &*{t_37});
r_39 = { let mut __t = t_23.f_0; let __v = t_38; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
x_40 = r_39;
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_42 = k_std_set_has_f402d93c_u(t_41, t_23.f_1.clone(), t_24.clone());
if (t_42) != 0 {
t_43 = k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166();
t_44 = __nm_cat(x_20.clone(), &*{t_43});
t_45 = __nm_cat(t_44, &*{t_24.f_0.clone()});
t_46 = k_strata_kernel_aggregates_problems_17b05020_u_k15afe4ea();
t_47 = __nm_cat(t_45, &*{t_46});
r_48 = { let mut __t = x_40; let __v = t_47; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_48 = x_40;
}
x_49 = r_48;
t_50 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_51 = k_std_set_insert_7629e770_u(t_50, t_23.f_1, t_24);
t_23 = Tstd_Tuple2_6ad711f0 { f_0: x_49, f_1: t_51 };
t_25 = (t_25).wrapping_add(1u64);
}
x_52 = t_23;
x_53 = x_52.f_0;
t_54 = k_strata_kernel_limits_MAX_AGGREGATES_PER__65799278(0u8);
t_55 = __nm_bofu((((x_6.len() as u64)) as u128));
t_56 = __nm_blt(t_54, t_55);
if (t_56) != 0 {
t_57 = k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2();
t_58 = __nm_cat(t_57, &*{x_20.clone()});
t_59 = k_strata_kernel_aggregates_problems_17b05020_u_k30f30443();
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = __nm_bofu((((x_6.len() as u64)) as u128));
t_62 = __nm_bdec(t_61);
t_63 = __nm_cat(t_60, &*{t_62});
t_64 = k_strata_kernel_aggregates_problems_17b05020_u_k176f0f65();
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = k_strata_kernel_limits_MAX_AGGREGATES_PER__65799278(0u8);
t_67 = __nm_bdec(t_66);
t_68 = __nm_cat(t_65, &*{t_67});
r_69 = { let mut __t = x_53; let __v = t_68; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_69 = x_53;
}
x_70 = r_69;
t_71 = k_std_set_empty_2988aa5d();
t_72 = Tstd_Tuple2_ed404424 { f_0: t_71, f_1: x_70 };
t_73 = t_72;
t_75 = 0u64;
t_76 = (x_6.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = x_6[__nm_ix(t_75)].clone();
t_78 = k_strata_kernel_aggregates_problems_17b05020_u_kc97be453();
t_79 = __nm_cat(x_20.clone(), &*{t_78});
t_80 = t_74.f_0.f_0.clone();
x_81 = __nm_cat(t_79, &*{t_80});
t_82 = { (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { k_strata_types_AggregateId_cmp_639224e4(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>) };
x_83 = k_std_set_has_1d897544_u(t_82, t_73.f_0.clone(), t_74.f_0.clone());
if (x_83) != 0 {
t_84 = k_strata_kernel_aggregates_problems_17b05020_u_k6fa9fcc2();
t_85 = __nm_cat(x_81.clone(), &*{t_84});
r_86 = { let mut __t = t_73.f_1; let __v = t_85; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_86 = t_73.f_1;
}
x_87 = r_86;
t_88 = { (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering> { k_strata_types_AggregateId_cmp_639224e4(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Tstd_Ordering>>) };
x_89 = k_std_set_insert_5be38d10_u(t_88, t_73.f_0, t_74.f_0.clone());
t_90 = (((t_74.f_7.clone()) == (0u32)) as u8);
t_91 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_92 = (((t_91) < (t_74.f_7.clone())) as u8);
t_93 = ((t_90) | (t_92));
if (t_93) != 0 {
t_94 = k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2();
t_95 = __nm_cat(t_94, &*{x_81.clone()});
t_96 = k_strata_kernel_aggregates_problems_17b05020_u_k637b075b();
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = __nm_bofu(((t_74.f_7.clone()) as u128));
t_99 = __nm_bdec(t_98);
t_100 = __nm_cat(t_97, &*{t_99});
t_101 = k_strata_kernel_aggregates_problems_17b05020_u_kcd7d19f2();
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_104 = __nm_bofu(((t_103) as u128));
t_105 = __nm_bdec(t_104);
t_106 = __nm_cat(t_102, &*{t_105});
r_107 = { let mut __t = x_87; let __v = t_106; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_107 = x_87;
}
x_108 = r_107;
{ let __nm_s = t_74.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
{ let __nm_s = t_74.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_113 = x_108;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_kernel_aggregates_problems_17b05020_u_k912ed77f();
t_111 = __nm_cat(x_81.clone(), &*{t_110});
t_112 = __nm_cat(t_111, &*{v_109.f_0});
r_113 = { let mut __t = x_108; let __v = t_112; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_160 = r_113;
}
__nm_Tstrata_types_AggregateKind::C1 => {
{ let __nm_s = t_74.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_114 = k_strata_kernel_aggregates_problems_17b05020_u_k7f6e39bf();
t_115 = __nm_cat(x_81.clone(), &*{t_114});
r_127 = { let mut __t = x_108; let __v = t_115; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_116 = __f0.clone();
t_117 = k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc();
t_126 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_118(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_127 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81.clone(), x_7.clone(), v_17.clone(), t_117, v_116, t_126);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_127;
}
__nm_Tstrata_types_AggregateKind::C2 => {
{ let __nm_s = t_74.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_128 = k_strata_kernel_aggregates_problems_17b05020_u_k5d327ef4();
t_129 = __nm_cat(x_81.clone(), &*{t_128});
r_141 = { let mut __t = x_108; let __v = t_129; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_130 = __f0.clone();
t_131 = k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc();
t_140 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_132(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_141 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81.clone(), x_7.clone(), v_17.clone(), t_131, v_130, t_140);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_141;
}
__nm_Tstrata_types_AggregateKind::C3 => {
{ let __nm_s = t_74.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_142 = k_strata_kernel_aggregates_problems_17b05020_u_kcbdf9924();
t_143 = __nm_cat(x_81.clone(), &*{t_142});
r_147 = { let mut __t = x_108; let __v = t_143; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_144 = __f0.clone();
t_145 = k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a();
t_146 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_147 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81.clone(), x_7.clone(), v_17.clone(), t_145, v_144, t_146);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_147;
}
__nm_Tstrata_types_AggregateKind::C4 => {
{ let __nm_s = t_74.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_148 = k_strata_kernel_aggregates_problems_17b05020_u_kb66a776a();
t_149 = __nm_cat(x_81.clone(), &*{t_148});
r_153 = { let mut __t = x_108; let __v = t_149; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_150 = __f0.clone();
t_151 = k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a();
t_152 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_153 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81.clone(), x_7.clone(), v_17.clone(), t_151, v_150, t_152);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_153;
}
__nm_Tstrata_types_AggregateKind::C5 => {
{ let __nm_s = t_74.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_154 = k_strata_kernel_aggregates_problems_17b05020_u_ke2b91856();
t_155 = __nm_cat(x_81.clone(), &*{t_154});
r_159 = { let mut __t = x_108; let __v = t_155; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_156 = __f0.clone();
t_157 = k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a();
t_158 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_orderable_bbc8a36a(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_159 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_108, x_81.clone(), x_7.clone(), v_17.clone(), t_157, v_156, t_158);
}
_ => {
__nm_trap();
}
}
}
r_160 = r_159;
}
_ => {
__nm_trap();
}
}
}
x_161 = r_160;
{ let __nm_s = t_74.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
{ let __nm_s = t_74.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_165 = x_161;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_162 = __f0.clone();
t_163 = k_strata_kernel_aggregates_problems_17b05020_u_kbd19b62f();
t_164 = __nm_cat(x_81.clone(), &*{t_163});
r_165 = { let mut __t = x_161; let __v = t_164; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_192 = r_165;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_166 = __f0.clone();
t_167 = k_strata_kernel_aggregates_problems_17b05020_u_k2d447452();
t_168 = k_strata_kernel_aggregates_roll_up_02d74ad1(t_74.clone());
if (t_168) != 0 {
r_191 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_169(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
} else {
{ let __nm_s = t_74.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
r_181 = 0u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_180 = __f0.clone();
r_181 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_181) != 0 {
r_190 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_182(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
} else {
r_190 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_groupable_a46a7dc0(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
}
r_191 = r_190;
}
r_192 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_161, x_81.clone(), x_7.clone(), v_17.clone(), t_167, v_166, r_191);
}
_ => {
__nm_trap();
}
}
}
x_193 = r_192;
{ let __nm_s = t_74.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_233 = x_193;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_194 = __f0.clone();
{ let __nm_s = t_74.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_195 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_195 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_195 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_195 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_195 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_195 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_195) != 0 {
t_196 = k_strata_kernel_aggregates_problems_17b05020_u_k36d5b1cc();
t_197 = __nm_cat(x_81.clone(), &*{t_196});
r_198 = { let mut __t = x_193; let __v = t_197; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_198 = x_193;
}
x_199 = r_198;
t_200 = k_std_set_size_906a4d9b(v_194.f_0);
t_201 = Big::S(0i64);
t_202 = __nm_beq(t_200, t_201);
if (t_202) != 0 {
t_203 = k_strata_kernel_aggregates_problems_17b05020_u_ka2947b2d();
t_204 = __nm_cat(x_81.clone(), &*{t_203});
r_205 = { let mut __t = x_199; let __v = t_204; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_205 = x_199;
}
x_206 = r_205;
x_207 = x_206;
{ let __nm_s = v_194.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_232 = x_207;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_208 = __f0;
t_209 = (((v_208) == (0u32)) as u8);
t_210 = k_strata_kernel_limits_MAX_SUMMARY_FAN_OUT_392c7181(0u8);
t_211 = (((t_210) < (v_208)) as u8);
t_212 = ((t_209) | (t_211));
if (t_212) != 0 {
t_213 = k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2();
t_214 = __nm_cat(t_213, &*{x_81.clone()});
t_215 = k_strata_kernel_aggregates_problems_17b05020_u_k16349ea9();
t_216 = __nm_cat(t_214, &*{t_215});
t_217 = __nm_bofu(((v_208) as u128));
t_218 = __nm_bdec(t_217);
t_219 = __nm_cat(t_216, &*{t_218});
t_220 = k_strata_kernel_aggregates_problems_17b05020_u_kcd7d19f2();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = k_strata_kernel_limits_MAX_SUMMARY_FAN_OUT_392c7181(0u8);
t_223 = __nm_bofu(((t_222) as u128));
t_224 = __nm_bdec(t_223);
t_225 = __nm_cat(t_221, &*{t_224});
r_231 = { let mut __t = x_207; let __v = t_225; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
{ let __nm_s = t_74.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_227 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_226 = __f0.clone();
r_227 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_227) != 0 {
t_228 = k_strata_kernel_aggregates_problems_17b05020_u_ka50b2709();
t_229 = __nm_cat(x_81.clone(), &*{t_228});
r_230 = { let mut __t = x_207; let __v = t_229; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_230 = x_207;
}
r_231 = r_230;
}
r_232 = r_231;
}
_ => {
__nm_trap();
}
}
}
r_233 = r_232;
}
_ => {
__nm_trap();
}
}
}
x_234 = r_233;
t_235 = k_strata_kernel_aggregates_roll_up_02d74ad1(t_74.clone());
{ let __nm_s = t_74.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d2b846bf::C0 => {
r_237 = 0u8;
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_236 = __f0;
r_237 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_238 = ((t_235) & (r_237));
if (t_238) != 0 {
t_239 = k_strata_kernel_aggregates_problems_17b05020_u_k6b710474();
t_240 = __nm_cat(x_81.clone(), &*{t_239});
r_241 = { let mut __t = x_234; let __v = t_240; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_241 = x_234;
}
x_242 = r_241;
{ let __nm_s = t_74.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_256 = x_242;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_243 = __f0;
{ let __nm_s = t_74.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
t_244 = k_strata_kernel_aggregates_problems_17b05020_u_k82cd4b61();
t_245 = __nm_cat(x_81.clone(), &*{t_244});
r_252 = { let mut __t = x_242; let __v = t_245; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_246 = __f0;
t_247 = k_strata_types_FieldId_eq_929a38f5_u(v_246, v_243.clone());
if (t_247) != 0 {
t_248 = k_strata_kernel_aggregates_problems_17b05020_u_k15a85861();
t_249 = __nm_cat(x_81.clone(), &*{t_248});
t_250 = __nm_cat(t_249, &*{v_243.f_0.clone()});
r_251 = { let mut __t = x_242; let __v = t_250; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_251 = x_242;
}
r_252 = r_251;
}
_ => {
__nm_trap();
}
}
}
x_253 = r_252;
t_254 = k_strata_kernel_aggregates_problems_17b05020_u_k2d447452();
t_255 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> u8 { k_strata_kernel_aggregates_groupable_a46a7dc0(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> u8>) };
r_256 = k_strata_kernel_aggregates_named_field_bc1da15c_u(x_253, x_81.clone(), x_7.clone(), v_17.clone(), t_254, v_243, t_255);
}
_ => {
__nm_trap();
}
}
}
x_257 = r_256;
{ let __nm_s = t_74.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C0 => {
{ let __nm_s = t_74.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_264 = x_257;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_258 = __f0;
t_259 = k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c();
t_260 = __nm_cat(x_81, &*{t_259});
t_261 = __nm_bofu(((v_258) as u128));
t_262 = __nm_bdec(t_261);
t_263 = __nm_cat(t_260, &*{t_262});
r_264 = { let mut __t = x_257; let __v = t_263; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_264;
}
__nm_Tstrata_types_AggregateKind::C1 => {
{ let __nm_s = t_74.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_271 = x_257;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_265 = __f0;
t_266 = k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c();
t_267 = __nm_cat(x_81, &*{t_266});
t_268 = __nm_bofu(((v_265) as u128));
t_269 = __nm_bdec(t_268);
t_270 = __nm_cat(t_267, &*{t_269});
r_271 = { let mut __t = x_257; let __v = t_270; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_271;
}
__nm_Tstrata_types_AggregateKind::C2 => {
{ let __nm_s = t_74.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_278 = x_257;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_272 = __f0;
t_273 = k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c();
t_274 = __nm_cat(x_81, &*{t_273});
t_275 = __nm_bofu(((v_272) as u128));
t_276 = __nm_bdec(t_275);
t_277 = __nm_cat(t_274, &*{t_276});
r_278 = { let mut __t = x_257; let __v = t_277; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_278;
}
__nm_Tstrata_types_AggregateKind::C3 => {
{ let __nm_s = t_74.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_285 = x_257;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_279 = __f0;
t_280 = k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c();
t_281 = __nm_cat(x_81, &*{t_280});
t_282 = __nm_bofu(((v_279) as u128));
t_283 = __nm_bdec(t_282);
t_284 = __nm_cat(t_281, &*{t_283});
r_285 = { let mut __t = x_257; let __v = t_284; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_285;
}
__nm_Tstrata_types_AggregateKind::C4 => {
{ let __nm_s = t_74.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_292 = x_257;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_286 = __f0;
t_287 = k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c();
t_288 = __nm_cat(x_81, &*{t_287});
t_289 = __nm_bofu(((v_286) as u128));
t_290 = __nm_bdec(t_289);
t_291 = __nm_cat(t_288, &*{t_290});
r_292 = { let mut __t = x_257; let __v = t_291; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_292;
}
__nm_Tstrata_types_AggregateKind::C5 => {
{ let __nm_s = t_74.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
t_293 = k_strata_kernel_aggregates_problems_17b05020_u_k7bea2ce3();
t_294 = __nm_cat(x_81, &*{t_293});
t_295 = k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(0u8);
t_296 = __nm_bofu(((t_295) as u128));
t_297 = __nm_bdec(t_296);
t_298 = __nm_cat(t_294, &*{t_297});
t_299 = k_strata_kernel_aggregates_problems_17b05020_u_kca29ee7c();
t_300 = __nm_cat(t_298, &*{t_299});
t_301 = { (Arc::new(move |_a0: u32| -> Arc<String> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<String>>) };
t_302 = k_strata_kernel_debug_option_20a64c27_u(t_301, t_74.f_5);
t_303 = __nm_cat(t_300, &*{t_302});
r_321 = { let mut __t = x_257; let __v = t_303; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_304 = __f0.clone();
t_305 = (((1u32) <= (v_304)) as u8);
t_306 = k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(0u8);
t_307 = (((v_304) <= (t_306)) as u8);
t_308 = ((t_305) & (t_307));
if (t_308) != 0 {
r_320 = x_257;
} else {
t_309 = k_strata_kernel_aggregates_problems_17b05020_u_k7bea2ce3();
t_310 = __nm_cat(x_81, &*{t_309});
t_311 = k_strata_kernel_limits_MAX_TOP_LEN_70abd6e7(0u8);
t_312 = __nm_bofu(((t_311) as u128));
t_313 = __nm_bdec(t_312);
t_314 = __nm_cat(t_310, &*{t_313});
t_315 = k_strata_kernel_aggregates_problems_17b05020_u_kca29ee7c();
t_316 = __nm_cat(t_314, &*{t_315});
t_317 = { (Arc::new(move |_a0: u32| -> Arc<String> { k_strata_kernel_debug_u32_b59a57a5(_a0) }) as Arc<dyn Fn(u32) -> Arc<String>>) };
t_318 = k_strata_kernel_debug_option_20a64c27_u(t_317, t_74.f_5);
t_319 = __nm_cat(t_316, &*{t_318});
r_320 = { let mut __t = x_257; let __v = t_319; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
r_321 = r_320;
}
_ => {
__nm_trap();
}
}
}
r_322 = r_321;
}
_ => {
__nm_trap();
}
}
}
x_323 = r_322;
t_73 = Tstd_Tuple2_ed404424 { f_0: x_89, f_1: x_323 };
t_75 = (t_75).wrapping_add(1u64);
}
x_324 = t_73;
r_325 = x_324.f_1;
}
_ => {
__nm_trap();
}
}
}
r_326 = r_325;
}
t_1 = r_326;
t_3 = (t_3).wrapping_add(1u64);
}
x_327 = t_1;
t_328 = k_std_map_values_24f5f66b(a0.f_9);
t_329 = x_327;
t_331 = 0u64;
t_332 = (t_328.len() as u64);
'l_L_333: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_331) >= (t_332)) as u8)) != 0 {
break 'l_L_333;
} else {
}
t_330 = t_328[__nm_ix(t_331)].clone();
t_334 = k_std_map_entries_c42aab45(t_330.f_3);
t_335 = t_329;
t_337 = 0u64;
t_338 = (t_334.len() as u64);
'l_L_339: loop {
__nm_tick("strata.kernel.aggregates.problems");
if ((((t_337) >= (t_338)) as u8)) != 0 {
break 'l_L_339;
} else {
}
t_336 = t_334[__nm_ix(t_337)].clone();
t_340 = t_336.f_1.f_5.clone();
{ let __nm_s = t_340;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b8b0810d::C0 => {
r_388 = t_335;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_341 = __f0;
t_342 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_343 = t_336.f_1.f_0.clone();
t_344 = k_std_map_get_44a7418e_u(t_342, a0.f_8.clone(), t_343);
{ let __nm_s = t_344;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_386 = t_335;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_345 = __f0;
t_348 = { let __c0 = v_341.clone(); (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> u8 { k_strata_kernel_aggregates_problems_17b05020_u_l_346(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>) };
t_349 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_345.clone());
t_350 = k_std_array_any_bec6bf04_u(t_348, t_349);
if (t_350) != 0 {
r_364 = t_335;
} else {
t_351 = k_strata_kernel_aggregates_problems_17b05020_u_kf6fb361b();
t_352 = t_330.f_0.f_0.clone();
t_353 = __nm_cat(t_351, &*{t_352});
t_354 = k_strata_kernel_aggregates_problems_17b05020_u_kc97be453();
t_355 = __nm_cat(t_353, &*{t_354});
t_356 = __nm_cat(t_355, &*{t_336.f_0.clone()});
t_357 = k_strata_kernel_aggregates_problems_17b05020_u_ka7ed490a();
t_358 = __nm_cat(t_356, &*{t_357});
t_359 = v_345.f_0.f_0;
t_360 = __nm_cat(t_358, &*{t_359});
t_361 = k_strata_kernel_aggregates_problems_17b05020_u_kf6832a35();
t_362 = __nm_cat(t_360, &*{t_361});
t_363 = __nm_cat(t_362, &*{v_341.f_0});
r_364 = { let mut __t = t_335; let __v = t_363; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
}
x_365 = r_364;
t_366 = Big::S(0i64);
t_367 = t_336.f_1.f_2.clone();
t_368 = __nm_bofu(((({t_367}.len() as u64)) as u128));
t_369 = __nm_blt(t_366, t_368);
t_370 = Big::S(0i64);
t_371 = t_336.f_1.f_3.clone();
t_372 = __nm_bofu(((({t_371}.len() as u64)) as u128));
t_373 = __nm_blt(t_370, t_372);
t_374 = t_336.f_1.f_4;
t_375 = ((t_373) | (t_374));
t_376 = ((t_369) | (t_375));
if (t_376) != 0 {
t_377 = k_strata_kernel_aggregates_problems_17b05020_u_kf6fb361b();
t_378 = t_330.f_0.f_0.clone();
t_379 = __nm_cat(t_377, &*{t_378});
t_380 = k_strata_kernel_aggregates_problems_17b05020_u_kc97be453();
t_381 = __nm_cat(t_379, &*{t_380});
t_382 = __nm_cat(t_381, &*{t_336.f_0});
t_383 = k_strata_kernel_aggregates_problems_17b05020_u_k3b16c512();
t_384 = __nm_cat(t_382, &*{t_383});
r_385 = { let mut __t = x_365; let __v = t_384; __nm_push("strata.kernel.aggregates.problems", &mut __t, __v); __t };
} else {
r_385 = x_365;
}
r_386 = r_385;
}
_ => {
__nm_trap();
}
}
}
x_387 = r_386;
r_388 = x_387;
}
_ => {
__nm_trap();
}
}
}
t_335 = r_388;
t_337 = (t_337).wrapping_add(1u64);
}
t_329 = t_335;
t_331 = (t_331).wrapping_add(1u64);
}
x_389 = t_329;
return x_389;
}

fn k_strata_kernel_aggregates_problems_17b05020_u_k15a85861__nm_init() -> Arc<String> {
return Arc::new(String::from(": the group fields are both "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k15a85861() -> Arc<String> { __nm_konst(3868817104903661463u64, "k_strata_kernel_aggregates_problems_17b05020_u_k15a85861", k_strata_kernel_aggregates_problems_17b05020_u_k15a85861__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k15afe4ea__nm_init() -> Arc<String> {
return Arc::new(String::from(" twice"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k15afe4ea() -> Arc<String> { __nm_konst(9058460262065644664u64, "k_strata_kernel_aggregates_problems_17b05020_u_k15afe4ea", k_strata_kernel_aggregates_problems_17b05020_u_k15afe4ea__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k16349ea9__nm_init() -> Arc<String> {
return Arc::new(String::from(": a fan-out cap of "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k16349ea9() -> Arc<String> { __nm_konst(15326951701814590154u64, "k_strata_kernel_aggregates_problems_17b05020_u_k16349ea9", k_strata_kernel_aggregates_problems_17b05020_u_k16349ea9__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k176f0f65__nm_init() -> Arc<String> {
return Arc::new(String::from(" aggregates, more than the maximum of "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k176f0f65() -> Arc<String> { __nm_konst(17908886493382831597u64, "k_strata_kernel_aggregates_problems_17b05020_u_k176f0f65", k_strata_kernel_aggregates_problems_17b05020_u_k176f0f65__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166__nm_init() -> Arc<String> {
return Arc::new(String::from(": declares "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166() -> Arc<String> { __nm_konst(13496493709423592705u64, "k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166", k_strata_kernel_aggregates_problems_17b05020_u_k1b1a4166__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k24c379cb__nm_init() -> Arc<String> {
return Arc::new(String::from("query "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k24c379cb() -> Arc<String> { __nm_konst(17311481058800457375u64, "k_strata_kernel_aggregates_problems_17b05020_u_k24c379cb", k_strata_kernel_aggregates_problems_17b05020_u_k24c379cb__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k2d447452__nm_init() -> Arc<String> {
return Arc::new(String::from("group field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k2d447452() -> Arc<String> { __nm_konst(16505957982458526599u64, "k_strata_kernel_aggregates_problems_17b05020_u_k2d447452", k_strata_kernel_aggregates_problems_17b05020_u_k2d447452__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k30f30443__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k30f30443() -> Arc<String> { __nm_konst(5758021197738331766u64, "k_strata_kernel_aggregates_problems_17b05020_u_k30f30443", k_strata_kernel_aggregates_problems_17b05020_u_k30f30443__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k36d5b1cc__nm_init() -> Arc<String> {
return Arc::new(String::from(": a top list is not maintained"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k36d5b1cc() -> Arc<String> { __nm_konst(14851507121660689914u64, "k_strata_kernel_aggregates_problems_17b05020_u_k36d5b1cc", k_strata_kernel_aggregates_problems_17b05020_u_k36d5b1cc__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k3b16c512__nm_init() -> Arc<String> {
return Arc::new(String::from(": a section that names an aggregate delivers no rows, so it includes and renders no field and is not single"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k3b16c512() -> Arc<String> { __nm_konst(10094024004112770932u64, "k_strata_kernel_aggregates_problems_17b05020_u_k3b16c512", k_strata_kernel_aggregates_problems_17b05020_u_k3b16c512__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k5d327ef4__nm_init() -> Arc<String> {
return Arc::new(String::from(": a average names a field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k5d327ef4() -> Arc<String> { __nm_konst(14647653195540183625u64, "k_strata_kernel_aggregates_problems_17b05020_u_k5d327ef4", k_strata_kernel_aggregates_problems_17b05020_u_k5d327ef4__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k637b075b__nm_init() -> Arc<String> {
return Arc::new(String::from(": a scan bound of "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k637b075b() -> Arc<String> { __nm_konst(17630085454368518438u64, "k_strata_kernel_aggregates_problems_17b05020_u_k637b075b", k_strata_kernel_aggregates_problems_17b05020_u_k637b075b__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k6b710474__nm_init() -> Arc<String> {
return Arc::new(String::from(": a roll-up has no time bucket"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k6b710474() -> Arc<String> { __nm_konst(5995205284956801886u64, "k_strata_kernel_aggregates_problems_17b05020_u_k6b710474", k_strata_kernel_aggregates_problems_17b05020_u_k6b710474__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k6fa9fcc2__nm_init() -> Arc<String> {
return Arc::new(String::from(": aggregate declared twice"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k6fa9fcc2() -> Arc<String> { __nm_konst(6521711826641918606u64, "k_strata_kernel_aggregates_problems_17b05020_u_k6fa9fcc2", k_strata_kernel_aggregates_problems_17b05020_u_k6fa9fcc2__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k7bea2ce3__nm_init() -> Arc<String> {
return Arc::new(String::from(": a top list is of 1 to "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k7bea2ce3() -> Arc<String> { __nm_konst(5122889245477296614u64, "k_strata_kernel_aggregates_problems_17b05020_u_k7bea2ce3", k_strata_kernel_aggregates_problems_17b05020_u_k7bea2ce3__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k7f6e39bf__nm_init() -> Arc<String> {
return Arc::new(String::from(": a sum names a field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k7f6e39bf() -> Arc<String> { __nm_konst(7351518059714058248u64, "k_strata_kernel_aggregates_problems_17b05020_u_k7f6e39bf", k_strata_kernel_aggregates_problems_17b05020_u_k7f6e39bf__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k82cd4b61__nm_init() -> Arc<String> {
return Arc::new(String::from(": a second group field needs a first one"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k82cd4b61() -> Arc<String> { __nm_konst(1863341759287133412u64, "k_strata_kernel_aggregates_problems_17b05020_u_k82cd4b61", k_strata_kernel_aggregates_problems_17b05020_u_k82cd4b61__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k912ed77f__nm_init() -> Arc<String> {
return Arc::new(String::from(": a count names no field, not "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k912ed77f() -> Arc<String> { __nm_konst(13709764936276913096u64, "k_strata_kernel_aggregates_problems_17b05020_u_k912ed77f", k_strata_kernel_aggregates_problems_17b05020_u_k912ed77f__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k91b8dceb__nm_init() -> Arc<String> {
return Arc::new(String::from(" lacks"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k91b8dceb() -> Arc<String> { __nm_konst(4942973854857014114u64, "k_strata_kernel_aggregates_problems_17b05020_u_k91b8dceb", k_strata_kernel_aggregates_problems_17b05020_u_k91b8dceb__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc__nm_init() -> Arc<String> {
return Arc::new(String::from("sum field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc() -> Arc<String> { __nm_konst(3912415926944357340u64, "k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc", k_strata_kernel_aggregates_problems_17b05020_u_k9877b1cc__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a__nm_init() -> Arc<String> {
return Arc::new(String::from("field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a() -> Arc<String> { __nm_konst(16842168387102236652u64, "k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a", k_strata_kernel_aggregates_problems_17b05020_u_k9b62127a__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_ka2947b2d__nm_init() -> Arc<String> {
return Arc::new(String::from(": a maintained summary names its audience"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_ka2947b2d() -> Arc<String> { __nm_konst(16178873119013809770u64, "k_strata_kernel_aggregates_problems_17b05020_u_ka2947b2d", k_strata_kernel_aggregates_problems_17b05020_u_ka2947b2d__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_ka50b2709__nm_init() -> Arc<String> {
return Arc::new(String::from(": a roll-up groups by its list of references alone"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_ka50b2709() -> Arc<String> { __nm_konst(14172201580014514632u64, "k_strata_kernel_aggregates_problems_17b05020_u_ka50b2709", k_strata_kernel_aggregates_problems_17b05020_u_ka50b2709__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_ka7ed490a__nm_init() -> Arc<String> {
return Arc::new(String::from(": query "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_ka7ed490a() -> Arc<String> { __nm_konst(2041249859000723788u64, "k_strata_kernel_aggregates_problems_17b05020_u_ka7ed490a", k_strata_kernel_aggregates_problems_17b05020_u_ka7ed490a__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kb66a776a__nm_init() -> Arc<String> {
return Arc::new(String::from(": a maximum names a field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kb66a776a() -> Arc<String> { __nm_konst(3994497513048285635u64, "k_strata_kernel_aggregates_problems_17b05020_u_kb66a776a", k_strata_kernel_aggregates_problems_17b05020_u_kb66a776a__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2() -> Arc<String> { __nm_konst(9555958094522724282u64, "k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2", k_strata_kernel_aggregates_problems_17b05020_u_kb7ffb8d2__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kbd19b62f__nm_init() -> Arc<String> {
return Arc::new(String::from(": a time bucket needs a group field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kbd19b62f() -> Arc<String> { __nm_konst(6229685386129238843u64, "k_strata_kernel_aggregates_problems_17b05020_u_kbd19b62f", k_strata_kernel_aggregates_problems_17b05020_u_kbd19b62f__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kc97be453__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kc97be453() -> Arc<String> { __nm_konst(12826403364407905470u64, "k_strata_kernel_aggregates_problems_17b05020_u_kc97be453", k_strata_kernel_aggregates_problems_17b05020_u_kc97be453__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kca29ee7c__nm_init() -> Arc<String> {
return Arc::new(String::from(" records, not "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kca29ee7c() -> Arc<String> { __nm_konst(402941331069684995u64, "k_strata_kernel_aggregates_problems_17b05020_u_kca29ee7c", k_strata_kernel_aggregates_problems_17b05020_u_kca29ee7c__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kcbdf9924__nm_init() -> Arc<String> {
return Arc::new(String::from(": a minimum names a field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kcbdf9924() -> Arc<String> { __nm_konst(5118850075819968002u64, "k_strata_kernel_aggregates_problems_17b05020_u_kcbdf9924", k_strata_kernel_aggregates_problems_17b05020_u_kcbdf9924__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kcd7d19f2__nm_init() -> Arc<String> {
return Arc::new(String::from(" is outside 1 to "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kcd7d19f2() -> Arc<String> { __nm_konst(6268972323013525304u64, "k_strata_kernel_aggregates_problems_17b05020_u_kcd7d19f2", k_strata_kernel_aggregates_problems_17b05020_u_kcd7d19f2__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c__nm_init() -> Arc<String> {
return Arc::new(String::from(": only a top list states a length, not "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c() -> Arc<String> { __nm_konst(10460203063352356650u64, "k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c", k_strata_kernel_aggregates_problems_17b05020_u_kd97b283c__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_ke2b91856__nm_init() -> Arc<String> {
return Arc::new(String::from(": a top names a field"));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_ke2b91856() -> Arc<String> { __nm_konst(15776843800905784570u64, "k_strata_kernel_aggregates_problems_17b05020_u_ke2b91856", k_strata_kernel_aggregates_problems_17b05020_u_ke2b91856__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kf642f233__nm_init() -> Arc<String> {
return Arc::new(String::from(", which "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kf642f233() -> Arc<String> { __nm_konst(17104216264261815922u64, "k_strata_kernel_aggregates_problems_17b05020_u_kf642f233", k_strata_kernel_aggregates_problems_17b05020_u_kf642f233__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kf6832a35__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares no aggregate "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kf6832a35() -> Arc<String> { __nm_konst(5528947804950000782u64, "k_strata_kernel_aggregates_problems_17b05020_u_kf6832a35", k_strata_kernel_aggregates_problems_17b05020_u_kf6832a35__nm_init) }

fn k_strata_kernel_aggregates_problems_17b05020_u_kf6fb361b__nm_init() -> Arc<String> {
return Arc::new(String::from("view "));
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_kf6fb361b() -> Arc<String> { __nm_konst(18349015474907169676u64, "k_strata_kernel_aggregates_problems_17b05020_u_kf6fb361b", k_strata_kernel_aggregates_problems_17b05020_u_kf6fb361b__nm_init) }

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_118(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_121: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_122: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_123: u64 = 0u64;
let mut v_124: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_125: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_125 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_119 = __f0;
v_120 = __f1;
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_121 = __f0;
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_122 = __f0;
v_123 = __f1;
v_124 = __f2;
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_125 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_125;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_132(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_134: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_135: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_136: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_137: u64 = 0u64;
let mut v_138: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_139: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_139 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_133 = __f0;
v_134 = __f1;
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_135 = __f0;
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_136 = __f0;
v_137 = __f1;
v_138 = __f2;
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_139 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_139;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_169(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_170: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_171: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_172: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_173: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_174: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_175: u8 = 0u8;
let mut v_176: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_177: u64 = 0u64;
let mut v_178: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_179: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_179 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_179 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_179 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_179 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_170 = __f0;
v_171 = __f1;
r_179 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_172 = __f0;
t_173 = k_strata_kernel_types_FieldType_ref_target_01044950(v_172);
{ let __nm_s = t_173;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_175 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_174 = __f0;
r_175 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_179 = r_175;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_176 = __f0;
v_177 = __f1;
v_178 = __f2;
r_179 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_179 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_179;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_182(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_183: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_184: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_185: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_186: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_187: u64 = 0u64;
let mut v_188: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_189: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_189 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_189 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_189 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_189 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_183 = __f0;
v_184 = __f1;
r_189 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_185 = __f0;
r_189 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_186 = __f0;
v_187 = __f1;
v_188 = __f2;
r_189 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_189 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_189;
}

pub fn k_strata_kernel_aggregates_problems_17b05020_u_l_346(mut cp_347: Tstrata_types_AggregateId, mut a0: Tstrata_types_AggregateDef) -> u8 {
return k_strata_types_AggregateId_eq_ff20ac64_u(a0.f_0, cp_347);
}

pub fn k_strata_kernel_aggregates_roll_up_02d74ad1(mut a0: Tstrata_types_AggregateDef) -> u8 {
let mut v_0: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut v_1: u32 = 0u32;
let mut r_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_1 = __f0;
r_2 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_3 = r_2;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_computed_store_9b29c6db_u(mut a0: Tstrata_types_Record, mut a1: Tstd_Map_53439446) -> Tstrata_types_Record {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_2: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_9: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_std_map_entries_53c3aff2(a1);
t_1 = a0;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.computed.store");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = k_strata_kernel_types_Value_is_null_1f043704(t_2.f_1.clone());
if (t_6) != 0 {
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_9 = k_std_map_remove_2e3a8cee_u(t_7, t_1.f_6, t_2.f_0);
} else {
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_9 = k_std_map_insert_a112722b_u(t_8, t_1.f_6, t_2.f_0, t_2.f_1);
}
t_1 = Tstrata_types_Record { f_0: t_1.f_0, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3, f_4: t_1.f_4, f_5: t_1.f_5, f_6: r_9 };
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Principal, mut a4: Tstd_Set_a4e5261e, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_9baf6166 {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_4: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_5: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut t_8: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut t_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut v_13: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_18: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_19: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_20: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_21: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_51: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut r_52: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_54: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2)) };
t_1 = k_strata_kernel_computed_values_d7eb0ede_u_k6ceab0b1();
t_2 = k_strata_kernel_computed_values_d7eb0ede_u_k6ceab0b1();
t_3 = k_std_map_empty_a5915e25();
t_4 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_5 = Tstrata_kernel_expr_Env { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: a5, f_5: a3, f_6: a4, f_7: t_4 };
t_6 = k_std_map_values_e3472a93(a1.f_2);
t_7 = k_strata_kernel_computed_values_d7eb0ede_u_k991953fb();
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.computed.values");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_13 = __f0;
{ let __nm_s = t_9.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_52 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(v_13)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_14 = __f0;
t_15 = k_strata_kernel_expr_eval_1a19cd7b_u(v_14.clone(), x_5.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_16 = __f0;
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_18 = k_std_map_insert_a112722b_u(t_17, v_13, t_9.f_0, v_16);
r_51 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_18)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_19 = __f0;
t_20 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_14.clone(), x_5.clone());
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_21 = k_strata_kernel_computed_values_d7eb0ede_u_k838b5a10();
t_22 = k_strata_kernel_computed_values_d7eb0ede_u_k785d2b0c();
t_23 = a1.f_0.f_0.clone();
t_24 = k_strata_kernel_computed_values_d7eb0ede_u_k95bebf2a();
t_25 = t_9.f_0.f_0.clone();
t_26 = k_strata_kernel_computed_values_d7eb0ede_u_k73587774();
t_27 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_19.clone());
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = __nm_cat(t_25, &*{t_28});
t_30 = __nm_cat(t_24, &*{t_29});
t_31 = __nm_cat(t_23, &*{t_30});
t_32 = __nm_cat(t_22, &*{t_31});
t_33 = k_strata_kernel_intent_DomainError_new_996df661_u(t_21, t_32);
t_34 = k_strata_kernel_computed_values_d7eb0ede_u_k1cd2fa4f();
t_35 = k_strata_kernel_computed_values_d7eb0ede_u_k2722833f();
t_36 = a1.f_0.f_0.clone();
t_37 = k_strata_kernel_computed_values_d7eb0ede_u_k95bebf2a();
t_38 = t_9.f_0.f_0;
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = __nm_cat(t_36, &*{t_39});
t_41 = __nm_cat(t_35, &*{t_40});
t_42 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_14);
t_43 = k_strata_kernel_computed_values_d7eb0ede_u_k73587774();
t_44 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_19);
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = __nm_cat(t_42, &*{t_45});
t_47 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_41, t_46);
t_48 = { let mut __t = t_34; let __v = t_47; __nm_push("strata.kernel.computed.values", &mut __t, __v); __t };
r_50 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_33, t_48);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_49 = __f0;
r_50 = v_49;
}
_ => {
__nm_trap();
}
}
}
r_51 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C1(r_50)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_51;
}
_ => {
__nm_trap();
}
}
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_53 = __f0;
r_54 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C1(v_53)) };
}
_ => {
__nm_trap();
}
}
}
t_8 = r_54;
t_10 = (t_10).wrapping_add(1u64);
}
return t_8;
}

fn k_strata_kernel_computed_values_d7eb0ede_u_k1cd2fa4f__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k1cd2fa4f() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(17465224506799309728u64, "k_strata_kernel_computed_values_d7eb0ede_u_k1cd2fa4f", k_strata_kernel_computed_values_d7eb0ede_u_k1cd2fa4f__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k2722833f__nm_init() -> Arc<String> {
return Arc::new(String::from("computed:"));
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k2722833f() -> Arc<String> { __nm_konst(16247677305971781725u64, "k_strata_kernel_computed_values_d7eb0ede_u_k2722833f", k_strata_kernel_computed_values_d7eb0ede_u_k2722833f__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k6ceab0b1__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k6ceab0b1() -> Tstd_Option_f8e46209 { __nm_konst(16416375207799909420u64, "k_strata_kernel_computed_values_d7eb0ede_u_k6ceab0b1", k_strata_kernel_computed_values_d7eb0ede_u_k6ceab0b1__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k73587774__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k73587774() -> Arc<String> { __nm_konst(17111805924790231947u64, "k_strata_kernel_computed_values_d7eb0ede_u_k73587774", k_strata_kernel_computed_values_d7eb0ede_u_k73587774__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k785d2b0c__nm_init() -> Arc<String> {
return Arc::new(String::from("computed "));
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k785d2b0c() -> Arc<String> { __nm_konst(746831853977685891u64, "k_strata_kernel_computed_values_d7eb0ede_u_k785d2b0c", k_strata_kernel_computed_values_d7eb0ede_u_k785d2b0c__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k838b5a10__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k838b5a10() -> Tstrata_types_ErrorKind { __nm_konst(18320225360707662064u64, "k_strata_kernel_computed_values_d7eb0ede_u_k838b5a10", k_strata_kernel_computed_values_d7eb0ede_u_k838b5a10__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k95bebf2a__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k95bebf2a() -> Arc<String> { __nm_konst(4319689020462256390u64, "k_strata_kernel_computed_values_d7eb0ede_u_k95bebf2a", k_strata_kernel_computed_values_d7eb0ede_u_k95bebf2a__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k991953fb__nm_init() -> Tstrata_types_Result_9baf6166 {
let mut t_0: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_std_map_empty_4af37d18();
return Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_0)) };
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k991953fb() -> Tstrata_types_Result_9baf6166 { __nm_konst(15577971403155862268u64, "k_strata_kernel_computed_values_d7eb0ede_u_k991953fb", k_strata_kernel_computed_values_d7eb0ede_u_k991953fb__nm_init) }

pub fn k_strata_kernel_definitions_capability_ref_7266ebaf_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: u8 = 0u8;
let mut x_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut r_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_kernel_capabilities_is_product_fo_509ee255(a1.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
r_2 = 1u8;
} else {
r_2 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0, a1.clone());
}
x_3 = r_2;
t_4 = ((x_3) ^ (1u8));
if (t_4) != 0 {
t_5 = k_strata_kernel_definitions_capability_ref_7266ebaf_u_k120da697();
t_6 = __nm_cat(t_5, &*{a1});
r_7 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_6)) };
} else {
r_7 = k_strata_kernel_definitions_capability_ref_7266ebaf_u_kdee89bf9();
}
return r_7;
}

fn k_strata_kernel_definitions_capability_ref_7266ebaf_u_k120da697__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown capability "));
}

pub fn k_strata_kernel_definitions_capability_ref_7266ebaf_u_k120da697() -> Arc<String> { __nm_konst(3705453401967076875u64, "k_strata_kernel_definitions_capability_ref_7266ebaf_u_k120da697", k_strata_kernel_definitions_capability_ref_7266ebaf_u_k120da697__nm_init) }

fn k_strata_kernel_definitions_capability_ref_7266ebaf_u_kdee89bf9__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_definitions_capability_ref_7266ebaf_u_kdee89bf9() -> Tstd_Option_ac72a09a { __nm_konst(18128865568296860195u64, "k_strata_kernel_definitions_capability_ref_7266ebaf_u_kdee89bf9", k_strata_kernel_definitions_capability_ref_7266ebaf_u_kdee89bf9__nm_init) }

pub fn k_strata_kernel_definitions_find_problems_47705862_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Expr, mut a4: Arc<String>, mut a5: Tstd_Set_284063f7, mut a6: Tstd_Set_a4e5261e, mut a7: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_6: Big = Big::default();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Big = Big::default();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut r_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_2 = k_strata_kernel_definitions_find_problems_47705862_u_kd7de6e2c();
t_3 = __nm_cat(t_2, &*{a2.f_0});
t_4 = __nm_cat(a1, &*{t_3});
r_31 = { let mut __t = a7; let __v = t_4; __nm_push("strata.kernel.definitions.find_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0;
x_6 = k_strata_kernel_definitions_expr_nodes_9ca76adc(a3.clone());
t_7 = k_std_str_trim_f3b21b62(a4);
t_8 = k_strata_kernel_definitions_find_problems_47705862_u_k093f9570();
t_9 = k_std_eq_str_3d2bf7a2_u(t_7, t_8);
if (t_9) != 0 {
t_10 = k_strata_kernel_definitions_find_problems_47705862_u_kff98d394();
t_11 = k_strata_kernel_definitions_find_problems_47705862_u_k1d6e7d4a();
t_12 = __nm_cat(a1.clone(), &*{t_11});
r_13 = { let mut __t = t_10; let __v = t_12; __nm_push("strata.kernel.definitions.find_problems", &mut __t, __v); __t };
} else {
r_13 = k_strata_kernel_definitions_find_problems_47705862_u_kff98d394();
}
t_14 = k_std_array_concat_2da9cacc_u(a7, r_13);
t_15 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_16 = __nm_blt(t_15, x_6.clone());
if (t_16) != 0 {
t_17 = k_strata_kernel_definitions_find_problems_47705862_u_kff98d394();
t_18 = k_strata_kernel_definitions_find_problems_47705862_u_ka7210e00();
t_19 = __nm_bdec(x_6);
t_20 = k_strata_kernel_definitions_find_problems_47705862_u_k04e38982();
t_21 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_22 = __nm_bdec(t_21);
t_23 = __nm_cat(t_20, &*{t_22});
t_24 = __nm_cat(t_19, &*{t_23});
t_25 = __nm_cat(t_18, &*{t_24});
t_26 = __nm_cat(a1.clone(), &*{t_25});
r_27 = { let mut __t = t_17; let __v = t_26; __nm_push("strata.kernel.definitions.find_problems", &mut __t, __v); __t };
} else {
r_27 = k_strata_kernel_definitions_find_problems_47705862_u_kff98d394();
}
t_28 = k_std_array_concat_2da9cacc_u(t_14, r_27);
t_29 = k_strata_kernel_definitions_find_problems_47705862_u_k1332d999();
t_30 = Tstrata_kernel_expr_TypeEnv { f_0: v_5.f_2, f_1: a5, f_2: a6, f_3: a0.f_1 };
r_31 = k_strata_kernel_definitions_check_expr_f11bd369_u(t_28, a1, t_29, a3, t_30, 1u8);
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

fn k_strata_kernel_definitions_find_problems_47705862_u_k04e38982__nm_init() -> Arc<String> {
return Arc::new(String::from(" nodes, more than the maximum of "));
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_k04e38982() -> Arc<String> { __nm_konst(9655543702544260892u64, "k_strata_kernel_definitions_find_problems_47705862_u_k04e38982", k_strata_kernel_definitions_find_problems_47705862_u_k04e38982__nm_init) }

fn k_strata_kernel_definitions_find_problems_47705862_u_k093f9570__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_k093f9570() -> Arc<String> { __nm_konst(29598700792596552u64, "k_strata_kernel_definitions_find_problems_47705862_u_k093f9570", k_strata_kernel_definitions_find_problems_47705862_u_k093f9570__nm_init) }

fn k_strata_kernel_definitions_find_problems_47705862_u_k1332d999__nm_init() -> Arc<String> {
return Arc::new(String::from("predicate"));
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_k1332d999() -> Arc<String> { __nm_konst(9827371479542866287u64, "k_strata_kernel_definitions_find_problems_47705862_u_k1332d999", k_strata_kernel_definitions_find_problems_47705862_u_k1332d999__nm_init) }

fn k_strata_kernel_definitions_find_problems_47705862_u_k1d6e7d4a__nm_init() -> Arc<String> {
return Arc::new(String::from(": names no error code for more than one match"));
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_k1d6e7d4a() -> Arc<String> { __nm_konst(7338684487935377100u64, "k_strata_kernel_definitions_find_problems_47705862_u_k1d6e7d4a", k_strata_kernel_definitions_find_problems_47705862_u_k1d6e7d4a__nm_init) }

fn k_strata_kernel_definitions_find_problems_47705862_u_ka7210e00__nm_init() -> Arc<String> {
return Arc::new(String::from(": predicate has "));
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_ka7210e00() -> Arc<String> { __nm_konst(13216096652100289882u64, "k_strata_kernel_definitions_find_problems_47705862_u_ka7210e00", k_strata_kernel_definitions_find_problems_47705862_u_ka7210e00__nm_init) }

fn k_strata_kernel_definitions_find_problems_47705862_u_kd7de6e2c__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown object type "));
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_kd7de6e2c() -> Arc<String> { __nm_konst(7426903654318464292u64, "k_strata_kernel_definitions_find_problems_47705862_u_kd7de6e2c", k_strata_kernel_definitions_find_problems_47705862_u_kd7de6e2c__nm_init) }

fn k_strata_kernel_definitions_find_problems_47705862_u_kff98d394__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_kff98d394() -> Arc<Vec<Arc<String>>> { __nm_konst(8113494354326630375u64, "k_strata_kernel_definitions_find_problems_47705862_u_kff98d394", k_strata_kernel_definitions_find_problems_47705862_u_kff98d394__nm_init) }

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_a4e5261e, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_TenantOperationDef>> = Arc::new(Vec::new());
let mut x_2: Arc<Vec<Tstrata_types_TenantOperationDef>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut x_10: Arc<String> = Arc::new(String::new());
let mut x_11: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Big = Big::default();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Big = Big::default();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut r_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_70: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>);
let mut t_71: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut x_72: Big = Big::default();
let mut t_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_74: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut v_78: Arc<String> = Arc::new(String::new());
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_81: Arc<String> = Arc::new(String::new());
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_84: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_85: Arc<String> = Arc::new(String::new());
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_88: Arc<String> = Arc::new(String::new());
let mut v_89: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_90: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_91: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_93: Arc<String> = Arc::new(String::new());
let mut v_94: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_95: Arc<String> = Arc::new(String::new());
let mut v_96: Arc<String> = Arc::new(String::new());
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>);
let mut t_144: u8 = 0u8;
let mut t_145: u8 = 0u8;
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut r_154: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_155: Arc<String> = Arc::new(String::new());
let mut v_156: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_157: Arc<String> = Arc::new(String::new());
let mut v_158: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_159: Arc<String> = Arc::new(String::new());
let mut v_160: Arc<String> = Arc::new(String::new());
let mut v_161: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_162: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>);
let mut t_208: u8 = 0u8;
let mut t_209: u8 = 0u8;
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<String> = Arc::new(String::new());
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Arc<String> = Arc::new(String::new());
let mut r_218: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_219: Arc<String> = Arc::new(String::new());
let mut v_220: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_221: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_222: Arc<String> = Arc::new(String::new());
let mut v_223: Arc<String> = Arc::new(String::new());
let mut v_224: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_225: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_226: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_227: Arc<String> = Arc::new(String::new());
let mut v_228: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_229: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_230: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_231: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_232: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_233: Big = Big::default();
let mut t_234: u8 = 0u8;
let mut t_235: Arc<String> = Arc::new(String::new());
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Big = Big::default();
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Arc<String> = Arc::new(String::new());
let mut r_244: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_245: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_246: u8 = 0u8;
let mut t_247: u8 = 0u8;
let mut t_248: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_249: Big = Big::default();
let mut t_250: Big = Big::default();
let mut t_251: u8 = 0u8;
let mut t_252: u8 = 0u8;
let mut t_253: Arc<String> = Arc::new(String::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut r_255: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_256: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_257: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_258: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_259: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_260: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_261: u64 = 0u64;
let mut t_262: u64 = 0u64;
let mut t_264: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_265: u8 = 0u8;
let mut t_266: u8 = 0u8;
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut r_270: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_271: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_272: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_273: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_274: u64 = 0u64;
let mut t_275: u64 = 0u64;
let mut t_277: u8 = 0u8;
let mut t_278: u8 = 0u8;
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Arc<String> = Arc::new(String::new());
let mut t_283: Arc<String> = Arc::new(String::new());
let mut t_284: Arc<String> = Arc::new(String::new());
let mut r_285: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_286: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_287: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_288: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_289: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_290: u8 = 0u8;
let mut t_291: u8 = 0u8;
let mut t_292: Arc<String> = Arc::new(String::new());
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Arc<String> = Arc::new(String::new());
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut r_299: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_300: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_301: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_303: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>);
let mut t_304: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_305: u64 = 0u64;
let mut t_306: u64 = 0u64;
let mut x_308: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_309: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_310: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_311: Arc<String> = Arc::new(String::new());
let mut t_312: u64 = 0u64;
let mut t_313: u64 = 0u64;
let mut t_315: Arc<String> = Arc::new(String::new());
let mut t_316: Arc<String> = Arc::new(String::new());
let mut t_317: Arc<String> = Arc::new(String::new());
let mut t_318: Arc<String> = Arc::new(String::new());
let mut t_319: Arc<String> = Arc::new(String::new());
let mut x_320: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_321: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_323: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_324: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_325: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_326: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_327: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut t_328: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_329: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_330: u8 = 0u8;
let mut t_331: Arc<String> = Arc::new(String::new());
let mut t_332: Arc<String> = Arc::new(String::new());
let mut t_333: Arc<String> = Arc::new(String::new());
let mut t_334: Arc<String> = Arc::new(String::new());
let mut r_335: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_336: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_348: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8>);
let mut t_349: u8 = 0u8;
let mut t_350: u8 = 0u8;
let mut t_351: Arc<String> = Arc::new(String::new());
let mut t_352: Arc<String> = Arc::new(String::new());
let mut t_353: Arc<String> = Arc::new(String::new());
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut t_357: Arc<String> = Arc::new(String::new());
let mut r_358: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_359: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_360: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_361: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_362: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_363: Arc<String> = Arc::new(String::new());
let mut t_364: Arc<String> = Arc::new(String::new());
let mut t_365: Arc<String> = Arc::new(String::new());
let mut t_366: Arc<String> = Arc::new(String::new());
let mut t_367: Arc<String> = Arc::new(String::new());
let mut t_368: Arc<String> = Arc::new(String::new());
let mut t_369: Arc<String> = Arc::new(String::new());
let mut v_370: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_371: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_372: u8 = 0u8;
let mut t_373: Arc<String> = Arc::new(String::new());
let mut t_374: Arc<String> = Arc::new(String::new());
let mut t_375: Arc<String> = Arc::new(String::new());
let mut t_376: Arc<String> = Arc::new(String::new());
let mut t_377: Arc<String> = Arc::new(String::new());
let mut t_378: Arc<String> = Arc::new(String::new());
let mut t_379: Arc<String> = Arc::new(String::new());
let mut t_380: Arc<String> = Arc::new(String::new());
let mut t_381: Arc<String> = Arc::new(String::new());
let mut r_382: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_383: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_384: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_385: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_386: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut x_387: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut x_388: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_389: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_390: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_391: Tstrata_types_TenantOperationCondition = Tstrata_types_TenantOperationCondition::__nm_zero();
let mut t_392: u64 = 0u64;
let mut t_393: u64 = 0u64;
let mut t_395: Arc<String> = Arc::new(String::new());
let mut x_396: Arc<String> = Arc::new(String::new());
let mut t_397: Arc<String> = Arc::new(String::new());
let mut t_398: Arc<String> = Arc::new(String::new());
let mut t_399: u8 = 0u8;
let mut t_400: Arc<String> = Arc::new(String::new());
let mut t_401: Arc<String> = Arc::new(String::new());
let mut t_402: Arc<String> = Arc::new(String::new());
let mut t_403: Arc<String> = Arc::new(String::new());
let mut t_404: Arc<String> = Arc::new(String::new());
let mut r_405: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_406: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_407: Big = Big::default();
let mut t_408: Big = Big::default();
let mut t_409: u8 = 0u8;
let mut t_410: Arc<String> = Arc::new(String::new());
let mut t_411: Arc<String> = Arc::new(String::new());
let mut t_412: Arc<String> = Arc::new(String::new());
let mut t_413: Arc<String> = Arc::new(String::new());
let mut t_414: Arc<String> = Arc::new(String::new());
let mut t_415: Arc<String> = Arc::new(String::new());
let mut t_416: Arc<String> = Arc::new(String::new());
let mut t_417: Arc<String> = Arc::new(String::new());
let mut t_418: Arc<String> = Arc::new(String::new());
let mut t_419: Big = Big::default();
let mut t_420: Arc<String> = Arc::new(String::new());
let mut t_421: Arc<String> = Arc::new(String::new());
let mut r_422: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_423: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_424: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_425: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_427: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationCondition| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>>);
let mut t_428: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_429: u64 = 0u64;
let mut t_430: u64 = 0u64;
let mut x_432: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_433: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_434: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_435: Arc<String> = Arc::new(String::new());
let mut t_436: u64 = 0u64;
let mut t_437: u64 = 0u64;
let mut t_439: Arc<String> = Arc::new(String::new());
let mut t_440: Arc<String> = Arc::new(String::new());
let mut t_441: Arc<String> = Arc::new(String::new());
let mut t_442: Arc<String> = Arc::new(String::new());
let mut t_443: Arc<String> = Arc::new(String::new());
let mut x_444: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_445: Tstrata_kernel_definitions_StepCheck = Tstrata_kernel_definitions_StepCheck::__nm_zero();
let mut t_446: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_447: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut x_448: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_450: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>);
let mut t_451: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_452: u64 = 0u64;
let mut t_453: u64 = 0u64;
let mut x_455: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_456: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_457: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_458: Arc<String> = Arc::new(String::new());
let mut t_459: u64 = 0u64;
let mut t_460: u64 = 0u64;
let mut t_462: Arc<String> = Arc::new(String::new());
let mut t_463: Arc<String> = Arc::new(String::new());
let mut t_464: Arc<String> = Arc::new(String::new());
let mut t_465: Arc<String> = Arc::new(String::new());
let mut t_466: Arc<String> = Arc::new(String::new());
let mut x_467: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_468: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut t_469: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_470: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_471: Arc<String> = Arc::new(String::new());
let mut t_472: u64 = 0u64;
let mut t_473: u64 = 0u64;
let mut t_475: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_476: Arc<String> = Arc::new(String::new());
let mut t_477: Arc<String> = Arc::new(String::new());
let mut t_478: Arc<String> = Arc::new(String::new());
let mut t_479: Arc<String> = Arc::new(String::new());
let mut r_480: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_481: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_12.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_1 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_0 = __f0.clone();
r_1 = k_std_map_values_bea09c15(v_0);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = a2;
t_5 = 0u64;
t_6 = (x_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = x_2[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad();
t_9 = t_4.f_0.f_0.clone();
x_10 = __nm_cat(t_8, &*{t_9});
x_11 = k_strata_kernel_definitions_all_steps_a0492d2e(t_4.f_6.clone());
t_12 = k_strata_kernel_limits_MAX_OPERATION_STEPS_e9265882(0u8);
t_13 = __nm_bofu((((x_11.len() as u64)) as u128));
t_14 = __nm_blt(t_12, t_13);
if (t_14) != 0 {
t_15 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_16 = __nm_cat(x_10.clone(), &*{t_15});
t_17 = __nm_bofu((((x_11.len() as u64)) as u128));
t_18 = __nm_bdec(t_17);
t_19 = __nm_cat(t_16, &*{t_18});
t_20 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_limits_MAX_OPERATION_STEPS_e9265882(0u8);
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(t_21, &*{t_23});
r_25 = { let mut __t = t_3; let __v = t_24; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_25 = t_3;
}
x_26 = r_25;
t_70 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_27(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_71 = k_std_array_filter_9b510815_u(t_70, x_11.clone());
x_72 = __nm_bofu(((({t_71}.len() as u64)) as u128));
t_73 = x_26;
t_75 = 0u64;
t_76 = (x_11.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = x_11[__nm_ix(t_75)].clone();
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_78 = __f0;
v_79 = __f1;
v_80 = __f2;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_81 = __f0;
v_82 = __f1;
v_83 = __f2;
v_84 = __f3;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_85 = __f0;
v_86 = __f1;
v_87 = __f2;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_88 = __f0;
v_89 = __f1;
v_90 = __f2;
v_91 = __f3;
v_92 = __f4;
v_93 = __f5;
v_94 = __f6;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_95 = __f0;
v_96 = __f1;
v_97 = __f2;
v_98 = __f3;
t_143 = { let __c0 = v_96.clone(); (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_99(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_144 = k_std_array_any_ffc70134_u(t_143, x_11.clone());
t_145 = ((t_144) ^ (1u8));
if (t_145) != 0 {
t_146 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8();
t_147 = __nm_cat(x_10.clone(), &*{t_146});
t_148 = __nm_cat(t_147, &*{v_95});
t_149 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a();
t_150 = __nm_cat(t_148, &*{t_149});
t_151 = __nm_cat(t_150, &*{v_96});
t_152 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6();
t_153 = __nm_cat(t_151, &*{t_152});
r_154 = { let mut __t = t_73; let __v = t_153; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_154 = t_73;
}
r_231 = r_154;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_155 = __f0;
v_156 = __f1;
v_157 = __f2;
v_158 = __f3;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_159 = __f0;
v_160 = __f1;
v_161 = __f2;
v_162 = __f3;
t_207 = { let __c0 = v_160.clone(); (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_163(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_208 = k_std_array_any_ffc70134_u(t_207, x_11.clone());
t_209 = ((t_208) ^ (1u8));
if (t_209) != 0 {
t_210 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8();
t_211 = __nm_cat(x_10.clone(), &*{t_210});
t_212 = __nm_cat(t_211, &*{v_159});
t_213 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a();
t_214 = __nm_cat(t_212, &*{t_213});
t_215 = __nm_cat(t_214, &*{v_160});
t_216 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa();
t_217 = __nm_cat(t_215, &*{t_216});
r_218 = { let mut __t = t_73; let __v = t_217; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_218 = t_73;
}
r_231 = r_218;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_219 = __f0;
v_220 = __f1;
v_221 = __f2;
v_222 = __f3;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_223 = __f0;
v_224 = __f1;
v_225 = __f2;
v_226 = __f3;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_227 = __f0;
v_228 = __f1;
v_229 = __f2;
v_230 = __f3;
r_231 = t_73;
}
_ => {
__nm_trap();
}
}
}
t_73 = r_231;
t_75 = (t_75).wrapping_add(1u64);
}
x_232 = t_73;
t_233 = k_strata_kernel_limits_MAX_OPERATION_POSTI_9cef5e1b(0u8);
t_234 = __nm_blt(t_233, x_72.clone());
if (t_234) != 0 {
t_235 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_236 = __nm_cat(x_10.clone(), &*{t_235});
t_237 = __nm_bdec(x_72);
t_238 = __nm_cat(t_236, &*{t_237});
t_239 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d();
t_240 = __nm_cat(t_238, &*{t_239});
t_241 = k_strata_kernel_limits_MAX_OPERATION_POSTI_9cef5e1b(0u8);
t_242 = __nm_bdec(t_241);
t_243 = __nm_cat(t_240, &*{t_242});
r_244 = { let mut __t = x_232; let __v = t_243; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_244 = x_232;
}
x_245 = r_244;
t_246 = t_4.f_3.f_0.clone();
t_247 = ((t_246) ^ (1u8));
t_248 = t_4.f_3.f_1.clone();
t_249 = k_std_set_size_906a4d9b(t_248);
t_250 = Big::S(0i64);
t_251 = __nm_beq(t_249, t_250);
t_252 = ((t_247) & (t_251));
if (t_252) != 0 {
t_253 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8();
t_254 = __nm_cat(x_10.clone(), &*{t_253});
r_255 = { let mut __t = x_245; let __v = t_254; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_255 = x_245;
}
x_256 = r_255;
t_257 = t_4.f_3.f_1.clone();
t_258 = k_std_set_elements_7ed4fff1(t_257);
t_259 = x_256;
t_261 = 0u64;
t_262 = (t_258.len() as u64);
'l_L_263: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_261) >= (t_262)) as u8)) != 0 {
break 'l_L_263;
} else {
}
t_260 = t_258[__nm_ix(t_261)].clone();
t_264 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_265 = k_std_set_has_4580e789_u(t_264, a1.clone(), t_260.clone());
t_266 = ((t_265) ^ (1u8));
if (t_266) != 0 {
t_267 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf();
t_268 = __nm_cat(x_10.clone(), &*{t_267});
t_269 = __nm_cat(t_268, &*{t_260.f_0});
r_270 = { let mut __t = t_259; let __v = t_269; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_270 = t_259;
}
t_259 = r_270;
t_261 = (t_261).wrapping_add(1u64);
}
x_271 = t_259;
t_272 = x_271;
t_274 = 0u64;
t_275 = (t_4.f_2.len() as u64);
'l_L_276: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_274) >= (t_275)) as u8)) != 0 {
break 'l_L_276;
} else {
}
t_273 = t_4.f_2[__nm_ix(t_274)].clone();
t_277 = k_strata_kernel_definitions_is_param_name_3394175b(t_273.f_0.clone());
t_278 = ((t_277) ^ (1u8));
if (t_278) != 0 {
t_279 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0();
t_280 = __nm_cat(x_10.clone(), &*{t_279});
t_281 = k_strata_kernel_debug_str_366768f8(t_273.f_0.clone());
t_282 = __nm_cat(t_280, &*{t_281});
t_283 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0();
t_284 = __nm_cat(t_282, &*{t_283});
r_285 = { let mut __t = t_272; let __v = t_284; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_285 = t_272;
}
x_286 = r_285;
t_287 = k_strata_kernel_types_FieldType_ref_target_01044950(t_273.f_1);
{ let __nm_s = t_287;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_300 = x_286;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_288 = __f0;
t_289 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_290 = k_std_map_has_603daa88_u(t_289, a0.f_1.clone(), v_288.f_0.clone());
t_291 = ((t_290) ^ (1u8));
if (t_291) != 0 {
t_292 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0();
t_293 = __nm_cat(x_10.clone(), &*{t_292});
t_294 = __nm_cat(t_293, &*{t_273.f_0});
t_295 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea();
t_296 = __nm_cat(t_294, &*{t_295});
t_297 = v_288.f_0.f_0;
t_298 = __nm_cat(t_296, &*{t_297});
r_299 = { let mut __t = x_286; let __v = t_298; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_299 = x_286;
}
r_300 = r_299;
}
_ => {
__nm_trap();
}
}
}
t_272 = r_300;
t_274 = (t_274).wrapping_add(1u64);
}
x_301 = t_272;
t_303 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Arc<String> { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_302(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>) };
t_304 = Arc::new(Vec::<Arc<String>>::new());
t_305 = 0u64;
t_306 = (t_4.f_2.len() as u64);
'l_L_307: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_305) >= (t_306)) as u8)) != 0 {
break 'l_L_307;
} else {
}
{ let __v = (&*(t_303.clone()))(t_4.f_2[__nm_ix(t_305)].clone()); __nm_push("strata.kernel.definitions.operation_problems", &mut t_304, __v); }
t_305 = (t_305).wrapping_add(1u64);
}
x_308 = t_304;
t_309 = k_strata_kernel_definitions_repeated_65409d39(x_308.clone());
t_310 = x_301;
t_312 = 0u64;
t_313 = (t_309.len() as u64);
'l_L_314: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_312) >= (t_313)) as u8)) != 0 {
break 'l_L_314;
} else {
}
t_311 = t_309[__nm_ix(t_312)].clone();
t_315 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0();
t_316 = __nm_cat(x_10.clone(), &*{t_315});
t_317 = __nm_cat(t_316, &*{t_311});
t_318 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9();
t_319 = __nm_cat(t_317, &*{t_318});
{ let __v = t_319; __nm_push("strata.kernel.definitions.operation_problems", &mut t_310, __v); }
t_312 = (t_312).wrapping_add(1u64);
}
x_320 = t_310;
t_321 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_323 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_322(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_324 = k_std_array_filter_f106dbf4_u(t_323, x_308);
x_325 = k_std_set_of_array_7ceb5b19_u(t_321, t_324);
{ let __nm_s = t_4.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_36a743c9::C0 => {
t_326 = k_std_map_empty_709d5aea();
r_386 = Tstd_Tuple2_4f77ba47 { f_0: t_326, f_1: x_320 };
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_327 = __f0.clone();
t_328 = k_std_map_empty_709d5aea();
x_329 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_327.f_0.clone(), t_328);
t_330 = ((x_329.f_1) ^ (1u8));
if (t_330) != 0 {
t_331 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df();
t_332 = __nm_cat(x_10.clone(), &*{t_331});
t_333 = v_327.f_0.f_0.clone();
t_334 = __nm_cat(t_332, &*{t_333});
r_335 = { let mut __t = x_320; let __v = t_334; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_335 = x_320;
}
x_336 = r_335;
t_348 = { let __c0 = v_327.f_1.clone(); let __c1 = v_327.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_337(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8>) };
t_349 = k_std_array_any_294fa619_u(t_348, t_4.f_2.clone());
t_350 = ((t_349) ^ (1u8));
if (t_350) != 0 {
t_351 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f();
t_352 = __nm_cat(x_10.clone(), &*{t_351});
t_353 = __nm_cat(t_352, &*{v_327.f_1});
t_354 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847();
t_355 = __nm_cat(t_353, &*{t_354});
t_356 = v_327.f_0.f_0.clone();
t_357 = __nm_cat(t_355, &*{t_356});
r_358 = { let mut __t = x_336; let __v = t_357; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_358 = x_336;
}
x_359 = r_358;
{ let __nm_s = v_327.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_384 = x_359;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_360 = __f0;
t_361 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_362 = k_std_map_get_57f6cd71_u(t_361, x_329.f_0.clone(), v_360.clone());
{ let __nm_s = t_362;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_363 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9();
t_364 = __nm_cat(x_10.clone(), &*{t_363});
t_365 = __nm_cat(t_364, &*{v_360.f_0});
t_366 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a();
t_367 = __nm_cat(t_365, &*{t_366});
t_368 = v_327.f_0.f_0;
t_369 = __nm_cat(t_367, &*{t_368});
r_383 = { let mut __t = x_359; let __v = t_369; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_370 = __f0;
t_371 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378();
t_372 = k_strata_types_FieldType_eq_ed28b960_u(v_370.f_2, t_371);
if (t_372) != 0 {
r_382 = x_359;
} else {
t_373 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9();
t_374 = __nm_cat(x_10.clone(), &*{t_373});
t_375 = __nm_cat(t_374, &*{v_360.f_0});
t_376 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831();
t_377 = __nm_cat(t_375, &*{t_376});
t_378 = v_327.f_0.f_0;
t_379 = __nm_cat(t_377, &*{t_378});
t_380 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55();
t_381 = __nm_cat(t_379, &*{t_380});
r_382 = { let mut __t = x_359; let __v = t_381; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
}
r_383 = r_382;
}
_ => {
__nm_trap();
}
}
}
r_384 = r_383;
}
_ => {
__nm_trap();
}
}
}
x_385 = r_384;
r_386 = Tstd_Tuple2_4f77ba47 { f_0: x_329.f_0, f_1: x_385 };
}
_ => {
__nm_trap();
}
}
}
x_387 = r_386;
x_388 = x_387.f_0;
x_389 = x_387.f_1;
t_390 = x_389;
t_392 = 0u64;
t_393 = (t_4.f_5.len() as u64);
'l_L_394: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_392) >= (t_393)) as u8)) != 0 {
break 'l_L_394;
} else {
}
t_391 = t_4.f_5[__nm_ix(t_392)].clone();
t_395 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc();
x_396 = __nm_cat(t_395, &*{t_391.f_0});
t_397 = k_std_str_trim_f3b21b62(t_391.f_2);
t_398 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1();
t_399 = __nm_seq(&*{t_397}, &*{t_398});
if (t_399) != 0 {
t_400 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_401 = __nm_cat(x_10.clone(), &*{t_400});
t_402 = __nm_cat(t_401, &*{x_396.clone()});
t_403 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e();
t_404 = __nm_cat(t_402, &*{t_403});
r_405 = { let mut __t = t_390; let __v = t_404; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_405 = t_390;
}
x_406 = r_405;
x_407 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_391.f_1.clone());
t_408 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_409 = __nm_blt(t_408, x_407.clone());
if (t_409) != 0 {
t_410 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_411 = __nm_cat(x_10.clone(), &*{t_410});
t_412 = __nm_cat(t_411, &*{x_396.clone()});
t_413 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a();
t_414 = __nm_cat(t_412, &*{t_413});
t_415 = __nm_bdec(x_407);
t_416 = __nm_cat(t_414, &*{t_415});
t_417 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48();
t_418 = __nm_cat(t_416, &*{t_417});
t_419 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_420 = __nm_bdec(t_419);
t_421 = __nm_cat(t_418, &*{t_420});
r_422 = { let mut __t = x_406; let __v = t_421; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_422 = x_406;
}
x_423 = r_422;
t_424 = Tstrata_kernel_expr_TypeEnv { f_0: x_388.clone(), f_1: x_325.clone(), f_2: a1.clone(), f_3: a0.f_1.clone() };
t_390 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_423, x_10.clone(), x_396, t_391.f_1, t_424, 1u8);
t_392 = (t_392).wrapping_add(1u64);
}
x_425 = t_390;
t_427 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> Arc<String> { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_426(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>>) };
t_428 = Arc::new(Vec::<Arc<String>>::new());
t_429 = 0u64;
t_430 = (t_4.f_5.len() as u64);
'l_L_431: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_429) >= (t_430)) as u8)) != 0 {
break 'l_L_431;
} else {
}
{ let __v = (&*(t_427.clone()))(t_4.f_5[__nm_ix(t_429)].clone()); __nm_push("strata.kernel.definitions.operation_problems", &mut t_428, __v); }
t_429 = (t_429).wrapping_add(1u64);
}
x_432 = t_428;
t_433 = k_strata_kernel_definitions_repeated_65409d39(x_432);
t_434 = x_425;
t_436 = 0u64;
t_437 = (t_433.len() as u64);
'l_L_438: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_436) >= (t_437)) as u8)) != 0 {
break 'l_L_438;
} else {
}
t_435 = t_433[__nm_ix(t_436)].clone();
t_439 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3();
t_440 = __nm_cat(x_10.clone(), &*{t_439});
t_441 = __nm_cat(t_440, &*{t_435});
t_442 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9();
t_443 = __nm_cat(t_441, &*{t_442});
{ let __v = t_443; __nm_push("strata.kernel.definitions.operation_problems", &mut t_434, __v); }
t_436 = (t_436).wrapping_add(1u64);
}
x_444 = t_434;
t_445 = Tstrata_kernel_definitions_StepCheck { f_0: a0.clone(), f_1: a1.clone(), f_2: x_388, f_3: x_10.clone(), f_4: x_325.clone() };
t_446 = k_std_set_empty_f00da84b();
t_447 = k_strata_kernel_definitions_steps_problems_37a0d63c_u(t_445, t_4.f_6.clone(), x_325, t_446, x_444);
x_448 = t_447.f_2;
t_450 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Arc<String> { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_449(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>) };
t_451 = Arc::new(Vec::<Arc<String>>::new());
t_452 = 0u64;
t_453 = (x_11.len() as u64);
'l_L_454: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_452) >= (t_453)) as u8)) != 0 {
break 'l_L_454;
} else {
}
{ let __v = (&*(t_450.clone()))(x_11[__nm_ix(t_452)].clone()); __nm_push("strata.kernel.definitions.operation_problems", &mut t_451, __v); }
t_452 = (t_452).wrapping_add(1u64);
}
x_455 = t_451;
t_456 = k_strata_kernel_definitions_repeated_65409d39(x_455);
t_457 = x_448;
t_459 = 0u64;
t_460 = (t_456.len() as u64);
'l_L_461: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_459) >= (t_460)) as u8)) != 0 {
break 'l_L_461;
} else {
}
t_458 = t_456[__nm_ix(t_459)].clone();
t_462 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f();
t_463 = __nm_cat(x_10.clone(), &*{t_462});
t_464 = __nm_cat(t_463, &*{t_458});
t_465 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9();
t_466 = __nm_cat(t_464, &*{t_465});
{ let __v = t_466; __nm_push("strata.kernel.definitions.operation_problems", &mut t_457, __v); }
t_459 = (t_459).wrapping_add(1u64);
}
x_467 = t_457;
t_468 = k_strata_kernel_definitions_operation_powe_04f6f68e(t_4);
t_469 = k_std_set_elements_d9bfcab4(t_468.f_1);
t_470 = x_467;
t_472 = 0u64;
t_473 = (t_469.len() as u64);
'l_L_474: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_472) >= (t_473)) as u8)) != 0 {
break 'l_L_474;
} else {
}
t_471 = t_469[__nm_ix(t_472)].clone();
t_475 = k_strata_kernel_definitions_capability_ref_7266ebaf_u(a0.clone(), t_471);
{ let __nm_s = t_475;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_480 = t_470;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_476 = __f0;
t_477 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_478 = __nm_cat(x_10.clone(), &*{t_477});
t_479 = __nm_cat(t_478, &*{v_476});
r_480 = { let mut __t = t_470; let __v = t_479; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_470 = r_480;
t_472 = (t_472).wrapping_add(1u64);
}
x_481 = t_470;
t_3 = x_481;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f__nm_init() -> Arc<String> {
return Arc::new(String::from(": step "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f() -> Arc<String> { __nm_konst(11735334355264138044u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f__nm_init) }

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_449(mut a0: Tstrata_types_TenantOperationStep) -> Arc<String> {
return k_strata_kernel_definitions_step_id_65e9c68b(a0);
}

pub fn k_strata_kernel_definitions_repeated_65409d39(mut a0: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_14: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut r_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_definitions_repeated_65409d39_k56ce12d8();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.definitions.repeated");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_8 = { let __c0 = t_2.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_definitions_repeated_65409d39_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_9 = k_std_array_any_2cbde623_u(t_8, t_1.clone());
t_10 = ((t_9) ^ (1u8));
t_11 = Big::S(1i64);
t_14 = { let __c0 = t_2.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_definitions_repeated_65409d39_l_12(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_15 = k_std_array_filter_f106dbf4_u(t_14, a0.clone());
t_16 = __nm_bofu(((({t_15}.len() as u64)) as u128));
t_17 = __nm_blt(t_11, t_16);
t_18 = ((t_10) & (t_17));
if (t_18) != 0 {
r_19 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.definitions.repeated", &mut __t, __v); __t };
} else {
r_19 = t_1;
}
t_1 = r_19;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_definitions_repeated_65409d39_k56ce12d8__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_definitions_repeated_65409d39_k56ce12d8() -> Arc<Vec<Arc<String>>> { __nm_konst(7314651799681926310u64, "k_strata_kernel_definitions_repeated_65409d39_k56ce12d8", k_strata_kernel_definitions_repeated_65409d39_k56ce12d8__nm_init) }

pub fn k_strata_kernel_definitions_repeated_65409d39_l_12(mut cp_13: Arc<String>, mut a0: Arc<String>) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0, cp_13);
}

pub fn k_strata_kernel_definitions_repeated_65409d39_l_6(mut cp_7: Arc<String>, mut a0: Arc<String>) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0, cp_7);
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_OperationSettingLevel, mut a4: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_7: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut r_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_settings_definition_4873b07d_u(a0, a2.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
t_1 = k_strata_kernel_definitions_setting_write__5434f66c_u_kb9a0cb61();
t_2 = k_strata_kernel_definitions_setting_write__5434f66c_u_k29a51eb2();
t_3 = __nm_cat(a2.f_0, &*{t_2});
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = __nm_cat(a1, &*{t_4});
r_20 = { let mut __t = a4; let __v = t_5; __nm_push("strata.kernel.definitions.setting_write_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_6 = __f0;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_7 = k_strata_kernel_definitions_setting_write__5434f66c_u_k0558d04e();
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_7 = k_strata_kernel_definitions_setting_write__5434f66c_u_k5ce87a97();
}
_ => {
__nm_trap();
}
}
}
t_8 = k_strata_kernel_settings_is_open_4b796051_u(v_6, r_7);
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
t_10 = k_strata_kernel_definitions_setting_write__5434f66c_u_kb9a0cb61();
t_11 = k_strata_kernel_definitions_setting_write__5434f66c_u_kc16890dd();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_12 = k_strata_kernel_definitions_setting_write__5434f66c_u_k09e178df();
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_12 = k_strata_kernel_definitions_setting_write__5434f66c_u_k7f14a840();
}
_ => {
__nm_trap();
}
}
}
t_13 = k_strata_kernel_definitions_setting_write__5434f66c_u_kc6707a28();
t_14 = __nm_cat(r_12, &*{t_13});
t_15 = __nm_cat(t_11, &*{t_14});
t_16 = __nm_cat(a2.f_0, &*{t_15});
t_17 = __nm_cat(t_10, &*{t_16});
t_18 = __nm_cat(a1, &*{t_17});
r_19 = { let mut __t = a4; let __v = t_18; __nm_push("strata.kernel.definitions.setting_write_problems", &mut __t, __v); __t };
} else {
r_19 = a4;
}
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

fn k_strata_kernel_definitions_setting_write__5434f66c_u_k0558d04e__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_k0558d04e() -> Tstrata_types_SettingLevel { __nm_konst(1463744084179280477u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_k0558d04e", k_strata_kernel_definitions_setting_write__5434f66c_u_k0558d04e__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_k09e178df__nm_init() -> Arc<String> {
return Arc::new(String::from("person"));
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_k09e178df() -> Arc<String> { __nm_konst(18220576932030024541u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_k09e178df", k_strata_kernel_definitions_setting_write__5434f66c_u_k09e178df__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_k29a51eb2__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the tenant does not define"));
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_k29a51eb2() -> Arc<String> { __nm_konst(12048874765445308392u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_k29a51eb2", k_strata_kernel_definitions_setting_write__5434f66c_u_k29a51eb2__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_k5ce87a97__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_k5ce87a97() -> Tstrata_types_SettingLevel { __nm_konst(12931440277701186595u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_k5ce87a97", k_strata_kernel_definitions_setting_write__5434f66c_u_k5ce87a97__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_k7f14a840__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant"));
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_k7f14a840() -> Arc<String> { __nm_konst(13560730359929096221u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_k7f14a840", k_strata_kernel_definitions_setting_write__5434f66c_u_k7f14a840__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_kb9a0cb61__nm_init() -> Arc<String> {
return Arc::new(String::from(": writes "));
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_kb9a0cb61() -> Arc<String> { __nm_konst(9344497102955756956u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_kb9a0cb61", k_strata_kernel_definitions_setting_write__5434f66c_u_kb9a0cb61__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_kc16890dd__nm_init() -> Arc<String> {
return Arc::new(String::from(" at the "));
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_kc16890dd() -> Arc<String> { __nm_konst(5579278439270805307u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_kc16890dd", k_strata_kernel_definitions_setting_write__5434f66c_u_kc16890dd__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_kc6707a28__nm_init() -> Arc<String> {
return Arc::new(String::from(" level, which its definition does not allow"));
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_kc6707a28() -> Arc<String> { __nm_konst(2107920592714963429u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_kc6707a28", k_strata_kernel_definitions_setting_write__5434f66c_u_kc6707a28__nm_init) }

pub fn k_strata_kernel_definitions_step_id_65e9c68b(mut a0: Tstrata_types_TenantOperationStep) -> Arc<String> {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_6: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_12: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut v_16: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut v_18: Arc<String> = Arc::new(String::new());
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Arc<String> = Arc::new(String::new());
let mut v_21: Arc<String> = Arc::new(String::new());
let mut v_22: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_23: Arc<String> = Arc::new(String::new());
let mut v_24: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_25: Arc<String> = Arc::new(String::new());
let mut v_26: Arc<String> = Arc::new(String::new());
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Arc<String> = Arc::new(String::new());
let mut v_33: Arc<String> = Arc::new(String::new());
let mut v_34: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_35: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_36: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_37: Arc<String> = Arc::new(String::new());
let mut v_38: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_39: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_41: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_41 = v_0;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
v_6 = __f3;
r_41 = v_3;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
r_41 = v_7;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
v_13 = __f3;
v_14 = __f4;
v_15 = __f5;
v_16 = __f6;
r_41 = v_10;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
v_20 = __f3;
r_41 = v_17;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_21 = __f0;
v_22 = __f1;
v_23 = __f2;
v_24 = __f3;
r_41 = v_21;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
v_28 = __f3;
r_41 = v_25;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
v_32 = __f3;
r_41 = v_29;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
v_36 = __f3;
r_41 = v_33;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
v_40 = __f3;
r_41 = v_37;
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u(mut a0: Tstrata_kernel_definitions_StepCheck, mut a1: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut a2: Tstd_Set_284063f7, mut a3: Tstd_Set_284063f7, mut a4: Arc<Vec<Arc<String>>>) -> Tstd_Tuple3_c152ec2d {
let mut t_0: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut t_1: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut t_2: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_18: u8 = 0u8;
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut r_24: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_26: Arc<String> = Arc::new(String::new());
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut x_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_33: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_36: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_37: Arc<String> = Arc::new(String::new());
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut x_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_45: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_49: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_51: Arc<String> = Arc::new(String::new());
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut x_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_58: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_59: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_60: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_63: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_65: Arc<String> = Arc::new(String::new());
let mut v_66: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_67: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_68: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_70: Arc<String> = Arc::new(String::new());
let mut v_71: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut x_74: Arc<String> = Arc::new(String::new());
let mut t_75: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut x_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_81: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_82: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_83: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_87: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_88: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_89: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_92: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_93: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_97: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_98: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_99: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_100: Arc<String> = Arc::new(String::new());
let mut v_101: Arc<String> = Arc::new(String::new());
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut x_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_109: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_110: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_111: Big = Big::default();
let mut t_112: Big = Big::default();
let mut t_113: u8 = 0u8;
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Big = Big::default();
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut r_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_122: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_123: Arc<String> = Arc::new(String::new());
let mut v_124: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_125: Arc<String> = Arc::new(String::new());
let mut v_126: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut x_129: Arc<String> = Arc::new(String::new());
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut t_132: u8 = 0u8;
let mut t_133: Big = Big::default();
let mut t_134: Big = Big::default();
let mut t_135: u8 = 0u8;
let mut t_136: u8 = 0u8;
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Big = Big::default();
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Big = Big::default();
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut r_147: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_148: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_149: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_150: Tstrata_types_TenantOperationLeg = Tstrata_types_TenantOperationLeg::__nm_zero();
let mut t_151: u64 = 0u64;
let mut t_152: u64 = 0u64;
let mut t_154: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut x_155: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_156: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_157: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_160: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_161: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_162: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_163: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_166: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_167: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_168: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_171: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_172: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_173: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_174: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_177: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_178: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_179: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_180: Arc<String> = Arc::new(String::new());
let mut v_181: Arc<String> = Arc::new(String::new());
let mut v_182: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut x_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_189: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_190: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_191: Arc<String> = Arc::new(String::new());
let mut v_192: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_193: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut x_197: Arc<String> = Arc::new(String::new());
let mut x_198: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_199: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_200: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_201: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_202: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_203: Arc<String> = Arc::new(String::new());
let mut v_204: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_205: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_206: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut x_209: Arc<String> = Arc::new(String::new());
let mut v_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_212: u8 = 0u8;
let mut t_213: u8 = 0u8;
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut r_219: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_220: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_223: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_224: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_225: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_226: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_227: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_228: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_229: u64 = 0u64;
let mut t_230: u64 = 0u64;
let mut v_232: Arc<String> = Arc::new(String::new());
let mut v_233: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_234: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_235: Arc<String> = Arc::new(String::new());
let mut v_236: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_237: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_238: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_239: Arc<String> = Arc::new(String::new());
let mut v_240: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_241: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_242: Arc<String> = Arc::new(String::new());
let mut v_243: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_244: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_245: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_246: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_247: Arc<String> = Arc::new(String::new());
let mut v_248: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_249: Arc<String> = Arc::new(String::new());
let mut v_250: Arc<String> = Arc::new(String::new());
let mut v_251: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_252: Arc<String> = Arc::new(String::new());
let mut v_253: Arc<String> = Arc::new(String::new());
let mut v_254: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_255: Arc<String> = Arc::new(String::new());
let mut v_256: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_257: Arc<String> = Arc::new(String::new());
let mut v_258: Arc<String> = Arc::new(String::new());
let mut v_259: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_260: Arc<String> = Arc::new(String::new());
let mut v_261: Arc<String> = Arc::new(String::new());
let mut v_262: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_263: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut v_271: Arc<String> = Arc::new(String::new());
let mut v_272: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_273: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_274: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_275: Arc<String> = Arc::new(String::new());
let mut t_276: Arc<String> = Arc::new(String::new());
let mut t_277: Arc<String> = Arc::new(String::new());
let mut t_278: Arc<String> = Arc::new(String::new());
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut v_281: Arc<String> = Arc::new(String::new());
let mut v_282: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_283: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_284: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_285: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_286: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_287: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut x_288: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_289: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut x_290: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_291: Arc<String> = Arc::new(String::new());
let mut v_292: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_293: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_294: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut x_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_300: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_301: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_302: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_303: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
t_0 = Tstd_Tuple3_c152ec2d { f_0: a2, f_1: a3, f_2: a4 };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.definitions.steps_problems");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = k_strata_kernel_definitions_step_id_65e9c68b(t_2.clone());
t_7 = k_strata_kernel_definitions_is_param_name_3394175b(x_6.clone());
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8();
t_10 = __nm_cat(a0.f_3.clone(), &*{t_9});
t_11 = k_strata_kernel_debug_str_366768f8(x_6.clone());
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k0f9b824b();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = { let mut __t = t_1.f_2; let __v = t_14; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_15 = t_1.f_2;
}
x_16 = r_15;
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_std_set_has_d3ea80de_u(t_17, a0.f_4.clone(), x_6.clone());
if (t_18) != 0 {
t_19 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8();
t_20 = __nm_cat(a0.f_3.clone(), &*{t_19});
t_21 = __nm_cat(t_20, &*{x_6.clone()});
t_22 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8db0afd2();
t_23 = __nm_cat(t_21, &*{t_22});
r_24 = { let mut __t = x_16; let __v = t_23; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_24 = x_16;
}
x_25 = r_24;
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_26 = __f0;
v_27 = __f1;
v_28 = __f2;
t_29 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_30 = __nm_cat(a0.f_3.clone(), &*{t_29});
x_31 = __nm_cat(t_30, &*{x_6.clone()});
t_32 = a0.f_0.f_1.clone();
t_33 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_32 };
x_34 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0.f_0.clone(), x_31, v_27, v_28, t_33, x_25);
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = k_std_set_insert_9d1a40e7_u(t_35, t_1.f_0, x_6);
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_36, f_1: t_1.f_1, f_2: x_34 };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
v_40 = __f3;
t_41 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_42 = __nm_cat(a0.f_3.clone(), &*{t_41});
x_43 = __nm_cat(t_42, &*{x_6});
t_44 = a0.f_0.f_1.clone();
t_45 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_44 };
x_46 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0.f_0.clone(), x_43.clone(), v_38, v_40, t_45, x_25);
t_47 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k95e946d3();
t_48 = a0.f_0.f_1.clone();
t_49 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_48 };
x_50 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_46, x_43, t_47, v_39, t_49, 0u8);
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_50 };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_51 = __f0;
v_52 = __f1;
v_53 = __f2;
t_54 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_55 = __nm_cat(a0.f_3.clone(), &*{t_54});
x_56 = __nm_cat(t_55, &*{x_6});
t_57 = k_std_map_empty_d25071cb();
t_58 = a0.f_0.f_1.clone();
t_59 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_58 };
x_60 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0.f_0.clone(), x_56.clone(), v_52, t_57, t_59, x_25);
t_61 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k95e946d3();
t_62 = a0.f_0.f_1.clone();
t_63 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_62 };
x_64 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_60, x_56, t_61, v_53, t_63, 0u8);
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_64 };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_65 = __f0;
v_66 = __f1;
v_67 = __f2;
v_68 = __f3;
v_69 = __f4;
v_70 = __f5;
v_71 = __f6;
t_72 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_73 = __nm_cat(a0.f_3.clone(), &*{t_72});
x_74 = __nm_cat(t_73, &*{x_6});
t_75 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0.f_0.clone(), v_67);
x_76 = k_strata_kernel_definitions_report_85b650e6_u(t_75, x_74.clone(), x_25);
{ let __nm_s = v_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_82 = x_76;
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
v_77 = __f0;
r_82 = x_76;
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
v_78 = __f0;
t_79 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889();
t_80 = a0.f_0.f_1.clone();
t_81 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_80 };
r_82 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_76, x_74.clone(), t_79, v_78, t_81, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_83 = r_82;
{ let __nm_s = v_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_88 = x_83;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_84 = __f0;
t_85 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k3537227b();
t_86 = a0.f_0.f_1.clone();
t_87 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_86 };
r_88 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_83, x_74.clone(), t_85, v_84, t_87, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_89 = r_88;
t_90 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k85af5e5e();
t_91 = a0.f_0.f_1.clone();
t_92 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_91 };
x_93 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_89, x_74.clone(), t_90, v_69, t_92, 0u8);
{ let __nm_s = v_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_98 = x_93;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_94 = __f0;
t_95 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088();
t_96 = a0.f_0.f_1.clone();
t_97 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_96 };
r_98 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_93, x_74, t_95, v_94, t_97, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_99 = r_98;
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_99 };
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_100 = __f0;
v_101 = __f1;
v_102 = __f2;
v_103 = __f3;
t_104 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_105 = __nm_cat(a0.f_3.clone(), &*{t_104});
x_106 = __nm_cat(t_105, &*{x_6});
t_107 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088();
t_108 = a0.f_0.f_1.clone();
t_109 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_108 };
x_110 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_25, x_106.clone(), t_107, v_102, t_109, 0u8);
t_111 = k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(0u8);
t_112 = __nm_bofu(((__nm_sblen(&*{v_103})) as u128));
t_113 = __nm_blt(t_111, t_112);
if (t_113) != 0 {
t_114 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k37343b85();
t_115 = __nm_cat(x_106, &*{t_114});
t_116 = k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(0u8);
t_117 = __nm_bdec(t_116);
t_118 = __nm_cat(t_115, &*{t_117});
t_119 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k70823b36();
t_120 = __nm_cat(t_118, &*{t_119});
r_121 = { let mut __t = x_110; let __v = t_120; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_121 = x_110;
}
x_122 = r_121;
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_122 };
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_123 = __f0;
v_124 = __f1;
v_125 = __f2;
v_126 = __f3;
t_127 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_128 = __nm_cat(a0.f_3.clone(), &*{t_127});
x_129 = __nm_cat(t_128, &*{x_6});
t_130 = __nm_bofu((((v_124.len() as u64)) as u128));
t_131 = Big::S(2i64);
t_132 = __nm_blt(t_130, t_131);
t_133 = k_strata_kernel_limits_MAX_LEDGER_TRANSACT_14652963(0u8);
t_134 = __nm_bofu((((v_124.len() as u64)) as u128));
t_135 = __nm_blt(t_133, t_134);
t_136 = ((t_132) | (t_135));
if (t_136) != 0 {
t_137 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_ke406cee6();
t_138 = __nm_cat(x_129.clone(), &*{t_137});
t_139 = k_strata_kernel_limits_MAX_LEDGER_TRANSACT_14652963(0u8);
t_140 = __nm_bdec(t_139);
t_141 = __nm_cat(t_138, &*{t_140});
t_142 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_kbb114167();
t_143 = __nm_cat(t_141, &*{t_142});
t_144 = __nm_bofu((((v_124.len() as u64)) as u128));
t_145 = __nm_bdec(t_144);
t_146 = __nm_cat(t_143, &*{t_145});
r_147 = { let mut __t = x_25; let __v = t_146; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_147 = x_25;
}
x_148 = r_147;
t_149 = x_148;
t_151 = 0u64;
t_152 = (v_124.len() as u64);
'l_L_153: loop {
__nm_tick("strata.kernel.definitions.steps_problems");
if ((((t_151) >= (t_152)) as u8)) != 0 {
break 'l_L_153;
} else {
}
t_150 = v_124[__nm_ix(t_151)].clone();
t_154 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0.f_0.clone(), t_150.f_1);
x_155 = k_strata_kernel_definitions_report_85b650e6_u(t_154, x_129.clone(), t_149);
{ let __nm_s = t_150.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_161 = x_155;
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
v_156 = __f0;
r_161 = x_155;
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
v_157 = __f0;
t_158 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889();
t_159 = a0.f_0.f_1.clone();
t_160 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_159 };
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_155, x_129.clone(), t_158, v_157, t_160, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_162 = r_161;
{ let __nm_s = t_150.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_167 = x_162;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_163 = __f0;
t_164 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k3537227b();
t_165 = a0.f_0.f_1.clone();
t_166 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_165 };
r_167 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_162, x_129.clone(), t_164, v_163, t_166, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_168 = r_167;
t_169 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k85af5e5e();
t_170 = a0.f_0.f_1.clone();
t_171 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_170 };
x_172 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_168, x_129.clone(), t_169, t_150.f_3, t_171, 0u8);
t_149 = x_172;
t_151 = (t_151).wrapping_add(1u64);
}
x_173 = t_149;
{ let __nm_s = v_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_178 = x_173;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_174 = __f0;
t_175 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088();
t_176 = a0.f_0.f_1.clone();
t_177 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_176 };
r_178 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_173, x_129, t_175, v_174, t_177, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_179 = r_178;
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_179 };
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_180 = __f0;
v_181 = __f1;
v_182 = __f2;
v_183 = __f3;
t_184 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_185 = __nm_cat(a0.f_3.clone(), &*{t_184});
x_186 = __nm_cat(t_185, &*{x_6});
t_187 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088();
t_188 = a0.f_0.f_1.clone();
t_189 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_188 };
x_190 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_25, x_186, t_187, v_182, t_189, 0u8);
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_190 };
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_191 = __f0;
v_192 = __f1;
v_193 = __f2;
v_194 = __f3;
t_195 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_196 = __nm_cat(a0.f_3.clone(), &*{t_195});
x_197 = __nm_cat(t_196, &*{x_6.clone()});
x_198 = k_strata_kernel_definitions_find_problems_47705862_u(a0.f_0.clone(), x_197, v_192, v_193, v_194, t_1.f_0.clone(), a0.f_1.clone(), x_25);
t_199 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_200 = k_std_set_insert_9d1a40e7_u(t_199, t_1.f_0, x_6.clone());
t_201 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_202 = k_std_set_insert_9d1a40e7_u(t_201, t_1.f_1, x_6);
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_200, f_1: t_202, f_2: x_198 };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_203 = __f0;
v_204 = __f1;
v_205 = __f2;
v_206 = __f3;
t_207 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_208 = __nm_cat(a0.f_3.clone(), &*{t_207});
x_209 = __nm_cat(t_208, &*{x_6});
{ let __nm_s = v_204;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
v_210 = __f0;
t_211 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_212 = k_std_set_has_d3ea80de_u(t_211, t_1.f_1.clone(), v_210.clone());
t_213 = ((t_212) ^ (1u8));
if (t_213) != 0 {
t_214 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8bf7160f();
t_215 = __nm_cat(x_209.clone(), &*{t_214});
t_216 = __nm_cat(t_215, &*{v_210});
t_217 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k74d05e86();
t_218 = __nm_cat(t_216, &*{t_217});
r_219 = { let mut __t = x_25; let __v = t_218; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_219 = x_25;
}
r_224 = r_219;
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
v_220 = __f0;
t_221 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k01b88750();
t_222 = a0.f_0.f_1.clone();
t_223 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_222 };
r_224 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_25, x_209.clone(), t_221, v_220, t_223, 1u8);
}
_ => {
__nm_trap();
}
}
}
x_225 = r_224;
t_226 = k_std_array_concat_3be11c0c_u(v_205.clone(), v_206.clone());
t_227 = x_225;
t_229 = 0u64;
t_230 = (t_226.len() as u64);
'l_L_231: loop {
__nm_tick("strata.kernel.definitions.steps_problems");
if ((((t_229) >= (t_230)) as u8)) != 0 {
break 'l_L_231;
} else {
}
t_228 = t_226[__nm_ix(t_229)].clone();
{ let __nm_s = t_228.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_232 = __f0.clone();
v_233 = __f1.clone();
v_234 = __f2.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_235 = __f0.clone();
v_236 = __f1.clone();
v_237 = __f2.clone();
v_238 = __f3.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_239 = __f0.clone();
v_240 = __f1.clone();
v_241 = __f2.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_242 = __f0.clone();
v_243 = __f1.clone();
v_244 = __f2.clone();
v_245 = __f3.clone();
v_246 = __f4.clone();
v_247 = __f5.clone();
v_248 = __f6.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_249 = __f0.clone();
v_250 = __f1.clone();
v_251 = __f2.clone();
v_252 = __f3.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_253 = __f0.clone();
v_254 = __f1.clone();
v_255 = __f2.clone();
v_256 = __f3.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_257 = __f0.clone();
v_258 = __f1.clone();
v_259 = __f2.clone();
v_260 = __f3.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_261 = __f0.clone();
v_262 = __f1.clone();
v_263 = __f2.clone();
v_264 = __f3.clone();
t_265 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8();
t_266 = __nm_cat(x_209.clone(), &*{t_265});
t_267 = k_strata_kernel_definitions_step_id_65e9c68b(t_228);
t_268 = __nm_cat(t_266, &*{t_267});
t_269 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995();
t_270 = __nm_cat(t_268, &*{t_269});
r_285 = { let mut __t = t_227; let __v = t_270; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_271 = __f0.clone();
v_272 = __f1.clone();
v_273 = __f2.clone();
v_274 = __f3.clone();
t_275 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8();
t_276 = __nm_cat(x_209.clone(), &*{t_275});
t_277 = k_strata_kernel_definitions_step_id_65e9c68b(t_228);
t_278 = __nm_cat(t_276, &*{t_277});
t_279 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995();
t_280 = __nm_cat(t_278, &*{t_279});
r_285 = { let mut __t = t_227; let __v = t_280; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_281 = __f0.clone();
v_282 = __f1.clone();
v_283 = __f2.clone();
v_284 = __f3.clone();
r_285 = t_227;
}
_ => {
__nm_trap();
}
}
}
t_227 = r_285;
t_229 = (t_229).wrapping_add(1u64);
}
x_286 = t_227;
t_287 = k_strata_kernel_definitions_steps_problems_37a0d63c_u(a0.clone(), v_205, t_1.f_0.clone(), t_1.f_1.clone(), x_286);
x_288 = t_287.f_2;
t_289 = k_strata_kernel_definitions_steps_problems_37a0d63c_u(a0.clone(), v_206, t_1.f_0.clone(), t_1.f_1.clone(), x_288);
x_290 = t_289.f_2;
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_290 };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_291 = __f0;
v_292 = __f1;
v_293 = __f2;
v_294 = __f3;
t_295 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_296 = __nm_cat(a0.f_3.clone(), &*{t_295});
x_297 = __nm_cat(t_296, &*{x_6});
t_298 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k9e8dbd65();
t_299 = a0.f_0.f_1.clone();
t_300 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_299 };
x_301 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_25, x_297.clone(), t_298, v_294, t_300, 0u8);
x_302 = k_strata_kernel_definitions_setting_write__5434f66c_u(a0.f_0.clone(), x_297, v_292, v_293, x_301);
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_302 };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_303;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k01b88750__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k01b88750() -> Arc<String> { __nm_konst(832168620883202819u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k01b88750", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k01b88750__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k0f9b824b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a name"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k0f9b824b() -> Arc<String> { __nm_konst(9219658226106723511u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k0f9b824b", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k0f9b824b__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k3537227b__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k3537227b() -> Arc<String> { __nm_konst(13672771142623775293u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k3537227b", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k3537227b__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k37343b85__nm_init() -> Arc<String> {
return Arc::new(String::from(": a reason is at most "));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k37343b85() -> Arc<String> { __nm_konst(16965801364249055859u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k37343b85", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k37343b85__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889() -> Arc<String> { __nm_konst(5811819094736689844u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff() -> Arc<String> { __nm_konst(14692800590454296407u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k70823b36__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k70823b36() -> Arc<String> { __nm_konst(14776601069504640859u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k70823b36", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k70823b36__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8__nm_init() -> Arc<String> {
return Arc::new(String::from(": step "));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8() -> Arc<String> { __nm_konst(17970395618845399318u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k74d05e86__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a find-record step before it"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k74d05e86() -> Arc<String> { __nm_konst(17194842114266720275u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k74d05e86", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k74d05e86__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k85af5e5e__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k85af5e5e() -> Arc<String> { __nm_konst(16060325192211171164u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k85af5e5e", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k85af5e5e__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8bf7160f__nm_init() -> Arc<String> {
return Arc::new(String::from(": tests "));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8bf7160f() -> Arc<String> { __nm_konst(8485859399921638019u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8bf7160f", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8bf7160f__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8db0afd2__nm_init() -> Arc<String> {
return Arc::new(String::from(" has the name of an input"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8db0afd2() -> Arc<String> { __nm_konst(7068872840747441775u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8db0afd2", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8db0afd2__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k95e946d3__nm_init() -> Arc<String> {
return Arc::new(String::from("record"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k95e946d3() -> Arc<String> { __nm_konst(6710242069429754433u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k95e946d3", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k95e946d3__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088__nm_init() -> Arc<String> {
return Arc::new(String::from("reference"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088() -> Arc<String> { __nm_konst(3608493513013576670u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k9e8dbd65__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k9e8dbd65() -> Arc<String> { __nm_konst(3384371429731786406u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k9e8dbd65", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k9e8dbd65__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_kbb114167__nm_init() -> Arc<String> {
return Arc::new(String::from(" legs, not "));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_kbb114167() -> Arc<String> { __nm_konst(8925140313889686183u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_kbb114167", k_strata_kernel_definitions_steps_problems_37a0d63c_u_kbb114167__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a find or a branch, which a branch does not hold"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995() -> Arc<String> { __nm_konst(14313376312878674880u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995", k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_ke406cee6__nm_init() -> Arc<String> {
return Arc::new(String::from(": a transaction has 2 to "));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_ke406cee6() -> Arc<String> { __nm_konst(10655960632829282540u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_ke406cee6", k_strata_kernel_definitions_steps_problems_37a0d63c_u_ke406cee6__nm_init) }

pub fn k_strata_kernel_duties_MAX_SEPARATIONS_48621ed0(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_duties_problems_53753172_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Big = Big::default();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut r_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Tstd_Tuple2_88be949b = Tstd_Tuple2_88be949b::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut r_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_36: Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8> = (Arc::new(|_p0: Tstrata_kernel_duties_Separation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>);
let mut t_37: Arc<Vec<Tstrata_kernel_duties_Separation>> = Arc::new(Vec::new());
let mut t_38: u8 = 0u8;
let mut t_39: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut r_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_46: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_47: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut r_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_60: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: u8 = 0u8;
let mut t_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_71: u8 = 0u8;
let mut t_72: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: u8 = 0u8;
let mut t_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut r_86: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_87: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: u8 = 0u8;
let mut t_92: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut r_98: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_99: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_100: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: u8 = 0u8;
let mut t_104: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_111: u8 = 0u8;
let mut t_112: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_113: u8 = 0u8;
let mut t_114: u8 = 0u8;
let mut t_115: u8 = 0u8;
let mut t_116: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut r_126: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_127: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: u8 = 0u8;
let mut t_132: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut r_138: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_139: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_140: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_141: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_144: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_145: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_24.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a89b1db4::C0 => {
r_145 = a1;
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_duties_MAX_SEPARATIONS_48621ed0(0u8);
t_2 = k_std_map_size_5f135411(v_0.clone());
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
t_4 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_5 = k_strata_kernel_duties_problems_53753172_u_k854cf8a3();
t_6 = k_std_map_size_5f135411(v_0.clone());
t_7 = __nm_bdec(t_6);
t_8 = k_strata_kernel_duties_problems_53753172_u_k72e089ec();
t_9 = k_strata_kernel_duties_MAX_SEPARATIONS_48621ed0(0u8);
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = __nm_cat(t_7, &*{t_11});
t_13 = __nm_cat(t_5, &*{t_12});
r_14 = { let mut __t = t_4; let __v = t_13; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_14 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_15 = k_std_map_entries_a313cfc4(v_0);
t_16 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_17 = t_16;
t_19 = 0u64;
t_20 = (t_15.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.duties.problems");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = t_15[__nm_ix(t_19)].clone();
t_22 = t_18.f_1.f_0.clone();
t_23 = k_strata_types_SeparationId_eq_c67f834d_u(t_18.f_0.clone(), t_22);
t_24 = ((t_23) ^ (1u8));
if (t_24) != 0 {
t_25 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_26 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_27 = t_18.f_0.f_0.clone();
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_duties_problems_53753172_u_k540762bd();
t_30 = t_18.f_1.f_0.clone();
t_31 = __nm_cat(t_29, &*{t_30.f_0});
t_32 = __nm_cat(t_28, &*{t_31});
r_33 = { let mut __t = t_25; let __v = t_32; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_33 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_36 = { let __c0 = t_18.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_duties_Separation| -> u8 { k_strata_kernel_duties_problems_53753172_u_l_34(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>) };
t_37 = k_strata_kernel_duties_SEPARATIONS_54ab75b5(0u8);
t_38 = k_std_array_any_59c014e0_u(t_36, t_37);
if (t_38) != 0 {
t_39 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_40 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_41 = t_18.f_0.f_0.clone();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_duties_problems_53753172_u_k7bb28ea4();
t_44 = __nm_cat(t_42, &*{t_43});
r_45 = { let mut __t = t_39; let __v = t_44; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_45 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_46 = t_18.f_1.f_1.clone();
t_47 = t_18.f_1.f_3.clone();
t_48 = k_strata_types_CapabilityName_eq_6c4686b9_u(t_46, t_47);
if (t_48) != 0 {
t_49 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_50 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_51 = t_18.f_0.f_0.clone();
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = k_strata_kernel_duties_problems_53753172_u_kf3710b51();
t_54 = t_18.f_1.f_1.clone();
t_55 = k_strata_kernel_duties_problems_53753172_u_kc72b2dad();
t_56 = __nm_cat(t_54.f_0, &*{t_55});
t_57 = __nm_cat(t_53, &*{t_56});
t_58 = __nm_cat(t_52, &*{t_57});
r_59 = { let mut __t = t_49; let __v = t_58; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_59 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_60 = t_18.f_1.f_1.clone();
t_61 = k_std_str_trim_f3b21b62(t_60.f_0);
t_62 = k_strata_kernel_duties_problems_53753172_u_kae65ac1b();
t_63 = k_std_eq_str_3d2bf7a2_u(t_61, t_62);
if (t_63) != 0 {
t_64 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_65 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_66 = t_18.f_0.f_0.clone();
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = k_strata_kernel_duties_problems_53753172_u_kfe346fd5();
t_69 = __nm_cat(t_67, &*{t_68});
r_87 = { let mut __t = t_64; let __v = t_69; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
t_70 = t_18.f_1.f_1.clone();
t_71 = k_strata_kernel_capabilities_is_product_fo_509ee255(t_70.f_0);
t_72 = t_18.f_1.f_1.clone();
t_73 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0.clone(), t_72.f_0);
t_74 = ((t_73) ^ (1u8));
t_75 = ((t_71) & (t_74));
if (t_75) != 0 {
t_76 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_77 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_78 = t_18.f_0.f_0.clone();
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = k_strata_kernel_duties_problems_53753172_u_kaaba4cfc();
t_81 = t_18.f_1.f_1.clone();
t_82 = k_strata_kernel_duties_problems_53753172_u_kd9be9c2b();
t_83 = __nm_cat(t_81.f_0, &*{t_82});
t_84 = __nm_cat(t_80, &*{t_83});
t_85 = __nm_cat(t_79, &*{t_84});
r_86 = { let mut __t = t_76; let __v = t_85; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_86 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
r_87 = r_86;
}
t_88 = t_18.f_1.f_2.clone();
t_89 = k_std_str_trim_f3b21b62(t_88);
t_90 = k_strata_kernel_duties_problems_53753172_u_kae65ac1b();
t_91 = k_std_eq_str_3d2bf7a2_u(t_89, t_90);
if (t_91) != 0 {
t_92 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_93 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_94 = t_18.f_0.f_0.clone();
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = k_strata_kernel_duties_problems_53753172_u_kf68e0461();
t_97 = __nm_cat(t_95, &*{t_96});
r_98 = { let mut __t = t_92; let __v = t_97; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_98 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_99 = k_std_array_concat_2da9cacc_u(r_87, r_98);
t_100 = t_18.f_1.f_3.clone();
t_101 = k_std_str_trim_f3b21b62(t_100.f_0);
t_102 = k_strata_kernel_duties_problems_53753172_u_kae65ac1b();
t_103 = k_std_eq_str_3d2bf7a2_u(t_101, t_102);
if (t_103) != 0 {
t_104 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_105 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_106 = t_18.f_0.f_0.clone();
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = k_strata_kernel_duties_problems_53753172_u_k8f91ad5a();
t_109 = __nm_cat(t_107, &*{t_108});
r_127 = { let mut __t = t_104; let __v = t_109; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
t_110 = t_18.f_1.f_3.clone();
t_111 = k_strata_kernel_capabilities_is_product_fo_509ee255(t_110.f_0);
t_112 = t_18.f_1.f_3.clone();
t_113 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0.clone(), t_112.f_0);
t_114 = ((t_113) ^ (1u8));
t_115 = ((t_111) & (t_114));
if (t_115) != 0 {
t_116 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_117 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_118 = t_18.f_0.f_0.clone();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = k_strata_kernel_duties_problems_53753172_u_kaaba4cfc();
t_121 = t_18.f_1.f_3.clone();
t_122 = k_strata_kernel_duties_problems_53753172_u_kd9be9c2b();
t_123 = __nm_cat(t_121.f_0, &*{t_122});
t_124 = __nm_cat(t_120, &*{t_123});
t_125 = __nm_cat(t_119, &*{t_124});
r_126 = { let mut __t = t_116; let __v = t_125; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_126 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
r_127 = r_126;
}
t_128 = t_18.f_1.f_4;
t_129 = k_std_str_trim_f3b21b62(t_128);
t_130 = k_strata_kernel_duties_problems_53753172_u_kae65ac1b();
t_131 = k_std_eq_str_3d2bf7a2_u(t_129, t_130);
if (t_131) != 0 {
t_132 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_133 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_134 = t_18.f_0.f_0;
t_135 = __nm_cat(t_133, &*{t_134});
t_136 = k_strata_kernel_duties_problems_53753172_u_k8d73ebf3();
t_137 = __nm_cat(t_135, &*{t_136});
r_138 = { let mut __t = t_132; let __v = t_137; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_138 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_139 = k_std_array_concat_2da9cacc_u(r_127, r_138);
t_140 = k_std_array_concat_2da9cacc_u(t_99, t_139);
t_141 = k_std_array_concat_2da9cacc_u(r_59, t_140);
t_142 = k_std_array_concat_2da9cacc_u(r_45, t_141);
t_143 = k_std_array_concat_2da9cacc_u(r_33, t_142);
t_17 = k_std_array_concat_2da9cacc_u(t_17, t_143);
t_19 = (t_19).wrapping_add(1u64);
}
t_144 = k_std_array_concat_2da9cacc_u(r_14, t_17);
r_145 = k_std_array_concat_2da9cacc_u(a1, t_144);
}
_ => {
__nm_trap();
}
}
}
return r_145;
}

fn k_strata_kernel_duties_problems_53753172_u_k034a74b7__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_duties_problems_53753172_u_k034a74b7() -> Arc<Vec<Arc<String>>> { __nm_konst(2353382451049101311u64, "k_strata_kernel_duties_problems_53753172_u_k034a74b7", k_strata_kernel_duties_problems_53753172_u_k034a74b7__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_k540762bd__nm_init() -> Arc<String> {
return Arc::new(String::from(": the key is not the id "));
}

pub fn k_strata_kernel_duties_problems_53753172_u_k540762bd() -> Arc<String> { __nm_konst(9865405213365220090u64, "k_strata_kernel_duties_problems_53753172_u_k540762bd", k_strata_kernel_duties_problems_53753172_u_k540762bd__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_k72e089ec__nm_init() -> Arc<String> {
return Arc::new(String::from(" separations is more than the maximum of "));
}

pub fn k_strata_kernel_duties_problems_53753172_u_k72e089ec() -> Arc<String> { __nm_konst(10120068558703606618u64, "k_strata_kernel_duties_problems_53753172_u_k72e089ec", k_strata_kernel_duties_problems_53753172_u_k72e089ec__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_k7bb28ea4__nm_init() -> Arc<String> {
return Arc::new(String::from(": the id is a separation of the platform"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_k7bb28ea4() -> Arc<String> { __nm_konst(6706573845691607325u64, "k_strata_kernel_duties_problems_53753172_u_k7bb28ea4", k_strata_kernel_duties_problems_53753172_u_k7bb28ea4__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_k854cf8a3__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_duties_problems_53753172_u_k854cf8a3() -> Arc<String> { __nm_konst(11833193143550413814u64, "k_strata_kernel_duties_problems_53753172_u_k854cf8a3", k_strata_kernel_duties_problems_53753172_u_k854cf8a3__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_k8d73ebf3__nm_init() -> Arc<String> {
return Arc::new(String::from(": the right duty needs a sentence"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_k8d73ebf3() -> Arc<String> { __nm_konst(15453210276536339932u64, "k_strata_kernel_duties_problems_53753172_u_k8d73ebf3", k_strata_kernel_duties_problems_53753172_u_k8d73ebf3__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_k8f91ad5a__nm_init() -> Arc<String> {
return Arc::new(String::from(": the right capability needs a name"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_k8f91ad5a() -> Arc<String> { __nm_konst(6611915201063634028u64, "k_strata_kernel_duties_problems_53753172_u_k8f91ad5a", k_strata_kernel_duties_problems_53753172_u_k8f91ad5a__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kaaba4cfc__nm_init() -> Arc<String> {
return Arc::new(String::from(": capability "));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kaaba4cfc() -> Arc<String> { __nm_konst(13795818894874483827u64, "k_strata_kernel_duties_problems_53753172_u_kaaba4cfc", k_strata_kernel_duties_problems_53753172_u_kaaba4cfc__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kae65ac1b__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_duties_problems_53753172_u_kae65ac1b() -> Arc<String> { __nm_konst(2995982477473095901u64, "k_strata_kernel_duties_problems_53753172_u_kae65ac1b", k_strata_kernel_duties_problems_53753172_u_kae65ac1b__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kb66d9c9a__nm_init() -> Arc<String> {
return Arc::new(String::from("separation "));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kb66d9c9a() -> Arc<String> { __nm_konst(8381135375423287763u64, "k_strata_kernel_duties_problems_53753172_u_kb66d9c9a", k_strata_kernel_duties_problems_53753172_u_kb66d9c9a__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kc72b2dad__nm_init() -> Arc<String> {
return Arc::new(String::from(" twice"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kc72b2dad() -> Arc<String> { __nm_konst(458433992912902126u64, "k_strata_kernel_duties_problems_53753172_u_kc72b2dad", k_strata_kernel_duties_problems_53753172_u_kc72b2dad__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kd9be9c2b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is neither a platform capability nor declared in the tenant"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kd9be9c2b() -> Arc<String> { __nm_konst(9313241764549188259u64, "k_strata_kernel_duties_problems_53753172_u_kd9be9c2b", k_strata_kernel_duties_problems_53753172_u_kd9be9c2b__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kf3710b51__nm_init() -> Arc<String> {
return Arc::new(String::from(": it names the capability "));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kf3710b51() -> Arc<String> { __nm_konst(9997544586924356313u64, "k_strata_kernel_duties_problems_53753172_u_kf3710b51", k_strata_kernel_duties_problems_53753172_u_kf3710b51__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kf68e0461__nm_init() -> Arc<String> {
return Arc::new(String::from(": the left duty needs a sentence"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kf68e0461() -> Arc<String> { __nm_konst(16560749071160959065u64, "k_strata_kernel_duties_problems_53753172_u_kf68e0461", k_strata_kernel_duties_problems_53753172_u_kf68e0461__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kfe346fd5__nm_init() -> Arc<String> {
return Arc::new(String::from(": the left capability needs a name"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kfe346fd5() -> Arc<String> { __nm_konst(3454578935240328450u64, "k_strata_kernel_duties_problems_53753172_u_kfe346fd5", k_strata_kernel_duties_problems_53753172_u_kfe346fd5__nm_init) }

pub fn k_strata_kernel_duties_problems_53753172_u_l_34(mut cp_35: Tstrata_types_SeparationId, mut a0: Tstrata_kernel_duties_Separation) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, cp_35.f_0);
}

pub fn k_strata_kernel_evolution_PinBook_behind_999bc9a3_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId) -> Tstd_Map_e50d5185 {
let mut t_0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_cc8b1a0a = Tstd_Option_cc8b1a0a::__nm_zero();
let mut v_2: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Tuple2_8c5ecf16>> = Arc::new(Vec::new());
let mut t_4: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut t_5: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut t_6: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut x_10: u64 = 0u64;
let mut t_11: u8 = 0u8;
let mut t_12: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_15: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_16: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut r_17: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut r_18: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_d32902ca_u(t_0, a0.f_1.clone(), a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8b1a0a::C0 => {
r_18 = k_std_map_empty_464ab4f9();
}
__nm_Tstd_Option_cc8b1a0a::C1(__f0) => {
v_2 = __f0;
t_3 = k_std_map_entries_9d9193c6(v_2);
t_4 = k_std_map_empty_464ab4f9();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.evolution.PinBook.behind");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
x_10 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(a0.clone(), t_6.f_0.clone());
t_11 = (((t_6.f_1.clone()) < (x_10)) as u8);
if (t_11) != 0 {
t_12 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_13 = k_std_Tuple2_cmp_04ec56b6(t_12);
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = (&*(t_13))(t_14);
t_16 = Tstd_Tuple2_e9b2764b { f_0: t_6.f_1, f_1: x_10 };
r_17 = k_std_map_insert_9d624f97_u(t_15, t_5, t_6.f_0, t_16);
} else {
r_17 = t_5;
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_18 = t_5;
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_evolution_PinBook_version_df4e9c58_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstd_Tuple2_8f02d251) -> u64 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_4: Big = Big::default();
let mut t_5: u64 = 0u64;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_Tuple2_cmp_04ec56b6(t_0);
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = (&*(t_1))(t_2);
t_4 = Big::S(1i64);
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_4.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.PinBook.version", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_5 = ((__nm_btos(t_4)) as u64);
return k_std_map_get_or_71a43b17_u(t_3, a0.f_0, a1, t_5);
}

pub fn k_strata_kernel_evolution_advance_82b40373_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>) -> Tstrata_kernel_evolution_PinBook {
let mut x_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut r_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_7: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Big = Big::default();
let mut x_13: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_14: Big = Big::default();
let mut x_15: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut r_16: u8 = 0u8;
let mut x_17: u8 = 0u8;
let mut t_18: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_19: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_20: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_21: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut x_25: u64 = 0u64;
let mut v_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_27: Arc<String> = Arc::new(String::new());
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_32: Arc<String> = Arc::new(String::new());
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_35: u8 = 0u8;
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_42: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_43: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_44: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_45: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_46: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_47: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_48: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_49: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_50: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_51: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_52: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_53: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_54: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_55: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_56: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_57: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_58: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_63: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_64: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_65: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_66: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_67: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_68: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_69: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_70: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: u8 = 0u8;
let mut v_85: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_86: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_87: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_88: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_89: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_90: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_91: Arc<String> = Arc::new(String::new());
let mut v_92: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_93: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_95: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_103: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_106: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_107: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_111: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_112: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_113: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_114: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_115: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_116: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_117: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_118: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_119: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut v_120: Arc<String> = Arc::new(String::new());
let mut v_121: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_122: Arc<String> = Arc::new(String::new());
let mut v_123: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_124: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_125: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_126: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_127: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut x_128: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut t_129: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_130: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_131: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_132: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_133: Big = Big::default();
let mut t_134: u64 = 0u64;
let mut t_135: u64 = 0u64;
let mut x_136: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut r_137: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut x_138: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_139: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_140: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_141: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_142: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_143: u64 = 0u64;
let mut t_144: u64 = 0u64;
let mut t_146: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_147: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
x_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_blt(x_0.clone(), x_1.clone());
if (t_2) != 0 {
r_3 = x_0;
} else {
r_3 = x_1;
}
x_4 = r_3;
t_5 = Big::S(0i64);
t_6 = k_std_array_range_b5e8a0dd_u(t_5, x_4);
t_7 = a0;
t_9 = 0u64;
t_10 = (t_6.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.evolution.advance");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_6[__nm_ix(t_9)].clone();
t_12 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.advance", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_13 = a1[__nm_ix(((__nm_btos(t_8.clone())) as u64))].clone();
t_14 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_14, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.advance", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_15 = a2[__nm_ix(((__nm_btos(t_8)) as u64))].clone();
{ let __nm_s = x_15.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_16 = 0u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_16 = 0u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_16 = 1u8;
}
_ => {
__nm_trap();
}
}
}
x_17 = r_16;
if (x_17) != 0 {
t_18 = x_15.f_0.f_0.clone();
t_19 = k_std_set_elements_e635f88a(t_18);
t_20 = t_7;
t_22 = 0u64;
t_23 = (t_19.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.evolution.advance");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_19[__nm_ix(t_22)].clone();
x_25 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(t_20.clone(), t_21.clone());
{ let __nm_s = x_13.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
v_33 = __f3.clone();
v_34 = __f4.clone();
v_35 = __f5.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_42 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_45 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_46 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_47 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_48 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_49 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_50 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_51 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_52 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_53 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_54 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_55 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_56 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_57 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_58 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_63 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_64 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_65 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_66 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_67 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_68 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_69 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_70 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_73 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_76 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_79 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_82 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_85 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_86 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_87 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_88 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_89 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_90 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_91 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_92 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_93 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_96 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_97 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
v_100 = __f2.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
v_103 = __f2.clone();
v_104 = __f3.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
v_107 = __f2.clone();
v_108 = __f3.clone();
v_109 = __f4.clone();
v_110 = __f5.clone();
t_111 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_112 = k_std_Tuple2_cmp_04ec56b6(t_111);
t_113 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_114 = (&*(t_112))(t_113);
t_115 = k_std_Tuple2_cmp_9a099497(t_114);
t_116 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_117 = (&*(t_115))(t_116);
t_118 = Tstd_Tuple2_8c5ecf16 { f_0: t_21.clone(), f_1: x_25 };
t_119 = Tstrata_kernel_evolution_Projection { f_0: v_108, f_1: v_109, f_2: v_110 };
r_127 = k_std_map_insert_6436cdb0_u(t_117, t_20.f_2, t_118, t_119);
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_120 = __f0.clone();
v_121 = __f1.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_122 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_123 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_124 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_125 = __f0.clone();
r_127 = t_20.f_2;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_126 = __f0.clone();
r_127 = t_20.f_2;
}
_ => {
__nm_trap();
}
}
}
x_128 = r_127;
t_129 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_130 = k_std_Tuple2_cmp_04ec56b6(t_129);
t_131 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_132 = (&*(t_130))(t_131);
t_133 = Big::S(1i64);
if (((__nm_blt(t_133.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_133.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.advance", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_134 = ((__nm_btos(t_133)) as u64);
t_135 = (x_25).wrapping_add(t_134);
x_136 = k_std_map_insert_34d28360_u(t_132, t_20.f_0, t_21, t_135);
t_20 = Tstrata_kernel_evolution_PinBook { f_0: x_136, f_1: t_20.f_1, f_2: x_128 };
t_22 = (t_22).wrapping_add(1u64);
}
r_137 = t_20;
} else {
r_137 = t_7;
}
x_138 = r_137;
t_139 = x_15.f_0.f_2;
t_140 = k_std_set_elements_1e0e2f82(t_139);
t_141 = x_138;
t_143 = 0u64;
t_144 = (t_140.len() as u64);
'l_L_145: loop {
__nm_tick("strata.kernel.evolution.advance");
if ((((t_143) >= (t_144)) as u8)) != 0 {
break 'l_L_145;
} else {
}
t_142 = t_140[__nm_ix(t_143)].clone();
t_146 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_147 = k_std_map_remove_0b98dd3d_u(t_146, t_141.f_1, t_142);
t_141 = Tstrata_kernel_evolution_PinBook { f_0: t_141.f_0, f_1: t_147, f_2: t_141.f_2 };
t_143 = (t_143).wrapping_add(1u64);
}
t_7 = t_141;
t_9 = (t_9).wrapping_add(1u64);
}
return t_7;
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_Expr, mut a2: Arc<Vec<Tstrata_types_Value>>, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_6525f067 {
let mut t_0: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_1: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: u8 = 0u8;
let mut v_7: u8 = 0u8;
let mut v_8: i64 = 0i64;
let mut v_9: Arc<String> = Arc::new(String::new());
let mut v_10: i64 = 0i64;
let mut v_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
let mut t_14: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_15: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_16: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut r_38: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut r_46: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_47: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_48: Arc<String> = Arc::new(String::new());
let mut r_49: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a2.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.evolution.check_left_inverse");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a2[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_6 = __f0.clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_7 = __f0.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_8 = __f0.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_9 = __f0.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_10 = __f0.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_11 = __f0.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_12 = __f0.clone();
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_13) != 0 {
r_47 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34();
} else {
t_14 = k_strata_kernel_evolution_recode_6acddfe3_u(a0.clone(), t_2.clone(), a3.clone());
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_15 = __f0;
t_16 = k_strata_kernel_evolution_recode_6acddfe3_u(a1.clone(), v_15.clone(), a3.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_17 = __f0;
t_18 = k_strata_types_Value_eq_f48447d0_u(v_17.clone(), t_2.clone());
if (t_18) != 0 {
r_30 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34();
} else {
t_19 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_k46312914();
t_20 = k_strata_kernel_debug_types_Value_e585e563(t_2);
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdb0a1475();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_Value_e585e563(v_15);
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdee9e8ac();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_debug_types_Value_e585e563(v_17);
t_29 = __nm_cat(t_27, &*{t_28});
r_30 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_29)) };
}
r_38 = r_30;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_31 = __f0;
t_32 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_k6912c9ec();
t_33 = k_strata_kernel_debug_types_Value_e585e563(v_15);
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_k29b721a6();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = __nm_cat(t_36, &*{v_31});
r_38 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_37)) };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_38;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_39 = __f0;
t_40 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_k34a3a1c3();
t_41 = k_strata_kernel_debug_types_Value_e585e563(t_2);
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_k29b721a6();
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = __nm_cat(t_44, &*{v_39});
r_46 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_45)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_48 = __f0.clone();
r_49 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_49;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k29b721a6__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k29b721a6() -> Arc<String> { __nm_konst(6399308873312382610u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_k29b721a6", k_strata_kernel_evolution_check_left_inver_db68cab7_u_k29b721a6__nm_init) }

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k34a3a1c3__nm_init() -> Arc<String> {
return Arc::new(String::from("encode of "));
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k34a3a1c3() -> Arc<String> { __nm_konst(4860128697808498925u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_k34a3a1c3", k_strata_kernel_evolution_check_left_inver_db68cab7_u_k34a3a1c3__nm_init) }

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k46312914__nm_init() -> Arc<String> {
return Arc::new(String::from("decode does not undo encode: "));
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k46312914() -> Arc<String> { __nm_konst(2404345239877126492u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_k46312914", k_strata_kernel_evolution_check_left_inver_db68cab7_u_k46312914__nm_init) }

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k6912c9ec__nm_init() -> Arc<String> {
return Arc::new(String::from("decode of "));
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k6912c9ec() -> Arc<String> { __nm_konst(9657741678172400072u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_k6912c9ec", k_strata_kernel_evolution_check_left_inver_db68cab7_u_k6912c9ec__nm_init) }

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdb0a1475__nm_init() -> Arc<String> {
return Arc::new(String::from(" encodes to "));
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdb0a1475() -> Arc<String> { __nm_konst(3846120105145082425u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdb0a1475", k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdb0a1475__nm_init) }

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdee9e8ac__nm_init() -> Arc<String> {
return Arc::new(String::from(" and decodes to "));
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdee9e8ac() -> Arc<String> { __nm_konst(18426783308443786155u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdee9e8ac", k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdee9e8ac__nm_init) }

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34() -> Tstrata_types_Result_6525f067 { __nm_konst(12232896228598676971u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34", k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34__nm_init) }

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_kernel_dependencies_Assessment, mut a2: Tstrata_kernel_evolution_PinBook, mut a3: Tstrata_types_Timestamp) -> Tstrata_kernel_evolution_Verdict {
let mut t_3: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_4: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_6: Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_7: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut x_11: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_39: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_40: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_49: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_51: Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_52: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut t_56: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_58: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>);
let mut t_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_63: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_64: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: u64 = 0u64;
let mut t_67: u64 = 0u64;
let mut v_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut r_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_74: Arc<String> = Arc::new(String::new());
let mut r_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_111: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_112: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_114: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>);
let mut t_115: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_116: u64 = 0u64;
let mut t_117: u64 = 0u64;
let mut t_119: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_120: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: u64 = 0u64;
let mut t_123: u64 = 0u64;
let mut v_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut r_129: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_130: Arc<String> = Arc::new(String::new());
let mut r_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Arc<String> = Arc::new(String::new());
let mut v_136: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_137: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_138: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_140: Arc<String> = Arc::new(String::new());
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_143: u8 = 0u8;
let mut v_144: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_145: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_147: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_148: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_149: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_150: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_151: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_152: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_153: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_154: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_155: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_156: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_157: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_158: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_159: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_160: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_161: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_162: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_163: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_164: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_165: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_166: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_167: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_168: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_169: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_170: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_171: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_172: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_173: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_174: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_175: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_176: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_177: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_178: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_179: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_180: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_181: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_182: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_183: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_184: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_185: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_186: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_187: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_188: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_189: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_190: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_191: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_192: u8 = 0u8;
let mut v_193: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_194: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_195: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_196: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_197: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_198: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_199: Arc<String> = Arc::new(String::new());
let mut v_200: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_201: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_202: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_203: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_204: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_205: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_206: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_207: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_208: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_209: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_210: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_211: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_212: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_213: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_214: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_215: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_216: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_217: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_218: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_219: Arc<String> = Arc::new(String::new());
let mut v_220: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_221: Arc<String> = Arc::new(String::new());
let mut v_222: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_223: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_224: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_225: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_226: u8 = 0u8;
let mut t_227: Arc<String> = Arc::new(String::new());
let mut t_228: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_230: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>);
let mut t_231: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_232: u64 = 0u64;
let mut t_233: u64 = 0u64;
let mut t_235: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_236: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: u64 = 0u64;
let mut t_239: u64 = 0u64;
let mut v_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<String> = Arc::new(String::new());
let mut r_245: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_246: Arc<String> = Arc::new(String::new());
let mut r_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut t_251: Arc<String> = Arc::new(String::new());
let mut r_252: Tstrata_kernel_evolution_Verdict = Tstrata_kernel_evolution_Verdict::__nm_zero();
let mut r_253: Tstrata_kernel_evolution_Verdict = Tstrata_kernel_evolution_Verdict::__nm_zero();
let mut r_254: Tstrata_kernel_evolution_Verdict = Tstrata_kernel_evolution_Verdict::__nm_zero();
t_3 = { let __c0 = a1.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_4 = k_strata_kernel_evolution_expired_pins_eeec7bb4_u(a2.clone(), a3.clone());
t_6 = { (Arc::new(move |_a0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_5(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>) };
t_7 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
{ let __v = (&*(t_6.clone()))(t_4[__nm_ix(t_8)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_7, __v); }
t_8 = (t_8).wrapping_add(1u64);
}
x_11 = k_std_array_filter_c2822460_u(t_3, t_7);
t_38 = { let __c0 = a2.f_1.clone(); let __c1 = a2.clone(); let __c2 = a1.f_0.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_12(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_39 = k_std_set_elements_1e0e2f82(a1.f_4.clone());
x_40 = k_std_array_filter_c2822460_u(t_38, t_39);
t_41 = Big::S(0i64);
t_42 = __nm_bofu(((({x_11}.len() as u64)) as u128));
t_43 = __nm_blt(t_41, t_42);
if (t_43) != 0 {
t_44 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kc71dd802();
t_48 = { let __c0 = a1.f_4; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_45(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_49 = k_strata_kernel_evolution_expired_pins_eeec7bb4_u(a2, a3);
t_51 = { (Arc::new(move |_a0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_50(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>) };
t_52 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_53 = 0u64;
t_54 = (t_49.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
{ let __v = (&*(t_51.clone()))(t_49[__nm_ix(t_53)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_52, __v); }
t_53 = (t_53).wrapping_add(1u64);
}
t_56 = k_std_array_filter_c2822460_u(t_48, t_52);
t_58 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_57(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>) };
t_59 = Arc::new(Vec::<Arc<String>>::new());
t_60 = 0u64;
t_61 = (t_56.len() as u64);
'l_L_62: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
{ let __v = (&*(t_58.clone()))(t_56[__nm_ix(t_60)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_59, __v); }
t_60 = (t_60).wrapping_add(1u64);
}
t_63 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2();
t_64 = t_63;
t_66 = 0u64;
t_67 = (t_59.len() as u64);
'l_L_68: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_66) >= (t_67)) as u8)) != 0 {
break 'l_L_68;
} else {
}
t_65 = t_59[__nm_ix(t_66)].clone();
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_73 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_65)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_69 = __f0;
t_70 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003();
t_71 = __nm_cat(t_70, &*{t_65});
t_72 = __nm_cat(v_69, &*{t_71});
r_73 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_72)) };
}
_ => {
__nm_trap();
}
}
}
t_64 = r_73;
t_66 = (t_66).wrapping_add(1u64);
}
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_75 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_74 = __f0;
r_75 = v_74;
}
_ => {
__nm_trap();
}
}
}
t_76 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kcd56da12();
t_77 = __nm_cat(r_75, &*{t_76});
t_78 = __nm_cat(t_44, &*{t_77});
t_79 = __nm_cat(a1.f_2, &*{t_78});
r_254 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C1(t_79)) };
} else {
t_80 = Big::S(0i64);
t_81 = __nm_bofu(((({x_40}.len() as u64)) as u128));
t_82 = __nm_blt(t_80, t_81);
if (t_82) != 0 {
t_83 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k7e3ce4a9();
t_110 = { let __c0 = a2.f_1.clone(); let __c1 = a2.clone(); let __c2 = a1.f_0.f_0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_84(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_111 = k_std_set_elements_1e0e2f82(a1.f_4);
t_112 = k_std_array_filter_c2822460_u(t_110, t_111);
t_114 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_113(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>) };
t_115 = Arc::new(Vec::<Arc<String>>::new());
t_116 = 0u64;
t_117 = (t_112.len() as u64);
'l_L_118: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_116) >= (t_117)) as u8)) != 0 {
break 'l_L_118;
} else {
}
{ let __v = (&*(t_114.clone()))(t_112[__nm_ix(t_116)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_115, __v); }
t_116 = (t_116).wrapping_add(1u64);
}
t_119 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2();
t_120 = t_119;
t_122 = 0u64;
t_123 = (t_115.len() as u64);
'l_L_124: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_122) >= (t_123)) as u8)) != 0 {
break 'l_L_124;
} else {
}
t_121 = t_115[__nm_ix(t_122)].clone();
{ let __nm_s = t_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_129 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_121)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_125 = __f0;
t_126 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003();
t_127 = __nm_cat(t_126, &*{t_121});
t_128 = __nm_cat(v_125, &*{t_127});
r_129 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_128)) };
}
_ => {
__nm_trap();
}
}
}
t_120 = r_129;
t_122 = (t_122).wrapping_add(1u64);
}
{ let __nm_s = t_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_131 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_130 = __f0;
r_131 = v_130;
}
_ => {
__nm_trap();
}
}
}
t_132 = __nm_cat(t_83, &*{r_131});
t_133 = __nm_cat(a1.f_2, &*{t_132});
r_253 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C1(t_133)) };
} else {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_134 = __f0;
v_135 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_136 = __f0;
v_137 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_138 = __f0;
v_139 = __f1;
v_140 = __f2;
v_141 = __f3;
v_142 = __f4;
v_143 = __f5;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_144 = __f0;
v_145 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_146 = __f0;
v_147 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_148 = __f0;
v_149 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_150 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_151 = __f0;
v_152 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_153 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_154 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_155 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_156 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_157 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_158 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_159 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_160 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_161 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_162 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_163 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_164 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_165 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_166 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_167 = __f0;
v_168 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_169 = __f0;
v_170 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_171 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_172 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_173 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_174 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_175 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_176 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_177 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_178 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_179 = __f0;
v_180 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_181 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_182 = __f0;
v_183 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_184 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_185 = __f0;
v_186 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_187 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_188 = __f0;
v_189 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_190 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_191 = __f0;
v_192 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_193 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_194 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_195 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_196 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_197 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_198 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_199 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_200 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_201 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_202 = __f0;
v_203 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_204 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_205 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_206 = __f0;
v_207 = __f1;
v_208 = __f2;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_209 = __f0;
v_210 = __f1;
v_211 = __f2;
v_212 = __f3;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_213 = __f0;
v_214 = __f1;
v_215 = __f2;
v_216 = __f3;
v_217 = __f4;
v_218 = __f5;
r_226 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_219 = __f0;
v_220 = __f1;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_221 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_222 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_223 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_224 = __f0;
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_225 = __f0;
r_226 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_226) != 0 {
r_252 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k65a9464c();
} else {
t_227 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k61fa477d();
t_228 = k_std_set_elements_1e0e2f82(a1.f_4);
t_230 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_229(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>) };
t_231 = Arc::new(Vec::<Arc<String>>::new());
t_232 = 0u64;
t_233 = (t_228.len() as u64);
'l_L_234: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_232) >= (t_233)) as u8)) != 0 {
break 'l_L_234;
} else {
}
{ let __v = (&*(t_230.clone()))(t_228[__nm_ix(t_232)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_231, __v); }
t_232 = (t_232).wrapping_add(1u64);
}
t_235 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2();
t_236 = t_235;
t_238 = 0u64;
t_239 = (t_231.len() as u64);
'l_L_240: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_238) >= (t_239)) as u8)) != 0 {
break 'l_L_240;
} else {
}
t_237 = t_231[__nm_ix(t_238)].clone();
{ let __nm_s = t_236;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_245 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_237)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_241 = __f0;
t_242 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003();
t_243 = __nm_cat(t_242, &*{t_237});
t_244 = __nm_cat(v_241, &*{t_243});
r_245 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_244)) };
}
_ => {
__nm_trap();
}
}
}
t_236 = r_245;
t_238 = (t_238).wrapping_add(1u64);
}
{ let __nm_s = t_236;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_247 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_246 = __f0;
r_247 = v_246;
}
_ => {
__nm_trap();
}
}
}
t_248 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k0a9ac4a7();
t_249 = __nm_cat(r_247, &*{t_248});
t_250 = __nm_cat(t_227, &*{t_249});
t_251 = __nm_cat(a1.f_2, &*{t_250});
r_252 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C1(t_251)) };
}
r_253 = r_252;
}
r_254 = r_253;
}
return r_254;
}

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k0a9ac4a7__nm_init() -> Arc<String> {
return Arc::new(String::from(" end (MIG-599)"));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k0a9ac4a7() -> Arc<String> { __nm_konst(3694283861874617426u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k0a9ac4a7", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k0a9ac4a7__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187() -> Arc<String> { __nm_konst(2627041924279299484u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2() -> Tstd_Option_ac72a09a { __nm_konst(6418188059805242515u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k61fa477d__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no left inverse (MIG-557), so it is not projected and waits until the pins of "));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k61fa477d() -> Arc<String> { __nm_konst(7690788878259718089u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k61fa477d", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k61fa477d__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k65a9464c__nm_init() -> Tstrata_kernel_evolution_Verdict {
return Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C0) };
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k65a9464c() -> Tstrata_kernel_evolution_Verdict { __nm_konst(16478827661874050u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k65a9464c", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k65a9464c__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k7e3ce4a9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a breaking change that reaches "));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k7e3ce4a9() -> Arc<String> { __nm_konst(16909060769152471797u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k7e3ce4a9", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k7e3ce4a9__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003() -> Arc<String> { __nm_konst(5990067188217615217u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kc71dd802__nm_init() -> Arc<String> {
return Arc::new(String::from(": the pin of "));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kc71dd802() -> Arc<String> { __nm_konst(2003798272838324078u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kc71dd802", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kc71dd802__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kcd56da12__nm_init() -> Arc<String> {
return Arc::new(String::from(" is held past its deprecation window (MIG-598)"));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kcd56da12() -> Arc<String> { __nm_konst(5711079593934475055u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kcd56da12", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kcd56da12__nm_init) }

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_0(mut cp_2: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
return k_std_set_has_e18df56a_u(t_1, cp_2, a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_113(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<String> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_12(mut cp_14: Tstd_Map_3fb0a56e, mut cp_33: Tstrata_kernel_evolution_PinBook, mut cp_35: Tstd_Set_bdc8c710, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_13: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Option_cc8b1a0a = Tstd_Option_cc8b1a0a::__nm_zero();
let mut v_16: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_36: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut r_37: u8 = 0u8;
t_13 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_d32902ca_u(t_13, cp_14, a0);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8b1a0a::C0 => {
r_37 = 1u8;
}
__nm_Tstd_Option_cc8b1a0a::C1(__f0) => {
v_16 = __f0;
t_34 = { let __c0 = v_16; let __c1 = cp_33; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_17(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_36 = k_std_set_elements_e635f88a(cp_35);
r_37 = k_std_array_any_d95f9cce_u(t_34, t_36);
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_17(mut cp_22: Tstd_Map_59c400e5, mut cp_29: Tstrata_kernel_evolution_PinBook, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_18: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_21: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_23: u8 = 0u8;
let mut t_24: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_25: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_27: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_28: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
t_18 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_19 = k_std_Tuple2_cmp_04ec56b6(t_18);
t_20 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_21 = (&*(t_19))(t_20);
t_23 = k_std_map_has_e7f2ba0f_u(t_21, cp_22.clone(), a0.clone());
t_24 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_25 = k_std_Tuple2_cmp_04ec56b6(t_24);
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_27 = (&*(t_25))(t_26);
t_28 = k_std_map_get_or_71a43b17_u(t_27, cp_22, a0.clone(), 0u64);
t_30 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(cp_29, a0);
t_31 = (((t_28) == (t_30)) as u8);
t_32 = ((t_31) ^ (1u8));
return ((t_23) & (t_32));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_229(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<String> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_45(mut cp_47: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_46: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
t_46 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
return k_std_set_has_e18df56a_u(t_46, cp_47, a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_5(mut a0: Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_50(mut a0: Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_57(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<String> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_84(mut cp_86: Tstd_Map_3fb0a56e, mut cp_105: Tstrata_kernel_evolution_PinBook, mut cp_107: Tstd_Set_bdc8c710, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_85: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_87: Tstd_Option_cc8b1a0a = Tstd_Option_cc8b1a0a::__nm_zero();
let mut v_88: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_106: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_108: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut r_109: u8 = 0u8;
t_85 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_87 = k_std_map_get_d32902ca_u(t_85, cp_86, a0);
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8b1a0a::C0 => {
r_109 = 1u8;
}
__nm_Tstd_Option_cc8b1a0a::C1(__f0) => {
v_88 = __f0;
t_106 = { let __c0 = v_88; let __c1 = cp_105; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_89(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_108 = k_std_set_elements_e635f88a(cp_107);
r_109 = k_std_array_any_d95f9cce_u(t_106, t_108);
}
_ => {
__nm_trap();
}
}
}
return r_109;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_89(mut cp_94: Tstd_Map_59c400e5, mut cp_101: Tstrata_kernel_evolution_PinBook, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_90: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_91: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_92: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_93: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_95: u8 = 0u8;
let mut t_96: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_97: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_98: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_99: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_100: u64 = 0u64;
let mut t_102: u64 = 0u64;
let mut t_103: u8 = 0u8;
let mut t_104: u8 = 0u8;
t_90 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_91 = k_std_Tuple2_cmp_04ec56b6(t_90);
t_92 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_93 = (&*(t_91))(t_92);
t_95 = k_std_map_has_e7f2ba0f_u(t_93, cp_94.clone(), a0.clone());
t_96 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_97 = k_std_Tuple2_cmp_04ec56b6(t_96);
t_98 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_99 = (&*(t_97))(t_98);
t_100 = k_std_map_get_or_71a43b17_u(t_99, cp_94, a0.clone(), 0u64);
t_102 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(cp_101, a0);
t_103 = (((t_100) == (t_102)) as u8);
t_104 = ((t_103) ^ (1u8));
return ((t_95) & (t_104));
}

pub fn k_strata_kernel_evolution_expired_pins_eeec7bb4_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_types_Timestamp) -> Arc<Vec<Tstd_Tuple2_866c813d>> {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_3: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut t_8: Arc<Vec<Tstd_Tuple2_d518395d>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_10: Tstd_Tuple2_d518395d = Tstd_Tuple2_d518395d::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_32: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut t_33: u64 = 0u64;
let mut t_34: Big = Big::default();
let mut t_35: u64 = 0u64;
let mut t_36: Big = Big::default();
let mut t_37: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_38: u8 = 0u8;
let mut t_39: Tstd_Tuple2_866c813d = Tstd_Tuple2_866c813d::__nm_zero();
let mut r_40: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
t_0 = k_std_map_keys_6a130b9c(a0.f_1.clone());
t_1 = k_strata_kernel_evolution_expired_pins_eeec7bb4_u_k57644820();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.evolution.expired_pins");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = k_strata_kernel_evolution_PinBook_behind_999bc9a3_u(a0.clone(), t_3.clone());
t_8 = k_std_map_entries_ef1a3783(t_7);
t_9 = t_2;
t_11 = 0u64;
t_12 = (t_8.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.evolution.expired_pins");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_8[__nm_ix(t_11)].clone();
t_32 = { let __c0 = a0.f_2.clone(); let __c1 = t_10.f_0.clone(); let __c2 = a1.f_0.clone(); (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_evolution_expired_pins_eeec7bb4_u_l_14(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
t_33 = t_10.f_1.f_0.clone();
t_34 = __nm_bofu(((t_33) as u128));
t_35 = t_10.f_1.f_1;
t_36 = __nm_bofu(((t_35) as u128));
t_37 = k_std_array_range_b5e8a0dd_u(t_34, t_36);
t_38 = k_std_array_any_c5927897_u(t_32, t_37);
if (t_38) != 0 {
t_39 = Tstd_Tuple2_866c813d { f_0: t_3.clone(), f_1: t_10.f_0 };
r_40 = { let mut __t = t_9; let __v = t_39; __nm_push("strata.kernel.evolution.expired_pins", &mut __t, __v); __t };
} else {
r_40 = t_9;
}
t_9 = r_40;
t_11 = (t_11).wrapping_add(1u64);
}
t_2 = t_9;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_evolution_expired_pins_eeec7bb4_u_k57644820__nm_init() -> Arc<Vec<Tstd_Tuple2_866c813d>> {
return Arc::new(Vec::<Tstd_Tuple2_866c813d>::new());
}

pub fn k_strata_kernel_evolution_expired_pins_eeec7bb4_u_k57644820() -> Arc<Vec<Tstd_Tuple2_866c813d>> { __nm_konst(11919637822055740324u64, "k_strata_kernel_evolution_expired_pins_eeec7bb4_u_k57644820", k_strata_kernel_evolution_expired_pins_eeec7bb4_u_k57644820__nm_init) }

pub fn k_strata_kernel_evolution_expired_pins_eeec7bb4_u_l_14(mut cp_22: Tstd_Map_f6f6da5f, mut cp_23: Tstd_Tuple2_8f02d251, mut cp_29: i64, mut a0: Big) -> u8 {
let mut t_15: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_16: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_18: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_20: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_21: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_24: u64 = 0u64;
let mut t_25: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_26: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
let mut v_27: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut v_28: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_30: u8 = 0u8;
let mut r_31: u8 = 0u8;
t_15 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_16 = k_std_Tuple2_cmp_04ec56b6(t_15);
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_18 = (&*(t_16))(t_17);
t_19 = k_std_Tuple2_cmp_9a099497(t_18);
t_20 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_21 = (&*(t_19))(t_20);
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), a0.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.expired_pins", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_24 = ((__nm_btos(a0)) as u64);
t_25 = Tstd_Tuple2_8c5ecf16 { f_0: cp_23, f_1: t_24 };
t_26 = k_std_map_get_c5c3c554_u(t_21, cp_22, t_25);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_598fb299::C0 => {
r_31 = 0u8;
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
v_27 = __f0;
{ let __nm_s = v_27.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_30 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_28 = __f0;
r_30 = (((v_28.f_0) <= (cp_29)) as u8);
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
return r_31;
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_Value, mut a2: Tstrata_types_Timestamp) -> Tstrata_types_Result_fb6d630f {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_7: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_10: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_11: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_12: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_13: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_14: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_15: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_16: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_17: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_18: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_19: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut x_20: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_22: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut r_24: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_25: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut r_27: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_28: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
t_0 = k_strata_kernel_evolution_recode_6acddfe3_u_kd217c4cb();
t_1 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_evolution_recode_6acddfe3_u_kf280a12f();
t_4 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_5 = __f0;
t_6 = Tstrata_types_RecordId { f_0: 0u64 };
t_7 = k_strata_kernel_evolution_recode_6acddfe3_u_k3b6a2859();
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_9 = k_std_map_empty_4af37d18();
t_10 = k_std_map_insert_a112722b_u(t_8, t_9, v_2, a1);
x_11 = Tstrata_types_Record { f_0: t_6, f_1: v_5, f_2: 1u64, f_3: t_7, f_4: a2.clone(), f_5: a2.clone(), f_6: t_10 };
t_12 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_11)) };
t_13 = k_strata_kernel_evolution_recode_6acddfe3_u_k7c36bb4c();
t_14 = k_strata_kernel_evolution_recode_6acddfe3_u_k7c36bb4c();
t_15 = k_std_map_empty_a5915e25();
t_16 = k_strata_kernel_evolution_recode_6acddfe3_u_k9dbcf081();
t_17 = k_std_set_empty_1c7e9b02();
t_18 = k_strata_kernel_evolution_recode_6acddfe3_u_k67d3e8e6();
x_19 = Tstrata_kernel_expr_Env { f_0: t_12, f_1: t_13, f_2: t_14, f_3: t_15, f_4: a2, f_5: t_16, f_6: t_17, f_7: t_18 };
x_20 = k_strata_kernel_expr_eval_1a19cd7b_u(a0, x_19);
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_21 = __f0;
r_24 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(v_21)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_22 = __f0;
t_23 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_22);
r_24 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_23)) };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_24;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_25);
r_27 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_26)) };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_27;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_28 = __f0;
t_29 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_28);
r_30 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_29)) };
}
_ => {
__nm_trap();
}
}
}
return r_30;
}

fn k_strata_kernel_evolution_recode_6acddfe3_u_k3b6a2859__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u_k3b6a2859() -> Tstd_Option_1e1b3699 { __nm_konst(16857109835800023744u64, "k_strata_kernel_evolution_recode_6acddfe3_u_k3b6a2859", k_strata_kernel_evolution_recode_6acddfe3_u_k3b6a2859__nm_init) }

fn k_strata_kernel_evolution_recode_6acddfe3_u_k67d3e8e6__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u_k67d3e8e6() -> Tstd_Option_af2ab5ca { __nm_konst(6561571367150835071u64, "k_strata_kernel_evolution_recode_6acddfe3_u_k67d3e8e6", k_strata_kernel_evolution_recode_6acddfe3_u_k67d3e8e6__nm_init) }

fn k_strata_kernel_evolution_recode_6acddfe3_u_k7c36bb4c__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u_k7c36bb4c() -> Tstd_Option_f8e46209 { __nm_konst(17209378907443529216u64, "k_strata_kernel_evolution_recode_6acddfe3_u_k7c36bb4c", k_strata_kernel_evolution_recode_6acddfe3_u_k7c36bb4c__nm_init) }

fn k_strata_kernel_evolution_recode_6acddfe3_u_k9dbcf081__nm_init() -> Tstrata_types_Principal {
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u_k9dbcf081() -> Tstrata_types_Principal { __nm_konst(8986038589711083101u64, "k_strata_kernel_evolution_recode_6acddfe3_u_k9dbcf081", k_strata_kernel_evolution_recode_6acddfe3_u_k9dbcf081__nm_init) }

fn k_strata_kernel_evolution_recode_6acddfe3_u_kd217c4cb__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u_kd217c4cb() -> Arc<String> { __nm_konst(16365758927994133901u64, "k_strata_kernel_evolution_recode_6acddfe3_u_kd217c4cb", k_strata_kernel_evolution_recode_6acddfe3_u_kd217c4cb__nm_init) }

fn k_strata_kernel_evolution_recode_6acddfe3_u_kf280a12f__nm_init() -> Arc<String> {
return Arc::new(String::from("recode"));
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u_kf280a12f() -> Arc<String> { __nm_konst(18068423125909362705u64, "k_strata_kernel_evolution_recode_6acddfe3_u_kf280a12f", k_strata_kernel_evolution_recode_6acddfe3_u_kf280a12f__nm_init) }

pub fn k_strata_kernel_holds_condition_params_85a46f77_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_HoldTarget) -> Tstd_Set_284063f7 {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_4: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>);
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut r_12: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_13: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_17: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_20: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_0 = __f0;
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_13 = k_std_set_empty_f00da84b();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_086d788b_u(t_2, v_1, v_0);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_12 = k_std_set_empty_f00da84b();
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Arc<String> { k_strata_kernel_holds_condition_params_85a46f77_u_l_6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>) };
t_8 = Arc::new(Vec::<Arc<String>>::new());
t_9 = 0u64;
t_10 = (v_4.f_2.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.holds.condition_params");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(v_4.f_2[__nm_ix(t_9)].clone()); __nm_push("strata.kernel.holds.condition_params", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
r_12 = k_std_set_of_array_7ceb5b19_u(t_5, t_8);
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
r_20 = r_13;
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
v_14 = __f0;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_holds_condition_params_85a46f77_u_k4de9b6af();
r_20 = k_std_set_of_array_7ceb5b19_u(t_15, t_16);
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_holds_condition_params_85a46f77_u_k945b3c92();
r_20 = k_std_set_of_array_7ceb5b19_u(t_18, t_19);
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

fn k_strata_kernel_holds_condition_params_85a46f77_u_k4de9b6af__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("principal")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("team")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("role")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("action")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::new(String::from("invitation")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
return { let mut __t = t_5; let __v = Arc::new(String::from("address")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_holds_condition_params_85a46f77_u_k4de9b6af() -> Arc<Vec<Arc<String>>> { __nm_konst(4114159818685823482u64, "k_strata_kernel_holds_condition_params_85a46f77_u_k4de9b6af", k_strata_kernel_holds_condition_params_85a46f77_u_k4de9b6af__nm_init) }

fn k_strata_kernel_holds_condition_params_85a46f77_u_k945b3c92__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("setting")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("level")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("team")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
return { let mut __t = t_3; let __v = Arc::new(String::from("value")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_holds_condition_params_85a46f77_u_k945b3c92() -> Arc<Vec<Arc<String>>> { __nm_konst(11125581062398559997u64, "k_strata_kernel_holds_condition_params_85a46f77_u_k945b3c92", k_strata_kernel_holds_condition_params_85a46f77_u_k945b3c92__nm_init) }

pub fn k_strata_kernel_holds_condition_params_85a46f77_u_l_6(mut a0: Tstrata_types_TenantOperationInput) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_holds_problems_9f278cba_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Big = Big::default();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Tstd_Tuple2_01560dd5 = Tstd_Tuple2_01560dd5::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut x_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut r_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut r_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_41: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_42: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut v_43: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_44: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_45: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_46: u8 = 0u8;
let mut v_47: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_48: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut v_49: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_50: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_51: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_52: u8 = 0u8;
let mut r_53: u8 = 0u8;
let mut x_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut r_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_66: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut r_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_72: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_73: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: u8 = 0u8;
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Big = Big::default();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut r_87: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_88: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_89: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut x_90: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_91: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_92: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut x_93: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_94: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_95: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_96: Arc<String> = Arc::new(String::new());
let mut r_97: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_98: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_22.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ad3387a8::C0 => {
r_98 = a1;
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_limits_MAX_HOLD_RULES_12f9d6d0(0u8);
t_2 = k_std_map_size_859c9dce(v_0.clone());
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
t_4 = k_strata_kernel_holds_problems_9f278cba_u_k58979ada();
t_5 = k_std_map_size_859c9dce(v_0.clone());
t_6 = __nm_bdec(t_5);
t_7 = k_strata_kernel_holds_problems_9f278cba_u_ke69b8b79();
t_8 = k_strata_kernel_limits_MAX_HOLD_RULES_12f9d6d0(0u8);
t_9 = __nm_bdec(t_8);
t_10 = __nm_cat(t_7, &*{t_9});
t_11 = __nm_cat(t_6, &*{t_10});
t_12 = __nm_cat(t_4, &*{t_11});
r_13 = { let mut __t = a1; let __v = t_12; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_13 = a1;
}
x_14 = r_13;
t_15 = k_std_map_entries_2fe3e1f8(v_0);
t_16 = x_14;
t_18 = 0u64;
t_19 = (t_15.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.holds.problems");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_15[__nm_ix(t_18)].clone();
t_21 = k_strata_kernel_holds_problems_9f278cba_u_k1cf14b95();
t_22 = t_17.f_0.f_0.clone();
x_23 = __nm_cat(t_21, &*{t_22});
t_24 = t_17.f_1.f_0.clone();
t_25 = k_strata_types_HoldRuleId_eq_56e07f29_u(t_17.f_0, t_24);
t_26 = ((t_25) ^ (1u8));
if (t_26) != 0 {
t_27 = k_strata_kernel_holds_problems_9f278cba_u_kb1143289();
t_28 = t_17.f_1.f_0.clone();
t_29 = __nm_cat(t_27, &*{t_28.f_0});
t_30 = __nm_cat(x_23.clone(), &*{t_29});
r_31 = { let mut __t = t_16; let __v = t_30; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_31 = t_16;
}
x_32 = r_31;
t_33 = t_17.f_1.f_1.clone();
t_34 = k_std_str_trim_f3b21b62(t_33);
t_35 = __nm_bofu(((__nm_sblen(&*{t_34})) as u128));
t_36 = Big::S(0i64);
t_37 = __nm_beq(t_35, t_36);
if (t_37) != 0 {
t_38 = k_strata_kernel_holds_problems_9f278cba_u_ke61bdcaa();
t_39 = __nm_cat(x_23.clone(), &*{t_38});
r_40 = { let mut __t = x_32; let __v = t_39; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_40 = x_32;
}
x_41 = r_40;
t_42 = t_17.f_1.f_2.clone();
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_43 = __f0;
{ let __nm_s = a0.f_12.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_46 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_46 = k_std_map_has_62d58222_u(t_45, v_44, v_43);
}
_ => {
__nm_trap();
}
}
}
r_53 = r_46;
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
v_47 = __f0;
t_48 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_53 = k_std_map_has_17017063_u(t_48, a0.f_2.clone(), v_47);
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
v_49 = __f0;
t_50 = k_strata_kernel_settings_definition_4873b07d_u(a0.clone(), v_49);
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
r_52 = 0u8;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_51 = __f0;
r_52 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
t_55 = ((x_54) ^ (1u8));
if (t_55) != 0 {
t_56 = k_strata_kernel_holds_problems_9f278cba_u_k75864474();
t_57 = t_17.f_1.f_2.clone();
t_58 = k_strata_kernel_debug_types_HoldTarget_02a345d1(t_57);
t_59 = k_strata_kernel_holds_problems_9f278cba_u_ka2155b02();
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = __nm_cat(t_56, &*{t_60});
t_62 = __nm_cat(x_23.clone(), &*{t_61});
r_63 = { let mut __t = x_41; let __v = t_62; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_63 = x_41;
}
x_64 = r_63;
t_65 = t_17.f_1.f_4.clone();
t_66 = k_strata_kernel_holds_approver_problem_c6c0a820_u(a0.clone(), t_65.f_0);
{ let __nm_s = t_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_71 = x_64;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_67 = __f0;
t_68 = k_strata_kernel_holds_problems_9f278cba_u_kca4f3fb4();
t_69 = __nm_cat(t_68, &*{v_67});
t_70 = __nm_cat(x_23.clone(), &*{t_69});
r_71 = { let mut __t = x_64; let __v = t_70; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
t_73 = t_17.f_1.f_3.clone();
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_97 = x_72;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_74 = __f0;
x_75 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_74.clone());
t_76 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_77 = __nm_blt(t_76, x_75.clone());
if (t_77) != 0 {
t_78 = k_strata_kernel_holds_problems_9f278cba_u_k62b7c80c();
t_79 = __nm_bdec(x_75);
t_80 = k_strata_kernel_holds_problems_9f278cba_u_k3a7a6fa0();
t_81 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_82 = __nm_bdec(t_81);
t_83 = __nm_cat(t_80, &*{t_82});
t_84 = __nm_cat(t_79, &*{t_83});
t_85 = __nm_cat(t_78, &*{t_84});
t_86 = __nm_cat(x_23.clone(), &*{t_85});
r_87 = { let mut __t = x_72; let __v = t_86; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_87 = x_72;
}
x_88 = r_87;
t_89 = t_17.f_1.f_2;
x_90 = k_strata_kernel_holds_condition_params_85a46f77_u(a0.clone(), t_89);
t_91 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_92 = k_std_map_keys_ba6a3fde(a0.f_2.clone());
x_93 = k_std_set_of_array_d69bd383_u(t_91, t_92);
t_94 = k_std_map_empty_709d5aea();
x_95 = Tstrata_kernel_expr_TypeEnv { f_0: t_94, f_1: x_90, f_2: x_93, f_3: a0.f_1.clone() };
t_96 = k_strata_kernel_holds_problems_9f278cba_u_k90dbdc58();
r_97 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_88, x_23, t_96, v_74, x_95, 1u8);
}
_ => {
__nm_trap();
}
}
}
t_16 = r_97;
t_18 = (t_18).wrapping_add(1u64);
}
r_98 = t_16;
}
_ => {
__nm_trap();
}
}
}
return r_98;
}

fn k_strata_kernel_holds_problems_9f278cba_u_k1cf14b95__nm_init() -> Arc<String> {
return Arc::new(String::from("hold rule "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_k1cf14b95() -> Arc<String> { __nm_konst(782936047306947362u64, "k_strata_kernel_holds_problems_9f278cba_u_k1cf14b95", k_strata_kernel_holds_problems_9f278cba_u_k1cf14b95__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_k3a7a6fa0__nm_init() -> Arc<String> {
return Arc::new(String::from(" nodes, more than the maximum of "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_k3a7a6fa0() -> Arc<String> { __nm_konst(5586045515195269771u64, "k_strata_kernel_holds_problems_9f278cba_u_k3a7a6fa0", k_strata_kernel_holds_problems_9f278cba_u_k3a7a6fa0__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_k58979ada__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_k58979ada() -> Arc<String> { __nm_konst(1957286671176829839u64, "k_strata_kernel_holds_problems_9f278cba_u_k58979ada", k_strata_kernel_holds_problems_9f278cba_u_k58979ada__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_k62b7c80c__nm_init() -> Arc<String> {
return Arc::new(String::from(": its condition has "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_k62b7c80c() -> Arc<String> { __nm_konst(5973008396220073698u64, "k_strata_kernel_holds_problems_9f278cba_u_k62b7c80c", k_strata_kernel_holds_problems_9f278cba_u_k62b7c80c__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_k75864474__nm_init() -> Arc<String> {
return Arc::new(String::from(": its target "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_k75864474() -> Arc<String> { __nm_konst(13030839962002296045u64, "k_strata_kernel_holds_problems_9f278cba_u_k75864474", k_strata_kernel_holds_problems_9f278cba_u_k75864474__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_k90dbdc58__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_k90dbdc58() -> Arc<String> { __nm_konst(2748272383559491211u64, "k_strata_kernel_holds_problems_9f278cba_u_k90dbdc58", k_strata_kernel_holds_problems_9f278cba_u_k90dbdc58__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_ka2155b02__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not exist"));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_ka2155b02() -> Arc<String> { __nm_konst(1343901948060282074u64, "k_strata_kernel_holds_problems_9f278cba_u_ka2155b02", k_strata_kernel_holds_problems_9f278cba_u_ka2155b02__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_kb1143289__nm_init() -> Arc<String> {
return Arc::new(String::from(": the key is not the id "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_kb1143289() -> Arc<String> { __nm_konst(4961915724136871195u64, "k_strata_kernel_holds_problems_9f278cba_u_kb1143289", k_strata_kernel_holds_problems_9f278cba_u_kb1143289__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_kca4f3fb4__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_kca4f3fb4() -> Arc<String> { __nm_konst(755511169435938798u64, "k_strata_kernel_holds_problems_9f278cba_u_kca4f3fb4", k_strata_kernel_holds_problems_9f278cba_u_kca4f3fb4__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_ke61bdcaa__nm_init() -> Arc<String> {
return Arc::new(String::from(": a hold rule needs a label"));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_ke61bdcaa() -> Arc<String> { __nm_konst(17399172154880795250u64, "k_strata_kernel_holds_problems_9f278cba_u_ke61bdcaa", k_strata_kernel_holds_problems_9f278cba_u_ke61bdcaa__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_ke69b8b79__nm_init() -> Arc<String> {
return Arc::new(String::from(" hold rules is more than the maximum of "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_ke69b8b79() -> Arc<String> { __nm_konst(14360394278898101541u64, "k_strata_kernel_holds_problems_9f278cba_u_ke69b8b79", k_strata_kernel_holds_problems_9f278cba_u_ke69b8b79__nm_init) }

pub fn k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Big = Big::default();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Big = Big::default();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Big = Big::default();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut r_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut v_35: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_36: Big = Big::default();
let mut r_37: Big = Big::default();
let mut x_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Big = Big::default();
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut r_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_53: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_57: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_58: u8 = 0u8;
let mut t_59: u8 = 0u8;
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut r_65: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_67: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut v_68: Tstrata_types_LedgerExpiry = Tstrata_types_LedgerExpiry::__nm_zero();
let mut x_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: u8 = 0u8;
let mut t_72: Big = Big::default();
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: u8 = 0u8;
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Big = Big::default();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut r_88: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_89: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_90: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_91: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_92: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_93: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_94: u64 = 0u64;
let mut t_95: u64 = 0u64;
let mut t_97: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut r_105: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_106: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_107: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_109: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_110: u64 = 0u64;
let mut t_111: u64 = 0u64;
let mut r_113: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_15.clone();
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_113 = a1;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_limits_MAX_LEDGER_UNITS_15bb57fc(0u8);
t_2 = k_std_map_size_8631b0f4(v_0.f_0.clone());
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
t_4 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b();
t_5 = k_std_map_size_8631b0f4(v_0.f_0.clone());
t_6 = __nm_bdec(t_5);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kbd48bb48();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_limits_MAX_LEDGER_UNITS_15bb57fc(0u8);
t_11 = __nm_bdec(t_10);
t_12 = __nm_cat(t_9, &*{t_11});
r_13 = { let mut __t = a1; let __v = t_12; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_13 = a1;
}
x_14 = r_13;
t_15 = k_strata_kernel_limits_MAX_LEDGER_POOLS_d699db06(0u8);
t_16 = k_std_map_size_25989d45(v_0.f_1.clone());
t_17 = __nm_blt(t_15, t_16);
if (t_17) != 0 {
t_18 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b();
t_19 = k_std_map_size_25989d45(v_0.f_1.clone());
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_ke01a1b85();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_limits_MAX_LEDGER_POOLS_d699db06(0u8);
t_25 = __nm_bdec(t_24);
t_26 = __nm_cat(t_23, &*{t_25});
r_27 = { let mut __t = x_14; let __v = t_26; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_27 = x_14;
}
x_28 = r_27;
t_29 = Big::S(0i64);
t_30 = t_29;
t_32 = 0u64;
t_33 = (v_0.f_2.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.ledger.declaration_problems");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = v_0.f_2[__nm_ix(t_32)].clone();
{ let __nm_s = t_31.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_37 = t_30;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_35 = __f0;
t_36 = Big::S(1i64);
r_37 = __nm_badd(t_30, t_36);
}
_ => {
__nm_trap();
}
}
}
t_30 = r_37;
t_32 = (t_32).wrapping_add(1u64);
}
x_38 = t_30;
t_39 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_40 = __nm_blt(t_39, x_38.clone());
if (t_40) != 0 {
t_41 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b();
t_42 = __nm_bdec(x_38);
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kf68aa2eb();
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_47 = __nm_bdec(t_46);
t_48 = __nm_cat(t_45, &*{t_47});
r_49 = { let mut __t = x_28; let __v = t_48; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_49 = x_28;
}
x_50 = r_49;
t_51 = k_std_map_entries_3eabed40(v_0.f_0.clone());
t_52 = x_50;
t_54 = 0u64;
t_55 = (t_51.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.ledger.declaration_problems");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_51[__nm_ix(t_54)].clone();
t_57 = t_53.f_1.f_0.clone();
t_58 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_57, t_53.f_0.clone());
t_59 = ((t_58) ^ (1u8));
if (t_59) != 0 {
t_60 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k786eab8d();
t_61 = t_53.f_0.f_0.clone();
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364();
t_64 = __nm_cat(t_62, &*{t_63});
r_65 = { let mut __t = t_52; let __v = t_64; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_65 = t_52;
}
x_66 = r_65;
t_67 = t_53.f_1.f_2;
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28ed1865::C0 => {
r_89 = x_66;
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
v_68 = __f0;
x_69 = __nm_bofu(((v_68.f_1) as u128));
t_70 = Big::S(1i64);
t_71 = __nm_ble(t_70, x_69.clone());
t_72 = k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(0u8);
t_73 = __nm_ble(x_69.clone(), t_72);
t_74 = ((t_71) & (t_73));
t_75 = ((t_74) ^ (1u8));
if (t_75) != 0 {
t_76 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k786eab8d();
t_77 = t_53.f_0.f_0;
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k0f7a9a49();
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(0u8);
t_82 = __nm_bdec(t_81);
t_83 = __nm_cat(t_80, &*{t_82});
t_84 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k1b3bb775();
t_85 = __nm_cat(t_83, &*{t_84});
t_86 = __nm_bdec(x_69);
t_87 = __nm_cat(t_85, &*{t_86});
r_88 = { let mut __t = x_66; let __v = t_87; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_88 = x_66;
}
r_89 = r_88;
}
_ => {
__nm_trap();
}
}
}
t_52 = r_89;
t_54 = (t_54).wrapping_add(1u64);
}
x_90 = t_52;
t_91 = k_std_map_entries_e2bdb017(v_0.f_1.clone());
t_92 = x_90;
t_94 = 0u64;
t_95 = (t_91.len() as u64);
'l_L_96: loop {
__nm_tick("strata.kernel.ledger.declaration_problems");
if ((((t_94) >= (t_95)) as u8)) != 0 {
break 'l_L_96;
} else {
}
t_93 = t_91[__nm_ix(t_94)].clone();
t_97 = t_93.f_1.f_0.clone();
t_98 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(t_97, t_93.f_0.clone());
t_99 = ((t_98) ^ (1u8));
if (t_99) != 0 {
t_100 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k259a887f();
t_101 = t_93.f_0.f_0.clone();
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364();
t_104 = __nm_cat(t_102, &*{t_103});
r_105 = { let mut __t = t_92; let __v = t_104; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_105 = t_92;
}
x_106 = r_105;
t_92 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u(v_0.clone(), t_93.f_0, t_93.f_1, x_106);
t_94 = (t_94).wrapping_add(1u64);
}
x_107 = t_92;
t_108 = x_107;
t_110 = 0u64;
t_111 = (v_0.f_2.len() as u64);
'l_L_112: loop {
__nm_tick("strata.kernel.ledger.declaration_problems");
if ((((t_110) >= (t_111)) as u8)) != 0 {
break 'l_L_112;
} else {
}
t_109 = v_0.f_2[__nm_ix(t_110)].clone();
t_108 = k_strata_kernel_ledger_limit_problems_6737f82c_u(a0.clone(), t_109, t_108);
t_110 = (t_110).wrapping_add(1u64);
}
r_113 = t_108;
}
_ => {
__nm_trap();
}
}
}
return r_113;
}

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k0f7a9a49__nm_init() -> Arc<String> {
return Arc::new(String::from(": an expiry is one to "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k0f7a9a49() -> Arc<String> { __nm_konst(16900245817477328425u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k0f7a9a49", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k0f7a9a49__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k1b3bb775__nm_init() -> Arc<String> {
return Arc::new(String::from(" periods, not "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k1b3bb775() -> Arc<String> { __nm_konst(8149164710228854166u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k1b3bb775", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k1b3bb775__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k259a887f__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger pool "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k259a887f() -> Arc<String> { __nm_konst(5279314515157962954u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k259a887f", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k259a887f__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b() -> Arc<String> { __nm_konst(13320656840815991802u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k786eab8d__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger unit "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k786eab8d() -> Arc<String> { __nm_konst(6972936506779537642u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k786eab8d", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k786eab8d__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kbd48bb48__nm_init() -> Arc<String> {
return Arc::new(String::from(" ledger units is more than the maximum of "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kbd48bb48() -> Arc<String> { __nm_konst(5797882790190814507u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kbd48bb48", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kbd48bb48__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364__nm_init() -> Arc<String> {
return Arc::new(String::from(": declared under another name"));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364() -> Arc<String> { __nm_konst(48663421452667918u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_ke01a1b85__nm_init() -> Arc<String> {
return Arc::new(String::from(" ledger pools is more than the maximum of "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_ke01a1b85() -> Arc<String> { __nm_konst(6991683261668935142u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_ke01a1b85", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_ke01a1b85__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kf68aa2eb__nm_init() -> Arc<String> {
return Arc::new(String::from(" ledger account limits is more than the maximum of "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kf68aa2eb() -> Arc<String> { __nm_konst(15843165469499562689u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kf68aa2eb", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kf68aa2eb__nm_init) }

pub fn k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(mut a0: u8) -> Big {
return Big::S(36i64);
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u(mut a0: Tstrata_types_LedgerDeclarations, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerPoolDecl, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut r_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a2.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be921c6a::C0 => {
r_14 = a3;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_2 = k_std_map_has_b0354769_u(t_1, a0.f_1.clone(), v_0.clone());
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
t_4 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k6013da2a();
t_5 = __nm_cat(t_4, &*{a1.f_0});
t_6 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_kef039b6d();
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = __nm_cat(t_7, &*{v_0.f_0});
t_9 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k5ba496d7();
t_10 = __nm_cat(t_8, &*{t_9});
r_13 = { let mut __t = a3; let __v = t_10; __nm_push("strata.kernel.ledger.pool_parent_problems", &mut __t, __v); __t };
} else {
t_11 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k95b7fb18();
t_12 = { let mut __t = t_11; let __v = a1.clone(); __nm_push("strata.kernel.ledger.pool_parent_problems", &mut __t, __v); __t };
r_13 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u(a0.f_1, v_0.clone(), a1, v_0.clone(), t_12, a3);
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

fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k5ba496d7__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a declared pool"));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k5ba496d7() -> Arc<String> { __nm_konst(187767386131735906u64, "k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k5ba496d7", k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k5ba496d7__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k6013da2a__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger pool "));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k6013da2a() -> Arc<String> { __nm_konst(13023615876318843519u64, "k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k6013da2a", k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k6013da2a__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k95b7fb18__nm_init() -> Arc<Vec<Tstrata_types_LedgerPoolName>> {
return Arc::new(Vec::<Tstrata_types_LedgerPoolName>::new());
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k95b7fb18() -> Arc<Vec<Tstrata_types_LedgerPoolName>> { __nm_konst(15596318747089191485u64, "k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k95b7fb18", k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k95b7fb18__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_kef039b6d__nm_init() -> Arc<String> {
return Arc::new(String::from(": its parent "));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_kef039b6d() -> Arc<String> { __nm_konst(1908492133715818364u64, "k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_kef039b6d", k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_kef039b6d__nm_init) }

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u(mut a0: Tstd_Map_19741f96, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerPoolName, mut a3: Tstrata_types_LedgerPoolName, mut a4: Arc<Vec<Tstrata_types_LedgerPoolName>>, mut a5: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>);
let mut t_11: u8 = 0u8;
let mut x_12: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_13: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_14: Tstd_Option_3b4505b3 = Tstd_Option_3b4505b3::__nm_zero();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Big = Big::default();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Big = Big::default();
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_31: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Big = Big::default();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Big = Big::default();
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut r_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_48: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_51: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_52: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut tcp_a0: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut tcp_a1: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut tcp_a2: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut tcp_a3: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut tcp_a4: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut tcp_a5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.ledger.pool_parent_problems/loop0");
t_0 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(a3.clone(), a2.clone());
if (t_0) != 0 {
t_1 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795();
t_2 = __nm_cat(t_1, &*{a2.f_0});
t_3 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k99c7ff5f();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1.f_0});
t_6 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k6e1b8469();
t_7 = __nm_cat(t_5, &*{t_6});
r_52 = { let mut __t = a5; let __v = t_7; __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
} else {
t_10 = { let __c0 = a3.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> u8 { k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>) };
t_11 = k_std_array_any_30dea2ad_u(t_10, a4.clone());
if (t_11) != 0 {
r_51 = a5;
} else {
x_12 = { let mut __t = a4; let __v = a3.clone(); __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
t_13 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_14 = k_std_map_get_9b4ae5b4_u(t_13, a0.clone(), a3);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3b4505b3::C0 => {
t_15 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_16 = __nm_bofu((((x_12.len() as u64)) as u128));
t_17 = __nm_blt(t_15, t_16);
if (t_17) != 0 {
t_18 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795();
t_19 = __nm_cat(t_18, &*{a2.f_0});
t_20 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k382d4b1f();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = __nm_bofu(((({x_12}.len() as u64)) as u128));
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(t_21, &*{t_23});
t_25 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka6824089();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_28 = __nm_bdec(t_27);
t_29 = __nm_cat(t_26, &*{t_28});
r_30 = { let mut __t = a5; let __v = t_29; __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
} else {
r_30 = a5;
}
r_50 = r_30;
}
__nm_Tstd_Option_3b4505b3::C1(__f0) => {
v_31 = __f0;
{ let __nm_s = v_31.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be921c6a::C0 => {
t_32 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_33 = __nm_bofu((((x_12.len() as u64)) as u128));
t_34 = __nm_blt(t_32, t_33);
if (t_34) != 0 {
t_35 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795();
t_36 = __nm_cat(t_35, &*{a2.f_0});
t_37 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k382d4b1f();
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = __nm_bofu(((({x_12}.len() as u64)) as u128));
t_40 = __nm_bdec(t_39);
t_41 = __nm_cat(t_38, &*{t_40});
t_42 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka6824089();
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_45 = __nm_bdec(t_44);
t_46 = __nm_cat(t_43, &*{t_45});
r_47 = { let mut __t = a5; let __v = t_46; __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
} else {
r_47 = a5;
}
r_49 = r_47;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_48 = __f0;
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_48;
tcp_a4 = x_12;
tcp_a5 = a5;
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
r_50 = r_49;
}
_ => {
__nm_trap();
}
}
}
r_51 = r_50;
}
r_52 = r_51;
}
return r_52;
}
}

fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k382d4b1f__nm_init() -> Arc<String> {
return Arc::new(String::from(": account-depth: "));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k382d4b1f() -> Arc<String> { __nm_konst(17669917651373381970u64, "k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k382d4b1f", k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k382d4b1f__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k6e1b8469__nm_init() -> Arc<String> {
return Arc::new(String::from(" would make the pool its own ancestor"));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k6e1b8469() -> Arc<String> { __nm_konst(12488558340515777713u64, "k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k6e1b8469", k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k6e1b8469__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k99c7ff5f__nm_init() -> Arc<String> {
return Arc::new(String::from(": account-cycle: the parent "));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k99c7ff5f() -> Arc<String> { __nm_konst(9774872016907620168u64, "k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k99c7ff5f", k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k99c7ff5f__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger pool "));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795() -> Arc<String> { __nm_konst(3256754770600341588u64, "k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795", k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka6824089__nm_init() -> Arc<String> {
return Arc::new(String::from(" pools in a chain of parents is more than the maximum of "));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka6824089() -> Arc<String> { __nm_konst(10592252732662774496u64, "k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka6824089", k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka6824089__nm_init) }

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_l_8(mut cp_9: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerPoolName) -> u8 {
return k_strata_types_LedgerPoolName_eq_c1f66e0f_u(a0, cp_9);
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut x_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_17: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut v_21: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_22: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_37: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut v_41: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut v_42: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_43: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_44: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut v_53: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut r_70: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_72: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_74: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_75: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_77: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_79: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_80: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut v_86: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_87: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_88: u8 = 0u8;
let mut t_89: u8 = 0u8;
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut r_95: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_96: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_97: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_98: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_99: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_100: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_101: u8 = 0u8;
let mut t_102: u8 = 0u8;
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut r_108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_109: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut v_112: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_113: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_114: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_std_map_values_0e7cc881(a0.f_1.clone());
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.object_meta.problems");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = t_2.f_0.f_0.clone();
t_7 = k_strata_kernel_object_meta_problems_6349296e_u_k9dd5ba46();
x_8 = __nm_cat(t_6, &*{t_7});
{ let __nm_s = t_2.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_33 = t_1;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_9 = __f0.clone();
t_10 = (((v_9.f_0) == (0u32)) as u8);
if (t_10) != 0 {
t_11 = k_strata_kernel_object_meta_problems_6349296e_u_k0ee0d3c0();
t_12 = __nm_cat(x_8.clone(), &*{t_11});
r_13 = { let mut __t = t_1; let __v = t_12; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_13 = t_1;
}
x_14 = r_13;
{ let __nm_s = v_9.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_RetentionStart::C0 => {
r_32 = x_14;
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_32 = x_14;
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_15 = __f0;
t_16 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_17 = k_std_map_get_57f6cd71_u(t_16, t_2.f_2.clone(), v_15.clone());
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_18 = k_strata_kernel_object_meta_problems_6349296e_u_kfd47586d();
t_19 = __nm_cat(x_8.clone(), &*{t_18});
t_20 = __nm_cat(t_19, &*{v_15.f_0});
r_31 = { let mut __t = x_14; let __v = t_20; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_21 = __f0;
t_22 = k_strata_kernel_object_meta_problems_6349296e_u_k6f96d180();
t_23 = k_strata_types_FieldType_eq_ed28b960_u(v_21.f_2, t_22);
t_24 = ((t_23) ^ (1u8));
if (t_24) != 0 {
t_25 = k_strata_kernel_object_meta_problems_6349296e_u_k209dfb2f();
t_26 = __nm_cat(x_8.clone(), &*{t_25});
t_27 = __nm_cat(t_26, &*{v_15.f_0});
t_28 = k_strata_kernel_object_meta_problems_6349296e_u_kd0fd3d6c();
t_29 = __nm_cat(t_27, &*{t_28});
r_30 = { let mut __t = x_14; let __v = t_29; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_30 = x_14;
}
r_31 = r_30;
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
x_34 = r_33;
t_35 = k_std_map_values_e3472a93(t_2.f_2.clone());
t_36 = x_34;
t_38 = 0u64;
t_39 = (t_35.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.object_meta.problems");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_35[__nm_ix(t_38)].clone();
{ let __nm_s = t_37.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_73 = t_36;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_41 = __f0;
{ let __nm_s = v_41.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_72 = t_36;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_42 = __f0;
t_43 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_57f6cd71_u(t_43, t_2.f_2.clone(), v_42.clone());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_45 = t_2.f_0.f_0.clone();
t_46 = k_strata_kernel_object_meta_problems_6349296e_u_k82d727f0();
t_47 = __nm_cat(t_45, &*{t_46});
t_48 = t_37.f_0.f_0;
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = k_strata_kernel_object_meta_problems_6349296e_u_k2b4ed7be();
t_51 = __nm_cat(t_49, &*{t_50});
t_52 = __nm_cat(t_51, &*{v_42.f_0});
r_71 = { let mut __t = t_36; let __v = t_52; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_53 = __f0;
t_54 = k_strata_kernel_object_meta_subject_holds__18503fb4(v_53.f_2.clone());
t_55 = ((t_54) ^ (1u8));
if (t_55) != 0 {
t_56 = t_2.f_0.f_0.clone();
t_57 = k_strata_kernel_object_meta_problems_6349296e_u_k82d727f0();
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = t_37.f_0.f_0;
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = k_strata_kernel_object_meta_problems_6349296e_u_k6e2d20f0();
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_62, &*{v_42.f_0});
t_64 = k_strata_kernel_object_meta_problems_6349296e_u_ke9342d26();
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = k_strata_kernel_types_FieldType_name_f8696b0f(v_53.f_2);
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = k_strata_kernel_object_meta_problems_6349296e_u_k73475f1b();
t_69 = __nm_cat(t_67, &*{t_68});
r_70 = { let mut __t = t_36; let __v = t_69; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_70 = t_36;
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
r_72 = r_71;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
}
_ => {
__nm_trap();
}
}
}
t_36 = r_73;
t_38 = (t_38).wrapping_add(1u64);
}
x_74 = t_36;
{ let __nm_s = t_2.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_76 = x_74;
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_75 = __f0.clone();
r_76 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u(a0.clone(), t_2.clone(), v_75, x_74);
}
_ => {
__nm_trap();
}
}
}
x_77 = r_76;
{ let __nm_s = t_2.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_97 = x_77;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_78 = __f0.clone();
t_79 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_80 = k_std_map_get_57f6cd71_u(t_79, t_2.f_2.clone(), v_78.clone());
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_81 = k_strata_kernel_object_meta_problems_6349296e_u_k17360e82();
t_82 = __nm_cat(x_8.clone(), &*{t_81});
t_83 = __nm_cat(t_82, &*{v_78.f_0});
t_84 = k_strata_kernel_object_meta_problems_6349296e_u_k5eb30b0d();
t_85 = __nm_cat(t_83, &*{t_84});
r_96 = { let mut __t = x_77; let __v = t_85; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_86 = __f0;
t_87 = k_strata_kernel_object_meta_problems_6349296e_u_k8f889cd7();
t_88 = k_strata_types_FieldType_eq_ed28b960_u(v_86.f_2, t_87);
t_89 = ((t_88) ^ (1u8));
if (t_89) != 0 {
t_90 = k_strata_kernel_object_meta_problems_6349296e_u_k17360e82();
t_91 = __nm_cat(x_8.clone(), &*{t_90});
t_92 = __nm_cat(t_91, &*{v_78.f_0});
t_93 = k_strata_kernel_object_meta_problems_6349296e_u_ke07f6d98();
t_94 = __nm_cat(t_92, &*{t_93});
r_95 = { let mut __t = x_77; let __v = t_94; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_95 = x_77;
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
x_98 = r_97;
{ let __nm_s = t_2.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_114 = x_98;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_99 = __f0;
t_100 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_101 = k_std_map_has_e02d1ba1_u(t_100, t_2.f_2, v_99.clone());
t_102 = ((t_101) ^ (1u8));
if (t_102) != 0 {
t_103 = k_strata_kernel_object_meta_problems_6349296e_u_k57d8b999();
t_104 = __nm_cat(x_8.clone(), &*{t_103});
t_105 = __nm_cat(t_104, &*{v_99.f_0});
t_106 = k_strata_kernel_object_meta_problems_6349296e_u_k5eb30b0d();
t_107 = __nm_cat(t_105, &*{t_106});
r_108 = { let mut __t = x_98; let __v = t_107; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_108 = x_98;
}
x_109 = r_108;
{ let __nm_s = t_2.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
t_110 = k_strata_kernel_object_meta_problems_6349296e_u_kaa47832d();
t_111 = __nm_cat(x_8, &*{t_110});
r_113 = { let mut __t = x_109; let __v = t_111; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_112 = __f0;
r_113 = x_109;
}
_ => {
__nm_trap();
}
}
}
r_114 = r_113;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_114;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_object_meta_problems_6349296e_u_k0ee0d3c0__nm_init() -> Arc<String> {
return Arc::new(String::from("retention is at least one day"));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k0ee0d3c0() -> Arc<String> { __nm_konst(1454950408536897321u64, "k_strata_kernel_object_meta_problems_6349296e_u_k0ee0d3c0", k_strata_kernel_object_meta_problems_6349296e_u_k0ee0d3c0__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k17360e82__nm_init() -> Arc<String> {
return Arc::new(String::from("language field "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k17360e82() -> Arc<String> { __nm_konst(493483977061169071u64, "k_strata_kernel_object_meta_problems_6349296e_u_k17360e82", k_strata_kernel_object_meta_problems_6349296e_u_k17360e82__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k209dfb2f__nm_init() -> Arc<String> {
return Arc::new(String::from("retention counts from "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k209dfb2f() -> Arc<String> { __nm_konst(11195036324522972692u64, "k_strata_kernel_object_meta_problems_6349296e_u_k209dfb2f", k_strata_kernel_object_meta_problems_6349296e_u_k209dfb2f__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k2b4ed7be__nm_init() -> Arc<String> {
return Arc::new(String::from(": the subject of its personal data is unknown field "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k2b4ed7be() -> Arc<String> { __nm_konst(15380523605692825763u64, "k_strata_kernel_object_meta_problems_6349296e_u_k2b4ed7be", k_strata_kernel_object_meta_problems_6349296e_u_k2b4ed7be__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k57d8b999__nm_init() -> Arc<String> {
return Arc::new(String::from("translation group "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k57d8b999() -> Arc<String> { __nm_konst(7591787527139839428u64, "k_strata_kernel_object_meta_problems_6349296e_u_k57d8b999", k_strata_kernel_object_meta_problems_6349296e_u_k57d8b999__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k5eb30b0d__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a field"));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k5eb30b0d() -> Arc<String> { __nm_konst(16065666796700946398u64, "k_strata_kernel_object_meta_problems_6349296e_u_k5eb30b0d", k_strata_kernel_object_meta_problems_6349296e_u_k5eb30b0d__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k6e2d20f0__nm_init() -> Arc<String> {
return Arc::new(String::from(": the subject of its personal data is field "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k6e2d20f0() -> Arc<String> { __nm_konst(7759545072263441735u64, "k_strata_kernel_object_meta_problems_6349296e_u_k6e2d20f0", k_strata_kernel_object_meta_problems_6349296e_u_k6e2d20f0__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k6f96d180__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C3) };
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k6f96d180() -> Tstrata_types_FieldType { __nm_konst(15854547254431014470u64, "k_strata_kernel_object_meta_problems_6349296e_u_k6f96d180", k_strata_kernel_object_meta_problems_6349296e_u_k6f96d180__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k73475f1b__nm_init() -> Arc<String> {
return Arc::new(String::from("; a subject field holds a principal id held as text (or a list of text)"));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k73475f1b() -> Arc<String> { __nm_konst(10303402412341928512u64, "k_strata_kernel_object_meta_problems_6349296e_u_k73475f1b", k_strata_kernel_object_meta_problems_6349296e_u_k73475f1b__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k82d727f0__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k82d727f0() -> Arc<String> { __nm_konst(11100172779567305909u64, "k_strata_kernel_object_meta_problems_6349296e_u_k82d727f0", k_strata_kernel_object_meta_problems_6349296e_u_k82d727f0__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k8f889cd7__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C7) };
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k8f889cd7() -> Tstrata_types_FieldType { __nm_konst(2424499515638756575u64, "k_strata_kernel_object_meta_problems_6349296e_u_k8f889cd7", k_strata_kernel_object_meta_problems_6349296e_u_k8f889cd7__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k9dd5ba46__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k9dd5ba46() -> Arc<String> { __nm_konst(13488547894930973029u64, "k_strata_kernel_object_meta_problems_6349296e_u_k9dd5ba46", k_strata_kernel_object_meta_problems_6349296e_u_k9dd5ba46__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_kaa47832d__nm_init() -> Arc<String> {
return Arc::new(String::from("a translation group needs a language field"));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_kaa47832d() -> Arc<String> { __nm_konst(1769851336715617607u64, "k_strata_kernel_object_meta_problems_6349296e_u_kaa47832d", k_strata_kernel_object_meta_problems_6349296e_u_kaa47832d__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_kd0fd3d6c__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a timestamp"));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_kd0fd3d6c() -> Arc<String> { __nm_konst(17737729009069033978u64, "k_strata_kernel_object_meta_problems_6349296e_u_kd0fd3d6c", k_strata_kernel_object_meta_problems_6349296e_u_kd0fd3d6c__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_ke07f6d98__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not have the language type"));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_ke07f6d98() -> Arc<String> { __nm_konst(8422992861119597585u64, "k_strata_kernel_object_meta_problems_6349296e_u_ke07f6d98", k_strata_kernel_object_meta_problems_6349296e_u_ke07f6d98__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_ke9342d26__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is a "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_ke9342d26() -> Arc<String> { __nm_konst(13132216075547842842u64, "k_strata_kernel_object_meta_problems_6349296e_u_ke9342d26", k_strata_kernel_object_meta_problems_6349296e_u_ke9342d26__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_kfd47586d__nm_init() -> Arc<String> {
return Arc::new(String::from("retention counts from unknown field "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_kfd47586d() -> Arc<String> { __nm_konst(7961464925223808361u64, "k_strata_kernel_object_meta_problems_6349296e_u_kfd47586d", k_strata_kernel_object_meta_problems_6349296e_u_kfd47586d__nm_init) }

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_PublicationDef, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut x_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut x_2: Arc<String> = Arc::new(String::new());
let mut x_3: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_5: Arc<String> = Arc::new(String::new());
let mut x_6: Arc<String> = Arc::new(String::new());
let mut x_7: Arc<String> = Arc::new(String::new());
let mut x_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_10: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_11: Tstd_Option_95a49c0d = Tstd_Option_95a49c0d::__nm_zero();
let mut x_12: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_13: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut x_14: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_16: u8 = 0u8;
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut r_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_23: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_25: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut t_26: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut t_27: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut r_34: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut v_35: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut r_36: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut x_37: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut v_44: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut x_45: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_46: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_47: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_50: u8 = 0u8;
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut r_57: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_58: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_60: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_63: u8 = 0u8;
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut r_70: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_72: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_76: u8 = 0u8;
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut r_83: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_84: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_85: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_88: u8 = 0u8;
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut r_95: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_96: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_97: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_100: u8 = 0u8;
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut r_107: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_109: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_110: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_111: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_112: Arc<String> = Arc::new(String::new());
let mut r_113: u8 = 0u8;
let mut v_114: Arc<String> = Arc::new(String::new());
let mut r_115: u8 = 0u8;
let mut t_116: u8 = 0u8;
let mut t_117: u8 = 0u8;
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut r_120: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_122: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_123: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_124: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut v_130: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_131: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_132: u8 = 0u8;
let mut t_133: u8 = 0u8;
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut r_139: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_140: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_141: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_142: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_143: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_144: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_145: u8 = 0u8;
let mut v_146: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_147: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_148: u8 = 0u8;
let mut t_149: u8 = 0u8;
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut r_153: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_154: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_155: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_156: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_157: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_158: u8 = 0u8;
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut r_164: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_165: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_166: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
x_0 = a1.f_0;
t_1 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k77514a3e();
x_2 = __nm_cat(x_0.f_0.clone(), &*{t_1});
x_3 = a1.f_2;
x_4 = a2.f_0;
x_5 = a2.f_1;
x_6 = a2.f_2;
x_7 = a2.f_3;
x_8 = a2.f_4;
x_9 = a2.f_5;
x_10 = a2.f_6;
x_11 = a2.f_7;
x_12 = a2.f_8;
x_13 = a0.f_7;
x_14 = a0.f_11;
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_16 = k_std_map_has_e02d1ba1_u(t_15, x_3.clone(), x_4.clone());
if (t_16) != 0 {
r_22 = a3;
} else {
t_17 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k8a099eb7();
t_18 = __nm_cat(x_2.clone(), &*{t_17});
t_19 = __nm_cat(t_18, &*{x_4.f_0.clone()});
t_20 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5();
t_21 = __nm_cat(t_19, &*{t_20});
r_22 = { let mut __t = a3; let __v = t_21; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
x_23 = r_22;
t_24 = k_std_map_values_c92b1204(x_13.clone());
t_25 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k3375f135();
t_26 = t_25;
t_28 = 0u64;
t_29 = (t_24.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.object_meta.publication_problems");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_24[__nm_ix(t_28)].clone();
{ let __nm_s = t_26.clone();
match &*__nm_s.v {
__nm_Tstd_Option_357aef69::C0 => {
t_31 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_27.f_1.clone(), x_0.clone());
t_32 = k_strata_types_FieldId_eq_929a38f5_u(t_27.f_2.clone(), x_4.clone());
t_33 = ((t_31) & (t_32));
if (t_33) != 0 {
r_34 = Tstd_Option_357aef69 { v: Arc::new(__nm_Tstd_Option_357aef69::C1(t_27)) };
} else {
r_34 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k3375f135();
}
r_36 = r_34;
}
__nm_Tstd_Option_357aef69::C1(__f0) => {
v_35 = __f0.clone();
r_36 = t_26;
}
_ => {
__nm_trap();
}
}
}
t_26 = r_36;
t_28 = (t_28).wrapping_add(1u64);
}
x_37 = t_26;
{ let __nm_s = x_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_357aef69::C0 => {
t_38 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke2131978();
t_39 = __nm_cat(x_2.clone(), &*{t_38});
t_40 = __nm_cat(t_39, &*{x_0.f_0});
t_41 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k6a8de0a2();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = __nm_cat(t_42, &*{x_4.f_0});
r_110 = { let mut __t = x_23; let __v = t_43; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_357aef69::C1(__f0) => {
v_44 = __f0;
x_45 = k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(v_44.clone());
x_46 = v_44.f_0;
t_47 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_5)) };
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_58 = x_23;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_48 = __f0;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_std_set_has_d3ea80de_u(t_49, x_45.clone(), v_48.clone());
if (t_50) != 0 {
r_57 = x_23;
} else {
t_51 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff();
t_52 = __nm_cat(x_2.clone(), &*{t_51});
t_53 = __nm_cat(t_52, &*{v_48});
t_54 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a();
t_55 = __nm_cat(t_53, &*{t_54});
t_56 = __nm_cat(t_55, &*{x_46.f_0.clone()});
r_57 = { let mut __t = x_23; let __v = t_56; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_71 = x_59;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_61 = __f0;
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = k_std_set_has_d3ea80de_u(t_62, x_45.clone(), v_61.clone());
if (t_63) != 0 {
r_70 = x_59;
} else {
t_64 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff();
t_65 = __nm_cat(x_2.clone(), &*{t_64});
t_66 = __nm_cat(t_65, &*{v_61});
t_67 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a();
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = __nm_cat(t_68, &*{x_46.f_0.clone()});
r_70 = { let mut __t = x_59; let __v = t_69; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
t_73 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_84 = x_72;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_74 = __f0;
t_75 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_76 = k_std_set_has_d3ea80de_u(t_75, x_45.clone(), v_74.clone());
if (t_76) != 0 {
r_83 = x_72;
} else {
t_77 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff();
t_78 = __nm_cat(x_2.clone(), &*{t_77});
t_79 = __nm_cat(t_78, &*{v_74});
t_80 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a();
t_81 = __nm_cat(t_79, &*{t_80});
t_82 = __nm_cat(t_81, &*{x_46.f_0.clone()});
r_83 = { let mut __t = x_72; let __v = t_82; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_84 = r_83;
}
_ => {
__nm_trap();
}
}
}
x_85 = r_84;
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_96 = x_85;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_86 = __f0.clone();
t_87 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_88 = k_std_set_has_d3ea80de_u(t_87, x_45.clone(), v_86.clone());
if (t_88) != 0 {
r_95 = x_85;
} else {
t_89 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff();
t_90 = __nm_cat(x_2.clone(), &*{t_89});
t_91 = __nm_cat(t_90, &*{v_86});
t_92 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = __nm_cat(t_93, &*{x_46.f_0.clone()});
r_95 = { let mut __t = x_85; let __v = t_94; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_96 = r_95;
}
_ => {
__nm_trap();
}
}
}
x_97 = r_96;
{ let __nm_s = x_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_108 = x_97;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_98 = __f0.clone();
t_99 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_100 = k_std_set_has_d3ea80de_u(t_99, x_45, v_98.clone());
if (t_100) != 0 {
r_107 = x_97;
} else {
t_101 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff();
t_102 = __nm_cat(x_2.clone(), &*{t_101});
t_103 = __nm_cat(t_102, &*{v_98});
t_104 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a();
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = __nm_cat(t_105, &*{x_46.f_0});
r_107 = { let mut __t = x_97; let __v = t_106; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_108 = r_107;
}
_ => {
__nm_trap();
}
}
}
x_109 = r_108;
r_110 = x_109;
}
_ => {
__nm_trap();
}
}
}
x_111 = r_110;
{ let __nm_s = x_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_113 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_112 = __f0;
r_113 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_115 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_114 = __f0;
r_115 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_116 = (((r_113) == (r_115)) as u8);
t_117 = ((t_116) ^ (1u8));
if (t_117) != 0 {
t_118 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k61cf5da1();
t_119 = __nm_cat(x_2.clone(), &*{t_118});
r_120 = { let mut __t = x_111; let __v = t_119; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
} else {
r_120 = x_111;
}
x_121 = r_120;
{ let __nm_s = x_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_141 = x_121;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_122 = __f0;
t_123 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_124 = k_std_map_get_57f6cd71_u(t_123, x_3.clone(), v_122.clone());
{ let __nm_s = x_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_125 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745();
t_126 = __nm_cat(x_2.clone(), &*{t_125});
t_127 = __nm_cat(t_126, &*{v_122.f_0});
t_128 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5();
t_129 = __nm_cat(t_127, &*{t_128});
r_140 = { let mut __t = x_121; let __v = t_129; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_130 = __f0;
t_131 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k45fcad17();
t_132 = k_strata_types_FieldType_eq_ed28b960_u(v_130.f_2, t_131);
t_133 = ((t_132) ^ (1u8));
if (t_133) != 0 {
t_134 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745();
t_135 = __nm_cat(x_2.clone(), &*{t_134});
t_136 = __nm_cat(t_135, &*{v_122.f_0});
t_137 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k1039527f();
t_138 = __nm_cat(t_136, &*{t_137});
r_139 = { let mut __t = x_121; let __v = t_138; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
} else {
r_139 = x_121;
}
r_140 = r_139;
}
_ => {
__nm_trap();
}
}
}
r_141 = r_140;
}
_ => {
__nm_trap();
}
}
}
x_142 = r_141;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_95a49c0d::C0 => {
r_154 = x_142;
}
__nm_Tstd_Option_95a49c0d::C1(__f0) => {
v_143 = __f0;
t_144 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_145 = k_std_map_has_7cb01060_u(t_144, x_13, v_143.clone());
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_148 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_146 = __f0;
t_147 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_148 = k_std_map_has_c4ce051a_u(t_147, v_146, v_143.clone());
}
_ => {
__nm_trap();
}
}
}
t_149 = ((t_145) | (r_148));
if (t_149) != 0 {
r_153 = x_142;
} else {
t_150 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k484e6486();
t_151 = __nm_cat(x_2.clone(), &*{t_150});
t_152 = __nm_cat(t_151, &*{v_143.f_0});
r_153 = { let mut __t = x_142; let __v = t_152; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_154 = r_153;
}
_ => {
__nm_trap();
}
}
}
x_155 = r_154;
{ let __nm_s = x_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_165 = x_155;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_156 = __f0;
t_157 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_158 = k_std_map_has_e02d1ba1_u(t_157, x_3, v_156.clone());
if (t_158) != 0 {
r_164 = x_155;
} else {
t_159 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke22107c8();
t_160 = __nm_cat(x_2, &*{t_159});
t_161 = __nm_cat(t_160, &*{v_156.f_0});
t_162 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5();
t_163 = __nm_cat(t_161, &*{t_162});
r_164 = { let mut __t = x_155; let __v = t_163; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_165 = r_164;
}
_ => {
__nm_trap();
}
}
}
x_166 = r_165;
return x_166;
}

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k1039527f__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a timestamp"));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k1039527f() -> Arc<String> { __nm_konst(1336984466804656132u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k1039527f", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k1039527f__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745__nm_init() -> Arc<String> {
return Arc::new(String::from(": time field "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745() -> Arc<String> { __nm_konst(5308282550730550987u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k3375f135__nm_init() -> Tstd_Option_357aef69 {
return Tstd_Option_357aef69 { v: Arc::new(__nm_Tstd_Option_357aef69::C0) };
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k3375f135() -> Tstd_Option_357aef69 { __nm_konst(11685333477780871489u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k3375f135", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k3375f135__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k45fcad17__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C3) };
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k45fcad17() -> Tstrata_types_FieldType { __nm_konst(15023582005057335657u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k45fcad17", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k45fcad17__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k484e6486__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown review workflow "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k484e6486() -> Arc<String> { __nm_konst(15930238445040814125u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k484e6486", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k484e6486__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a field"));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5() -> Arc<String> { __nm_konst(7361817837446821212u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k61cf5da1__nm_init() -> Arc<String> {
return Arc::new(String::from(": in-review and approved are declared together, or not at all"));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k61cf5da1() -> Arc<String> { __nm_konst(5350512373981269434u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k61cf5da1", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k61cf5da1__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k6a8de0a2__nm_init() -> Arc<String> {
return Arc::new(String::from(" runs on the state field "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k6a8de0a2() -> Arc<String> { __nm_konst(375178887715735763u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k6a8de0a2", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k6a8de0a2__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k77514a3e__nm_init() -> Arc<String> {
return Arc::new(String::from(": publication"));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k77514a3e() -> Arc<String> { __nm_konst(3272752148701466579u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k77514a3e", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k77514a3e__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k8a099eb7__nm_init() -> Arc<String> {
return Arc::new(String::from(": state field "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k8a099eb7() -> Arc<String> { __nm_konst(12779404549623260479u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k8a099eb7", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k8a099eb7__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a state of the workflow "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a() -> Arc<String> { __nm_konst(9765438037445878477u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke2131978__nm_init() -> Arc<String> {
return Arc::new(String::from(": no workflow of "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke2131978() -> Arc<String> { __nm_konst(17285639360109358655u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke2131978", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke2131978__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke22107c8__nm_init() -> Arc<String> {
return Arc::new(String::from(": review run field "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke22107c8() -> Arc<String> { __nm_konst(12112565100443438072u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke22107c8", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke22107c8__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff() -> Arc<String> { __nm_konst(11197110088769328184u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff__nm_init) }

pub fn k_strata_kernel_object_meta_subject_holds__18503fb4(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_7: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_9: u8 = 0u8;
let mut v_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_9 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_5 = __f0;
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_9 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_9;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_read_visible_a84b410e_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp) -> u8 {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_3: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_4: Tstd_Tuple2_2c640bef = Tstd_Tuple2_2c640bef::__nm_zero();
t_0 = k_strata_kernel_read_visible_a84b410e_u_kc616baa0();
t_1 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.f_1.clone())) };
t_2 = k_strata_kernel_rules_Subject_stored_2b30de6e(a2);
t_3 = k_strata_kernel_read_visible_a84b410e_u_kd68a9371();
t_4 = k_strata_kernel_rules_authorize_6067ffab_u(a0.clone(), a0.f_5.clone(), a1, a3, t_0, t_1, t_2, t_3);
return t_4.f_0;
}

fn k_strata_kernel_read_visible_a84b410e_u_kc616baa0__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_read_visible_a84b410e_u_kc616baa0() -> Tstrata_types_Action { __nm_konst(15150878626281045990u64, "k_strata_kernel_read_visible_a84b410e_u_kc616baa0", k_strata_kernel_read_visible_a84b410e_u_kc616baa0__nm_init) }

fn k_strata_kernel_read_visible_a84b410e_u_kd68a9371__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_kernel_read_visible_a84b410e_u_kd68a9371() -> Tstd_Option_af2ab5ca { __nm_konst(10640191877907364036u64, "k_strata_kernel_read_visible_a84b410e_u_kd68a9371", k_strata_kernel_read_visible_a84b410e_u_kd68a9371__nm_init) }

pub fn k_strata_kernel_rewrite_carry_fields_53719a60_u(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Map_53439446, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_8ff63fca {
let mut t_0: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut t_1: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_16: u8 = 0u8;
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_23: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_26: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_27: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_28: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_29: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_30: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_31: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_32: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_33: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_34: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_35: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_36: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_37: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_38: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_39: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_43: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_44: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_45: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_46: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_47: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_48: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_49: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_50: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_51: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_65: u8 = 0u8;
let mut v_66: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_67: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_68: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_69: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_70: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_71: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_72: Arc<String> = Arc::new(String::new());
let mut v_73: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_74: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_82: u8 = 0u8;
let mut t_83: u8 = 0u8;
let mut t_84: u8 = 0u8;
let mut t_85: u8 = 0u8;
let mut t_86: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_87: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_88: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_89: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_90: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_91: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_92: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_93: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_94: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_101: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_105: u8 = 0u8;
let mut t_106: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_107: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_108: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_109: u8 = 0u8;
let mut t_110: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_111: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_112: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_113: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut r_123: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_124: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_125: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_126: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_127: Arc<String> = Arc::new(String::new());
let mut v_128: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_129: Arc<String> = Arc::new(String::new());
let mut v_130: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_131: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_132: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_133: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_134: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_135: Arc<String> = Arc::new(String::new());
let mut r_136: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
t_0 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(a2)) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.rewrite.carry_fields");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ff63fca::C0(__f0) => {
v_6 = __f0;
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_7 = __f0;
v_8 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_9 = __f0;
v_10 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
v_14 = __f3;
v_15 = __f4;
v_16 = __f5;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_23 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_26 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_27 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_28 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_29 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_30 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_31 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_32 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_33 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_34 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_35 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_36 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_37 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_38 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_39 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_40 = __f0;
v_41 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_42 = __f0;
v_43 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_44 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_45 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_46 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_47 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_48 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_49 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_50 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_51 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_54 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_57 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_58 = __f0;
v_59 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_60 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_61 = __f0;
v_62 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_63 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_64 = __f0;
v_65 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_66 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_67 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_68 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_69 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_70 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_71 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_72 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_73 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_74 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_75 = __f0;
v_76 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_77 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_78 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_79 = __f0;
v_80 = __f1;
v_81 = __f2;
t_82 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_79, a1.clone());
t_83 = k_strata_types_FieldId_eq_929a38f5_u(v_80.clone(), v_81.clone());
t_84 = ((t_83) ^ (1u8));
t_85 = ((t_82) & (t_84));
if (t_85) != 0 {
t_86 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_87 = k_std_map_get_3d9cea3a_u(t_86, v_6.clone(), v_80.clone());
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_93 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_88 = __f0;
t_89 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_90 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_91 = k_std_map_remove_2e3a8cee_u(t_90, v_6, v_80);
t_92 = k_std_map_insert_a112722b_u(t_89, t_91, v_81, v_88);
r_93 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(t_92)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_93;
} else {
r_94 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
r_134 = r_94;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_95 = __f0;
v_96 = __f1;
v_97 = __f2;
v_98 = __f3;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_99 = __f0;
v_100 = __f1;
v_101 = __f2;
v_102 = __f3;
v_103 = __f4;
v_104 = __f5;
t_105 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_99, a1.clone());
if (t_105) != 0 {
t_106 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_107 = k_std_map_get_3d9cea3a_u(t_106, v_6.clone(), v_100.clone());
{ let __nm_s = t_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_125 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_108 = __f0;
t_109 = k_strata_kernel_types_Value_is_null_1f043704(v_108.clone());
if (t_109) != 0 {
r_124 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
} else {
t_110 = k_strata_kernel_evolution_recode_6acddfe3_u(v_102, v_108, a3.clone());
{ let __nm_s = t_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_111 = __f0;
t_112 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_113 = k_std_map_insert_a112722b_u(t_112, v_6, v_100, v_111);
r_123 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(t_113)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_114 = __f0;
t_115 = k_strata_kernel_rewrite_carry_fields_53719a60_u_k45e668a8();
t_116 = k_strata_kernel_rewrite_carry_fields_53719a60_u_k1dd002ff();
t_117 = k_strata_kernel_rewrite_carry_fields_53719a60_u_k219d9636();
t_118 = __nm_cat(t_117, &*{v_114});
t_119 = __nm_cat(v_100.f_0, &*{t_118});
t_120 = __nm_cat(t_116, &*{t_119});
t_121 = __nm_cat(a1.f_0.clone(), &*{t_120});
t_122 = __nm_cat(t_115, &*{t_121});
r_123 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C1(t_122)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_123;
}
r_125 = r_124;
}
_ => {
__nm_trap();
}
}
}
r_126 = r_125;
} else {
r_126 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
r_134 = r_126;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_127 = __f0;
v_128 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_129 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_130 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_131 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_132 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_133 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_134;
}
__nm_Tstrata_types_Result_8ff63fca::C1(__f0) => {
v_135 = __f0;
r_136 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C1(v_135)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_136;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_rewrite_carry_fields_53719a60_u_k1dd002ff__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_rewrite_carry_fields_53719a60_u_k1dd002ff() -> Arc<String> { __nm_konst(10355038072822307288u64, "k_strata_kernel_rewrite_carry_fields_53719a60_u_k1dd002ff", k_strata_kernel_rewrite_carry_fields_53719a60_u_k1dd002ff__nm_init) }

fn k_strata_kernel_rewrite_carry_fields_53719a60_u_k219d9636__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_rewrite_carry_fields_53719a60_u_k219d9636() -> Arc<String> { __nm_konst(3835627221037091360u64, "k_strata_kernel_rewrite_carry_fields_53719a60_u_k219d9636", k_strata_kernel_rewrite_carry_fields_53719a60_u_k219d9636__nm_init) }

fn k_strata_kernel_rewrite_carry_fields_53719a60_u_k45e668a8__nm_init() -> Arc<String> {
return Arc::new(String::from("re-encoding "));
}

pub fn k_strata_kernel_rewrite_carry_fields_53719a60_u_k45e668a8() -> Arc<String> { __nm_konst(2872309497768147009u64, "k_strata_kernel_rewrite_carry_fields_53719a60_u_k45e668a8", k_strata_kernel_rewrite_carry_fields_53719a60_u_k45e668a8__nm_init) }

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstrata_types_TenantSchema) -> Tstrata_types_Result_eb1aed80 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut t_4: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_18: Arc<String> = Arc::new(String::new());
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_21: u8 = 0u8;
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_27: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_28: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_29: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_30: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_31: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_32: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_33: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_34: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_35: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_36: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_37: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_38: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_39: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_40: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_41: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_42: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_43: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_44: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_49: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_50: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_51: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_52: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_53: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_54: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_55: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_56: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_66: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_67: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: u8 = 0u8;
let mut v_71: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_72: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_73: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_74: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_75: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_76: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_77: Arc<String> = Arc::new(String::new());
let mut v_78: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_79: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_86: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_90: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_206: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_207: Big = Big::default();
let mut t_208: Big = Big::default();
let mut t_209: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_210: u8 = 0u8;
let mut t_211: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_223: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_224: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_225: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_226: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_227: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut t_228: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut t_229: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_230: u64 = 0u64;
let mut t_231: u64 = 0u64;
let mut v_233: Tstd_Map_4e40862c = Tstd_Map_4e40862c::__nm_zero();
let mut t_234: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_235: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_236: u8 = 0u8;
let mut t_237: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: u64 = 0u64;
let mut t_242: Big = Big::default();
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Arc<String> = Arc::new(String::new());
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut t_251: Arc<String> = Arc::new(String::new());
let mut t_252: Arc<String> = Arc::new(String::new());
let mut t_253: Arc<String> = Arc::new(String::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<String> = Arc::new(String::new());
let mut t_256: Arc<String> = Arc::new(String::new());
let mut t_257: Arc<String> = Arc::new(String::new());
let mut t_258: Arc<String> = Arc::new(String::new());
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_261: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_262: u8 = 0u8;
let mut t_263: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_264: u8 = 0u8;
let mut t_265: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: u64 = 0u64;
let mut t_270: Big = Big::default();
let mut t_271: Arc<String> = Arc::new(String::new());
let mut t_272: Arc<String> = Arc::new(String::new());
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Arc<String> = Arc::new(String::new());
let mut t_275: Arc<String> = Arc::new(String::new());
let mut t_276: Arc<String> = Arc::new(String::new());
let mut t_277: Arc<String> = Arc::new(String::new());
let mut t_278: Arc<String> = Arc::new(String::new());
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Arc<String> = Arc::new(String::new());
let mut t_283: Arc<String> = Arc::new(String::new());
let mut t_284: Arc<String> = Arc::new(String::new());
let mut t_285: Arc<String> = Arc::new(String::new());
let mut t_286: Arc<String> = Arc::new(String::new());
let mut t_287: Arc<String> = Arc::new(String::new());
let mut t_288: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_289: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_290: i64 = 0i64;
let mut t_291: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_292: u8 = 0u8;
let mut t_293: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_294: Arc<String> = Arc::new(String::new());
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: u64 = 0u64;
let mut t_298: Big = Big::default();
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Arc<String> = Arc::new(String::new());
let mut t_301: Arc<String> = Arc::new(String::new());
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut t_304: Arc<String> = Arc::new(String::new());
let mut t_305: Arc<String> = Arc::new(String::new());
let mut t_306: Arc<String> = Arc::new(String::new());
let mut t_307: Arc<String> = Arc::new(String::new());
let mut t_308: Arc<String> = Arc::new(String::new());
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Arc<String> = Arc::new(String::new());
let mut t_311: Arc<String> = Arc::new(String::new());
let mut t_312: Arc<String> = Arc::new(String::new());
let mut t_313: Arc<String> = Arc::new(String::new());
let mut t_314: Arc<String> = Arc::new(String::new());
let mut t_315: Arc<String> = Arc::new(String::new());
let mut t_316: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_317: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_318: Arc<String> = Arc::new(String::new());
let mut t_319: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_320: u8 = 0u8;
let mut t_321: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_322: Arc<String> = Arc::new(String::new());
let mut t_323: Arc<String> = Arc::new(String::new());
let mut t_324: Arc<String> = Arc::new(String::new());
let mut t_325: u64 = 0u64;
let mut t_326: Big = Big::default();
let mut t_327: Arc<String> = Arc::new(String::new());
let mut t_328: Arc<String> = Arc::new(String::new());
let mut t_329: Arc<String> = Arc::new(String::new());
let mut t_330: Arc<String> = Arc::new(String::new());
let mut t_331: Arc<String> = Arc::new(String::new());
let mut t_332: Arc<String> = Arc::new(String::new());
let mut t_333: Arc<String> = Arc::new(String::new());
let mut t_334: Arc<String> = Arc::new(String::new());
let mut t_335: Arc<String> = Arc::new(String::new());
let mut t_336: Arc<String> = Arc::new(String::new());
let mut t_337: Arc<String> = Arc::new(String::new());
let mut t_338: Arc<String> = Arc::new(String::new());
let mut t_339: Arc<String> = Arc::new(String::new());
let mut t_340: Arc<String> = Arc::new(String::new());
let mut t_341: Arc<String> = Arc::new(String::new());
let mut t_342: Arc<String> = Arc::new(String::new());
let mut t_343: Arc<String> = Arc::new(String::new());
let mut t_344: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_345: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_346: i64 = 0i64;
let mut t_347: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_348: u8 = 0u8;
let mut t_349: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_350: Arc<String> = Arc::new(String::new());
let mut t_351: Arc<String> = Arc::new(String::new());
let mut t_352: Arc<String> = Arc::new(String::new());
let mut t_353: u64 = 0u64;
let mut t_354: Big = Big::default();
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut t_357: Arc<String> = Arc::new(String::new());
let mut t_358: Arc<String> = Arc::new(String::new());
let mut t_359: Arc<String> = Arc::new(String::new());
let mut t_360: Arc<String> = Arc::new(String::new());
let mut t_361: Arc<String> = Arc::new(String::new());
let mut t_362: Arc<String> = Arc::new(String::new());
let mut t_363: Arc<String> = Arc::new(String::new());
let mut t_364: Arc<String> = Arc::new(String::new());
let mut t_365: Arc<String> = Arc::new(String::new());
let mut t_366: Arc<String> = Arc::new(String::new());
let mut t_367: Arc<String> = Arc::new(String::new());
let mut t_368: Arc<String> = Arc::new(String::new());
let mut t_369: Arc<String> = Arc::new(String::new());
let mut t_370: Arc<String> = Arc::new(String::new());
let mut t_371: Arc<String> = Arc::new(String::new());
let mut t_372: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_373: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_374: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_375: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_376: Tstd_Option_f5777061 = Tstd_Option_f5777061::__nm_zero();
let mut t_377: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_378: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_379: Tstd_Tuple2_28aefa8c = Tstd_Tuple2_28aefa8c::__nm_zero();
let mut t_380: Tstd_Map_4e40862c = Tstd_Map_4e40862c::__nm_zero();
let mut v_381: Tstd_Tuple2_28aefa8c = Tstd_Tuple2_28aefa8c::__nm_zero();
let mut t_382: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_383: u8 = 0u8;
let mut t_384: u8 = 0u8;
let mut t_385: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_386: Arc<String> = Arc::new(String::new());
let mut t_387: Arc<String> = Arc::new(String::new());
let mut t_388: Arc<String> = Arc::new(String::new());
let mut t_389: u64 = 0u64;
let mut t_390: Big = Big::default();
let mut t_391: Arc<String> = Arc::new(String::new());
let mut t_392: Arc<String> = Arc::new(String::new());
let mut t_393: u64 = 0u64;
let mut t_394: Big = Big::default();
let mut t_395: Arc<String> = Arc::new(String::new());
let mut t_396: Arc<String> = Arc::new(String::new());
let mut t_397: Arc<String> = Arc::new(String::new());
let mut t_398: Big = Big::default();
let mut t_399: Arc<String> = Arc::new(String::new());
let mut t_400: Arc<String> = Arc::new(String::new());
let mut t_401: Arc<String> = Arc::new(String::new());
let mut t_402: Arc<String> = Arc::new(String::new());
let mut t_403: Arc<String> = Arc::new(String::new());
let mut t_404: Arc<String> = Arc::new(String::new());
let mut t_405: Arc<String> = Arc::new(String::new());
let mut t_406: Arc<String> = Arc::new(String::new());
let mut t_407: Arc<String> = Arc::new(String::new());
let mut t_408: Arc<String> = Arc::new(String::new());
let mut t_409: Arc<String> = Arc::new(String::new());
let mut t_410: Arc<String> = Arc::new(String::new());
let mut t_411: Arc<String> = Arc::new(String::new());
let mut t_412: Arc<String> = Arc::new(String::new());
let mut t_413: Arc<String> = Arc::new(String::new());
let mut t_414: Arc<String> = Arc::new(String::new());
let mut t_415: Arc<String> = Arc::new(String::new());
let mut t_416: Arc<String> = Arc::new(String::new());
let mut t_417: Arc<String> = Arc::new(String::new());
let mut t_418: Arc<String> = Arc::new(String::new());
let mut t_419: Arc<String> = Arc::new(String::new());
let mut t_420: Arc<String> = Arc::new(String::new());
let mut t_421: Arc<String> = Arc::new(String::new());
let mut t_422: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_423: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut r_424: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_425: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_426: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_427: u8 = 0u8;
let mut t_428: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_429: Arc<String> = Arc::new(String::new());
let mut t_430: Arc<String> = Arc::new(String::new());
let mut t_431: Arc<String> = Arc::new(String::new());
let mut t_432: u64 = 0u64;
let mut t_433: Big = Big::default();
let mut t_434: Arc<String> = Arc::new(String::new());
let mut t_435: Arc<String> = Arc::new(String::new());
let mut t_436: Arc<String> = Arc::new(String::new());
let mut t_437: Arc<String> = Arc::new(String::new());
let mut t_438: Arc<String> = Arc::new(String::new());
let mut t_439: Arc<String> = Arc::new(String::new());
let mut t_440: Arc<String> = Arc::new(String::new());
let mut t_441: Arc<String> = Arc::new(String::new());
let mut t_442: Arc<String> = Arc::new(String::new());
let mut t_443: Arc<String> = Arc::new(String::new());
let mut t_444: Arc<String> = Arc::new(String::new());
let mut t_445: Arc<String> = Arc::new(String::new());
let mut t_446: Arc<String> = Arc::new(String::new());
let mut t_447: Arc<String> = Arc::new(String::new());
let mut t_448: Arc<String> = Arc::new(String::new());
let mut t_449: Arc<String> = Arc::new(String::new());
let mut t_450: Arc<String> = Arc::new(String::new());
let mut t_451: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_452: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut r_453: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_454: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_455: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_456: Tstd_Map_4e40862c = Tstd_Map_4e40862c::__nm_zero();
let mut t_457: Arc<Vec<Tstd_Tuple2_77d97577>> = Arc::new(Vec::new());
let mut t_458: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut t_459: Tstd_Tuple2_77d97577 = Tstd_Tuple2_77d97577::__nm_zero();
let mut t_460: u64 = 0u64;
let mut t_461: u64 = 0u64;
let mut t_463: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_464: u8 = 0u8;
let mut t_465: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_466: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_467: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_468: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_469: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_470: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_471: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_472: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_473: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_474: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_475: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_476: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_477: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_478: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_479: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_480: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut v_481: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_482: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut v_483: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_484: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut r_485: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut r_486: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut v_487: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_488: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_489: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_490: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_491: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_492: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_493: Arc<String> = Arc::new(String::new());
let mut v_494: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_495: Arc<String> = Arc::new(String::new());
let mut v_496: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_497: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_498: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_499: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_500: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut v_501: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_502: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a1.len() as u64)) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k403973f9();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.rewrite.plan_moves");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_eb1aed80::C0(__f0) => {
v_9 = __f0;
t_10 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_10, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.rewrite.plan_moves", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_11 = a1[__nm_ix(((__nm_btos(t_5.clone())) as u64))].clone();
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
v_19 = __f3;
v_20 = __f4;
v_21 = __f5;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_22 = __f0;
v_23 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_26 = __f0;
v_27 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_28 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_29 = __f0;
v_30 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_31 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_32 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_33 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_34 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_35 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_36 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_37 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_38 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_39 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_40 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_41 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_42 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_43 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_44 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_45 = __f0;
v_46 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_47 = __f0;
v_48 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_49 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_50 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_51 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_52 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_53 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_54 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_55 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_56 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_59 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_60 = __f0;
v_61 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_62 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_63 = __f0;
v_64 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_65 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_66 = __f0;
v_67 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_68 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_69 = __f0;
v_70 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_71 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_72 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_73 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_74 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_75 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_76 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_77 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_78 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_79 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_80 = __f0;
v_81 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_82 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_83 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_84 = __f0;
v_85 = __f1;
v_86 = __f2;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_87 = __f0;
v_88 = __f1;
v_89 = __f2;
v_90 = __f3;
t_206 = { let __c0 = v_87.clone(); let __c1 = v_88.clone(); let __c2 = v_89.clone(); (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_rewrite_plan_moves_853e1f6c_u_l_91(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_207 = Big::S(0i64);
t_208 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_207.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_208.clone(), t_207.clone())) | (__nm_blt(__nm_bsub(t_208.clone(), t_207.clone()), t_5.clone())))))))) != 0 {
__nm_fail("strata.kernel.rewrite.plan_moves", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_209 = __nm_arr_slice("strata.kernel.rewrite.plan_moves", a1.clone(), ((__nm_btos(t_207)) as u64), ((__nm_btos(t_5)) as u64));
t_210 = k_std_array_any_fdb59c1b_u(t_206, t_209);
if (t_210) != 0 {
t_211 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe();
t_212 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d();
t_213 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8();
t_214 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k72d27126();
t_215 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1cbeb396();
t_216 = __nm_cat(v_89.f_0, &*{t_215});
t_217 = __nm_cat(t_214, &*{t_216});
t_218 = __nm_cat(v_88.f_0, &*{t_217});
t_219 = __nm_cat(t_213, &*{t_218});
t_220 = __nm_cat(v_87.f_0, &*{t_219});
t_221 = __nm_cat(t_212, &*{t_220});
t_222 = k_strata_kernel_intent_DomainError_new_996df661_u(t_211, t_221);
r_486 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C1(t_222)) };
} else {
t_223 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a2.clone(), v_87.clone(), v_89.clone());
{ let __nm_s = t_223;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_485 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_224 = __f0;
t_225 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0.clone(), v_87.clone());
{ let __nm_s = t_225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_226 = __f0;
t_227 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8be2f635();
t_228 = t_227;
t_230 = 0u64;
t_231 = (v_226.len() as u64);
'l_L_232: loop {
__nm_tick("strata.kernel.rewrite.plan_moves");
if ((((t_230) >= (t_231)) as u8)) != 0 {
break 'l_L_232;
} else {
}
t_229 = v_226[__nm_ix(t_230)].clone();
{ let __nm_s = t_228;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_de2120fa::C0(__f0) => {
v_233 = __f0;
t_234 = k_strata_kernel_state_Record_get_4ef205d7_u(t_229.clone(), v_89.clone());
{ let __nm_s = t_234;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
t_235 = k_strata_kernel_state_Record_get_4ef205d7_u(t_229.clone(), v_88.clone());
t_236 = k_strata_kernel_types_Value_is_null_1f043704(t_235);
if (t_236) != 0 {
r_261 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_233)) };
} else {
t_237 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe();
t_238 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d();
t_239 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8();
t_240 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f();
t_241 = t_229.f_0.f_0;
t_242 = __nm_bofu(((t_241) as u128));
t_243 = __nm_bdec(t_242);
t_244 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551();
t_245 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5();
t_246 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a();
t_247 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86();
t_248 = __nm_cat(v_224.f_0.clone(), &*{t_247});
t_249 = __nm_cat(t_246, &*{t_248});
t_250 = __nm_cat(v_89.f_0.clone(), &*{t_249});
t_251 = __nm_cat(t_245, &*{t_250});
t_252 = __nm_cat(v_87.f_0.clone(), &*{t_251});
t_253 = __nm_cat(t_244, &*{t_252});
t_254 = __nm_cat(t_243, &*{t_253});
t_255 = __nm_cat(t_240, &*{t_254});
t_256 = __nm_cat(v_88.f_0.clone(), &*{t_255});
t_257 = __nm_cat(t_239, &*{t_256});
t_258 = __nm_cat(v_87.f_0.clone(), &*{t_257});
t_259 = __nm_cat(t_238, &*{t_258});
t_260 = k_strata_kernel_intent_DomainError_new_996df661_u(t_237, t_259);
r_261 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_260)) };
}
r_453 = r_261;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_262 = __f0;
t_263 = k_strata_kernel_state_Record_get_4ef205d7_u(t_229.clone(), v_88.clone());
t_264 = k_strata_kernel_types_Value_is_null_1f043704(t_263);
if (t_264) != 0 {
r_289 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_233)) };
} else {
t_265 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe();
t_266 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d();
t_267 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8();
t_268 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f();
t_269 = t_229.f_0.f_0;
t_270 = __nm_bofu(((t_269) as u128));
t_271 = __nm_bdec(t_270);
t_272 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551();
t_273 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5();
t_274 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a();
t_275 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86();
t_276 = __nm_cat(v_224.f_0.clone(), &*{t_275});
t_277 = __nm_cat(t_274, &*{t_276});
t_278 = __nm_cat(v_89.f_0.clone(), &*{t_277});
t_279 = __nm_cat(t_273, &*{t_278});
t_280 = __nm_cat(v_87.f_0.clone(), &*{t_279});
t_281 = __nm_cat(t_272, &*{t_280});
t_282 = __nm_cat(t_271, &*{t_281});
t_283 = __nm_cat(t_268, &*{t_282});
t_284 = __nm_cat(v_88.f_0.clone(), &*{t_283});
t_285 = __nm_cat(t_267, &*{t_284});
t_286 = __nm_cat(v_87.f_0.clone(), &*{t_285});
t_287 = __nm_cat(t_266, &*{t_286});
t_288 = k_strata_kernel_intent_DomainError_new_996df661_u(t_265, t_287);
r_289 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_288)) };
}
r_453 = r_289;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_290 = __f0;
t_291 = k_strata_kernel_state_Record_get_4ef205d7_u(t_229.clone(), v_88.clone());
t_292 = k_strata_kernel_types_Value_is_null_1f043704(t_291);
if (t_292) != 0 {
r_317 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_233)) };
} else {
t_293 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe();
t_294 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d();
t_295 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8();
t_296 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f();
t_297 = t_229.f_0.f_0;
t_298 = __nm_bofu(((t_297) as u128));
t_299 = __nm_bdec(t_298);
t_300 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551();
t_301 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5();
t_302 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a();
t_303 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86();
t_304 = __nm_cat(v_224.f_0.clone(), &*{t_303});
t_305 = __nm_cat(t_302, &*{t_304});
t_306 = __nm_cat(v_89.f_0.clone(), &*{t_305});
t_307 = __nm_cat(t_301, &*{t_306});
t_308 = __nm_cat(v_87.f_0.clone(), &*{t_307});
t_309 = __nm_cat(t_300, &*{t_308});
t_310 = __nm_cat(t_299, &*{t_309});
t_311 = __nm_cat(t_296, &*{t_310});
t_312 = __nm_cat(v_88.f_0.clone(), &*{t_311});
t_313 = __nm_cat(t_295, &*{t_312});
t_314 = __nm_cat(v_87.f_0.clone(), &*{t_313});
t_315 = __nm_cat(t_294, &*{t_314});
t_316 = k_strata_kernel_intent_DomainError_new_996df661_u(t_293, t_315);
r_317 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_316)) };
}
r_453 = r_317;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_318 = __f0;
t_319 = k_strata_kernel_state_Record_get_4ef205d7_u(t_229.clone(), v_88.clone());
t_320 = k_strata_kernel_types_Value_is_null_1f043704(t_319);
if (t_320) != 0 {
r_345 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_233)) };
} else {
t_321 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe();
t_322 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d();
t_323 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8();
t_324 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f();
t_325 = t_229.f_0.f_0;
t_326 = __nm_bofu(((t_325) as u128));
t_327 = __nm_bdec(t_326);
t_328 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551();
t_329 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5();
t_330 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a();
t_331 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86();
t_332 = __nm_cat(v_224.f_0.clone(), &*{t_331});
t_333 = __nm_cat(t_330, &*{t_332});
t_334 = __nm_cat(v_89.f_0.clone(), &*{t_333});
t_335 = __nm_cat(t_329, &*{t_334});
t_336 = __nm_cat(v_87.f_0.clone(), &*{t_335});
t_337 = __nm_cat(t_328, &*{t_336});
t_338 = __nm_cat(t_327, &*{t_337});
t_339 = __nm_cat(t_324, &*{t_338});
t_340 = __nm_cat(v_88.f_0.clone(), &*{t_339});
t_341 = __nm_cat(t_323, &*{t_340});
t_342 = __nm_cat(v_87.f_0.clone(), &*{t_341});
t_343 = __nm_cat(t_322, &*{t_342});
t_344 = k_strata_kernel_intent_DomainError_new_996df661_u(t_321, t_343);
r_345 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_344)) };
}
r_453 = r_345;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_346 = __f0;
t_347 = k_strata_kernel_state_Record_get_4ef205d7_u(t_229.clone(), v_88.clone());
t_348 = k_strata_kernel_types_Value_is_null_1f043704(t_347);
if (t_348) != 0 {
r_373 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_233)) };
} else {
t_349 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe();
t_350 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d();
t_351 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8();
t_352 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f();
t_353 = t_229.f_0.f_0;
t_354 = __nm_bofu(((t_353) as u128));
t_355 = __nm_bdec(t_354);
t_356 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551();
t_357 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5();
t_358 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a();
t_359 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86();
t_360 = __nm_cat(v_224.f_0.clone(), &*{t_359});
t_361 = __nm_cat(t_358, &*{t_360});
t_362 = __nm_cat(v_89.f_0.clone(), &*{t_361});
t_363 = __nm_cat(t_357, &*{t_362});
t_364 = __nm_cat(v_87.f_0.clone(), &*{t_363});
t_365 = __nm_cat(t_356, &*{t_364});
t_366 = __nm_cat(t_355, &*{t_365});
t_367 = __nm_cat(t_352, &*{t_366});
t_368 = __nm_cat(v_88.f_0.clone(), &*{t_367});
t_369 = __nm_cat(t_351, &*{t_368});
t_370 = __nm_cat(v_87.f_0.clone(), &*{t_369});
t_371 = __nm_cat(t_350, &*{t_370});
t_372 = k_strata_kernel_intent_DomainError_new_996df661_u(t_349, t_371);
r_373 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_372)) };
}
r_453 = r_373;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_374 = __f0;
t_375 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_376 = k_std_map_get_7dc84755_u(t_375, v_233.clone(), v_374.clone());
{ let __nm_s = t_376;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f5777061::C0 => {
t_377 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_378 = k_strata_kernel_state_Record_get_4ef205d7_u(t_229.clone(), v_88.clone());
t_379 = Tstd_Tuple2_28aefa8c { f_0: t_229.f_0, f_1: t_378 };
t_380 = k_std_map_insert_36b08cea_u(t_377, v_233, v_374, t_379);
r_424 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(t_380)) };
}
__nm_Tstd_Option_f5777061::C1(__f0) => {
v_381 = __f0;
t_382 = k_strata_kernel_state_Record_get_4ef205d7_u(t_229.clone(), v_88.clone());
t_383 = k_strata_types_Value_eq_f48447d0_u(v_381.f_1, t_382);
t_384 = ((t_383) ^ (1u8));
if (t_384) != 0 {
t_385 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe();
t_386 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d();
t_387 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8();
t_388 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka9e8c4d6();
t_389 = v_381.f_0.f_0;
t_390 = __nm_bofu(((t_389) as u128));
t_391 = __nm_bdec(t_390);
t_392 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k87e51ec7();
t_393 = t_229.f_0.f_0;
t_394 = __nm_bofu(((t_393) as u128));
t_395 = __nm_bdec(t_394);
t_396 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551();
t_397 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k7c3c26b2();
t_398 = __nm_bofu(((v_374.f_0) as u128));
t_399 = __nm_bdec(t_398);
t_400 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551();
t_401 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kc2ddbaf7();
t_402 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8();
t_403 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k494a9c5a();
t_404 = __nm_cat(v_90.f_0.clone(), &*{t_403});
t_405 = __nm_cat(t_402, &*{t_404});
t_406 = __nm_cat(v_224.f_0.clone(), &*{t_405});
t_407 = __nm_cat(t_401, &*{t_406});
t_408 = __nm_cat(v_224.f_0.clone(), &*{t_407});
t_409 = __nm_cat(t_400, &*{t_408});
t_410 = __nm_cat(t_399, &*{t_409});
t_411 = __nm_cat(t_397, &*{t_410});
t_412 = __nm_cat(v_87.f_0.clone(), &*{t_411});
t_413 = __nm_cat(t_396, &*{t_412});
t_414 = __nm_cat(t_395, &*{t_413});
t_415 = __nm_cat(t_392, &*{t_414});
t_416 = __nm_cat(t_391, &*{t_415});
t_417 = __nm_cat(t_388, &*{t_416});
t_418 = __nm_cat(v_88.f_0.clone(), &*{t_417});
t_419 = __nm_cat(t_387, &*{t_418});
t_420 = __nm_cat(v_87.f_0.clone(), &*{t_419});
t_421 = __nm_cat(t_386, &*{t_420});
t_422 = k_strata_kernel_intent_DomainError_new_996df661_u(t_385, t_421);
r_423 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_422)) };
} else {
r_423 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_233)) };
}
r_424 = r_423;
}
_ => {
__nm_trap();
}
}
}
r_453 = r_424;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_425 = __f0;
t_426 = k_strata_kernel_state_Record_get_4ef205d7_u(t_229.clone(), v_88.clone());
t_427 = k_strata_kernel_types_Value_is_null_1f043704(t_426);
if (t_427) != 0 {
r_452 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_233)) };
} else {
t_428 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe();
t_429 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d();
t_430 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8();
t_431 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f();
t_432 = t_229.f_0.f_0;
t_433 = __nm_bofu(((t_432) as u128));
t_434 = __nm_bdec(t_433);
t_435 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551();
t_436 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5();
t_437 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a();
t_438 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86();
t_439 = __nm_cat(v_224.f_0.clone(), &*{t_438});
t_440 = __nm_cat(t_437, &*{t_439});
t_441 = __nm_cat(v_89.f_0.clone(), &*{t_440});
t_442 = __nm_cat(t_436, &*{t_441});
t_443 = __nm_cat(v_87.f_0.clone(), &*{t_442});
t_444 = __nm_cat(t_435, &*{t_443});
t_445 = __nm_cat(t_434, &*{t_444});
t_446 = __nm_cat(t_431, &*{t_445});
t_447 = __nm_cat(v_88.f_0.clone(), &*{t_446});
t_448 = __nm_cat(t_430, &*{t_447});
t_449 = __nm_cat(v_87.f_0.clone(), &*{t_448});
t_450 = __nm_cat(t_429, &*{t_449});
t_451 = k_strata_kernel_intent_DomainError_new_996df661_u(t_428, t_450);
r_452 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_451)) };
}
r_453 = r_452;
}
_ => {
__nm_trap();
}
}
}
r_455 = r_453;
}
__nm_Tstrata_types_Result_de2120fa::C1(__f0) => {
v_454 = __f0;
r_455 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(v_454)) };
}
_ => {
__nm_trap();
}
}
}
t_228 = r_455;
t_230 = (t_230).wrapping_add(1u64);
}
{ let __nm_s = t_228;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_de2120fa::C0(__f0) => {
v_456 = __f0;
t_457 = k_std_map_entries_5af3ba97(v_456);
t_458 = v_9;
t_460 = 0u64;
t_461 = (t_457.len() as u64);
'l_L_462: loop {
__nm_tick("strata.kernel.rewrite.plan_moves");
if ((((t_460) >= (t_461)) as u8)) != 0 {
break 'l_L_462;
} else {
}
t_459 = t_457[__nm_ix(t_460)].clone();
t_463 = t_459.f_1.f_1.clone();
t_464 = k_strata_kernel_types_Value_is_null_1f043704(t_463);
if (t_464) != 0 {
r_480 = t_458;
} else {
t_465 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_466 = k_std_Tuple2_cmp_5f72b2af(t_465);
t_467 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_468 = (&*(t_466))(t_467);
t_469 = Tstd_Tuple2_da862ef4 { f_0: v_224.clone(), f_1: t_459.f_0.clone() };
t_470 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_471 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_472 = k_std_Tuple2_cmp_5f72b2af(t_471);
t_473 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_474 = (&*(t_472))(t_473);
t_475 = Tstd_Tuple2_da862ef4 { f_0: v_224.clone(), f_1: t_459.f_0 };
t_476 = k_std_map_empty_4af37d18();
t_477 = k_std_map_get_or_94cb4c6c_u(t_474, t_458.clone(), t_475, t_476);
t_478 = t_459.f_1.f_1;
t_479 = k_std_map_insert_a112722b_u(t_470, t_477, v_90.clone(), t_478);
r_480 = k_std_map_insert_9df93aa1_u(t_468, t_458, t_469, t_479);
}
t_458 = r_480;
t_460 = (t_460).wrapping_add(1u64);
}
r_482 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(t_458)) };
}
__nm_Tstrata_types_Result_de2120fa::C1(__f0) => {
v_481 = __f0;
r_482 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C1(v_481)) };
}
_ => {
__nm_trap();
}
}
}
r_484 = r_482;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_483 = __f0;
r_484 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C1(v_483)) };
}
_ => {
__nm_trap();
}
}
}
r_485 = r_484;
}
_ => {
__nm_trap();
}
}
}
r_486 = r_485;
}
r_500 = r_486;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_487 = __f0;
v_488 = __f1;
v_489 = __f2;
v_490 = __f3;
v_491 = __f4;
v_492 = __f5;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_493 = __f0;
v_494 = __f1;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_495 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_496 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_497 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_498 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_499 = __f0;
r_500 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_9)) };
}
_ => {
__nm_trap();
}
}
}
r_502 = r_500;
}
__nm_Tstrata_types_Result_eb1aed80::C1(__f0) => {
v_501 = __f0;
r_502 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C1(v_501)) };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_502;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86__nm_init() -> Arc<String> {
return Arc::new(String::from("; the value would be lost"));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86() -> Arc<String> { __nm_konst(5984331223496460283u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1cbeb396__nm_init() -> Arc<String> {
return Arc::new(String::from("; make the move a change of its own"));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1cbeb396() -> Arc<String> { __nm_konst(4688540651312436405u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1cbeb396", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1cbeb396__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k403973f9__nm_init() -> Tstrata_types_Result_eb1aed80 {
let mut t_0: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
t_0 = k_std_map_empty_a7660f87();
return Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k403973f9() -> Tstrata_types_Result_eb1aed80 { __nm_konst(7695266609396994332u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k403973f9", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k403973f9__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k494a9c5a__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds one"));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k494a9c5a() -> Arc<String> { __nm_konst(18049842939650482484u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k494a9c5a", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k494a9c5a__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k72d27126__nm_init() -> Arc<String> {
return Arc::new(String::from(": an earlier change of the list renames, moves or retypes it or "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k72d27126() -> Arc<String> { __nm_konst(500353063713111004u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k72d27126", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k72d27126__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a__nm_init() -> Arc<String> {
return Arc::new(String::from(" points at no "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a() -> Arc<String> { __nm_konst(7522792474022814630u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8() -> Arc<String> { __nm_konst(14482111837535393683u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k7c3c26b2__nm_init() -> Arc<String> {
return Arc::new(String::from(" point at record "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k7c3c26b2() -> Arc<String> { __nm_konst(9596294263398926248u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k7c3c26b2", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k7c3c26b2__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k87e51ec7__nm_init() -> Arc<String> {
return Arc::new(String::from(" and "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k87e51ec7() -> Arc<String> { __nm_konst(2083657747540532728u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k87e51ec7", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k87e51ec7__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8be2f635__nm_init() -> Tstrata_types_Result_de2120fa {
let mut t_0: Tstd_Map_4e40862c = Tstd_Map_4e40862c::__nm_zero();
t_0 = k_std_map_empty_07745ef7();
return Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8be2f635() -> Tstrata_types_Result_de2120fa { __nm_konst(12124030131082886026u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8be2f635", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8be2f635__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551() -> Arc<String> { __nm_konst(7724770834615288369u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f__nm_init() -> Arc<String> {
return Arc::new(String::from(": record "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f() -> Arc<String> { __nm_konst(14995524835994606669u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka9e8c4d6__nm_init() -> Arc<String> {
return Arc::new(String::from(": records "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka9e8c4d6() -> Arc<String> { __nm_konst(7645705979148014711u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka9e8c4d6", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka9e8c4d6__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d__nm_init() -> Arc<String> {
return Arc::new(String::from("move of "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d() -> Arc<String> { __nm_konst(9524147179105395600u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe() -> Tstrata_types_ErrorKind { __nm_konst(13570981343457230770u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kc2ddbaf7__nm_init() -> Arc<String> {
return Arc::new(String::from(" with different values, and "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kc2ddbaf7() -> Arc<String> { __nm_konst(11168783683949985790u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kc2ddbaf7", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kc2ddbaf7__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds a value but "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5() -> Arc<String> { __nm_konst(6652874548127508998u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5__nm_init) }

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_l_91(mut cp_167: Tstrata_types_ObjectTypeId, mut cp_169: Tstrata_types_FieldId, mut cp_171: Tstrata_types_FieldId, mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Arc<String> = Arc::new(String::new());
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_95: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_98: Arc<String> = Arc::new(String::new());
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_101: u8 = 0u8;
let mut v_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_103: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_106: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_107: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_108: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_109: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_110: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_111: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_112: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_113: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_114: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_115: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_116: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_117: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_118: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_119: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_120: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_121: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_122: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_123: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_124: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_127: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_128: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_129: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_130: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_131: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_132: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_133: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_134: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_135: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_136: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_137: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_138: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_139: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_141: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_142: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_144: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_145: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_147: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_148: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_149: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_150: u8 = 0u8;
let mut v_151: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_152: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_153: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_154: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_155: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_156: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_157: Arc<String> = Arc::new(String::new());
let mut v_158: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_159: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_160: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_161: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_162: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_163: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_164: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_165: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_166: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_168: u8 = 0u8;
let mut t_170: u8 = 0u8;
let mut t_172: u8 = 0u8;
let mut t_173: u8 = 0u8;
let mut t_174: u8 = 0u8;
let mut t_175: u8 = 0u8;
let mut t_176: u8 = 0u8;
let mut t_177: u8 = 0u8;
let mut v_178: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_179: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_180: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_181: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_182: u8 = 0u8;
let mut t_183: u8 = 0u8;
let mut t_184: u8 = 0u8;
let mut t_185: u8 = 0u8;
let mut t_186: u8 = 0u8;
let mut t_187: u8 = 0u8;
let mut v_188: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_189: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_190: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_191: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_192: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_193: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_194: u8 = 0u8;
let mut t_195: u8 = 0u8;
let mut t_196: u8 = 0u8;
let mut t_197: u8 = 0u8;
let mut v_198: Arc<String> = Arc::new(String::new());
let mut v_199: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_200: Arc<String> = Arc::new(String::new());
let mut v_201: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_202: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_203: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_204: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_205: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_92 = __f0;
v_93 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_94 = __f0;
v_95 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_96 = __f0;
v_97 = __f1;
v_98 = __f2;
v_99 = __f3;
v_100 = __f4;
v_101 = __f5;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_102 = __f0;
v_103 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_104 = __f0;
v_105 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_106 = __f0;
v_107 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_108 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_109 = __f0;
v_110 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_111 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_112 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_113 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_114 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_115 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_116 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_117 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_118 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_119 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_120 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_121 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_122 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_123 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_124 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_125 = __f0;
v_126 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_127 = __f0;
v_128 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_129 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_130 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_131 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_132 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_133 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_134 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_135 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_136 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_137 = __f0;
v_138 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_139 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_140 = __f0;
v_141 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_142 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_143 = __f0;
v_144 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_145 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_146 = __f0;
v_147 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_148 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_149 = __f0;
v_150 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_151 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_152 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_153 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_154 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_155 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_156 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_157 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_158 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_159 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_160 = __f0;
v_161 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_162 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_163 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_164 = __f0;
v_165 = __f1;
v_166 = __f2;
t_168 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_164, cp_167);
t_170 = k_strata_types_FieldId_eq_929a38f5_u(v_165.clone(), cp_169.clone());
t_172 = k_strata_types_FieldId_eq_929a38f5_u(v_165, cp_171.clone());
t_173 = ((t_170) | (t_172));
t_174 = k_strata_types_FieldId_eq_929a38f5_u(v_166.clone(), cp_169);
t_175 = ((t_173) | (t_174));
t_176 = k_strata_types_FieldId_eq_929a38f5_u(v_166, cp_171);
t_177 = ((t_175) | (t_176));
r_205 = ((t_168) & (t_177));
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_178 = __f0;
v_179 = __f1;
v_180 = __f2;
v_181 = __f3;
t_182 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_178, cp_167);
t_183 = k_strata_types_FieldId_eq_929a38f5_u(v_179.clone(), cp_169);
t_184 = k_strata_types_FieldId_eq_929a38f5_u(v_179, cp_171.clone());
t_185 = ((t_183) | (t_184));
t_186 = k_strata_types_FieldId_eq_929a38f5_u(v_180, cp_171);
t_187 = ((t_185) | (t_186));
r_205 = ((t_182) & (t_187));
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_188 = __f0;
v_189 = __f1;
v_190 = __f2;
v_191 = __f3;
v_192 = __f4;
v_193 = __f5;
t_194 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_188, cp_167);
t_195 = k_strata_types_FieldId_eq_929a38f5_u(v_189.clone(), cp_169);
t_196 = k_strata_types_FieldId_eq_929a38f5_u(v_189, cp_171);
t_197 = ((t_195) | (t_196));
r_205 = ((t_194) & (t_197));
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_198 = __f0;
v_199 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_200 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_201 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_202 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_203 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_204 = __f0;
r_205 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_205;
}

pub fn k_strata_kernel_rules_Lookup_all_of_217610a1_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_ead41353 {
let mut x_0: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_4: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_5: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_6: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_8: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(a1.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = a0.f_0.f_7;
x_4 = k_std_map_get_c0f25c9a_u(t_2, t_3, a1);
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_6 = k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_5 = __f0;
r_6 = k_std_map_values_f3310c06(v_5);
}
_ => {
__nm_trap();
}
}
}
r_8 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(r_6)) };
} else {
t_7 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_8 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_7)) };
}
return r_8;
}

fn k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(1999632856026168784u64, "k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c", k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c__nm_init) }

pub fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Map_53439446) -> Tstrata_types_Result_ead41353 {
let mut x_0: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_12: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_13: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_14: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_17: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C4(a1.clone(), a2.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
t_9 = { let __c0 = a2; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_11 = a0.f_0.f_7;
x_12 = k_std_map_get_c0f25c9a_u(t_10, t_11, a1);
{ let __nm_s = x_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_14 = k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_k127b4361();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_13 = __f0;
r_14 = k_std_map_values_f3310c06(v_13);
}
_ => {
__nm_trap();
}
}
}
t_15 = k_std_array_filter_7cea53a3_u(t_9, r_14);
r_17 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_15)) };
} else {
t_16 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_17 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_16)) };
}
return r_17;
}

fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_k127b4361__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_k127b4361() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(15252944797105914317u64, "k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_k127b4361", k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_k127b4361__nm_init) }

pub fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_2(mut cp_7: Tstd_Map_53439446, mut a0: Tstrata_types_Record) -> u8 {
let mut t_6: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_8: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
t_6 = { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_8 = k_std_map_entries_53c3aff2(cp_7);
return k_std_array_all_ed145705_u(t_6, t_8);
}

pub fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_3(mut cp_4: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_5 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_4, a0.f_0);
return k_strata_types_Value_eq_f48447d0_u(t_5, a0.f_1);
}

pub fn k_strata_kernel_rules_Validation_fail_38a7897f_u(mut a0: Tstrata_kernel_rules_Validation, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstrata_kernel_rules_Validation {
let mut t_0: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_1: Tstrata_kernel_rules_Failure = Tstrata_kernel_rules_Failure::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3);
t_1 = Tstrata_kernel_rules_Failure { f_0: t_0, f_1: a1 };
t_2 = { let mut __t = a0.f_1; let __v = t_1; __nm_push("strata.kernel.rules.Validation.fail", &mut __t, __v); __t };
return Tstrata_kernel_rules_Validation { f_0: a0.f_0, f_1: t_2 };
}

pub fn k_strata_kernel_rules_Validation_pass_d5a88897_u(mut a0: Tstrata_kernel_rules_Validation, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_kernel_rules_Validation {
let mut t_0: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(a1, a2);
t_1 = { let mut __t = a0.f_0; let __v = t_0; __nm_push("strata.kernel.rules.Validation.pass", &mut __t, __v); __t };
return Tstrata_kernel_rules_Validation { f_0: t_1, f_1: a0.f_1 };
}

pub fn k_strata_kernel_rules_authorize_6067ffab_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Principal, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut a6: Tstrata_kernel_rules_Subject, mut a7: Tstd_Option_af2ab5ca) -> Tstd_Tuple2_2c640bef {
let mut t_0: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
t_0 = k_strata_kernel_rules_authorize_needing_68404312_u(a0, a1, a2, a3, a4, a5, a6, a7);
return Tstd_Tuple2_2c640bef { f_0: t_0.f_0, f_1: t_0.f_1 };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_ObjectTypeDef, mut a3: Tstrata_types_Record, mut a4: Tstd_Option_f8e46209, mut a5: Tstrata_types_Principal, mut a6: Tstrata_types_Timestamp) -> Tstrata_types_Result_bdeb424f {
let mut x_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_2: Arc<String> = Arc::new(String::new());
let mut x_3: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_4: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut x_5: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut x_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut x_10: Big = Big::default();
let mut t_11: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_16: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_29: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_30: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_31: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_32: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut v_37: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_49: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_51: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_52: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_53: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut v_57: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut x_58: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut x_62: Arc<String> = Arc::new(String::new());
let mut t_63: u8 = 0u8;
let mut t_64: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_69: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut r_73: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut x_74: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_75: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: u8 = 0u8;
let mut t_79: u8 = 0u8;
let mut t_80: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Big = Big::default();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut t_92: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut x_106: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_107: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_108: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_109: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_110: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_111: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_112: u64 = 0u64;
let mut t_113: u64 = 0u64;
let mut t_115: u8 = 0u8;
let mut t_116: u8 = 0u8;
let mut r_117: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_118: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_119: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut x_120: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut v_124: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_125: u8 = 0u8;
let mut t_126: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: u64 = 0u64;
let mut t_131: Big = Big::default();
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut r_140: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_141: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_142: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_143: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_144: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_145: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_146: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_147: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_148: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_149: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_150: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_151: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_152: u64 = 0u64;
let mut t_153: u64 = 0u64;
let mut v_155: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_156: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_157: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_158: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Big = Big::default();
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_170: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Big = Big::default();
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_182: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_183: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_184: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_185: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_186: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_187: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_188: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_189: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_190: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_191: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_192: Arc<String> = Arc::new(String::new());
let mut t_193: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_197: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_198: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_199: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_200: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_201: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_202: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_203: u64 = 0u64;
let mut t_204: u64 = 0u64;
let mut v_206: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_207: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut t_208: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut t_209: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_210: u64 = 0u64;
let mut t_211: u64 = 0u64;
let mut v_213: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_214: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_215: u8 = 0u8;
let mut t_216: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_217: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_218: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_219: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut r_220: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut v_221: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_222: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_223: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_224: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_225: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_226: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_227: u64 = 0u64;
let mut t_228: u64 = 0u64;
let mut t_230: u8 = 0u8;
let mut t_231: u8 = 0u8;
let mut r_232: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_233: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_234: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut x_235: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut v_243: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_244: u8 = 0u8;
let mut t_245: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut t_251: Arc<String> = Arc::new(String::new());
let mut t_252: Arc<String> = Arc::new(String::new());
let mut t_253: u64 = 0u64;
let mut t_254: Big = Big::default();
let mut t_255: Arc<String> = Arc::new(String::new());
let mut t_256: Arc<String> = Arc::new(String::new());
let mut t_257: Arc<String> = Arc::new(String::new());
let mut t_258: Arc<String> = Arc::new(String::new());
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut r_269: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_270: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_271: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_272: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_273: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_274: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_275: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_276: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_277: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_278: u64 = 0u64;
let mut t_279: u64 = 0u64;
let mut v_281: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_282: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_283: u8 = 0u8;
let mut v_284: i64 = 0i64;
let mut v_285: Arc<String> = Arc::new(String::new());
let mut x_286: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_287: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_288: u8 = 0u8;
let mut t_289: Arc<String> = Arc::new(String::new());
let mut t_290: Arc<String> = Arc::new(String::new());
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Arc<String> = Arc::new(String::new());
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Arc<String> = Arc::new(String::new());
let mut r_300: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_301: i64 = 0i64;
let mut v_302: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_303: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_304: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_305: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_306: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_307: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_308: Big = Big::default();
let mut t_309: Big = Big::default();
let mut t_310: u8 = 0u8;
let mut x_311: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_312: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_313: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_314: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_315: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_316: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_317: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_318: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_319: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_320: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_321: u64 = 0u64;
let mut t_322: u64 = 0u64;
let mut v_324: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut x_325: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_326: Arc<String> = Arc::new(String::new());
let mut t_327: Arc<String> = Arc::new(String::new());
let mut t_328: Arc<String> = Arc::new(String::new());
let mut t_329: Arc<String> = Arc::new(String::new());
let mut t_330: Arc<String> = Arc::new(String::new());
let mut x_331: Arc<String> = Arc::new(String::new());
let mut v_332: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_333: u8 = 0u8;
let mut v_334: i64 = 0i64;
let mut v_335: Arc<String> = Arc::new(String::new());
let mut v_336: i64 = 0i64;
let mut v_337: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_338: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_339: u8 = 0u8;
let mut t_340: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_341: Arc<String> = Arc::new(String::new());
let mut t_342: Arc<String> = Arc::new(String::new());
let mut t_343: Arc<String> = Arc::new(String::new());
let mut t_344: Arc<String> = Arc::new(String::new());
let mut t_345: Arc<String> = Arc::new(String::new());
let mut t_346: Arc<String> = Arc::new(String::new());
let mut t_347: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_348: Arc<String> = Arc::new(String::new());
let mut t_349: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_350: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_351: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_352: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_353: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut t_357: Arc<String> = Arc::new(String::new());
let mut t_358: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_359: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_360: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_361: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_362: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_363: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_364: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_365: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_366: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
x_0 = a0.f_0.clone();
x_1 = a2.f_0.clone();
x_2 = x_1.f_0.clone();
x_3 = a2.f_2.clone();
x_4 = a2.f_3.clone();
x_5 = a3.f_6.clone();
x_6 = a3.f_0.clone();
t_7 = k_strata_kernel_json_str_types_Record_07f4e56f(a3.clone());
x_8 = __nm_bofu(((__nm_sblen(&*{t_7})) as u128));
x_9 = k_strata_kernel_limits_MAX_RECORD_BYTES_71423516(0u8);
x_10 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_11 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(a1, x_1.clone());
t_12 = k_strata_kernel_definitions_uniques_78652d1e(a2);
t_13 = k_std_map_values_e3472a93(x_3.clone());
t_14 = k_std_map_keys_4df52101(x_5);
t_15 = k_strata_kernel_rules_validate_record_0aafab07_u_k47fac581();
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_16 = __f0;
t_17 = __nm_blt(x_9.clone(), x_8.clone());
if (t_17) != 0 {
t_18 = k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928();
t_19 = k_strata_kernel_rules_validate_record_0aafab07_u_k427834a2();
t_20 = __nm_cat(t_19, &*{x_2.clone()});
t_21 = k_strata_kernel_rules_validate_record_0aafab07_u_k94aae7a2();
t_22 = __nm_bdec(x_8);
t_23 = k_strata_kernel_rules_validate_record_0aafab07_u_ka6c86450();
t_24 = __nm_bdec(x_9);
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = __nm_cat(t_22, &*{t_25});
t_27 = __nm_cat(t_21, &*{t_26});
t_28 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_16, t_18, t_20, t_27);
r_29 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_28)) };
} else {
r_29 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_16)) };
}
r_31 = r_29;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_30 = __f0;
r_31 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_30)) };
}
_ => {
__nm_trap();
}
}
}
t_32 = r_31;
t_34 = 0u64;
t_35 = (t_14.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_14[__nm_ix(t_34)].clone();
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_37 = __f0;
t_38 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_39 = k_std_map_has_e02d1ba1_u(t_38, x_3.clone(), t_33.clone());
t_40 = ((t_39) ^ (1u8));
if (t_40) != 0 {
t_41 = k_strata_kernel_rules_validate_record_0aafab07_u_k840af07d();
t_42 = k_strata_kernel_rules_validate_record_0aafab07_u_k64c67119();
t_43 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_44 = __nm_cat(t_43, &*{t_33.f_0});
t_45 = __nm_cat(x_2.clone(), &*{t_44});
t_46 = __nm_cat(t_42, &*{t_45});
t_47 = k_strata_kernel_rules_validate_record_0aafab07_u_k235313d9();
t_48 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_37, t_41, t_46, t_47);
r_49 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_48)) };
} else {
r_49 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_37)) };
}
r_51 = r_49;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_50 = __f0;
r_51 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_50)) };
}
_ => {
__nm_trap();
}
}
}
t_32 = r_51;
t_34 = (t_34).wrapping_add(1u64);
}
t_52 = t_32;
t_54 = 0u64;
t_55 = (t_13.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_13[__nm_ix(t_54)].clone();
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_57 = __f0;
x_58 = k_strata_kernel_state_Record_get_4ef205d7_u(a3.clone(), t_53.f_0.clone());
t_59 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_60 = t_53.f_0.f_0.clone();
t_61 = __nm_cat(t_59, &*{t_60});
x_62 = __nm_cat(x_2.clone(), &*{t_61});
t_63 = k_strata_kernel_types_Value_is_null_1f043704(x_58.clone());
if (t_63) != 0 {
if (t_53.f_3) != 0 {
t_64 = k_strata_kernel_rules_validate_record_0aafab07_u_kd7231710();
t_65 = k_strata_kernel_rules_validate_record_0aafab07_u_k88d48ad1();
t_66 = __nm_cat(t_65, &*{x_62});
t_67 = k_strata_kernel_rules_validate_record_0aafab07_u_k6117eefa();
t_68 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_57, t_64, t_66, t_67);
r_69 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_68)) };
} else {
r_69 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_57)) };
}
r_198 = r_69;
} else {
if (t_53.f_3) != 0 {
t_70 = k_strata_kernel_rules_validate_record_0aafab07_u_k88d48ad1();
t_71 = __nm_cat(t_70, &*{x_62.clone()});
t_72 = k_strata_kernel_rules_validate_record_0aafab07_u_k97f15be3();
r_73 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_57, t_71, t_72);
} else {
r_73 = v_57;
}
x_74 = r_73;
t_75 = k_strata_kernel_limits_value_problem_5fb13762(x_58.clone());
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_76 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_77 = k_strata_kernel_limits_encoded_len_e589fe17(x_58.clone());
t_78 = __nm_blt(t_76, t_77);
t_79 = ((t_53.f_4.clone()) & (t_78));
if (t_79) != 0 {
t_80 = k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928();
t_81 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c510f29();
t_82 = __nm_cat(t_81, &*{x_62});
t_83 = k_strata_kernel_rules_validate_record_0aafab07_u_k6563ec63();
t_84 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_85 = __nm_bdec(t_84);
t_86 = k_strata_kernel_rules_validate_record_0aafab07_u_ke79cf139();
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = __nm_cat(t_83, &*{t_87});
t_89 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_74, t_80, t_82, t_88);
r_191 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_89)) };
} else {
t_90 = k_strata_kernel_types_FieldType_admits_1f78a871_u(t_53.f_2.clone(), x_58.clone());
t_91 = ((t_90) ^ (1u8));
if (t_91) != 0 {
t_92 = k_strata_kernel_rules_validate_record_0aafab07_u_k49cbffca();
t_93 = k_strata_kernel_rules_validate_record_0aafab07_u_k0f223210();
t_94 = __nm_cat(t_93, &*{x_62});
t_95 = k_strata_kernel_rules_validate_record_0aafab07_u_kc9dcdda3();
t_96 = k_strata_kernel_types_FieldType_name_f8696b0f(t_53.f_2);
t_97 = k_strata_kernel_rules_validate_record_0aafab07_u_kd6f0955f();
t_98 = k_strata_kernel_types_Value_kind_9a8444fc(x_58);
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = __nm_cat(t_96, &*{t_99});
t_101 = __nm_cat(t_95, &*{t_100});
t_102 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_74, t_92, t_94, t_101);
r_190 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_102)) };
} else {
t_103 = k_strata_kernel_rules_validate_record_0aafab07_u_k0f223210();
t_104 = __nm_cat(t_103, &*{x_62.clone()});
t_105 = k_strata_kernel_types_FieldType_name_f8696b0f(t_53.f_2.clone());
x_106 = k_strata_kernel_rules_Validation_pass_d5a88897_u(x_74, t_104, t_105);
if (t_53.f_4) != 0 {
t_107 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a0.clone(), x_1.clone(), t_53.f_0, x_58.clone());
{ let __nm_s = t_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_108 = __f0;
t_109 = k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3();
t_110 = t_109;
t_112 = 0u64;
t_113 = (v_108.len() as u64);
'l_L_114: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_112) >= (t_113)) as u8)) != 0 {
break 'l_L_114;
} else {
}
t_111 = v_108[__nm_ix(t_112)].clone();
{ let __nm_s = t_110.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_115 = k_strata_types_RecordId_eq_5262f089_u(t_111.f_0.clone(), x_6.clone());
t_116 = ((t_115) ^ (1u8));
if (t_116) != 0 {
r_117 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_111)) };
} else {
r_117 = k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3();
}
r_119 = r_117;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_118 = __f0.clone();
r_119 = t_110;
}
_ => {
__nm_trap();
}
}
}
t_110 = r_119;
t_112 = (t_112).wrapping_add(1u64);
}
x_120 = t_110;
{ let __nm_s = x_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
t_121 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_122 = __nm_cat(t_121, &*{x_62.clone()});
t_123 = k_strata_kernel_rules_validate_record_0aafab07_u_k06253bb4();
r_141 = k_strata_kernel_rules_Validation_pass_d5a88897_u(x_106, t_122, t_123);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_124 = __f0;
t_125 = k_strata_kernel_read_visible_a84b410e_u(x_0.clone(), a5.clone(), v_124.clone(), a6.clone());
if (t_125) != 0 {
t_126 = k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93();
t_127 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_128 = __nm_cat(t_127, &*{x_62.clone()});
t_129 = k_strata_kernel_rules_validate_record_0aafab07_u_k446e00fe();
t_130 = v_124.f_0.f_0;
t_131 = __nm_bofu(((t_130) as u128));
t_132 = __nm_bdec(t_131);
t_133 = k_strata_kernel_rules_validate_record_0aafab07_u_k5a5ce336();
t_134 = __nm_cat(t_132, &*{t_133});
t_135 = __nm_cat(t_129, &*{t_134});
r_140 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_106, t_126, t_128, t_135);
} else {
t_136 = k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93();
t_137 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_138 = __nm_cat(t_137, &*{x_62.clone()});
t_139 = k_strata_kernel_rules_validate_record_0aafab07_u_k4e330862();
r_140 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_106, t_136, t_138, t_139);
}
r_141 = r_140;
}
_ => {
__nm_trap();
}
}
}
r_143 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(r_141)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_142 = __f0;
r_143 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_142)) };
}
_ => {
__nm_trap();
}
}
}
r_144 = r_143;
} else {
r_144 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(x_106)) };
}
{ let __nm_s = r_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_145 = __f0;
t_146 = k_strata_kernel_types_FieldType_ref_target_01044950(t_53.f_2);
{ let __nm_s = t_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_187 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_145)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_147 = __f0;
t_148 = k_strata_kernel_types_refs_in_8ba8161a(x_58);
t_149 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_145)) };
t_150 = t_149;
t_152 = 0u64;
t_153 = (t_148.len() as u64);
'l_L_154: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_152) >= (t_153)) as u8)) != 0 {
break 'l_L_154;
} else {
}
t_151 = t_148[__nm_ix(t_152)].clone();
{ let __nm_s = t_150;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_155 = __f0;
t_156 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), v_147.f_0.clone(), t_151.clone());
{ let __nm_s = t_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_157 = __f0;
{ let __nm_s = v_157;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
t_158 = k_strata_kernel_rules_validate_record_0aafab07_u_k2985d24b();
t_159 = k_strata_kernel_rules_validate_record_0aafab07_u_k8444a1e0();
t_160 = __nm_cat(t_159, &*{x_62.clone()});
t_161 = v_147.f_0.f_0.clone();
t_162 = k_strata_kernel_rules_validate_record_0aafab07_u_k570828f3();
t_163 = __nm_bofu(((t_151.f_0) as u128));
t_164 = __nm_bdec(t_163);
t_165 = k_strata_kernel_rules_validate_record_0aafab07_u_k2b391e9b();
t_166 = __nm_cat(t_164, &*{t_165});
t_167 = __nm_cat(t_162, &*{t_166});
t_168 = __nm_cat(t_161, &*{t_167});
t_169 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_155, t_158, t_160, t_168);
r_182 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_169)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_170 = __f0;
t_171 = k_strata_kernel_rules_validate_record_0aafab07_u_k8444a1e0();
t_172 = __nm_cat(t_171, &*{x_62.clone()});
t_173 = v_147.f_0.f_0.clone();
t_174 = k_strata_kernel_rules_validate_record_0aafab07_u_k570828f3();
t_175 = __nm_bofu(((t_151.f_0) as u128));
t_176 = __nm_bdec(t_175);
t_177 = k_strata_kernel_rules_validate_record_0aafab07_u_k88f2a789();
t_178 = __nm_cat(t_176, &*{t_177});
t_179 = __nm_cat(t_174, &*{t_178});
t_180 = __nm_cat(t_173, &*{t_179});
t_181 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_155, t_172, t_180);
r_182 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_181)) };
}
_ => {
__nm_trap();
}
}
}
r_184 = r_182;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_183 = __f0;
r_184 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_183)) };
}
_ => {
__nm_trap();
}
}
}
r_186 = r_184;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_185 = __f0;
r_186 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_185)) };
}
_ => {
__nm_trap();
}
}
}
t_150 = r_186;
t_152 = (t_152).wrapping_add(1u64);
}
r_187 = t_150;
}
_ => {
__nm_trap();
}
}
}
r_189 = r_187;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_188 = __f0;
r_189 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_188)) };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
}
r_191 = r_190;
}
r_197 = r_191;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_192 = __f0;
t_193 = k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928();
t_194 = k_strata_kernel_rules_validate_record_0aafab07_u_k484c7c34();
t_195 = __nm_cat(t_194, &*{x_62});
t_196 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_74, t_193, t_195, v_192);
r_197 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_196)) };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_197;
}
r_200 = r_198;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_199 = __f0;
r_200 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_199)) };
}
_ => {
__nm_trap();
}
}
}
t_52 = r_200;
t_54 = (t_54).wrapping_add(1u64);
}
t_201 = t_52;
t_203 = 0u64;
t_204 = (t_12.len() as u64);
'l_L_205: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_203) >= (t_204)) as u8)) != 0 {
break 'l_L_205;
} else {
}
t_202 = t_12[__nm_ix(t_203)].clone();
{ let __nm_s = t_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_206 = __f0;
t_207 = k_strata_kernel_rules_validate_record_0aafab07_u_kbee29186();
t_208 = t_207;
t_210 = 0u64;
t_211 = (t_202.f_1.len() as u64);
'l_L_212: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_210) >= (t_211)) as u8)) != 0 {
break 'l_L_212;
} else {
}
t_209 = t_202.f_1[__nm_ix(t_210)].clone();
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7450b5e::C0 => {
r_220 = k_strata_kernel_rules_validate_record_0aafab07_u_k5831656e();
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_213 = __f0;
t_214 = k_strata_kernel_state_Record_get_4ef205d7_u(a3.clone(), t_209.clone());
t_215 = k_strata_kernel_types_Value_is_null_1f043704(t_214);
if (t_215) != 0 {
r_219 = k_strata_kernel_rules_validate_record_0aafab07_u_k5831656e();
} else {
t_216 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_217 = k_strata_kernel_state_Record_get_4ef205d7_u(a3.clone(), t_209.clone());
t_218 = k_std_map_insert_a112722b_u(t_216, v_213, t_209, t_217);
r_219 = Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C1(t_218)) };
}
r_220 = r_219;
}
_ => {
__nm_trap();
}
}
}
t_208 = r_220;
t_210 = (t_210).wrapping_add(1u64);
}
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7450b5e::C0 => {
r_273 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_206)) };
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_221 = __f0;
t_222 = k_strata_kernel_rules_Lookup_by_fields_172f92bc_u(a0.clone(), x_1.clone(), v_221);
{ let __nm_s = t_222;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_223 = __f0;
t_224 = k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3();
t_225 = t_224;
t_227 = 0u64;
t_228 = (v_223.len() as u64);
'l_L_229: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_227) >= (t_228)) as u8)) != 0 {
break 'l_L_229;
} else {
}
t_226 = v_223[__nm_ix(t_227)].clone();
{ let __nm_s = t_225.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_230 = k_strata_types_RecordId_eq_5262f089_u(t_226.f_0.clone(), x_6.clone());
t_231 = ((t_230) ^ (1u8));
if (t_231) != 0 {
r_232 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_226)) };
} else {
r_232 = k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3();
}
r_234 = r_232;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_233 = __f0.clone();
r_234 = t_225;
}
_ => {
__nm_trap();
}
}
}
t_225 = r_234;
t_227 = (t_227).wrapping_add(1u64);
}
x_235 = t_225;
{ let __nm_s = x_235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
t_236 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_237 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_238 = t_202.f_0.f_0;
t_239 = __nm_cat(t_237, &*{t_238});
t_240 = __nm_cat(x_2.clone(), &*{t_239});
t_241 = __nm_cat(t_236, &*{t_240});
t_242 = k_strata_kernel_rules_validate_record_0aafab07_u_k1be093a7();
r_270 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_206, t_241, t_242);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_243 = __f0;
t_244 = k_strata_kernel_read_visible_a84b410e_u(x_0.clone(), a5.clone(), v_243.clone(), a6.clone());
if (t_244) != 0 {
t_245 = k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93();
t_246 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_247 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_248 = t_202.f_0.f_0;
t_249 = __nm_cat(t_247, &*{t_248});
t_250 = __nm_cat(x_2.clone(), &*{t_249});
t_251 = __nm_cat(t_246, &*{t_250});
t_252 = k_strata_kernel_rules_validate_record_0aafab07_u_kc04256ea();
t_253 = v_243.f_0.f_0;
t_254 = __nm_bofu(((t_253) as u128));
t_255 = __nm_bdec(t_254);
t_256 = k_strata_kernel_rules_validate_record_0aafab07_u_k79b03224();
t_257 = __nm_cat(t_255, &*{t_256});
t_258 = __nm_cat(t_252, &*{t_257});
t_259 = __nm_cat(t_202.f_2, &*{t_258});
r_269 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_206, t_245, t_251, t_259);
} else {
t_260 = k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93();
t_261 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_262 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_263 = t_202.f_0.f_0;
t_264 = __nm_cat(t_262, &*{t_263});
t_265 = __nm_cat(x_2.clone(), &*{t_264});
t_266 = __nm_cat(t_261, &*{t_265});
t_267 = k_strata_kernel_rules_validate_record_0aafab07_u_k73185e30();
t_268 = __nm_cat(t_202.f_2, &*{t_267});
r_269 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_206, t_260, t_266, t_268);
}
r_270 = r_269;
}
_ => {
__nm_trap();
}
}
}
r_272 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(r_270)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_271 = __f0;
r_272 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_271)) };
}
_ => {
__nm_trap();
}
}
}
r_273 = r_272;
}
_ => {
__nm_trap();
}
}
}
r_275 = r_273;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_274 = __f0;
r_275 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_274)) };
}
_ => {
__nm_trap();
}
}
}
t_201 = r_275;
t_203 = (t_203).wrapping_add(1u64);
}
t_276 = t_201;
t_278 = 0u64;
t_279 = (t_11.len() as u64);
'l_L_280: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_278) >= (t_279)) as u8)) != 0 {
break 'l_L_280;
} else {
}
t_277 = t_11[__nm_ix(t_278)].clone();
{ let __nm_s = t_276;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_281 = __f0;
t_282 = k_strata_kernel_state_Record_get_4ef205d7_u(a3.clone(), t_277.f_2.clone());
{ let __nm_s = t_282;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_281)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_283 = __f0;
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_281)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_284 = __f0;
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_281)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_285 = __f0;
x_286 = k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(t_277.clone());
t_287 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_288 = k_std_set_has_d3ea80de_u(t_287, x_286, v_285.clone());
if (t_288) != 0 {
t_289 = k_strata_kernel_rules_validate_record_0aafab07_u_k9d82f5b0();
t_290 = t_277.f_0.f_0;
t_291 = __nm_cat(t_289, &*{t_290});
t_292 = k_strata_kernel_rules_validate_record_0aafab07_u_k6ea105a9();
t_293 = __nm_cat(v_285, &*{t_292});
r_300 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_281, t_291, t_293);
} else {
t_294 = k_strata_kernel_rules_validate_record_0aafab07_u_ka0dcb426();
t_295 = k_strata_kernel_rules_validate_record_0aafab07_u_k9d82f5b0();
t_296 = t_277.f_0.f_0;
t_297 = __nm_cat(t_295, &*{t_296});
t_298 = k_strata_kernel_rules_validate_record_0aafab07_u_ka0ef953b();
t_299 = __nm_cat(v_285, &*{t_298});
r_300 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_281, t_294, t_297, t_299);
}
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(r_300)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_301 = __f0;
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_281)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_302 = __f0;
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_281)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_303 = __f0;
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_281)) };
}
_ => {
__nm_trap();
}
}
}
r_306 = r_304;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_305 = __f0;
r_306 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_305)) };
}
_ => {
__nm_trap();
}
}
}
t_276 = r_306;
t_278 = (t_278).wrapping_add(1u64);
}
{ let __nm_s = t_276;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_307 = __f0;
t_308 = __nm_bofu((((v_307.f_1.len() as u64)) as u128));
t_309 = Big::S(0i64);
t_310 = __nm_beq(t_308, t_309);
if (t_310) != 0 {
x_311 = k_strata_kernel_rules_roles_of_b70b3808_u(x_0, a5.clone());
t_312 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a3.clone())) };
t_313 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a3)) };
t_314 = k_std_map_empty_a5915e25();
t_315 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_316 = Tstrata_kernel_expr_Env { f_0: t_312, f_1: a4, f_2: t_313, f_3: t_314, f_4: a6, f_5: a5, f_6: x_311, f_7: t_315 };
t_317 = k_std_map_values_8ee93d36(x_4);
t_318 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_307)) };
t_319 = t_318;
t_321 = 0u64;
t_322 = (t_317.len() as u64);
'l_L_323: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_321) >= (t_322)) as u8)) != 0 {
break 'l_L_323;
} else {
}
t_320 = t_317[__nm_ix(t_321)].clone();
{ let __nm_s = t_319;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_324 = __f0;
x_325 = k_strata_kernel_expr_eval_1a19cd7b_u(t_320.f_1.clone(), x_316.clone());
t_326 = k_strata_kernel_rules_validate_record_0aafab07_u_kc368af49();
t_327 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_328 = t_320.f_0.f_0;
t_329 = __nm_cat(t_327, &*{t_328});
t_330 = __nm_cat(x_2.clone(), &*{t_329});
x_331 = __nm_cat(t_326, &*{t_330});
{ let __nm_s = x_325;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_332 = __f0;
{ let __nm_s = v_332;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_339 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_333 = __f0;
r_339 = ((v_333) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_334 = __f0;
r_339 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_335 = __f0;
r_339 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_336 = __f0;
r_339 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_337 = __f0;
r_339 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_338 = __f0;
r_339 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_339) != 0 {
t_340 = k_strata_kernel_rules_validate_record_0aafab07_u_kfe40659f();
t_341 = k_strata_kernel_rules_validate_record_0aafab07_u_k298b56c2();
t_342 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_320.f_1);
t_343 = k_strata_kernel_rules_validate_record_0aafab07_u_k372a6c29();
t_344 = __nm_cat(t_342, &*{t_343});
t_345 = __nm_cat(t_341, &*{t_344});
t_346 = __nm_cat(t_320.f_2, &*{t_345});
t_347 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_324, t_340, x_331, t_346);
r_350 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_347)) };
} else {
t_348 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_320.f_1);
t_349 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_324, x_331, t_348);
r_350 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_349)) };
}
r_361 = r_350;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_351 = __f0;
t_352 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_320.f_1.clone(), x_316.clone());
{ let __nm_s = t_352;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_353 = k_strata_kernel_rules_validate_record_0aafab07_u_k95708fc0();
t_354 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_320.f_1);
t_355 = k_strata_kernel_rules_validate_record_0aafab07_u_k6caee88a();
t_356 = __nm_cat(t_355, &*{v_351.f_0});
t_357 = __nm_cat(t_354, &*{t_356});
t_358 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_324, t_353, x_331, t_357);
r_360 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_358)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_359 = __f0;
r_360 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_359)) };
}
_ => {
__nm_trap();
}
}
}
r_361 = r_360;
}
_ => {
__nm_trap();
}
}
}
r_363 = r_361;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_362 = __f0;
r_363 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_362)) };
}
_ => {
__nm_trap();
}
}
}
t_319 = r_363;
t_321 = (t_321).wrapping_add(1u64);
}
r_364 = t_319;
} else {
r_364 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_307)) };
}
r_366 = r_364;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_365 = __f0;
r_366 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_365)) };
}
_ => {
__nm_trap();
}
}
}
return r_366;
}

fn k_strata_kernel_rules_validate_record_0aafab07_u_k06253bb4__nm_init() -> Arc<String> {
return Arc::new(String::from("no other record has this value"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k06253bb4() -> Arc<String> { __nm_konst(17768308217972808922u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k06253bb4", k_strata_kernel_rules_validate_record_0aafab07_u_k06253bb4__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k0f223210__nm_init() -> Arc<String> {
return Arc::new(String::from("type:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k0f223210() -> Arc<String> { __nm_konst(13341947786540735472u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k0f223210", k_strata_kernel_rules_validate_record_0aafab07_u_k0f223210__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C12) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93() -> Tstrata_types_ErrorKind { __nm_konst(11497081579761187548u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93", k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k1be093a7__nm_init() -> Arc<String> {
return Arc::new(String::from("no other record has these values"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k1be093a7() -> Arc<String> { __nm_konst(3266561397098108283u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k1be093a7", k_strata_kernel_rules_validate_record_0aafab07_u_k1be093a7__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k235313d9__nm_init() -> Arc<String> {
return Arc::new(String::from("no such field"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k235313d9() -> Arc<String> { __nm_konst(7360058095529739320u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k235313d9", k_strata_kernel_rules_validate_record_0aafab07_u_k235313d9__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k2985d24b__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C13) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k2985d24b() -> Tstrata_types_ErrorKind { __nm_konst(10509733872857901491u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k2985d24b", k_strata_kernel_rules_validate_record_0aafab07_u_k2985d24b__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k298b56c2__nm_init() -> Arc<String> {
return Arc::new(String::from(" ["));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k298b56c2() -> Arc<String> { __nm_konst(14546055837919138789u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k298b56c2", k_strata_kernel_rules_validate_record_0aafab07_u_k298b56c2__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k2b391e9b__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not exist"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k2b391e9b() -> Arc<String> { __nm_konst(5479048724049318667u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k2b391e9b", k_strata_kernel_rules_validate_record_0aafab07_u_k2b391e9b__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k372a6c29__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k372a6c29() -> Arc<String> { __nm_konst(13919200647036285083u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k372a6c29", k_strata_kernel_rules_validate_record_0aafab07_u_k372a6c29__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k427834a2__nm_init() -> Arc<String> {
return Arc::new(String::from("limit:record:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k427834a2() -> Arc<String> { __nm_konst(6895616357985638239u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k427834a2", k_strata_kernel_rules_validate_record_0aafab07_u_k427834a2__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928() -> Tstrata_types_ErrorKind { __nm_konst(11652616230393940422u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928", k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k446e00fe__nm_init() -> Arc<String> {
return Arc::new(String::from("record "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k446e00fe() -> Arc<String> { __nm_konst(2442021931857528211u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k446e00fe", k_strata_kernel_rules_validate_record_0aafab07_u_k446e00fe__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k47fac581__nm_init() -> Tstrata_types_Result_bdeb424f {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_1 = Arc::new(Vec::<Tstrata_kernel_rules_Failure>::new());
t_2 = Tstrata_kernel_rules_Validation { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_2)) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k47fac581() -> Tstrata_types_Result_bdeb424f { __nm_konst(689587416955492919u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k47fac581", k_strata_kernel_rules_validate_record_0aafab07_u_k47fac581__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k484c7c34__nm_init() -> Arc<String> {
return Arc::new(String::from("limit:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k484c7c34() -> Arc<String> { __nm_konst(16502883511310071625u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k484c7c34", k_strata_kernel_rules_validate_record_0aafab07_u_k484c7c34__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k49cbffca__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k49cbffca() -> Tstrata_types_ErrorKind { __nm_konst(2519670481250134221u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k49cbffca", k_strata_kernel_rules_validate_record_0aafab07_u_k49cbffca__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k4e330862__nm_init() -> Arc<String> {
return Arc::new(String::from("another record already has this value"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k4e330862() -> Arc<String> { __nm_konst(14786918657188846762u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k4e330862", k_strata_kernel_rules_validate_record_0aafab07_u_k4e330862__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83() -> Arc<String> { __nm_konst(12648985841339310438u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83", k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k570828f3__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k570828f3() -> Arc<String> { __nm_konst(18162859035872547276u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k570828f3", k_strata_kernel_rules_validate_record_0aafab07_u_k570828f3__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k5831656e__nm_init() -> Tstd_Option_d7450b5e {
return Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C0) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k5831656e() -> Tstd_Option_d7450b5e { __nm_konst(13836338373909344757u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k5831656e", k_strata_kernel_rules_validate_record_0aafab07_u_k5831656e__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k5a5ce336__nm_init() -> Arc<String> {
return Arc::new(String::from(" already has this value"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k5a5ce336() -> Arc<String> { __nm_konst(4820333335766522431u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k5a5ce336", k_strata_kernel_rules_validate_record_0aafab07_u_k5a5ce336__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k6117eefa__nm_init() -> Arc<String> {
return Arc::new(String::from("a value is required"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k6117eefa() -> Arc<String> { __nm_konst(4934493982806179623u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k6117eefa", k_strata_kernel_rules_validate_record_0aafab07_u_k6117eefa__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k64c67119__nm_init() -> Arc<String> {
return Arc::new(String::from("field:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k64c67119() -> Arc<String> { __nm_konst(5955572065261442148u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k64c67119", k_strata_kernel_rules_validate_record_0aafab07_u_k64c67119__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k6563ec63__nm_init() -> Arc<String> {
return Arc::new(String::from("a value in a unique field is at most "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k6563ec63() -> Arc<String> { __nm_konst(16113791944114492179u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k6563ec63", k_strata_kernel_rules_validate_record_0aafab07_u_k6563ec63__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k6caee88a__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k6caee88a() -> Arc<String> { __nm_konst(11703012978360434160u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k6caee88a", k_strata_kernel_rules_validate_record_0aafab07_u_k6caee88a__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k6ea105a9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a state"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k6ea105a9() -> Arc<String> { __nm_konst(14207666339974927089u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k6ea105a9", k_strata_kernel_rules_validate_record_0aafab07_u_k6ea105a9__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k73185e30__nm_init() -> Arc<String> {
return Arc::new(String::from(": another record already has these values"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k73185e30() -> Arc<String> { __nm_konst(9744346839654859500u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k73185e30", k_strata_kernel_rules_validate_record_0aafab07_u_k73185e30__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k79b03224__nm_init() -> Arc<String> {
return Arc::new(String::from(" already has these values"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k79b03224() -> Arc<String> { __nm_konst(5092462513376404459u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k79b03224", k_strata_kernel_rules_validate_record_0aafab07_u_k79b03224__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k7c510f29__nm_init() -> Arc<String> {
return Arc::new(String::from("limit:unique:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k7c510f29() -> Arc<String> { __nm_konst(131200516161752893u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k7c510f29", k_strata_kernel_rules_validate_record_0aafab07_u_k7c510f29__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6__nm_init() -> Arc<String> {
return Arc::new(String::from("unique:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6() -> Arc<String> { __nm_konst(13934537189306124798u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6", k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k840af07d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C5) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k840af07d() -> Tstrata_types_ErrorKind { __nm_konst(2798117800988751030u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k840af07d", k_strata_kernel_rules_validate_record_0aafab07_u_k840af07d__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k8444a1e0__nm_init() -> Arc<String> {
return Arc::new(String::from("reference:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k8444a1e0() -> Arc<String> { __nm_konst(16134791344714748516u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k8444a1e0", k_strata_kernel_rules_validate_record_0aafab07_u_k8444a1e0__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k88d48ad1__nm_init() -> Arc<String> {
return Arc::new(String::from("required:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k88d48ad1() -> Arc<String> { __nm_konst(1863592150660588144u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k88d48ad1", k_strata_kernel_rules_validate_record_0aafab07_u_k88d48ad1__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k88f2a789__nm_init() -> Arc<String> {
return Arc::new(String::from(" exists"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k88f2a789() -> Arc<String> { __nm_konst(2038154512732451379u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k88f2a789", k_strata_kernel_rules_validate_record_0aafab07_u_k88f2a789__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k94aae7a2__nm_init() -> Arc<String> {
return Arc::new(String::from("a record of "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k94aae7a2() -> Arc<String> { __nm_konst(7797608295426506087u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k94aae7a2", k_strata_kernel_rules_validate_record_0aafab07_u_k94aae7a2__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k95708fc0__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k95708fc0() -> Tstrata_types_ErrorKind { __nm_konst(9744397181888756577u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k95708fc0", k_strata_kernel_rules_validate_record_0aafab07_u_k95708fc0__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k97f15be3__nm_init() -> Arc<String> {
return Arc::new(String::from("present"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k97f15be3() -> Arc<String> { __nm_konst(11480227023452452442u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k97f15be3", k_strata_kernel_rules_validate_record_0aafab07_u_k97f15be3__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3() -> Tstd_Option_f8e46209 { __nm_konst(10794211315328135856u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3", k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k9d82f5b0__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow_state:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k9d82f5b0() -> Arc<String> { __nm_konst(8748704484951080082u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k9d82f5b0", k_strata_kernel_rules_validate_record_0aafab07_u_k9d82f5b0__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_ka0dcb426__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_ka0dcb426() -> Tstrata_types_ErrorKind { __nm_konst(11395321032296334339u64, "k_strata_kernel_rules_validate_record_0aafab07_u_ka0dcb426", k_strata_kernel_rules_validate_record_0aafab07_u_ka0dcb426__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_ka0ef953b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a state"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_ka0ef953b() -> Arc<String> { __nm_konst(13440881487370051603u64, "k_strata_kernel_rules_validate_record_0aafab07_u_ka0ef953b", k_strata_kernel_rules_validate_record_0aafab07_u_ka0ef953b__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_ka6c86450__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes is larger than the maximum of "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_ka6c86450() -> Arc<String> { __nm_konst(18207506433724322772u64, "k_strata_kernel_rules_validate_record_0aafab07_u_ka6c86450", k_strata_kernel_rules_validate_record_0aafab07_u_ka6c86450__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kbee29186__nm_init() -> Tstd_Option_d7450b5e {
let mut t_0: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_std_map_empty_4af37d18();
return Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C1(t_0)) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kbee29186() -> Tstd_Option_d7450b5e { __nm_konst(6305442283326538475u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kbee29186", k_strata_kernel_rules_validate_record_0aafab07_u_kbee29186__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kc04256ea__nm_init() -> Arc<String> {
return Arc::new(String::from(": record "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kc04256ea() -> Arc<String> { __nm_konst(10335849520049473035u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kc04256ea", k_strata_kernel_rules_validate_record_0aafab07_u_kc04256ea__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kc368af49__nm_init() -> Arc<String> {
return Arc::new(String::from("constraint:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kc368af49() -> Arc<String> { __nm_konst(1458089155076188563u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kc368af49", k_strata_kernel_rules_validate_record_0aafab07_u_kc368af49__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kc9dcdda3__nm_init() -> Arc<String> {
return Arc::new(String::from("expected "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kc9dcdda3() -> Arc<String> { __nm_konst(9768352822506402111u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kc9dcdda3", k_strata_kernel_rules_validate_record_0aafab07_u_kc9dcdda3__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kd6f0955f__nm_init() -> Arc<String> {
return Arc::new(String::from(", found "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kd6f0955f() -> Arc<String> { __nm_konst(1510365619174386103u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kd6f0955f", k_strata_kernel_rules_validate_record_0aafab07_u_kd6f0955f__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kd7231710__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C10) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kd7231710() -> Tstrata_types_ErrorKind { __nm_konst(12211127953957900852u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kd7231710", k_strata_kernel_rules_validate_record_0aafab07_u_kd7231710__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_ke79cf139__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes encoded"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_ke79cf139() -> Arc<String> { __nm_konst(6807999815463724883u64, "k_strata_kernel_rules_validate_record_0aafab07_u_ke79cf139", k_strata_kernel_rules_validate_record_0aafab07_u_ke79cf139__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kfe40659f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kfe40659f() -> Tstrata_types_ErrorKind { __nm_konst(17606726586335684898u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kfe40659f", k_strata_kernel_rules_validate_record_0aafab07_u_kfe40659f__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut x_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Big = Big::default();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Big = Big::default();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut x_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Big = Big::default();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Big = Big::default();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut x_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Big = Big::default();
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Big = Big::default();
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut x_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_51: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut v_55: u32 = 0u32;
let mut t_56: u8 = 0u8;
let mut t_57: u32 = 0u32;
let mut t_58: u8 = 0u8;
let mut t_59: u8 = 0u8;
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: u32 = 0u32;
let mut t_66: Big = Big::default();
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut x_69: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_70: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_72: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_74: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_76: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_78: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_80: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_81: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_82: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_83: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_84: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_85: u8 = 0u8;
let mut t_86: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut r_87: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut r_88: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut v_89: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_90: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut r_91: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut x_92: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut v_93: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut t_94: u8 = 0u8;
let mut r_95: u8 = 0u8;
let mut t_96: u8 = 0u8;
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut x_107: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_109: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_110: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_111: u8 = 0u8;
let mut t_112: u8 = 0u8;
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut x_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_122: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_123: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_124: u8 = 0u8;
let mut t_125: u32 = 0u32;
let mut t_126: u8 = 0u8;
let mut t_127: u8 = 0u8;
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: u32 = 0u32;
let mut t_134: Big = Big::default();
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut x_137: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_138: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_139: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_140: Big = Big::default();
let mut t_141: Big = Big::default();
let mut t_142: u8 = 0u8;
let mut t_143: u8 = 0u8;
let mut v_144: u32 = 0u32;
let mut r_145: u8 = 0u8;
let mut t_146: u8 = 0u8;
let mut v_147: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut r_148: u8 = 0u8;
let mut t_149: u8 = 0u8;
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut x_155: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_156: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_157: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_158: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_159: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_160: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_161: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_162: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_163: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_164: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_165: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_166: u64 = 0u64;
let mut t_167: u64 = 0u64;
let mut t_169: Big = Big::default();
let mut t_170: Big = Big::default();
let mut t_171: u8 = 0u8;
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Big = Big::default();
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Big = Big::default();
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut x_185: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_186: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_187: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_188: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_189: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_190: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_191: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_192: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_193: u64 = 0u64;
let mut t_194: u64 = 0u64;
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut x_200: Arc<String> = Arc::new(String::new());
let mut t_201: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_202: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_203: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_204: u8 = 0u8;
let mut t_205: u8 = 0u8;
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut x_210: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_211: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_212: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_213: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_214: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_215: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_216: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_217: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_218: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_219: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_220: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_221: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_222: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_223: u64 = 0u64;
let mut v_224: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_225: u8 = 0u8;
let mut t_226: Arc<String> = Arc::new(String::new());
let mut t_227: Arc<String> = Arc::new(String::new());
let mut x_228: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_229: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_230: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Arc<String> = Arc::new(String::new());
let mut x_233: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_234: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_235: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_236: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_237: u64 = 0u64;
let mut v_238: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_239: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_240: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_241: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_242: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_243: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_244: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_245: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_246: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_247: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut t_251: Arc<String> = Arc::new(String::new());
let mut x_252: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_253: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_254: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_255: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_256: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_257: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_258: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_259: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_260: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_261: u8 = 0u8;
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut x_268: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_269: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_270: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_271: Arc<String> = Arc::new(String::new());
let mut t_272: Arc<String> = Arc::new(String::new());
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Arc<String> = Arc::new(String::new());
let mut x_275: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_276: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_277: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_278: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_279: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_280: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_281: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_282: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_283: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_284: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_285: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_286: u64 = 0u64;
let mut t_287: u64 = 0u64;
let mut t_289: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_290: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_291: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_292: u8 = 0u8;
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Arc<String> = Arc::new(String::new());
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Arc<String> = Arc::new(String::new());
let mut t_301: Arc<String> = Arc::new(String::new());
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut x_304: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_305: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_306: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_307: Arc<String> = Arc::new(String::new());
let mut t_308: Arc<String> = Arc::new(String::new());
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Arc<String> = Arc::new(String::new());
let mut t_311: Arc<String> = Arc::new(String::new());
let mut t_312: Arc<String> = Arc::new(String::new());
let mut t_313: Arc<String> = Arc::new(String::new());
let mut t_314: Arc<String> = Arc::new(String::new());
let mut t_315: Arc<String> = Arc::new(String::new());
let mut x_316: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_317: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_318: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_319: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_320: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_321: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_322: u8 = 0u8;
let mut t_326: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>);
let mut t_327: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_328: u8 = 0u8;
let mut t_329: u8 = 0u8;
let mut t_330: Arc<String> = Arc::new(String::new());
let mut t_331: Arc<String> = Arc::new(String::new());
let mut t_332: Arc<String> = Arc::new(String::new());
let mut x_333: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_334: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_335: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_336: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_337: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_338: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_339: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
let mut t_340: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_341: Tstd_Tuple2_d72919e0 = Tstd_Tuple2_d72919e0::__nm_zero();
let mut t_342: u64 = 0u64;
let mut t_343: u64 = 0u64;
let mut t_345: Arc<String> = Arc::new(String::new());
let mut t_346: Arc<String> = Arc::new(String::new());
let mut x_347: Arc<String> = Arc::new(String::new());
let mut t_348: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_349: u8 = 0u8;
let mut t_350: u8 = 0u8;
let mut t_351: Arc<String> = Arc::new(String::new());
let mut t_352: Arc<String> = Arc::new(String::new());
let mut x_353: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_354: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_355: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_356: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_357: u8 = 0u8;
let mut t_358: Arc<String> = Arc::new(String::new());
let mut t_359: Arc<String> = Arc::new(String::new());
let mut x_360: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_361: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_362: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_363: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_364: Tstrata_types_Permission = Tstrata_types_Permission::__nm_zero();
let mut t_365: u64 = 0u64;
let mut t_366: u64 = 0u64;
let mut v_368: Arc<String> = Arc::new(String::new());
let mut t_369: Arc<String> = Arc::new(String::new());
let mut t_370: Big = Big::default();
let mut t_371: Big = Big::default();
let mut t_372: u8 = 0u8;
let mut t_373: Arc<String> = Arc::new(String::new());
let mut t_374: Arc<String> = Arc::new(String::new());
let mut x_375: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_376: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_377: Arc<String> = Arc::new(String::new());
let mut t_378: Arc<String> = Arc::new(String::new());
let mut t_379: Arc<String> = Arc::new(String::new());
let mut t_380: Arc<String> = Arc::new(String::new());
let mut x_381: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_382: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_383: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_384: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_385: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_386: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_387: Tstd_Set_ce3f58bf = Tstd_Set_ce3f58bf::__nm_zero();
let mut t_388: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_389: u8 = 0u8;
let mut t_390: u8 = 0u8;
let mut t_391: Arc<String> = Arc::new(String::new());
let mut t_392: Arc<String> = Arc::new(String::new());
let mut t_393: Arc<String> = Arc::new(String::new());
let mut x_394: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_395: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_396: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_397: Big = Big::default();
let mut t_398: Big = Big::default();
let mut t_399: u8 = 0u8;
let mut t_400: Arc<String> = Arc::new(String::new());
let mut t_401: Arc<String> = Arc::new(String::new());
let mut t_402: Arc<String> = Arc::new(String::new());
let mut t_403: Arc<String> = Arc::new(String::new());
let mut t_404: Arc<String> = Arc::new(String::new());
let mut x_405: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_406: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_407: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_408: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_409: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_410: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_411: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_412: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_413: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_414: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_415: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_416: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_417: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_418: u64 = 0u64;
let mut t_419: u64 = 0u64;
let mut t_421: Arc<String> = Arc::new(String::new());
let mut t_422: Arc<String> = Arc::new(String::new());
let mut x_423: Arc<String> = Arc::new(String::new());
let mut t_424: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_425: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_426: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_427: u64 = 0u64;
let mut t_428: u64 = 0u64;
let mut t_430: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_431: u8 = 0u8;
let mut t_432: u8 = 0u8;
let mut t_433: Arc<String> = Arc::new(String::new());
let mut t_434: Arc<String> = Arc::new(String::new());
let mut t_435: Arc<String> = Arc::new(String::new());
let mut x_436: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_437: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_438: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_439: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_440: u8 = 0u8;
let mut t_441: Arc<String> = Arc::new(String::new());
let mut t_442: Arc<String> = Arc::new(String::new());
let mut x_443: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_444: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_445: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_446: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_447: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_448: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_449: Arc<Vec<Tstrata_types_InvitationDef>> = Arc::new(Vec::new());
let mut t_450: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_451: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut t_452: u64 = 0u64;
let mut t_453: u64 = 0u64;
let mut t_455: Arc<String> = Arc::new(String::new());
let mut t_456: Arc<String> = Arc::new(String::new());
let mut x_457: Arc<String> = Arc::new(String::new());
let mut t_458: Big = Big::default();
let mut t_459: Big = Big::default();
let mut t_460: u8 = 0u8;
let mut t_461: Arc<String> = Arc::new(String::new());
let mut t_462: Arc<String> = Arc::new(String::new());
let mut x_463: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_464: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_465: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_466: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_467: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_468: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_469: u64 = 0u64;
let mut t_470: u64 = 0u64;
let mut t_472: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_473: u8 = 0u8;
let mut t_474: u8 = 0u8;
let mut t_475: Arc<String> = Arc::new(String::new());
let mut t_476: Arc<String> = Arc::new(String::new());
let mut t_477: Arc<String> = Arc::new(String::new());
let mut x_478: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_479: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_480: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_481: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_482: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_483: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_484: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_485: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_486: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_487: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_488: u64 = 0u64;
let mut t_489: u64 = 0u64;
let mut t_491: Arc<String> = Arc::new(String::new());
let mut t_492: Arc<String> = Arc::new(String::new());
let mut x_493: Arc<String> = Arc::new(String::new());
let mut t_494: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_495: u8 = 0u8;
let mut t_496: u8 = 0u8;
let mut t_497: Arc<String> = Arc::new(String::new());
let mut t_498: Arc<String> = Arc::new(String::new());
let mut t_499: Arc<String> = Arc::new(String::new());
let mut t_500: Arc<String> = Arc::new(String::new());
let mut x_501: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_502: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_503: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_504: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_505: u8 = 0u8;
let mut t_506: Arc<String> = Arc::new(String::new());
let mut t_507: Arc<String> = Arc::new(String::new());
let mut x_508: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_509: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_510: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_511: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_512: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_513: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_514: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_515: Tstd_Option_2433a560 = Tstd_Option_2433a560::__nm_zero();
let mut v_516: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_517: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_518: Tstd_Option_2433a560 = Tstd_Option_2433a560::__nm_zero();
let mut x_519: Tstd_Option_2433a560 = Tstd_Option_2433a560::__nm_zero();
let mut v_520: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_521: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_522: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_523: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_524: u8 = 0u8;
let mut t_525: Arc<String> = Arc::new(String::new());
let mut t_526: Arc<String> = Arc::new(String::new());
let mut t_527: Arc<String> = Arc::new(String::new());
let mut x_528: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_529: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_530: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_531: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_532: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_533: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_534: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_535: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_536: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_537: u8 = 0u8;
let mut x_538: u8 = 0u8;
let mut t_539: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_540: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_541: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_542: u64 = 0u64;
let mut t_543: u64 = 0u64;
let mut r_545: u8 = 0u8;
let mut t_546: u8 = 0u8;
let mut t_547: u8 = 0u8;
let mut t_548: Arc<String> = Arc::new(String::new());
let mut t_549: Arc<String> = Arc::new(String::new());
let mut t_550: Arc<String> = Arc::new(String::new());
let mut t_551: Arc<String> = Arc::new(String::new());
let mut t_552: Arc<String> = Arc::new(String::new());
let mut t_553: Arc<String> = Arc::new(String::new());
let mut x_554: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_555: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_556: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_557: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_558: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_559: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_560: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_561: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_562: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut v_563: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_564: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_565: u8 = 0u8;
let mut t_566: u8 = 0u8;
let mut t_567: u8 = 0u8;
let mut t_568: Arc<String> = Arc::new(String::new());
let mut t_569: Arc<String> = Arc::new(String::new());
let mut x_570: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_571: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_572: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_573: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_574: Arc<String> = Arc::new(String::new());
let mut t_575: Arc<String> = Arc::new(String::new());
let mut t_576: Arc<String> = Arc::new(String::new());
let mut t_577: Arc<String> = Arc::new(String::new());
let mut x_578: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_579: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_580: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_581: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_582: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_583: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_584: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_585: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_586: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_587: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_588: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_589: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_590: u64 = 0u64;
let mut t_591: u64 = 0u64;
let mut t_593: Arc<String> = Arc::new(String::new());
let mut t_594: Arc<String> = Arc::new(String::new());
let mut x_595: Arc<String> = Arc::new(String::new());
let mut t_596: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_597: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_598: Arc<String> = Arc::new(String::new());
let mut t_599: Arc<String> = Arc::new(String::new());
let mut t_600: Arc<String> = Arc::new(String::new());
let mut t_601: Arc<String> = Arc::new(String::new());
let mut x_602: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_603: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_604: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_605: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_606: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_607: Arc<String> = Arc::new(String::new());
let mut t_608: Arc<String> = Arc::new(String::new());
let mut t_609: Arc<String> = Arc::new(String::new());
let mut t_610: Arc<String> = Arc::new(String::new());
let mut x_611: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_612: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_613: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_614: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_615: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_616: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_617: u64 = 0u64;
let mut v_618: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_619: u8 = 0u8;
let mut t_620: Arc<String> = Arc::new(String::new());
let mut t_621: Arc<String> = Arc::new(String::new());
let mut t_622: Arc<String> = Arc::new(String::new());
let mut t_623: Arc<String> = Arc::new(String::new());
let mut t_624: Arc<String> = Arc::new(String::new());
let mut t_625: Arc<String> = Arc::new(String::new());
let mut x_626: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_627: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_628: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_629: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_630: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_631: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_632: Big = Big::default();
let mut t_633: Big = Big::default();
let mut t_634: u8 = 0u8;
let mut t_635: Arc<String> = Arc::new(String::new());
let mut t_636: Arc<String> = Arc::new(String::new());
let mut x_637: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_638: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_639: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_640: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_641: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_642: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_643: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_644: u64 = 0u64;
let mut t_645: u64 = 0u64;
let mut v_647: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_648: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_649: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_650: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_651: Arc<String> = Arc::new(String::new());
let mut t_652: Arc<String> = Arc::new(String::new());
let mut t_653: Arc<String> = Arc::new(String::new());
let mut t_654: Arc<String> = Arc::new(String::new());
let mut t_655: Arc<String> = Arc::new(String::new());
let mut t_656: Arc<String> = Arc::new(String::new());
let mut t_657: Arc<String> = Arc::new(String::new());
let mut x_658: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_659: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_660: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_661: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_662: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_663: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_664: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_665: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_666: u64 = 0u64;
let mut t_667: u64 = 0u64;
let mut t_669: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_670: u8 = 0u8;
let mut t_671: u8 = 0u8;
let mut t_672: Arc<String> = Arc::new(String::new());
let mut t_673: Arc<String> = Arc::new(String::new());
let mut t_674: Arc<String> = Arc::new(String::new());
let mut t_675: Arc<String> = Arc::new(String::new());
let mut t_676: Arc<String> = Arc::new(String::new());
let mut t_677: Arc<String> = Arc::new(String::new());
let mut t_678: Arc<String> = Arc::new(String::new());
let mut x_679: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_680: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_681: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_682: u8 = 0u8;
let mut t_692: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>);
let mut t_693: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_694: u8 = 0u8;
let mut t_695: Arc<String> = Arc::new(String::new());
let mut t_696: Arc<String> = Arc::new(String::new());
let mut t_697: Arc<String> = Arc::new(String::new());
let mut t_698: Arc<String> = Arc::new(String::new());
let mut t_699: Arc<String> = Arc::new(String::new());
let mut t_700: Arc<String> = Arc::new(String::new());
let mut t_701: Arc<String> = Arc::new(String::new());
let mut t_702: Arc<String> = Arc::new(String::new());
let mut t_703: Arc<String> = Arc::new(String::new());
let mut t_704: Arc<String> = Arc::new(String::new());
let mut t_705: Arc<String> = Arc::new(String::new());
let mut t_706: Arc<String> = Arc::new(String::new());
let mut t_707: Arc<String> = Arc::new(String::new());
let mut x_708: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_709: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_710: u8 = 0u8;
let mut v_711: i64 = 0i64;
let mut v_712: Arc<String> = Arc::new(String::new());
let mut v_713: i64 = 0i64;
let mut v_714: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_715: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_716: u8 = 0u8;
let mut v_717: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_718: Arc<String> = Arc::new(String::new());
let mut v_719: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_720: Arc<String> = Arc::new(String::new());
let mut v_721: Arc<String> = Arc::new(String::new());
let mut v_722: Arc<String> = Arc::new(String::new());
let mut v_723: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_724: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_725: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_726: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_727: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_728: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_729: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_730: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_731: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_732: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_733: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_734: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_735: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_736: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_737: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_738: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_739: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_740: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_741: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_742: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_743: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_744: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_745: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_746: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_747: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_748: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_749: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_750: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_751: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_752: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_753: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_754: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_755: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_756: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_757: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_758: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_759: u8 = 0u8;
let mut t_760: u8 = 0u8;
let mut t_761: u8 = 0u8;
let mut t_762: Arc<String> = Arc::new(String::new());
let mut t_763: Arc<String> = Arc::new(String::new());
let mut t_764: Arc<String> = Arc::new(String::new());
let mut t_765: Arc<String> = Arc::new(String::new());
let mut t_766: Arc<String> = Arc::new(String::new());
let mut t_767: Arc<String> = Arc::new(String::new());
let mut t_768: Arc<String> = Arc::new(String::new());
let mut t_769: Arc<String> = Arc::new(String::new());
let mut t_770: Arc<String> = Arc::new(String::new());
let mut x_771: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_772: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_773: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_774: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_775: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_776: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_777: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_778: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_779: Arc<String> = Arc::new(String::new());
let mut t_780: Arc<String> = Arc::new(String::new());
let mut t_781: Arc<String> = Arc::new(String::new());
let mut t_782: Arc<String> = Arc::new(String::new());
let mut t_783: Arc<String> = Arc::new(String::new());
let mut t_784: Arc<String> = Arc::new(String::new());
let mut t_785: Arc<String> = Arc::new(String::new());
let mut t_786: Arc<String> = Arc::new(String::new());
let mut t_787: Arc<String> = Arc::new(String::new());
let mut t_788: Arc<String> = Arc::new(String::new());
let mut t_789: Arc<String> = Arc::new(String::new());
let mut x_790: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_791: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_792: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_793: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_794: u8 = 0u8;
let mut v_795: i64 = 0i64;
let mut v_796: Arc<String> = Arc::new(String::new());
let mut t_797: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_798: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_799: u8 = 0u8;
let mut t_800: u8 = 0u8;
let mut t_801: Arc<String> = Arc::new(String::new());
let mut t_802: Arc<String> = Arc::new(String::new());
let mut t_803: Arc<String> = Arc::new(String::new());
let mut t_804: Arc<String> = Arc::new(String::new());
let mut t_805: Arc<String> = Arc::new(String::new());
let mut t_806: Arc<String> = Arc::new(String::new());
let mut t_807: Arc<String> = Arc::new(String::new());
let mut t_808: Arc<String> = Arc::new(String::new());
let mut t_809: Arc<String> = Arc::new(String::new());
let mut t_810: Arc<String> = Arc::new(String::new());
let mut t_811: Arc<String> = Arc::new(String::new());
let mut t_812: Arc<String> = Arc::new(String::new());
let mut t_813: Arc<String> = Arc::new(String::new());
let mut t_814: Arc<String> = Arc::new(String::new());
let mut x_815: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_816: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_817: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_818: i64 = 0i64;
let mut v_819: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_820: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_821: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_822: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_823: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_824: Arc<String> = Arc::new(String::new());
let mut v_825: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_826: Arc<String> = Arc::new(String::new());
let mut v_827: Arc<String> = Arc::new(String::new());
let mut v_828: Arc<String> = Arc::new(String::new());
let mut v_829: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_830: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_831: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_832: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_833: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_834: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_835: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_836: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_837: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_838: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_839: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_840: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_841: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_842: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_843: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_844: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_845: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_846: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_847: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_848: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_849: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_850: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_851: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_852: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_853: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_854: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_855: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_856: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_857: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_858: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_859: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_860: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_861: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_862: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_863: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_864: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_865: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_866: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_867: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_868: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_869: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_870: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_871: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_872: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_873: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_874: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_875: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_876: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_877: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_878: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_879: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_880: u64 = 0u64;
let mut t_881: u64 = 0u64;
let mut t_883: Arc<String> = Arc::new(String::new());
let mut t_884: Arc<String> = Arc::new(String::new());
let mut x_885: Arc<String> = Arc::new(String::new());
let mut t_886: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_887: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_888: Arc<String> = Arc::new(String::new());
let mut t_889: Arc<String> = Arc::new(String::new());
let mut t_890: Arc<String> = Arc::new(String::new());
let mut t_891: Arc<String> = Arc::new(String::new());
let mut x_892: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_893: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_894: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_895: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut v_896: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_897: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_898: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_899: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_900: Arc<String> = Arc::new(String::new());
let mut t_901: Arc<String> = Arc::new(String::new());
let mut t_902: Arc<String> = Arc::new(String::new());
let mut t_903: Arc<String> = Arc::new(String::new());
let mut x_904: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_905: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_906: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_907: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_908: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_909: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_910: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_911: u64 = 0u64;
let mut t_912: u64 = 0u64;
let mut t_914: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut x_915: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_916: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_917: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_918: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_919: Arc<String> = Arc::new(String::new());
let mut t_920: Arc<String> = Arc::new(String::new());
let mut t_921: Arc<String> = Arc::new(String::new());
let mut t_922: Arc<String> = Arc::new(String::new());
let mut x_923: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_924: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_925: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_926: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_927: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_928: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_929: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_930: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_931: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_932: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_933: Tstd_Tuple2_ef805bd5 = Tstd_Tuple2_ef805bd5::__nm_zero();
let mut t_934: Tstd_Tuple2_ef805bd5 = Tstd_Tuple2_ef805bd5::__nm_zero();
let mut t_935: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_936: u64 = 0u64;
let mut t_937: u64 = 0u64;
let mut t_939: Arc<String> = Arc::new(String::new());
let mut t_940: Arc<String> = Arc::new(String::new());
let mut x_941: Arc<String> = Arc::new(String::new());
let mut t_942: Arc<String> = Arc::new(String::new());
let mut t_943: u8 = 0u8;
let mut t_944: u8 = 0u8;
let mut t_945: Arc<String> = Arc::new(String::new());
let mut t_946: Arc<String> = Arc::new(String::new());
let mut x_947: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_948: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_949: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_950: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_951: u8 = 0u8;
let mut t_952: Arc<String> = Arc::new(String::new());
let mut t_953: Arc<String> = Arc::new(String::new());
let mut t_954: Arc<String> = Arc::new(String::new());
let mut t_955: Arc<String> = Arc::new(String::new());
let mut t_956: Arc<String> = Arc::new(String::new());
let mut x_957: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_958: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_959: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_960: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_961: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_962: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_963: u64 = 0u64;
let mut t_964: u64 = 0u64;
let mut t_966: Arc<String> = Arc::new(String::new());
let mut t_967: Arc<String> = Arc::new(String::new());
let mut x_968: Arc<String> = Arc::new(String::new());
let mut t_969: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_970: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_971: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_972: Arc<String> = Arc::new(String::new());
let mut t_973: Arc<String> = Arc::new(String::new());
let mut t_974: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_975: Arc<String> = Arc::new(String::new());
let mut x_976: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_977: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_978: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_979: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_980: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_981: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_982: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_983: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_984: u64 = 0u64;
let mut t_985: u64 = 0u64;
let mut t_987: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_988: u8 = 0u8;
let mut t_989: u8 = 0u8;
let mut t_990: Arc<String> = Arc::new(String::new());
let mut t_991: Arc<String> = Arc::new(String::new());
let mut t_992: Arc<String> = Arc::new(String::new());
let mut x_993: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_994: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_995: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_996: Arc<String> = Arc::new(String::new());
let mut v_997: Arc<String> = Arc::new(String::new());
let mut v_998: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_999: Arc<String> = Arc::new(String::new());
let mut v_1000: Arc<String> = Arc::new(String::new());
let mut v_1001: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_1002: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1003: Arc<String> = Arc::new(String::new());
let mut t_1004: Arc<String> = Arc::new(String::new());
let mut t_1005: Arc<String> = Arc::new(String::new());
let mut t_1006: Arc<String> = Arc::new(String::new());
let mut x_1007: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1008: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1009: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1010: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1011: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_1012: Arc<String> = Arc::new(String::new());
let mut v_1013: Arc<String> = Arc::new(String::new());
let mut v_1014: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1015: Arc<String> = Arc::new(String::new());
let mut v_1016: Arc<String> = Arc::new(String::new());
let mut t_1017: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1018: Tstd_Option_52fe7aae = Tstd_Option_52fe7aae::__nm_zero();
let mut t_1019: Arc<String> = Arc::new(String::new());
let mut t_1020: Arc<String> = Arc::new(String::new());
let mut t_1021: Arc<String> = Arc::new(String::new());
let mut x_1022: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_1023: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_1024: u8 = 0u8;
let mut t_1025: Arc<String> = Arc::new(String::new());
let mut t_1026: Arc<String> = Arc::new(String::new());
let mut t_1027: Arc<String> = Arc::new(String::new());
let mut t_1028: Arc<String> = Arc::new(String::new());
let mut t_1029: Arc<String> = Arc::new(String::new());
let mut x_1030: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1039: Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>);
let mut t_1040: Arc<Vec<Tstrata_types_ArgSource>> = Arc::new(Vec::new());
let mut t_1041: u8 = 0u8;
let mut t_1042: Arc<String> = Arc::new(String::new());
let mut t_1043: Arc<String> = Arc::new(String::new());
let mut t_1044: Arc<String> = Arc::new(String::new());
let mut t_1045: Arc<String> = Arc::new(String::new());
let mut t_1046: Arc<String> = Arc::new(String::new());
let mut x_1047: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1048: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1049: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1050: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1051: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1052: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1053: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1054: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_1055: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_1056: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1057: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1058: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1059: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1060: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut v_1061: Tstd_Map_cca7c101 = Tstd_Map_cca7c101::__nm_zero();
let mut t_1062: Arc<Vec<Tstd_Tuple2_5e3756a3>> = Arc::new(Vec::new());
let mut t_1063: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1064: Tstd_Tuple2_5e3756a3 = Tstd_Tuple2_5e3756a3::__nm_zero();
let mut t_1065: u64 = 0u64;
let mut t_1066: u64 = 0u64;
let mut t_1068: Arc<String> = Arc::new(String::new());
let mut t_1069: Arc<String> = Arc::new(String::new());
let mut x_1070: Arc<String> = Arc::new(String::new());
let mut t_1071: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1072: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_1073: Arc<String> = Arc::new(String::new());
let mut t_1074: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut t_1075: Tstd_Tuple4_4e479f68 = Tstd_Tuple4_4e479f68::__nm_zero();
let mut x_1076: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1077: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1078: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1079: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1080: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1081: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1082: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut v_1083: Tstd_Map_55f0dfeb = Tstd_Map_55f0dfeb::__nm_zero();
let mut t_1084: Arc<Vec<Tstd_Tuple2_00fe6f7c>> = Arc::new(Vec::new());
let mut t_1085: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1086: Tstd_Tuple2_00fe6f7c = Tstd_Tuple2_00fe6f7c::__nm_zero();
let mut t_1087: u64 = 0u64;
let mut t_1088: u64 = 0u64;
let mut t_1090: Arc<String> = Arc::new(String::new());
let mut t_1091: Arc<String> = Arc::new(String::new());
let mut x_1092: Arc<String> = Arc::new(String::new());
let mut t_1093: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1094: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_1095: Arc<String> = Arc::new(String::new());
let mut t_1096: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut t_1097: Tstd_Tuple4_4e479f68 = Tstd_Tuple4_4e479f68::__nm_zero();
let mut x_1098: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1099: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1100: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1101: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1102: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1103: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1104: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1105: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_1106: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1107: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_1108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1109: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1110: u64 = 0u64;
let mut t_1111: u64 = 0u64;
let mut t_1113: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1114: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_1115: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1116: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_1117: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_1118: u8 = 0u8;
let mut r_1119: u8 = 0u8;
let mut t_1120: u8 = 0u8;
let mut t_1121: Arc<String> = Arc::new(String::new());
let mut t_1122: Arc<String> = Arc::new(String::new());
let mut t_1123: Arc<String> = Arc::new(String::new());
let mut t_1124: Arc<String> = Arc::new(String::new());
let mut t_1125: Arc<String> = Arc::new(String::new());
let mut x_1126: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1127: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1128: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1129: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1130: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_1131: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1133: u64 = 0u64;
let mut t_1134: u64 = 0u64;
let mut t_1136: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1137: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_1138: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_1139: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1140: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_1141: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_1142: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_1143: u64 = 0u64;
let mut v_1144: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_1145: u8 = 0u8;
let mut r_1146: u8 = 0u8;
let mut t_1147: u8 = 0u8;
let mut t_1148: Arc<String> = Arc::new(String::new());
let mut t_1149: Arc<String> = Arc::new(String::new());
let mut t_1150: Arc<String> = Arc::new(String::new());
let mut t_1151: Arc<String> = Arc::new(String::new());
let mut t_1152: Arc<String> = Arc::new(String::new());
let mut x_1153: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1154: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1155: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1156: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1157: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1158: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1159: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1160: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1161: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1162: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1163: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1164: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_1165: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1166: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_1167: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1168: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1169: u64 = 0u64;
let mut t_1170: u64 = 0u64;
let mut x_1172: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1173: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1174: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1175: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1176: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1177: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1178: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1179: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1180: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1181: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1182: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1183: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1184: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1185: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1186: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1187: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_1 = k_std_map_keys_ba6a3fde(a0.f_2.clone());
x_2 = k_std_set_of_array_d69bd383_u(t_0, t_1);
t_3 = k_strata_kernel_limits_MAX_OBJECTS_47f36b38(0u8);
t_4 = k_std_map_size_009a48ad(a0.f_1.clone());
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
t_6 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959();
t_7 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c();
t_8 = k_std_map_size_009a48ad(a0.f_1.clone());
t_9 = __nm_bdec(t_8);
t_10 = __nm_cat(t_7, &*{t_9});
t_11 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k45e5422e();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_limits_MAX_OBJECTS_47f36b38(0u8);
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(t_12, &*{t_14});
x_16 = { let mut __t = t_6; let __v = t_15; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_17 = x_16;
} else {
r_17 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959();
}
x_18 = r_17;
t_19 = k_strata_kernel_limits_MAX_POLICIES_c54c2726(0u8);
t_20 = k_std_map_size_fe54ebdb(a0.f_6.clone());
t_21 = __nm_blt(t_19, t_20);
if (t_21) != 0 {
t_22 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c();
t_23 = k_std_map_size_fe54ebdb(a0.f_6.clone());
t_24 = __nm_bdec(t_23);
t_25 = __nm_cat(t_22, &*{t_24});
t_26 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kaf75dd31();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_limits_MAX_POLICIES_c54c2726(0u8);
t_29 = __nm_bdec(t_28);
t_30 = __nm_cat(t_27, &*{t_29});
x_31 = { let mut __t = x_18; let __v = t_30; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_32 = x_31;
} else {
r_32 = x_18;
}
x_33 = r_32;
t_34 = k_strata_kernel_limits_MAX_QUERIES_7fcfd84e(0u8);
t_35 = k_std_map_size_dbaeead2(a0.f_8.clone());
t_36 = __nm_blt(t_34, t_35);
if (t_36) != 0 {
t_37 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c();
t_38 = k_std_map_size_dbaeead2(a0.f_8.clone());
t_39 = __nm_bdec(t_38);
t_40 = __nm_cat(t_37, &*{t_39});
t_41 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b0a8df0();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_limits_MAX_QUERIES_7fcfd84e(0u8);
t_44 = __nm_bdec(t_43);
t_45 = __nm_cat(t_42, &*{t_44});
x_46 = { let mut __t = x_33; let __v = t_45; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_47 = x_46;
} else {
r_47 = x_33;
}
x_48 = r_47;
t_49 = k_std_map_values_2725ca6a(a0.f_8.clone());
t_50 = x_48;
t_52 = 0u64;
t_53 = (t_49.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_49[__nm_ix(t_52)].clone();
{ let __nm_s = t_51.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_72 = t_50;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_55 = __f0.clone();
t_56 = (((v_55) == (0u32)) as u8);
t_57 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_58 = (((v_55) > (t_57)) as u8);
t_59 = ((t_56) | (t_58));
if (t_59) != 0 {
t_60 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcc9862d8();
t_61 = t_51.f_0.f_0.clone();
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1d62d078();
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_66 = __nm_bofu(((t_65) as u128));
t_67 = __nm_bdec(t_66);
t_68 = __nm_cat(t_64, &*{t_67});
x_69 = { let mut __t = t_50; let __v = t_68; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_70 = x_69;
} else {
r_70 = t_50;
}
x_71 = r_70;
r_72 = x_71;
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
{ let __nm_s = t_51.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1397fb54::C0 => {
r_159 = x_73;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_74 = __f0;
t_75 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_76 = k_std_map_get_72d7be2b_u(t_75, a0.f_1.clone(), t_51.f_1.clone());
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_91 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_77 = __f0;
t_78 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_74.f_0.clone());
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_79 = __f0;
t_80 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_81 = k_std_map_get_57f6cd71_u(t_80, v_77.f_2, v_79);
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_88 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_82 = __f0;
t_83 = k_strata_kernel_types_FieldType_ref_target_01044950(v_82.f_2);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_87 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_84 = __f0;
t_85 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_84.f_0, t_51.f_1.clone());
t_86 = Tstd_Tuple2_63fbd647 { f_0: t_85, f_1: v_84.f_2 };
r_87 = Tstd_Option_5cf8fb16 { v: Arc::new(__nm_Tstd_Option_5cf8fb16::C1(t_86)) };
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
r_90 = r_88;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_89 = __f0;
r_90 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb();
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
x_92 = r_91;
{ let __nm_s = x_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5cf8fb16::C0 => {
r_95 = 0u8;
}
__nm_Tstd_Option_5cf8fb16::C1(__f0) => {
v_93 = __f0;
t_94 = ((v_93.f_1) ^ (1u8));
r_95 = ((v_93.f_0) & (t_94));
}
_ => {
__nm_trap();
}
}
}
t_96 = ((r_95) ^ (1u8));
if (t_96) != 0 {
t_97 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea();
t_98 = t_51.f_0.f_0.clone();
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k16c33bd9();
t_101 = __nm_cat(t_99, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_74.f_0});
t_103 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kfbbabd5f();
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = t_51.f_1.f_0;
t_106 = __nm_cat(t_104, &*{t_105});
x_107 = { let mut __t = x_73; let __v = t_106; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_108 = x_107;
} else {
r_108 = x_73;
}
x_109 = r_108;
t_110 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_111 = k_std_set_has_d3ea80de_u(t_110, t_51.f_3, v_74.f_1.clone());
t_112 = ((t_111) ^ (1u8));
if (t_112) != 0 {
t_113 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea();
t_114 = t_51.f_0.f_0.clone();
t_115 = __nm_cat(t_113, &*{t_114});
t_116 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k16c33bd9();
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = __nm_cat(t_117, &*{v_74.f_1});
t_119 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8497bf74();
t_120 = __nm_cat(t_118, &*{t_119});
x_121 = { let mut __t = x_109; let __v = t_120; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_122 = x_121;
} else {
r_122 = x_109;
}
x_123 = r_122;
t_124 = (((v_74.f_2.clone()) == (0u32)) as u8);
t_125 = k_strata_kernel_limits_MAX_TREE_DEPTH_dd22196b(0u8);
t_126 = (((v_74.f_2) > (t_125)) as u8);
t_127 = ((t_124) | (t_126));
if (t_127) != 0 {
t_128 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea();
t_129 = t_51.f_0.f_0.clone();
t_130 = __nm_cat(t_128, &*{t_129});
t_131 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ffef826();
t_132 = __nm_cat(t_130, &*{t_131});
t_133 = k_strata_kernel_limits_MAX_TREE_DEPTH_dd22196b(0u8);
t_134 = __nm_bofu(((t_133) as u128));
t_135 = __nm_bdec(t_134);
t_136 = __nm_cat(t_132, &*{t_135});
x_137 = { let mut __t = x_123; let __v = t_136; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_138 = x_137;
} else {
r_138 = x_123;
}
x_139 = r_138;
t_140 = __nm_bofu(((({t_51.f_4}.len() as u64)) as u128));
t_141 = Big::S(0i64);
t_142 = __nm_beq(t_140, t_141);
t_143 = ((t_142) ^ (1u8));
{ let __nm_s = t_51.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_145 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_144 = __f0;
r_145 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_146 = ((t_143) | (r_145));
{ let __nm_s = t_51.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_148 = 0u8;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_147 = __f0;
r_148 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_149 = ((t_146) | (r_148));
if (t_149) != 0 {
t_150 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea();
t_151 = t_51.f_0.f_0;
t_152 = __nm_cat(t_150, &*{t_151});
t_153 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k23974165();
t_154 = __nm_cat(t_152, &*{t_153});
x_155 = { let mut __t = x_139; let __v = t_154; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_156 = x_155;
} else {
r_156 = x_139;
}
x_157 = r_156;
x_158 = x_157;
r_159 = x_158;
}
_ => {
__nm_trap();
}
}
}
x_160 = r_159;
x_161 = x_160;
t_50 = x_161;
t_52 = (t_52).wrapping_add(1u64);
}
x_162 = t_50;
t_163 = k_std_map_values_0e7cc881(a0.f_1.clone());
t_164 = x_162;
t_166 = 0u64;
t_167 = (t_163.len() as u64);
'l_L_168: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_166) >= (t_167)) as u8)) != 0 {
break 'l_L_168;
} else {
}
t_165 = t_163[__nm_ix(t_166)].clone();
t_169 = k_strata_kernel_limits_MAX_FIELDS_PER_OBJE_ff14ced2(0u8);
t_170 = k_std_map_size_d50f4068(t_165.f_2.clone());
t_171 = __nm_blt(t_169, t_170);
if (t_171) != 0 {
t_172 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c();
t_173 = t_165.f_0.f_0.clone();
t_174 = __nm_cat(t_172, &*{t_173});
t_175 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1ee72d7a();
t_176 = __nm_cat(t_174, &*{t_175});
t_177 = k_std_map_size_d50f4068(t_165.f_2.clone());
t_178 = __nm_bdec(t_177);
t_179 = __nm_cat(t_176, &*{t_178});
t_180 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf16268d8();
t_181 = __nm_cat(t_179, &*{t_180});
t_182 = k_strata_kernel_limits_MAX_FIELDS_PER_OBJE_ff14ced2(0u8);
t_183 = __nm_bdec(t_182);
t_184 = __nm_cat(t_181, &*{t_183});
x_185 = { let mut __t = t_164; let __v = t_184; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_186 = x_185;
} else {
r_186 = t_164;
}
x_187 = r_186;
t_188 = k_std_set_empty_f00da84b();
x_189 = Tstrata_kernel_expr_TypeEnv { f_0: t_165.f_2.clone(), f_1: t_188, f_2: x_2.clone(), f_3: a0.f_1.clone() };
t_190 = k_std_map_values_e3472a93(t_165.f_2.clone());
t_191 = x_187;
t_193 = 0u64;
t_194 = (t_190.len() as u64);
'l_L_195: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_193) >= (t_194)) as u8)) != 0 {
break 'l_L_195;
} else {
}
t_192 = t_190[__nm_ix(t_193)].clone();
t_196 = t_165.f_0.f_0.clone();
t_197 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_198 = __nm_cat(t_196, &*{t_197});
t_199 = t_192.f_0.f_0;
x_200 = __nm_cat(t_198, &*{t_199});
t_201 = k_strata_kernel_types_FieldType_ref_target_01044950(t_192.f_2.clone());
{ let __nm_s = t_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_214 = t_191;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_202 = __f0;
t_203 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_204 = k_std_map_has_603daa88_u(t_203, a0.f_1.clone(), v_202.f_0.clone());
t_205 = ((t_204) ^ (1u8));
if (t_205) != 0 {
t_206 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9ac10855();
t_207 = __nm_cat(x_200.clone(), &*{t_206});
t_208 = v_202.f_0.f_0;
t_209 = __nm_cat(t_207, &*{t_208});
x_210 = { let mut __t = t_191; let __v = t_209; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_211 = x_210;
} else {
r_211 = t_191;
}
x_212 = r_211;
x_213 = x_212;
r_214 = x_213;
}
_ => {
__nm_trap();
}
}
}
x_215 = r_214;
{ let __nm_s = t_192.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_239 = x_215;
}
__nm_Tstrata_types_FieldType::C1 => {
r_239 = x_215;
}
__nm_Tstrata_types_FieldType::C2 => {
r_239 = x_215;
}
__nm_Tstrata_types_FieldType::C3 => {
r_239 = x_215;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_216 = __f0;
v_217 = __f1;
r_239 = x_215;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_218 = __f0;
{ let __nm_s = v_218;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_225 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_225 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_225 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_225 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_219 = __f0;
v_220 = __f1;
r_225 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_221 = __f0;
r_225 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_222 = __f0;
v_223 = __f1;
v_224 = __f2;
r_225 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_225 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_225) != 0 {
t_226 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke542a0ea();
t_227 = __nm_cat(x_200.clone(), &*{t_226});
x_228 = { let mut __t = x_215; let __v = t_227; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_229 = x_228;
} else {
r_229 = x_215;
}
x_230 = r_229;
if (t_192.f_4) != 0 {
t_231 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5b0c9a86();
t_232 = __nm_cat(x_200.clone(), &*{t_231});
x_233 = { let mut __t = x_230; let __v = t_232; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_234 = x_233;
} else {
r_234 = x_230;
}
x_235 = r_234;
r_239 = x_235;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_236 = __f0;
v_237 = __f1;
v_238 = __f2;
r_239 = x_215;
}
__nm_Tstrata_types_FieldType::C7 => {
r_239 = x_215;
}
_ => {
__nm_trap();
}
}
}
x_240 = r_239;
{ let __nm_s = t_192.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_255 = x_240;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_241 = __f0;
t_242 = k_std_map_empty_709d5aea();
t_243 = k_std_set_empty_f00da84b();
x_244 = Tstrata_kernel_expr_TypeEnv { f_0: t_242, f_1: t_243, f_2: x_2.clone(), f_3: a0.f_1.clone() };
t_245 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_244);
t_246 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_241, t_245);
{ let __nm_s = t_246;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_247 = __f0;
r_253 = x_240;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_248 = __f0;
t_249 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke3532268();
t_250 = __nm_cat(x_200.clone(), &*{t_249});
t_251 = __nm_cat(t_250, &*{v_248});
x_252 = { let mut __t = x_240; let __v = t_251; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_253 = x_252;
}
_ => {
__nm_trap();
}
}
}
x_254 = r_253;
r_255 = x_254;
}
_ => {
__nm_trap();
}
}
}
x_256 = r_255;
{ let __nm_s = t_192.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_278 = x_256;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_257 = __f0;
t_258 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_189.clone());
t_259 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_257, t_258);
{ let __nm_s = t_259;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_260 = __f0;
{ let __nm_s = v_260.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_261 = 1u8;
}
__nm_Tstrata_types_Shape::C1 => {
r_261 = 0u8;
}
__nm_Tstrata_types_Shape::C2 => {
r_261 = 0u8;
}
__nm_Tstrata_types_Shape::C3 => {
r_261 = 0u8;
}
__nm_Tstrata_types_Shape::C4 => {
r_261 = 0u8;
}
__nm_Tstrata_types_Shape::C5 => {
r_261 = 0u8;
}
__nm_Tstrata_types_Shape::C6 => {
r_261 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_261) != 0 {
r_269 = x_256;
} else {
t_262 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka0ebf5fc();
t_263 = __nm_cat(x_200, &*{t_262});
t_264 = k_strata_kernel_debug_types_Shape_d236c0b5(v_260);
t_265 = __nm_cat(t_263, &*{t_264});
t_266 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc2ef1df1();
t_267 = __nm_cat(t_265, &*{t_266});
x_268 = { let mut __t = x_256; let __v = t_267; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_269 = x_268;
}
x_270 = r_269;
r_276 = x_270;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_271 = __f0;
t_272 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k37dc8bf1();
t_273 = __nm_cat(x_200, &*{t_272});
t_274 = __nm_cat(t_273, &*{v_271});
x_275 = { let mut __t = x_256; let __v = t_274; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_276 = x_275;
}
_ => {
__nm_trap();
}
}
}
x_277 = r_276;
r_278 = x_277;
}
_ => {
__nm_trap();
}
}
}
x_279 = r_278;
x_280 = x_279;
t_191 = x_280;
t_193 = (t_193).wrapping_add(1u64);
}
x_281 = t_191;
x_282 = k_strata_kernel_computed_problems_7588fade_u(a0.clone(), t_165.clone(), x_2.clone(), x_281);
t_283 = k_std_map_values_8ee93d36(t_165.f_3);
t_284 = x_282;
t_286 = 0u64;
t_287 = (t_283.len() as u64);
'l_L_288: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_286) >= (t_287)) as u8)) != 0 {
break 'l_L_288;
} else {
}
t_285 = t_283[__nm_ix(t_286)].clone();
t_289 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_189.clone());
t_290 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_285.f_1, t_289);
{ let __nm_s = t_290;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_291 = __f0;
{ let __nm_s = v_291.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_292 = 1u8;
}
__nm_Tstrata_types_Shape::C1 => {
r_292 = 0u8;
}
__nm_Tstrata_types_Shape::C2 => {
r_292 = 0u8;
}
__nm_Tstrata_types_Shape::C3 => {
r_292 = 0u8;
}
__nm_Tstrata_types_Shape::C4 => {
r_292 = 0u8;
}
__nm_Tstrata_types_Shape::C5 => {
r_292 = 0u8;
}
__nm_Tstrata_types_Shape::C6 => {
r_292 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_292) != 0 {
r_305 = t_284;
} else {
t_293 = t_165.f_0.f_0.clone();
t_294 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_295 = __nm_cat(t_293, &*{t_294});
t_296 = t_285.f_0.f_0;
t_297 = __nm_cat(t_295, &*{t_296});
t_298 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0ed23db2();
t_299 = __nm_cat(t_297, &*{t_298});
t_300 = k_strata_kernel_debug_types_Shape_d236c0b5(v_291);
t_301 = __nm_cat(t_299, &*{t_300});
t_302 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc2ef1df1();
t_303 = __nm_cat(t_301, &*{t_302});
x_304 = { let mut __t = t_284; let __v = t_303; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_305 = x_304;
}
x_306 = r_305;
r_317 = x_306;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_307 = __f0;
t_308 = t_165.f_0.f_0.clone();
t_309 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_310 = __nm_cat(t_308, &*{t_309});
t_311 = t_285.f_0.f_0;
t_312 = __nm_cat(t_310, &*{t_311});
t_313 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_314 = __nm_cat(t_312, &*{t_313});
t_315 = __nm_cat(t_314, &*{v_307});
x_316 = { let mut __t = t_284; let __v = t_315; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_317 = x_316;
}
_ => {
__nm_trap();
}
}
}
x_318 = r_317;
x_319 = x_318;
t_284 = x_319;
t_286 = (t_286).wrapping_add(1u64);
}
x_320 = t_284;
{ let __nm_s = t_165.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_477ee66a::C0 => {
r_322 = 1u8;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_321 = __f0;
r_322 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_326 = { (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_323(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_327 = k_std_map_values_e3472a93(t_165.f_2);
t_328 = k_std_array_any_8517e7e8_u(t_326, t_327);
t_329 = ((r_322) & (t_328));
if (t_329) != 0 {
t_330 = t_165.f_0.f_0;
t_331 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k80f7007d();
t_332 = __nm_cat(t_330, &*{t_331});
x_333 = { let mut __t = x_320; let __v = t_332; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_334 = x_333;
} else {
r_334 = x_320;
}
x_335 = r_334;
x_336 = x_335;
t_164 = x_336;
t_166 = (t_166).wrapping_add(1u64);
}
x_337 = t_164;
{ let __nm_s = a0.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d6ed177d::C0 => {
r_413 = x_337;
}
__nm_Tstd_Option_d6ed177d::C1(__f0) => {
v_338 = __f0.clone();
t_339 = k_std_map_entries_36f3a1b3(v_338);
t_340 = x_337;
t_342 = 0u64;
t_343 = (t_339.len() as u64);
'l_L_344: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_342) >= (t_343)) as u8)) != 0 {
break 'l_L_344;
} else {
}
t_341 = t_339[__nm_ix(t_342)].clone();
t_345 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2302a153();
t_346 = t_341.f_0.f_0.clone();
x_347 = __nm_cat(t_345, &*{t_346});
t_348 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_349 = k_std_set_has_4580e789_u(t_348, x_2.clone(), t_341.f_0.clone());
t_350 = ((t_349) ^ (1u8));
if (t_350) != 0 {
t_351 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9356af05();
t_352 = __nm_cat(x_347.clone(), &*{t_351});
x_353 = { let mut __t = t_340; let __v = t_352; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_354 = x_353;
} else {
r_354 = t_340;
}
x_355 = r_354;
t_356 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_357 = k_strata_types_RoleId_eq_72a603d0_u(t_341.f_0.clone(), t_356);
if (t_357) != 0 {
t_358 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_keefcad6b();
t_359 = __nm_cat(x_347.clone(), &*{t_358});
x_360 = { let mut __t = x_355; let __v = t_359; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_361 = x_360;
} else {
r_361 = x_355;
}
x_362 = r_361;
t_363 = x_362;
t_365 = 0u64;
t_366 = (t_341.f_1.len() as u64);
'l_L_367: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_365) >= (t_366)) as u8)) != 0 {
break 'l_L_367;
} else {
}
t_364 = t_341.f_1[__nm_ix(t_365)].clone();
{ let __nm_s = t_364;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Permission::C0(__f0) => {
v_368 = __f0;
t_369 = k_std_str_trim_f3b21b62(v_368.clone());
t_370 = __nm_bofu(((__nm_slen(&*{t_369})) as u128));
t_371 = Big::S(0i64);
t_372 = __nm_beq(t_370, t_371);
if (t_372) != 0 {
t_373 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9c438717();
t_374 = __nm_cat(x_347.clone(), &*{t_373});
x_375 = { let mut __t = t_363; let __v = t_374; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_384 = x_375;
} else {
t_376 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u(a0.clone(), t_341.f_0.clone(), v_368);
{ let __nm_s = t_376;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_382 = t_363;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_377 = __f0;
t_378 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_379 = __nm_cat(x_347.clone(), &*{t_378});
t_380 = __nm_cat(t_379, &*{v_377});
x_381 = { let mut __t = t_363; let __v = t_380; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_382 = x_381;
}
_ => {
__nm_trap();
}
}
}
x_383 = r_382;
r_384 = x_383;
}
x_385 = r_384;
r_408 = x_385;
}
__nm_Tstrata_types_Permission::C1(__f0, __f1) => {
v_386 = __f0;
v_387 = __f1;
t_388 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_389 = k_std_map_has_603daa88_u(t_388, a0.f_1.clone(), v_386.clone());
t_390 = ((t_389) ^ (1u8));
if (t_390) != 0 {
t_391 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke6672254();
t_392 = __nm_cat(x_347.clone(), &*{t_391});
t_393 = __nm_cat(t_392, &*{v_386.f_0.clone()});
x_394 = { let mut __t = t_363; let __v = t_393; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_395 = x_394;
} else {
r_395 = t_363;
}
x_396 = r_395;
t_397 = k_std_set_size_29fe46a7(v_387);
t_398 = Big::S(0i64);
t_399 = __nm_beq(t_397, t_398);
if (t_399) != 0 {
t_400 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf967e489();
t_401 = __nm_cat(x_347.clone(), &*{t_400});
t_402 = __nm_cat(t_401, &*{v_386.f_0});
t_403 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf251ada2();
t_404 = __nm_cat(t_402, &*{t_403});
x_405 = { let mut __t = x_396; let __v = t_404; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_406 = x_405;
} else {
r_406 = x_396;
}
x_407 = r_406;
r_408 = x_407;
}
_ => {
__nm_trap();
}
}
}
x_409 = r_408;
t_363 = x_409;
t_365 = (t_365).wrapping_add(1u64);
}
x_410 = t_363;
x_411 = x_410;
t_340 = x_411;
t_342 = (t_342).wrapping_add(1u64);
}
x_412 = t_340;
r_413 = x_412;
}
_ => {
__nm_trap();
}
}
}
x_414 = r_413;
t_415 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a0.clone());
t_416 = x_414;
t_418 = 0u64;
t_419 = (t_415.len() as u64);
'l_L_420: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_418) >= (t_419)) as u8)) != 0 {
break 'l_L_420;
} else {
}
t_417 = t_415[__nm_ix(t_418)].clone();
t_421 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99457d7d();
t_422 = t_417.f_0.f_0;
x_423 = __nm_cat(t_421, &*{t_422});
t_424 = k_std_set_elements_7ed4fff1(t_417.f_3);
t_425 = t_416;
t_427 = 0u64;
t_428 = (t_424.len() as u64);
'l_L_429: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_427) >= (t_428)) as u8)) != 0 {
break 'l_L_429;
} else {
}
t_426 = t_424[__nm_ix(t_427)].clone();
t_430 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_431 = k_std_set_has_4580e789_u(t_430, x_2.clone(), t_426.clone());
t_432 = ((t_431) ^ (1u8));
if (t_432) != 0 {
t_433 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef();
t_434 = __nm_cat(x_423.clone(), &*{t_433});
t_435 = __nm_cat(t_434, &*{t_426.f_0.clone()});
x_436 = { let mut __t = t_425; let __v = t_435; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_437 = x_436;
} else {
r_437 = t_425;
}
x_438 = r_437;
t_439 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_440 = k_strata_types_RoleId_eq_72a603d0_u(t_426, t_439);
if (t_440) != 0 {
t_441 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k908fb66a();
t_442 = __nm_cat(x_423.clone(), &*{t_441});
x_443 = { let mut __t = x_438; let __v = t_442; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_444 = x_443;
} else {
r_444 = x_438;
}
x_445 = r_444;
t_425 = x_445;
t_427 = (t_427).wrapping_add(1u64);
}
x_446 = t_425;
x_447 = x_446;
t_416 = x_447;
t_418 = (t_418).wrapping_add(1u64);
}
x_448 = t_416;
t_449 = k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1(a0.clone());
t_450 = x_448;
t_452 = 0u64;
t_453 = (t_449.len() as u64);
'l_L_454: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_452) >= (t_453)) as u8)) != 0 {
break 'l_L_454;
} else {
}
t_451 = t_449[__nm_ix(t_452)].clone();
t_455 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2c9eb9c7();
t_456 = t_451.f_0.f_0;
x_457 = __nm_cat(t_455, &*{t_456});
t_458 = __nm_bofu(((__nm_slen(&*{t_451.f_1})) as u128));
t_459 = Big::S(0i64);
t_460 = __nm_beq(t_458, t_459);
if (t_460) != 0 {
t_461 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1dee2205();
t_462 = __nm_cat(x_457.clone(), &*{t_461});
x_463 = { let mut __t = t_450; let __v = t_462; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_464 = x_463;
} else {
r_464 = t_450;
}
x_465 = r_464;
t_466 = k_std_set_elements_7ed4fff1(t_451.f_2);
t_467 = x_465;
t_469 = 0u64;
t_470 = (t_466.len() as u64);
'l_L_471: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_469) >= (t_470)) as u8)) != 0 {
break 'l_L_471;
} else {
}
t_468 = t_466[__nm_ix(t_469)].clone();
t_472 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_473 = k_std_set_has_4580e789_u(t_472, x_2.clone(), t_468.clone());
t_474 = ((t_473) ^ (1u8));
if (t_474) != 0 {
t_475 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef();
t_476 = __nm_cat(x_457.clone(), &*{t_475});
t_477 = __nm_cat(t_476, &*{t_468.f_0});
x_478 = { let mut __t = t_467; let __v = t_477; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_479 = x_478;
} else {
r_479 = t_467;
}
x_480 = r_479;
t_467 = x_480;
t_469 = (t_469).wrapping_add(1u64);
}
x_481 = t_467;
x_482 = x_481;
t_450 = x_482;
t_452 = (t_452).wrapping_add(1u64);
}
x_483 = t_450;
x_484 = k_strata_kernel_scoped_problems_a1b41f88_u(a0.clone(), x_483);
t_485 = k_std_map_values_8f64977d(a0.f_6.clone());
t_486 = x_484;
t_488 = 0u64;
t_489 = (t_485.len() as u64);
'l_L_490: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_488) >= (t_489)) as u8)) != 0 {
break 'l_L_490;
} else {
}
t_487 = t_485[__nm_ix(t_488)].clone();
t_491 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kbe8ee485();
t_492 = t_487.f_0.f_0.clone();
x_493 = __nm_cat(t_491, &*{t_492});
t_494 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_495 = k_std_set_has_4580e789_u(t_494, x_2.clone(), t_487.f_1.clone());
t_496 = ((t_495) ^ (1u8));
if (t_496) != 0 {
t_497 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef();
t_498 = __nm_cat(x_493.clone(), &*{t_497});
t_499 = t_487.f_1.f_0.clone();
t_500 = __nm_cat(t_498, &*{t_499});
x_501 = { let mut __t = t_486; let __v = t_500; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_502 = x_501;
} else {
r_502 = t_486;
}
x_503 = r_502;
t_504 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_505 = k_strata_types_RoleId_eq_72a603d0_u(t_487.f_1.clone(), t_504);
if (t_505) != 0 {
t_506 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka4821fda();
t_507 = __nm_cat(x_493.clone(), &*{t_506});
x_508 = { let mut __t = x_503; let __v = t_507; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_509 = x_508;
} else {
r_509 = x_503;
}
x_510 = r_509;
{ let __nm_s = t_487.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_511 = __f0.clone();
t_512 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_513 = k_std_map_get_72d7be2b_u(t_512, a0.f_1.clone(), v_511);
{ let __nm_s = t_513;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_515 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_514 = __f0;
r_515 = Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C1(v_514.f_2)) };
}
_ => {
__nm_trap();
}
}
}
r_518 = r_515;
}
__nm_Tstrata_types_Resource::C1 => {
r_518 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1();
}
__nm_Tstrata_types_Resource::C2 => {
r_518 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1();
}
__nm_Tstrata_types_Resource::C3 => {
r_518 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1();
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_516 = __f0.clone();
t_517 = k_strata_kernel_ledger_policy_fields_b1f74f63(0u8);
r_518 = Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C1(t_517)) };
}
_ => {
__nm_trap();
}
}
}
x_519 = r_518;
{ let __nm_s = t_487.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_520 = __f0.clone();
t_521 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_522 = k_std_map_get_72d7be2b_u(t_521, a0.f_1.clone(), v_520.clone());
{ let __nm_s = t_522;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_524 = 1u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_523 = __f0;
r_524 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_524) != 0 {
t_525 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67();
t_526 = __nm_cat(x_493.clone(), &*{t_525});
t_527 = __nm_cat(t_526, &*{v_520.f_0});
x_528 = { let mut __t = x_510; let __v = t_527; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_529 = x_528;
} else {
r_529 = x_510;
}
x_530 = r_529;
r_532 = x_530;
}
__nm_Tstrata_types_Resource::C1 => {
r_532 = x_510;
}
__nm_Tstrata_types_Resource::C2 => {
r_532 = x_510;
}
__nm_Tstrata_types_Resource::C3 => {
r_532 = x_510;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_531 = __f0.clone();
r_532 = x_510;
}
_ => {
__nm_trap();
}
}
}
x_533 = r_532;
x_534 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u(a0.clone(), t_487.clone(), x_493.clone(), x_533);
{ let __nm_s = t_487.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_535 = __f0.clone();
r_537 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_537 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_537 = 1u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_537 = 1u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_536 = __f0.clone();
r_537 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_538 = r_537;
t_539 = k_std_set_elements_39aac489(t_487.f_3);
t_540 = x_534;
t_542 = 0u64;
t_543 = (t_539.len() as u64);
'l_L_544: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_542) >= (t_543)) as u8)) != 0 {
break 'l_L_544;
} else {
}
t_541 = t_539[__nm_ix(t_542)].clone();
{ let __nm_s = t_541.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Action::C0 => {
r_545 = 0u8;
}
__nm_Tstrata_types_Action::C1 => {
r_545 = 0u8;
}
__nm_Tstrata_types_Action::C2 => {
r_545 = 0u8;
}
__nm_Tstrata_types_Action::C3 => {
r_545 = 0u8;
}
__nm_Tstrata_types_Action::C4 => {
r_545 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_546 = (((x_538) == (r_545)) as u8);
t_547 = ((t_546) ^ (1u8));
if (t_547) != 0 {
t_548 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k732e000b();
t_549 = __nm_cat(x_493.clone(), &*{t_548});
t_550 = k_strata_kernel_debug_types_Action_c1269c7d(t_541);
t_551 = __nm_cat(t_549, &*{t_550});
t_552 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9fdd3ad1();
t_553 = __nm_cat(t_551, &*{t_552});
x_554 = { let mut __t = t_540; let __v = t_553; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_555 = x_554;
} else {
r_555 = t_540;
}
x_556 = r_555;
t_540 = x_556;
t_542 = (t_542).wrapping_add(1u64);
}
x_557 = t_540;
{ let __nm_s = t_487.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_583 = x_557;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_558 = __f0;
{ let __nm_s = x_519;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2433a560::C0 => {
r_560 = k_std_map_empty_709d5aea();
}
__nm_Tstd_Option_2433a560::C1(__f0) => {
v_559 = __f0;
r_560 = v_559;
}
_ => {
__nm_trap();
}
}
}
t_561 = k_std_set_empty_f00da84b();
x_562 = Tstrata_kernel_expr_TypeEnv { f_0: r_560, f_1: t_561, f_2: x_2.clone(), f_3: a0.f_1.clone() };
{ let __nm_s = t_487.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_563 = __f0;
r_565 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_565 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_565 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_565 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_564 = __f0;
r_565 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_566 = k_strata_kernel_schema_mentions_field_f70e150d(v_558.clone());
t_567 = ((r_565) & (t_566));
if (t_567) != 0 {
t_568 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k874df44c();
t_569 = __nm_cat(x_493, &*{t_568});
x_570 = { let mut __t = x_557; let __v = t_569; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_581 = x_570;
} else {
t_571 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_562);
t_572 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_558, t_571);
{ let __nm_s = t_572;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_573 = __f0;
r_579 = x_557;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_574 = __f0;
t_575 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_576 = __nm_cat(x_493, &*{t_575});
t_577 = __nm_cat(t_576, &*{v_574});
x_578 = { let mut __t = x_557; let __v = t_577; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_579 = x_578;
}
_ => {
__nm_trap();
}
}
}
x_580 = r_579;
r_581 = x_580;
}
x_582 = r_581;
r_583 = x_582;
}
_ => {
__nm_trap();
}
}
}
x_584 = r_583;
x_585 = x_584;
t_486 = x_585;
t_488 = (t_488).wrapping_add(1u64);
}
x_586 = t_486;
t_587 = k_std_map_values_c92b1204(a0.f_7.clone());
t_588 = x_586;
t_590 = 0u64;
t_591 = (t_587.len() as u64);
'l_L_592: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_590) >= (t_591)) as u8)) != 0 {
break 'l_L_592;
} else {
}
t_589 = t_587[__nm_ix(t_590)].clone();
t_593 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1b472371();
t_594 = t_589.f_0.f_0.clone();
x_595 = __nm_cat(t_593, &*{t_594});
t_596 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_597 = k_std_map_get_72d7be2b_u(t_596, a0.f_1.clone(), t_589.f_1.clone());
{ let __nm_s = t_597;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_598 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67();
t_599 = __nm_cat(x_595, &*{t_598});
t_600 = t_589.f_1.f_0;
t_601 = __nm_cat(t_599, &*{t_600});
x_602 = { let mut __t = t_588; let __v = t_601; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_873 = x_602;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_603 = __f0;
x_604 = v_603.f_2;
t_605 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_606 = k_std_map_get_57f6cd71_u(t_605, x_604.clone(), t_589.f_2.clone());
{ let __nm_s = t_606;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_607 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ked354989();
t_608 = __nm_cat(x_595.clone(), &*{t_607});
t_609 = t_589.f_2.f_0.clone();
t_610 = __nm_cat(t_608, &*{t_609});
x_611 = { let mut __t = t_588; let __v = t_610; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_630 = x_611;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_612 = __f0;
{ let __nm_s = v_612.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_619 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_619 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_619 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_619 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_613 = __f0;
v_614 = __f1;
r_619 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_615 = __f0;
r_619 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_616 = __f0;
v_617 = __f1;
v_618 = __f2;
r_619 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_619 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_619) != 0 {
r_627 = t_588;
} else {
t_620 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka733451c();
t_621 = __nm_cat(x_595.clone(), &*{t_620});
t_622 = t_589.f_2.f_0.clone();
t_623 = __nm_cat(t_621, &*{t_622});
t_624 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k990c0444();
t_625 = __nm_cat(t_623, &*{t_624});
x_626 = { let mut __t = t_588; let __v = t_625; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_627 = x_626;
}
x_628 = r_627;
x_629 = x_628;
r_630 = x_629;
}
_ => {
__nm_trap();
}
}
}
x_631 = r_630;
t_632 = k_std_set_size_09cafd70(t_589.f_3.clone());
t_633 = Big::S(0i64);
t_634 = __nm_beq(t_632, t_633);
if (t_634) != 0 {
t_635 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k787e0358();
t_636 = __nm_cat(x_595.clone(), &*{t_635});
x_637 = { let mut __t = x_631; let __v = t_636; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_638 = x_637;
} else {
r_638 = x_631;
}
x_639 = r_638;
t_640 = k_std_set_empty_f00da84b();
x_641 = Tstrata_kernel_expr_TypeEnv { f_0: x_604.clone(), f_1: t_640, f_2: x_2.clone(), f_3: a0.f_1.clone() };
t_642 = x_639;
t_644 = 0u64;
t_645 = (t_589.f_4.len() as u64);
'l_L_646: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_644) >= (t_645)) as u8)) != 0 {
break 'l_L_646;
} else {
}
t_643 = t_589.f_4[__nm_ix(t_644)].clone();
{ let __nm_s = t_643.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_661 = t_642;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_647 = __f0;
t_648 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_641.clone());
t_649 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_647, t_648);
{ let __nm_s = t_649;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_650 = __f0;
r_659 = t_642;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_651 = __f0;
t_652 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_653 = __nm_cat(x_595.clone(), &*{t_652});
t_654 = __nm_cat(t_653, &*{t_643.f_0.clone()});
t_655 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka77296d4();
t_656 = __nm_cat(t_654, &*{t_655});
t_657 = __nm_cat(t_656, &*{v_651});
x_658 = { let mut __t = t_642; let __v = t_657; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_659 = x_658;
}
_ => {
__nm_trap();
}
}
}
x_660 = r_659;
r_661 = x_660;
}
_ => {
__nm_trap();
}
}
}
x_662 = r_661;
t_663 = k_std_map_entries_72a575c4(t_643.f_4);
t_664 = x_662;
t_666 = 0u64;
t_667 = (t_663.len() as u64);
'l_L_668: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_666) >= (t_667)) as u8)) != 0 {
break 'l_L_668;
} else {
}
t_665 = t_663[__nm_ix(t_666)].clone();
t_669 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_670 = k_std_map_has_e02d1ba1_u(t_669, x_604.clone(), t_665.f_0.clone());
t_671 = ((t_670) ^ (1u8));
if (t_671) != 0 {
t_672 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_673 = __nm_cat(x_595.clone(), &*{t_672});
t_674 = __nm_cat(t_673, &*{t_643.f_0.clone()});
t_675 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k7d8c1d12();
t_676 = __nm_cat(t_674, &*{t_675});
t_677 = t_665.f_0.f_0.clone();
t_678 = __nm_cat(t_676, &*{t_677});
x_679 = { let mut __t = t_664; let __v = t_678; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_680 = x_679;
} else {
r_680 = t_664;
}
x_681 = r_680;
x_682 = k_strata_types_FieldId_eq_929a38f5_u(t_665.f_0.clone(), t_589.f_2.clone());
t_692 = { let __c0 = t_589.f_0.clone(); let __c1 = t_589.f_1.clone(); let __c2 = t_665.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_WorkflowDef| -> u8 { k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_683(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>) };
t_693 = k_std_map_values_c92b1204(a0.f_7.clone());
t_694 = k_std_array_any_9f370724_u(t_692, t_693);
if (t_694) != 0 {
t_695 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_696 = __nm_cat(x_595.clone(), &*{t_695});
t_697 = __nm_cat(t_696, &*{t_643.f_0.clone()});
t_698 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15();
t_699 = __nm_cat(t_697, &*{t_698});
t_700 = t_665.f_0.f_0.clone();
t_701 = __nm_cat(t_699, &*{t_700});
t_702 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc849f395();
t_703 = __nm_cat(t_701, &*{t_702});
t_704 = t_589.f_1.f_0.clone();
t_705 = __nm_cat(t_703, &*{t_704});
t_706 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke02978fe();
t_707 = __nm_cat(t_705, &*{t_706});
x_708 = { let mut __t = x_681; let __v = t_707; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_774 = x_708;
} else {
{ let __nm_s = t_665.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_709 = __f0.clone();
{ let __nm_s = v_709;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_716 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_710 = __f0;
r_716 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_711 = __f0;
r_716 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_712 = __f0;
r_716 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_713 = __f0;
r_716 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_714 = __f0;
r_716 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_715 = __f0;
r_716 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_759 = r_716;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_717 = __f0.clone();
v_718 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_719 = __f0.clone();
v_720 = __f1.clone();
v_721 = __f2.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_722 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C4 => {
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_723 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_724 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_725 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_726 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_727 = __f0.clone();
v_728 = __f1.clone();
v_729 = __f2.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_730 = __f0.clone();
v_731 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_732 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_733 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_734 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_735 = __f0.clone();
v_736 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_737 = __f0.clone();
v_738 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_739 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_740 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_741 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_742 = __f0.clone();
v_743 = __f1.clone();
v_744 = __f2.clone();
v_745 = __f3.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_746 = __f0.clone();
v_747 = __f1.clone();
v_748 = __f2.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_749 = __f0.clone();
v_750 = __f1.clone();
v_751 = __f2.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_752 = __f0.clone();
v_753 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_754 = __f0.clone();
v_755 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_756 = __f0.clone();
v_757 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_758 = __f0.clone();
r_759 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_760 = ((r_759) ^ (1u8));
t_761 = ((x_682) & (t_760));
if (t_761) != 0 {
t_762 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_763 = __nm_cat(x_595.clone(), &*{t_762});
t_764 = __nm_cat(t_763, &*{t_643.f_0.clone()});
t_765 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15();
t_766 = __nm_cat(t_764, &*{t_765});
t_767 = t_665.f_0.f_0.clone();
t_768 = __nm_cat(t_766, &*{t_767});
t_769 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8b964a78();
t_770 = __nm_cat(t_768, &*{t_769});
x_771 = { let mut __t = x_681; let __v = t_770; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_772 = x_771;
} else {
r_772 = x_681;
}
x_773 = r_772;
r_774 = x_773;
}
x_775 = r_774;
t_776 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_641.clone());
t_777 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_665.f_1.clone(), t_776);
{ let __nm_s = t_777;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_778 = __f0;
r_791 = x_775;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_779 = __f0;
t_780 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_781 = __nm_cat(x_595.clone(), &*{t_780});
t_782 = __nm_cat(t_781, &*{t_643.f_0.clone()});
t_783 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k35b42cc4();
t_784 = __nm_cat(t_782, &*{t_783});
t_785 = t_665.f_0.f_0.clone();
t_786 = __nm_cat(t_784, &*{t_785});
t_787 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_788 = __nm_cat(t_786, &*{t_787});
t_789 = __nm_cat(t_788, &*{v_779});
x_790 = { let mut __t = x_775; let __v = t_789; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_791 = x_790;
}
_ => {
__nm_trap();
}
}
}
x_792 = r_791;
if (x_682) != 0 {
{ let __nm_s = t_665.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_793 = __f0;
{ let __nm_s = v_793;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_821 = x_792;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_794 = __f0;
r_821 = x_792;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_795 = __f0;
r_821 = x_792;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_796 = __f0;
t_797 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_798 = k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(t_589.clone());
t_799 = k_std_set_has_d3ea80de_u(t_797, t_798, v_796.clone());
t_800 = ((t_799) ^ (1u8));
if (t_800) != 0 {
t_801 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_802 = __nm_cat(x_595.clone(), &*{t_801});
t_803 = __nm_cat(t_802, &*{t_643.f_0.clone()});
t_804 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15();
t_805 = __nm_cat(t_803, &*{t_804});
t_806 = t_665.f_0.f_0;
t_807 = __nm_cat(t_805, &*{t_806});
t_808 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k592004d6();
t_809 = __nm_cat(t_807, &*{t_808});
t_810 = __nm_cat(t_809, &*{v_796});
t_811 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1c061583();
t_812 = __nm_cat(t_810, &*{t_811});
t_813 = t_589.f_0.f_0.clone();
t_814 = __nm_cat(t_812, &*{t_813});
x_815 = { let mut __t = x_792; let __v = t_814; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_816 = x_815;
} else {
r_816 = x_792;
}
x_817 = r_816;
r_821 = x_817;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_818 = __f0;
r_821 = x_792;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_819 = __f0;
r_821 = x_792;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_820 = __f0;
r_821 = x_792;
}
_ => {
__nm_trap();
}
}
}
x_822 = r_821;
r_865 = x_822;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_823 = __f0;
v_824 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_825 = __f0;
v_826 = __f1;
v_827 = __f2;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_828 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C4 => {
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C5 => {
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_829 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_830 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_831 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_832 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_833 = __f0;
v_834 = __f1;
v_835 = __f2;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_836 = __f0;
v_837 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_838 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_839 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_840 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_841 = __f0;
v_842 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_843 = __f0;
v_844 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_845 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_846 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_847 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_848 = __f0;
v_849 = __f1;
v_850 = __f2;
v_851 = __f3;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_852 = __f0;
v_853 = __f1;
v_854 = __f2;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_855 = __f0;
v_856 = __f1;
v_857 = __f2;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_858 = __f0;
v_859 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_860 = __f0;
v_861 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_862 = __f0;
v_863 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_864 = __f0;
r_865 = x_792;
}
_ => {
__nm_trap();
}
}
}
x_866 = r_865;
r_867 = x_866;
} else {
r_867 = x_792;
}
x_868 = r_867;
x_869 = x_868;
t_664 = x_869;
t_666 = (t_666).wrapping_add(1u64);
}
x_870 = t_664;
x_871 = x_870;
t_642 = x_871;
t_644 = (t_644).wrapping_add(1u64);
}
x_872 = t_642;
r_873 = x_872;
}
_ => {
__nm_trap();
}
}
}
x_874 = r_873;
t_588 = x_874;
t_590 = (t_590).wrapping_add(1u64);
}
x_875 = t_588;
x_876 = k_strata_kernel_computed_writer_problems_d8ad91fd_u(a0.clone(), x_875);
t_877 = k_std_map_values_2725ca6a(a0.f_8.clone());
t_878 = x_876;
t_880 = 0u64;
t_881 = (t_877.len() as u64);
'l_L_882: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_880) >= (t_881)) as u8)) != 0 {
break 'l_L_882;
} else {
}
t_879 = t_877[__nm_ix(t_880)].clone();
t_883 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd7c3c568();
t_884 = t_879.f_0.f_0;
x_885 = __nm_cat(t_883, &*{t_884});
t_886 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_887 = k_std_map_get_72d7be2b_u(t_886, a0.f_1.clone(), t_879.f_1.clone());
{ let __nm_s = t_887;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_888 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67();
t_889 = __nm_cat(x_885, &*{t_888});
t_890 = t_879.f_1.f_0;
t_891 = __nm_cat(t_889, &*{t_890});
x_892 = { let mut __t = t_878; let __v = t_891; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_928 = x_892;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_893 = __f0;
x_894 = v_893.f_2;
x_895 = Tstrata_kernel_expr_TypeEnv { f_0: x_894, f_1: t_879.f_3, f_2: x_2.clone(), f_3: a0.f_1.clone() };
{ let __nm_s = t_879.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_907 = t_878;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_896 = __f0;
t_897 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_895.clone());
t_898 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_896, t_897);
{ let __nm_s = t_898;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_899 = __f0;
r_905 = t_878;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_900 = __f0;
t_901 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke2f57a02();
t_902 = __nm_cat(x_885.clone(), &*{t_901});
t_903 = __nm_cat(t_902, &*{v_900});
x_904 = { let mut __t = t_878; let __v = t_903; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_905 = x_904;
}
_ => {
__nm_trap();
}
}
}
x_906 = r_905;
r_907 = x_906;
}
_ => {
__nm_trap();
}
}
}
x_908 = r_907;
t_909 = x_908;
t_911 = 0u64;
t_912 = (t_879.f_4.len() as u64);
'l_L_913: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_911) >= (t_912)) as u8)) != 0 {
break 'l_L_913;
} else {
}
t_910 = t_879.f_4[__nm_ix(t_911)].clone();
t_914 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k46c8c0d0();
x_915 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_914, t_910.f_0)) };
t_916 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_895.clone());
t_917 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(x_915, t_916);
{ let __nm_s = t_917;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_918 = __f0;
r_924 = t_909;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_919 = __f0;
t_920 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1a5ac92e();
t_921 = __nm_cat(x_885.clone(), &*{t_920});
t_922 = __nm_cat(t_921, &*{v_919});
x_923 = { let mut __t = t_909; let __v = t_922; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_924 = x_923;
}
_ => {
__nm_trap();
}
}
}
x_925 = r_924;
x_926 = x_925;
t_909 = x_926;
t_911 = (t_911).wrapping_add(1u64);
}
x_927 = t_909;
r_928 = x_927;
}
_ => {
__nm_trap();
}
}
}
x_929 = r_928;
t_878 = x_929;
t_880 = (t_880).wrapping_add(1u64);
}
x_930 = t_878;
t_931 = k_std_map_values_24f5f66b(a0.f_9.clone());
t_932 = k_std_set_empty_f00da84b();
t_933 = Tstd_Tuple2_ef805bd5 { f_0: x_930, f_1: t_932 };
t_934 = t_933;
t_936 = 0u64;
t_937 = (t_931.len() as u64);
'l_L_938: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_936) >= (t_937)) as u8)) != 0 {
break 'l_L_938;
} else {
}
t_935 = t_931[__nm_ix(t_936)].clone();
t_939 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf09345c3();
t_940 = t_935.f_0.f_0;
x_941 = __nm_cat(t_939, &*{t_940});
t_942 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k499930fe();
t_943 = k_std_str_starts_with_27c40306_u(t_935.f_1.clone(), t_942);
t_944 = ((t_943) ^ (1u8));
if (t_944) != 0 {
t_945 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99e8e045();
t_946 = __nm_cat(x_941.clone(), &*{t_945});
x_947 = { let mut __t = t_934.f_0; let __v = t_946; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_948 = x_947;
} else {
r_948 = t_934.f_0;
}
x_949 = r_948;
t_950 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_951 = k_std_set_has_d3ea80de_u(t_950, t_934.f_1.clone(), t_935.f_1.clone());
if (t_951) != 0 {
t_952 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4fd58ac9();
t_953 = __nm_cat(x_941.clone(), &*{t_952});
t_954 = __nm_cat(t_953, &*{t_935.f_1.clone()});
t_955 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke590abf3();
t_956 = __nm_cat(t_954, &*{t_955});
x_957 = { let mut __t = x_949; let __v = t_956; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_958 = x_957;
} else {
r_958 = x_949;
}
x_959 = r_958;
t_960 = k_std_map_entries_c42aab45(t_935.f_3.clone());
t_961 = x_959;
t_963 = 0u64;
t_964 = (t_960.len() as u64);
'l_L_965: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_963) >= (t_964)) as u8)) != 0 {
break 'l_L_965;
} else {
}
t_962 = t_960[__nm_ix(t_963)].clone();
t_966 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_967 = __nm_cat(x_941.clone(), &*{t_966});
x_968 = __nm_cat(t_967, &*{t_962.f_0});
t_969 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_970 = t_962.f_1.f_0.clone();
t_971 = k_std_map_get_44a7418e_u(t_969, a0.f_8.clone(), t_970);
{ let __nm_s = t_971;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
t_972 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5ba3e7fb();
t_973 = __nm_cat(x_968, &*{t_972});
t_974 = t_962.f_1.f_0;
t_975 = __nm_cat(t_973, &*{t_974.f_0});
x_976 = { let mut __t = t_961; let __v = t_975; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1159 = x_976;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_977 = __f0;
x_978 = v_977.f_3;
x_979 = v_977.f_1;
t_980 = t_962.f_1.f_1.clone();
t_981 = k_std_map_entries_1d1ceaac(t_980);
t_982 = t_961;
t_984 = 0u64;
t_985 = (t_981.len() as u64);
'l_L_986: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_984) >= (t_985)) as u8)) != 0 {
break 'l_L_986;
} else {
}
t_983 = t_981[__nm_ix(t_984)].clone();
t_987 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_988 = k_std_set_has_d3ea80de_u(t_987, x_978.clone(), t_983.f_0.clone());
t_989 = ((t_988) ^ (1u8));
if (t_989) != 0 {
t_990 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0a3e7bc2();
t_991 = __nm_cat(x_968.clone(), &*{t_990});
t_992 = __nm_cat(t_991, &*{t_983.f_0});
x_993 = { let mut __t = t_982; let __v = t_992; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_994 = x_993;
} else {
r_994 = t_982;
}
x_995 = r_994;
{ let __nm_s = t_983.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_996 = __f0.clone();
r_1010 = x_995;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_997 = __f0.clone();
r_1010 = x_995;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_998 = __f0.clone();
r_1010 = x_995;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_999 = __f0.clone();
v_1000 = __f1.clone();
r_1010 = x_995;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_1001 = __f0.clone();
t_1002 = k_strata_kernel_settings_view_argument_pro_ad5724a0_u(a0.clone(), v_1001);
{ let __nm_s = t_1002;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1008 = x_995;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1003 = __f0;
t_1004 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_1005 = __nm_cat(x_968.clone(), &*{t_1004});
t_1006 = __nm_cat(t_1005, &*{v_1003});
x_1007 = { let mut __t = x_995; let __v = t_1006; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1008 = x_1007;
}
_ => {
__nm_trap();
}
}
}
x_1009 = r_1008;
r_1010 = x_1009;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_1010 = x_995;
}
_ => {
__nm_trap();
}
}
}
x_1011 = r_1010;
{ let __nm_s = t_983.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_1012 = __f0;
r_1056 = x_1011;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_1013 = __f0;
r_1056 = x_1011;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_1014 = __f0;
r_1056 = x_1011;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_1015 = __f0;
v_1016 = __f1;
t_1017 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1018 = k_std_map_get_ab55f9eb_u(t_1017, t_935.f_3.clone(), v_1015.clone());
{ let __nm_s = t_1018;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_52fe7aae::C0 => {
t_1019 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kce8a39dd();
t_1020 = __nm_cat(x_968.clone(), &*{t_1019});
t_1021 = __nm_cat(t_1020, &*{v_1015});
x_1022 = { let mut __t = x_1011; let __v = t_1021; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1053 = x_1022;
}
__nm_Tstd_Option_52fe7aae::C1(__f0) => {
v_1023 = __f0;
t_1024 = ((v_1023.f_4) ^ (1u8));
if (t_1024) != 0 {
t_1025 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf();
t_1026 = __nm_cat(x_968.clone(), &*{t_1025});
t_1027 = __nm_cat(t_1026, &*{v_1015});
t_1028 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k42856c0b();
t_1029 = __nm_cat(t_1027, &*{t_1028});
x_1030 = { let mut __t = x_1011; let __v = t_1029; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1050 = x_1030;
} else {
t_1039 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> u8 { k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_1031(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>) };
t_1040 = k_std_map_values_9d67bb69(v_1023.f_1);
t_1041 = k_std_array_any_354c1bc1_u(t_1039, t_1040);
if (t_1041) != 0 {
t_1042 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf();
t_1043 = __nm_cat(x_968.clone(), &*{t_1042});
t_1044 = __nm_cat(t_1043, &*{v_1015});
t_1045 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k074175df();
t_1046 = __nm_cat(t_1044, &*{t_1045});
x_1047 = { let mut __t = x_1011; let __v = t_1046; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1048 = x_1047;
} else {
r_1048 = x_1011;
}
x_1049 = r_1048;
r_1050 = x_1049;
}
x_1051 = r_1050;
x_1052 = x_1051;
r_1053 = x_1052;
}
_ => {
__nm_trap();
}
}
}
x_1054 = r_1053;
r_1056 = x_1054;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_1055 = __f0;
r_1056 = x_1011;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_1056 = x_1011;
}
_ => {
__nm_trap();
}
}
}
x_1057 = r_1056;
x_1058 = x_1057;
t_982 = x_1058;
t_984 = (t_984).wrapping_add(1u64);
}
x_1059 = t_982;
t_1060 = t_962.f_1.f_6.clone();
{ let __nm_s = t_1060;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_1080 = x_1059;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_1061 = __f0;
t_1062 = k_std_map_entries_9d6fd27b(v_1061);
t_1063 = x_1059;
t_1065 = 0u64;
t_1066 = (t_1062.len() as u64);
'l_L_1067: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_1065) >= (t_1066)) as u8)) != 0 {
break 'l_L_1067;
} else {
}
t_1064 = t_1062[__nm_ix(t_1065)].clone();
t_1068 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2a5adedb();
t_1069 = __nm_cat(x_968.clone(), &*{t_1068});
x_1070 = __nm_cat(t_1069, &*{t_1064.f_0});
t_1071 = t_1064.f_1.f_0.clone();
t_1072 = t_1064.f_1.f_1.clone();
t_1073 = t_1064.f_1.f_2.clone();
t_1074 = t_1064.f_1.f_3;
t_1075 = Tstd_Tuple4_4e479f68 { f_0: t_1071, f_1: t_1072, f_2: t_1073, f_3: t_1074 };
x_1076 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u(a0.clone(), x_1070, x_979.clone(), t_1075, 1u8, t_1063);
x_1077 = x_1076;
x_1078 = x_1077;
t_1063 = x_1078;
t_1065 = (t_1065).wrapping_add(1u64);
}
x_1079 = t_1063;
r_1080 = x_1079;
}
_ => {
__nm_trap();
}
}
}
x_1081 = r_1080;
t_1082 = t_962.f_1.f_7.clone();
{ let __nm_s = t_1082;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_1102 = x_1081;
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_1083 = __f0;
t_1084 = k_std_map_entries_45c2102e(v_1083);
t_1085 = x_1081;
t_1087 = 0u64;
t_1088 = (t_1084.len() as u64);
'l_L_1089: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_1087) >= (t_1088)) as u8)) != 0 {
break 'l_L_1089;
} else {
}
t_1086 = t_1084[__nm_ix(t_1087)].clone();
t_1090 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd17c4ff4();
t_1091 = __nm_cat(x_968.clone(), &*{t_1090});
x_1092 = __nm_cat(t_1091, &*{t_1086.f_0});
t_1093 = t_1086.f_1.f_0.clone();
t_1094 = t_1086.f_1.f_1.clone();
t_1095 = t_1086.f_1.f_2.clone();
t_1096 = t_1086.f_1.f_3;
t_1097 = Tstd_Tuple4_4e479f68 { f_0: t_1093, f_1: t_1094, f_2: t_1095, f_3: t_1096 };
x_1098 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u(a0.clone(), x_1092, x_979.clone(), t_1097, 0u8, t_1085);
x_1099 = x_1098;
x_1100 = x_1099;
t_1085 = x_1100;
t_1087 = (t_1087).wrapping_add(1u64);
}
x_1101 = t_1085;
r_1102 = x_1101;
}
_ => {
__nm_trap();
}
}
}
x_1103 = r_1102;
t_1104 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1105 = k_std_map_get_72d7be2b_u(t_1104, a0.f_1.clone(), x_979);
{ let __nm_s = t_1105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_1157 = x_1103;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_1106 = __f0;
t_1107 = t_962.f_1.f_2.clone();
t_1108 = x_1103;
t_1110 = 0u64;
t_1111 = (t_1107.len() as u64);
'l_L_1112: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_1110) >= (t_1111)) as u8)) != 0 {
break 'l_L_1112;
} else {
}
t_1109 = t_1107[__nm_ix(t_1110)].clone();
t_1113 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1114 = k_std_map_get_57f6cd71_u(t_1113, v_1106.f_2.clone(), t_1109.clone());
{ let __nm_s = t_1114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_1119 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_1115 = __f0;
t_1116 = k_strata_kernel_types_FieldType_ref_target_01044950(v_1115.f_2);
{ let __nm_s = t_1116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_1118 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_1117 = __f0;
r_1118 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_1119 = r_1118;
}
_ => {
__nm_trap();
}
}
}
t_1120 = ((r_1119) ^ (1u8));
if (t_1120) != 0 {
t_1121 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_1122 = __nm_cat(x_968.clone(), &*{t_1121});
t_1123 = __nm_cat(t_1122, &*{t_1109.f_0});
t_1124 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka814e58d();
t_1125 = __nm_cat(t_1123, &*{t_1124});
x_1126 = { let mut __t = t_1108; let __v = t_1125; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1127 = x_1126;
} else {
r_1127 = t_1108;
}
x_1128 = r_1127;
t_1108 = x_1128;
t_1110 = (t_1110).wrapping_add(1u64);
}
x_1129 = t_1108;
t_1130 = t_962.f_1.f_3;
t_1131 = x_1129;
t_1133 = 0u64;
t_1134 = (t_1130.len() as u64);
'l_L_1135: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_1133) >= (t_1134)) as u8)) != 0 {
break 'l_L_1135;
} else {
}
t_1132 = t_1130[__nm_ix(t_1133)].clone();
t_1136 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1137 = k_std_map_get_57f6cd71_u(t_1136, v_1106.f_2.clone(), t_1132.clone());
{ let __nm_s = t_1137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_1146 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_1138 = __f0;
{ let __nm_s = v_1138.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_1145 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_1145 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_1145 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_1145 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_1139 = __f0;
v_1140 = __f1;
r_1145 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_1141 = __f0;
r_1145 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_1142 = __f0;
v_1143 = __f1;
v_1144 = __f2;
r_1145 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_1145 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_1146 = r_1145;
}
_ => {
__nm_trap();
}
}
}
t_1147 = ((r_1146) ^ (1u8));
if (t_1147) != 0 {
t_1148 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_1149 = __nm_cat(x_968.clone(), &*{t_1148});
t_1150 = __nm_cat(t_1149, &*{t_1132.f_0});
t_1151 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k402c6faf();
t_1152 = __nm_cat(t_1150, &*{t_1151});
x_1153 = { let mut __t = t_1131; let __v = t_1152; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1154 = x_1153;
} else {
r_1154 = t_1131;
}
x_1155 = r_1154;
t_1131 = x_1155;
t_1133 = (t_1133).wrapping_add(1u64);
}
x_1156 = t_1131;
r_1157 = x_1156;
}
_ => {
__nm_trap();
}
}
}
x_1158 = r_1157;
r_1159 = x_1158;
}
_ => {
__nm_trap();
}
}
}
x_1160 = r_1159;
x_1161 = x_1160;
t_961 = x_1161;
t_963 = (t_963).wrapping_add(1u64);
}
x_1162 = t_961;
t_1163 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1164 = k_std_set_insert_9d1a40e7_u(t_1163, t_934.f_1, t_935.f_1);
t_934 = Tstd_Tuple2_ef805bd5 { f_0: x_1162, f_1: t_1164 };
t_936 = (t_936).wrapping_add(1u64);
}
x_1165 = t_934.f_0;
t_1166 = k_std_map_values_0e7cc881(a0.f_1.clone());
t_1167 = x_1165;
t_1169 = 0u64;
t_1170 = (t_1166.len() as u64);
'l_L_1171: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_1169) >= (t_1170)) as u8)) != 0 {
break 'l_L_1171;
} else {
}
t_1168 = t_1166[__nm_ix(t_1169)].clone();
x_1172 = k_strata_kernel_definitions_unique_problem_c2f2131d_u(t_1168, t_1167);
t_1167 = x_1172;
t_1169 = (t_1169).wrapping_add(1u64);
}
x_1173 = t_1167;
x_1174 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u(a0.clone(), x_2.clone(), x_1173);
x_1175 = k_strata_kernel_definitions_automation_pro_12d527e1_u(a0.clone(), x_2.clone(), x_1174);
x_1176 = k_strata_kernel_definitions_operation_prob_0777cbb4_u(a0.clone(), x_2, x_1175);
x_1177 = k_strata_kernel_aggregates_problems_17b05020_u(a0.clone(), x_1176);
x_1178 = k_strata_kernel_settings_definition_proble_3256fd2f_u(a0.clone(), x_1177);
x_1179 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u(a0.clone(), x_1178);
x_1180 = k_strata_kernel_holds_problems_9f278cba_u(a0.clone(), x_1179);
x_1181 = k_strata_kernel_duties_problems_53753172_u(a0.clone(), x_1180);
x_1182 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u(a0.clone(), x_1181);
x_1183 = k_strata_kernel_object_meta_problems_6349296e_u(a0.clone(), x_1182);
x_1184 = k_strata_kernel_search_problems_833baaed_u(a0.clone(), x_1183);
x_1185 = k_strata_kernel_templates_problems_ca8fa7cd_u(a0.clone(), x_1184);
x_1186 = k_strata_kernel_products_problems_8aa5d983_u(a0.clone(), x_1185);
x_1187 = k_strata_kernel_ui_problems_8fa4825d_u(a0, x_1186);
return x_1187;
}

pub fn k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Arc<Vec<Tstrata_types_WorkflowDef>> {
let mut t_2: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>);
let mut t_3: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
t_2 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_WorkflowDef| -> u8 { k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>) };
t_3 = k_std_map_values_c92b1204(a0.f_7);
return k_std_array_filter_7fd3ab8b_u(t_2, t_3);
}

pub fn k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u_l_0(mut cp_1: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_WorkflowDef) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_1, cp_1);
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u(mut a0: Arc<String>, mut a1: Tstrata_types_SettingDef, mut a2: Tstrata_types_SettingAllowed, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_3: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut r_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_19: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut r_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut r_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_35: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_36: u64 = 0u64;
let mut t_37: u64 = 0u64;
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_41: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut r_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_49: i64 = 0i64;
let mut v_50: i64 = 0i64;
let mut v_51: u8 = 0u8;
let mut v_52: i64 = 0i64;
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut v_55: Arc<String> = Arc::new(String::new());
let mut v_56: i64 = 0i64;
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut v_59: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_60: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut r_79: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Big = Big::default();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Big = Big::default();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: u8 = 0u8;
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut r_107: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Big = Big::default();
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
let mut t_121: u8 = 0u8;
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: u8 = 0u8;
let mut t_125: u8 = 0u8;
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: u8 = 0u8;
let mut t_129: u8 = 0u8;
let mut t_130: u8 = 0u8;
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut r_137: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Big = Big::default();
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Big = Big::default();
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: u8 = 0u8;
let mut t_153: u8 = 0u8;
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: u8 = 0u8;
let mut t_157: u8 = 0u8;
let mut t_158: u8 = 0u8;
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut r_165: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_166: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_167: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: u8 = 0u8;
let mut t_172: u8 = 0u8;
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut r_179: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_180: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingAllowed::C0(__f0) => {
v_0 = __f0;
t_3 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_settings_allowed_definitio_e1578d48_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_4 = k_std_array_any_8ead2542_u(t_3, v_0.clone());
t_5 = ((t_4) ^ (1u8));
if (t_5) != 0 {
t_6 = __nm_bofu((((v_0.len() as u64)) as u128));
t_7 = Big::S(0i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
t_9 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kce61363c();
t_10 = __nm_cat(a0.clone(), &*{t_9});
r_11 = { let mut __t = a3; let __v = t_10; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_11 = a3;
}
t_12 = r_11;
t_14 = 0u64;
t_15 = (v_0.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.settings.allowed_definition_problems");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = v_0[__nm_ix(t_14)].clone();
t_17 = a1.f_2.f_0.clone();
t_18 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_17, t_13);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
r_25 = t_12;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_19 = __f0;
t_20 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_k79c666a7();
t_21 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_22 = __nm_cat(v_19.f_1, &*{t_21});
t_23 = __nm_cat(t_20, &*{t_22});
t_24 = __nm_cat(a0.clone(), &*{t_23});
r_25 = { let mut __t = t_12; let __v = t_24; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_25;
t_14 = (t_14).wrapping_add(1u64);
}
t_26 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kf12b46a7();
t_27 = __nm_cat(a0, &*{t_26});
r_48 = { let mut __t = t_12; let __v = t_27; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
t_28 = __nm_bofu((((v_0.len() as u64)) as u128));
t_29 = Big::S(0i64);
t_30 = __nm_beq(t_28, t_29);
if (t_30) != 0 {
t_31 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kce61363c();
t_32 = __nm_cat(a0.clone(), &*{t_31});
r_33 = { let mut __t = a3; let __v = t_32; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_33 = a3;
}
t_34 = r_33;
t_36 = 0u64;
t_37 = (v_0.len() as u64);
'l_L_38: loop {
__nm_tick("strata.kernel.settings.allowed_definition_problems");
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = v_0[__nm_ix(t_36)].clone();
t_39 = a1.f_2.f_0.clone();
t_40 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_39, t_35);
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
r_47 = t_34;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_41 = __f0;
t_42 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_k79c666a7();
t_43 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_44 = __nm_cat(v_41.f_1, &*{t_43});
t_45 = __nm_cat(t_42, &*{t_44});
t_46 = __nm_cat(a0.clone(), &*{t_45});
r_47 = { let mut __t = t_34; let __v = t_46; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_34 = r_47;
t_36 = (t_36).wrapping_add(1u64);
}
r_48 = t_34;
}
r_180 = r_48;
}
__nm_Tstrata_types_SettingAllowed::C1(__f0, __f1) => {
v_49 = __f0;
v_50 = __f1;
{ let __nm_s = a1.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_61 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_51 = __f0;
r_61 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_52 = __f0;
t_53 = (((v_49) <= (v_52)) as u8);
t_54 = (((v_52) <= (v_50)) as u8);
r_61 = ((t_53) & (t_54));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_55 = __f0;
r_61 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_56 = __f0;
t_57 = (((v_49) <= (v_56)) as u8);
t_58 = (((v_56) <= (v_50)) as u8);
r_61 = ((t_57) & (t_58));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_59 = __f0;
r_61 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_60 = __f0;
r_61 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_62 = ((r_61) ^ (1u8));
if (t_62) != 0 {
t_63 = (((v_50) < (v_49)) as u8);
if (t_63) != 0 {
t_64 = a1.f_2.f_0.clone();
t_65 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd();
t_66 = __nm_seq(&*{t_64}, &*{t_65});
t_67 = ((t_66) ^ (1u8));
t_68 = a1.f_2.f_0.clone();
t_69 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e();
t_70 = __nm_seq(&*{t_68}, &*{t_69});
t_71 = ((t_70) ^ (1u8));
t_72 = ((t_67) & (t_71));
if (t_72) != 0 {
t_73 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82();
t_74 = a1.f_2.f_0;
t_75 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = __nm_cat(t_73, &*{t_76});
t_78 = __nm_cat(a0.clone(), &*{t_77});
r_79 = { let mut __t = a3; let __v = t_78; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_79 = a3;
}
t_80 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kee0c2fda();
t_81 = __nm_bofs(((v_49) as i128));
t_82 = __nm_bdec(t_81);
t_83 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_k705f0b5b();
t_84 = __nm_bofs(((v_50) as i128));
t_85 = __nm_bdec(t_84);
t_86 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = __nm_cat(t_83, &*{t_87});
t_89 = __nm_cat(t_82, &*{t_88});
t_90 = __nm_cat(t_80, &*{t_89});
t_91 = __nm_cat(a0.clone(), &*{t_90});
r_108 = { let mut __t = r_79; let __v = t_91; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
t_92 = a1.f_2.f_0.clone();
t_93 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd();
t_94 = __nm_seq(&*{t_92}, &*{t_93});
t_95 = ((t_94) ^ (1u8));
t_96 = a1.f_2.f_0.clone();
t_97 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e();
t_98 = __nm_seq(&*{t_96}, &*{t_97});
t_99 = ((t_98) ^ (1u8));
t_100 = ((t_95) & (t_99));
if (t_100) != 0 {
t_101 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82();
t_102 = a1.f_2.f_0;
t_103 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = __nm_cat(t_101, &*{t_104});
t_106 = __nm_cat(a0.clone(), &*{t_105});
r_107 = { let mut __t = a3; let __v = t_106; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_107 = a3;
}
r_108 = r_107;
}
t_109 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_k4266f392();
t_110 = __nm_bofs(((v_49) as i128));
t_111 = __nm_bdec(t_110);
t_112 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd60c1d11();
t_113 = __nm_bofs(((v_50) as i128));
t_114 = __nm_bdec(t_113);
t_115 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_116 = __nm_cat(t_114, &*{t_115});
t_117 = __nm_cat(t_112, &*{t_116});
t_118 = __nm_cat(t_111, &*{t_117});
t_119 = __nm_cat(t_109, &*{t_118});
t_120 = __nm_cat(a0, &*{t_119});
r_167 = { let mut __t = r_108; let __v = t_120; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
t_121 = (((v_50) < (v_49)) as u8);
if (t_121) != 0 {
t_122 = a1.f_2.f_0.clone();
t_123 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd();
t_124 = __nm_seq(&*{t_122}, &*{t_123});
t_125 = ((t_124) ^ (1u8));
t_126 = a1.f_2.f_0.clone();
t_127 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e();
t_128 = __nm_seq(&*{t_126}, &*{t_127});
t_129 = ((t_128) ^ (1u8));
t_130 = ((t_125) & (t_129));
if (t_130) != 0 {
t_131 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82();
t_132 = a1.f_2.f_0;
t_133 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_134 = __nm_cat(t_132, &*{t_133});
t_135 = __nm_cat(t_131, &*{t_134});
t_136 = __nm_cat(a0.clone(), &*{t_135});
r_137 = { let mut __t = a3; let __v = t_136; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_137 = a3;
}
t_138 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kee0c2fda();
t_139 = __nm_bofs(((v_49) as i128));
t_140 = __nm_bdec(t_139);
t_141 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_k705f0b5b();
t_142 = __nm_bofs(((v_50) as i128));
t_143 = __nm_bdec(t_142);
t_144 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_145 = __nm_cat(t_143, &*{t_144});
t_146 = __nm_cat(t_141, &*{t_145});
t_147 = __nm_cat(t_140, &*{t_146});
t_148 = __nm_cat(t_138, &*{t_147});
t_149 = __nm_cat(a0, &*{t_148});
r_166 = { let mut __t = r_137; let __v = t_149; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
t_150 = a1.f_2.f_0.clone();
t_151 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd();
t_152 = __nm_seq(&*{t_150}, &*{t_151});
t_153 = ((t_152) ^ (1u8));
t_154 = a1.f_2.f_0.clone();
t_155 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e();
t_156 = __nm_seq(&*{t_154}, &*{t_155});
t_157 = ((t_156) ^ (1u8));
t_158 = ((t_153) & (t_157));
if (t_158) != 0 {
t_159 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82();
t_160 = a1.f_2.f_0;
t_161 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_162 = __nm_cat(t_160, &*{t_161});
t_163 = __nm_cat(t_159, &*{t_162});
t_164 = __nm_cat(a0, &*{t_163});
r_165 = { let mut __t = a3; let __v = t_164; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_165 = a3;
}
r_166 = r_165;
}
r_167 = r_166;
}
r_180 = r_167;
}
__nm_Tstrata_types_SettingAllowed::C2(__f0) => {
v_168 = __f0;
t_169 = a1.f_2.f_0.clone();
t_170 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd();
t_171 = __nm_seq(&*{t_169}, &*{t_170});
t_172 = ((t_171) ^ (1u8));
if (t_172) != 0 {
t_173 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_k05ae248d();
t_174 = a1.f_2.f_0;
t_175 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_176 = __nm_cat(t_174, &*{t_175});
t_177 = __nm_cat(t_173, &*{t_176});
t_178 = __nm_cat(a0, &*{t_177});
r_179 = { let mut __t = a3; let __v = t_178; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_179 = a3;
}
r_180 = r_179;
}
_ => {
__nm_trap();
}
}
}
return r_180;
}

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k05ae248d__nm_init() -> Arc<String> {
return Arc::new(String::from(": a reference names a record by a whole number, so its type is i64, not "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k05ae248d() -> Arc<String> { __nm_konst(14348377078322201541u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_k05ae248d", k_strata_kernel_settings_allowed_definitio_e1578d48_u_k05ae248d__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k4266f392__nm_init() -> Arc<String> {
return Arc::new(String::from(": the default is outside the range "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k4266f392() -> Arc<String> { __nm_konst(9828214426245699838u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_k4266f392", k_strata_kernel_settings_allowed_definitio_e1578d48_u_k4266f392__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k705f0b5b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is more than "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k705f0b5b() -> Arc<String> { __nm_konst(13708263996208053353u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_k705f0b5b", k_strata_kernel_settings_allowed_definitio_e1578d48_u_k705f0b5b__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k79c666a7__nm_init() -> Arc<String> {
return Arc::new(String::from(": allowed value: "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k79c666a7() -> Arc<String> { __nm_konst(7547802988382917891u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_k79c666a7", k_strata_kernel_settings_allowed_definitio_e1578d48_u_k79c666a7__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82__nm_init() -> Arc<String> {
return Arc::new(String::from(": a range allows whole numbers, not type "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82() -> Arc<String> { __nm_konst(10901247432425163446u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82", k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd__nm_init() -> Arc<String> {
return Arc::new(String::from("i64"));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd() -> Arc<String> { __nm_konst(12223456273090366358u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kce61363c__nm_init() -> Arc<String> {
return Arc::new(String::from(": a closed list allows at least one value"));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kce61363c() -> Arc<String> { __nm_konst(14483303785442553756u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kce61363c", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kce61363c__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9__nm_init() -> Arc<String> {
return Arc::new(String::from(" (WG-5600)"));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9() -> Arc<String> { __nm_konst(12393780023373721601u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd60c1d11__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd60c1d11() -> Arc<String> { __nm_konst(16605985091344109330u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd60c1d11", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd60c1d11__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kee0c2fda__nm_init() -> Arc<String> {
return Arc::new(String::from(": the range is empty: "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kee0c2fda() -> Arc<String> { __nm_konst(18032495524120310344u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kee0c2fda", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kee0c2fda__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kf12b46a7__nm_init() -> Arc<String> {
return Arc::new(String::from(": the default is not one of the allowed values (WG-5600)"));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kf12b46a7() -> Arc<String> { __nm_konst(16363157562171339463u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kf12b46a7", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kf12b46a7__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e__nm_init() -> Arc<String> {
return Arc::new(String::from("timestamp"));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e() -> Arc<String> { __nm_konst(2188761634364732713u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e__nm_init) }

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_l_1(mut cp_2: Tstrata_types_SettingDef, mut a0: Tstrata_types_Value) -> u8 {
return k_strata_types_Value_eq_f48447d0_u(a0, cp_2.f_3);
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Big = Big::default();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_16: Tstd_Tuple2_ce2945c9 = Tstd_Tuple2_ce2945c9::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut x_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_32: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut r_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_39: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_40: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut v_41: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut r_42: u8 = 0u8;
let mut r_43: u8 = 0u8;
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut r_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: u8 = 0u8;
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut r_54: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_55: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_59: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_60: u8 = 0u8;
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut r_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_66: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_67: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_68: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut r_74: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_75: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_76: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut v_77: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
let mut r_78: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_79: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_80: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d569fa66::C0 => {
r_80 = a2;
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_0 = __f0;
x_1 = k_std_map_size_335da5fe(v_0.clone());
t_2 = k_strata_kernel_limits_MAX_SETTINGS_2869536e(0u8);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = k_strata_kernel_settings_definition_proble_17431caa_u_k7d71c532();
t_5 = __nm_bdec(x_1);
t_6 = k_strata_kernel_settings_definition_proble_17431caa_u_k5cecba35();
t_7 = k_strata_kernel_limits_MAX_SETTINGS_2869536e(0u8);
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(t_6, &*{t_8});
t_10 = __nm_cat(t_5, &*{t_9});
t_11 = __nm_cat(t_4, &*{t_10});
r_12 = { let mut __t = a2; let __v = t_11; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_12 = a2;
}
x_13 = r_12;
t_14 = k_std_map_entries_f6179a58(v_0);
t_15 = x_13;
t_17 = 0u64;
t_18 = (t_14.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.settings.definition_problems_against");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_14[__nm_ix(t_17)].clone();
t_20 = k_strata_kernel_settings_definition_proble_17431caa_u_k8f90ad18();
t_21 = t_16.f_1.f_0.clone();
x_22 = __nm_cat(t_20, &*{t_21.f_0});
t_23 = t_16.f_1.f_0.clone();
t_24 = k_strata_types_SettingId_eq_2c123bba_u(t_16.f_0.clone(), t_23);
t_25 = ((t_24) ^ (1u8));
if (t_25) != 0 {
t_26 = k_strata_kernel_settings_definition_proble_17431caa_u_ka5c8957b();
t_27 = t_16.f_0.f_0;
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = __nm_cat(x_22.clone(), &*{t_28});
r_30 = { let mut __t = t_15; let __v = t_29; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_30 = t_15;
}
x_31 = r_30;
t_32 = t_16.f_1.f_4.clone();
t_33 = k_std_set_size_77bcfc52(t_32);
t_34 = Big::S(0i64);
t_35 = __nm_beq(t_33, t_34);
if (t_35) != 0 {
t_36 = k_strata_kernel_settings_definition_proble_17431caa_u_kb5e09549();
t_37 = __nm_cat(x_22.clone(), &*{t_36});
r_38 = { let mut __t = x_31; let __v = t_37; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_38 = x_31;
}
x_39 = r_38;
t_40 = t_16.f_1.f_5.clone();
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0a901e80::C0 => {
r_43 = 0u8;
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
v_41 = __f0;
{ let __nm_s = v_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_42 = 0u8;
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_42 = 0u8;
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_42 = 1u8;
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_42 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_43 = r_42;
}
_ => {
__nm_trap();
}
}
}
if (r_43) != 0 {
t_44 = k_strata_kernel_settings_definition_proble_17431caa_u_kad948ebb();
t_45 = __nm_cat(x_22.clone(), &*{t_44});
r_46 = { let mut __t = x_39; let __v = t_45; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_46 = x_39;
}
x_47 = r_46;
t_48 = t_16.f_1.f_1.clone();
t_49 = k_std_str_trim_f3b21b62(t_48);
t_50 = k_strata_kernel_settings_definition_proble_17431caa_u_k1ed806db();
t_51 = __nm_seq(&*{t_49}, &*{t_50});
if (t_51) != 0 {
t_52 = k_strata_kernel_settings_definition_proble_17431caa_u_k27a55acf();
t_53 = __nm_cat(x_22.clone(), &*{t_52});
r_54 = { let mut __t = x_47; let __v = t_53; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_54 = x_47;
}
x_55 = r_54;
t_59 = { let __c0 = t_16.f_1.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_settings_definition_proble_17431caa_u_l_56(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_60 = k_std_array_any_2cbde623_u(t_59, a1.clone());
if (t_60) != 0 {
t_61 = k_strata_kernel_settings_definition_proble_17431caa_u_ka8bfe8e8();
t_62 = __nm_cat(x_22.clone(), &*{t_61});
r_63 = { let mut __t = x_55; let __v = t_62; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_63 = x_55;
}
x_64 = r_63;
t_65 = t_16.f_1.f_2.clone();
t_66 = t_16.f_1.f_3.clone();
t_67 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_65.f_0, t_66);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
r_74 = x_64;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_68 = __f0;
t_69 = k_strata_kernel_settings_definition_proble_17431caa_u_k56d93913();
t_70 = k_strata_kernel_settings_definition_proble_17431caa_u_k148f2896();
t_71 = __nm_cat(v_68.f_1, &*{t_70});
t_72 = __nm_cat(t_69, &*{t_71});
t_73 = __nm_cat(x_22.clone(), &*{t_72});
r_74 = { let mut __t = x_64; let __v = t_73; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_75 = r_74;
t_76 = t_16.f_1.f_8.clone();
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_94b86190::C0 => {
r_78 = x_75;
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
v_77 = __f0;
r_78 = k_strata_kernel_settings_allowed_definitio_e1578d48_u(x_22, t_16.f_1, v_77, x_75);
}
_ => {
__nm_trap();
}
}
}
x_79 = r_78;
t_15 = x_79;
t_17 = (t_17).wrapping_add(1u64);
}
r_80 = t_15;
}
_ => {
__nm_trap();
}
}
}
return r_80;
}

fn k_strata_kernel_settings_definition_proble_17431caa_u_k148f2896__nm_init() -> Arc<String> {
return Arc::new(String::from(" (SET-002)"));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k148f2896() -> Arc<String> { __nm_konst(1895412725159315170u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k148f2896", k_strata_kernel_settings_definition_proble_17431caa_u_k148f2896__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_k1ed806db__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k1ed806db() -> Arc<String> { __nm_konst(987618793372518133u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k1ed806db", k_strata_kernel_settings_definition_proble_17431caa_u_k1ed806db__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_k27a55acf__nm_init() -> Arc<String> {
return Arc::new(String::from(": a setting needs a label"));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k27a55acf() -> Arc<String> { __nm_konst(12326813626185627615u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k27a55acf", k_strata_kernel_settings_definition_proble_17431caa_u_k27a55acf__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_k56d93913__nm_init() -> Arc<String> {
return Arc::new(String::from(": default: "));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k56d93913() -> Arc<String> { __nm_konst(3020690252461618187u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k56d93913", k_strata_kernel_settings_definition_proble_17431caa_u_k56d93913__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_k5cecba35__nm_init() -> Arc<String> {
return Arc::new(String::from(" settings is more than the maximum of "));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k5cecba35() -> Arc<String> { __nm_konst(14649032797755488509u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k5cecba35", k_strata_kernel_settings_definition_proble_17431caa_u_k5cecba35__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_k7d71c532__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k7d71c532() -> Arc<String> { __nm_konst(2519681021477732151u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k7d71c532", k_strata_kernel_settings_definition_proble_17431caa_u_k7d71c532__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_k8f90ad18__nm_init() -> Arc<String> {
return Arc::new(String::from("setting "));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k8f90ad18() -> Arc<String> { __nm_konst(3770550472135745357u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k8f90ad18", k_strata_kernel_settings_definition_proble_17431caa_u_k8f90ad18__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_ka5c8957b__nm_init() -> Arc<String> {
return Arc::new(String::from(": held under the key "));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_ka5c8957b() -> Arc<String> { __nm_konst(11328174737330508457u64, "k_strata_kernel_settings_definition_proble_17431caa_u_ka5c8957b", k_strata_kernel_settings_definition_proble_17431caa_u_ka5c8957b__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_ka8bfe8e8__nm_init() -> Arc<String> {
return Arc::new(String::from(": the name is that of a platform setting (SET-003)"));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_ka8bfe8e8() -> Arc<String> { __nm_konst(14292240588458368711u64, "k_strata_kernel_settings_definition_proble_17431caa_u_ka8bfe8e8", k_strata_kernel_settings_definition_proble_17431caa_u_ka8bfe8e8__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_kad948ebb__nm_init() -> Arc<String> {
return Arc::new(String::from(": a lock is by the platform or the tenant"));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_kad948ebb() -> Arc<String> { __nm_konst(17808372216506965902u64, "k_strata_kernel_settings_definition_proble_17431caa_u_kad948ebb", k_strata_kernel_settings_definition_proble_17431caa_u_kad948ebb__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_kb5e09549__nm_init() -> Arc<String> {
return Arc::new(String::from(": a setting allows at least one level"));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_kb5e09549() -> Arc<String> { __nm_konst(11835755745541383360u64, "k_strata_kernel_settings_definition_proble_17431caa_u_kb5e09549", k_strata_kernel_settings_definition_proble_17431caa_u_kb5e09549__nm_init) }

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_l_56(mut cp_57: Tstrata_types_SettingDef, mut a0: Arc<String>) -> u8 {
let mut t_58: Arc<String> = Arc::new(String::new());
t_58 = cp_57.f_0.f_0;
return __nm_seq(&*{a0}, &*{t_58});
}

pub fn k_strata_kernel_settings_definition_proble_3256fd2f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f(0u8);
return k_strata_kernel_settings_definition_proble_17431caa_u(a0, t_0, a1);
}

pub fn k_strata_kernel_settings_is_open_4b796051_u(mut a0: Tstrata_types_SettingDef, mut a1: Tstrata_types_SettingLevel) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_1: u8 = 0u8;
let mut v_2: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_1 = k_std_set_has_bc5e3875_u(t_0, a0.f_4, a1.clone());
if (t_1) != 0 {
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0a901e80::C0 => {
r_5 = 1u8;
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_settings_rank_94d462f4(a1);
t_4 = k_strata_kernel_settings_rank_94d462f4(v_2);
r_5 = (((t_3) <= (t_4)) as u8);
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

pub fn k_strata_kernel_settings_overrides_of_40b54414_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingId) -> Arc<Vec<Tstrata_types_SettingOverride>> {
let mut v_0: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_SettingOverride) -> u8> = (Arc::new(|_p0: Tstrata_types_SettingOverride| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingOverride) -> u8>);
let mut t_4: Arc<Vec<Tstrata_types_SettingOverride>> = Arc::new(Vec::new());
let mut r_5: Arc<Vec<Tstrata_types_SettingOverride>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_5 = k_strata_kernel_settings_overrides_of_40b54414_u_kc4dc1491();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_0 = __f0;
t_3 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_SettingOverride| -> u8 { k_strata_kernel_settings_overrides_of_40b54414_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingOverride) -> u8>) };
t_4 = k_std_map_values_b3d83791(v_0.f_0);
r_5 = k_std_array_filter_2c63bb01_u(t_3, t_4);
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_settings_overrides_of_40b54414_u_kc4dc1491__nm_init() -> Arc<Vec<Tstrata_types_SettingOverride>> {
return Arc::new(Vec::<Tstrata_types_SettingOverride>::new());
}

pub fn k_strata_kernel_settings_overrides_of_40b54414_u_kc4dc1491() -> Arc<Vec<Tstrata_types_SettingOverride>> { __nm_konst(8318521129049718167u64, "k_strata_kernel_settings_overrides_of_40b54414_u_kc4dc1491", k_strata_kernel_settings_overrides_of_40b54414_u_kc4dc1491__nm_init) }

pub fn k_strata_kernel_settings_overrides_of_40b54414_u_l_1(mut cp_2: Tstrata_types_SettingId, mut a0: Tstrata_types_SettingOverride) -> u8 {
return k_strata_types_SettingId_eq_2c123bba_u(a0.f_0, cp_2);
}

pub fn k_strata_kernel_settings_rank_94d462f4(mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut r_0: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_0 = 0u8;
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_0 = 1u8;
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_0 = 2u8;
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_0 = 3u8;
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k34b04bb5__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k34b04bb5() -> Arc<String> { __nm_konst(12554723047969253133u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k34b04bb5", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k34b04bb5__nm_init) }

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k52025a8f__nm_init() -> Arc<String> {
return Arc::new(String::from(": the type changes from "));
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k52025a8f() -> Arc<String> { __nm_konst(10600140153419410449u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k52025a8f", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k52025a8f__nm_init) }

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k5dc648d9__nm_init() -> Arc<String> {
return Arc::new(String::from("setting "));
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k5dc648d9() -> Arc<String> { __nm_konst(7315467051820481624u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k5dc648d9", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k5dc648d9__nm_init) }

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k94dd7790__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k94dd7790() -> Tstrata_types_SettingLevel { __nm_konst(4856425634708776468u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k94dd7790", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k94dd7790__nm_init) }

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kc3b6f199__nm_init() -> Arc<String> {
return Arc::new(String::from(" while overrides of it exist (SET-004)"));
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kc3b6f199() -> Arc<String> { __nm_konst(2633703645592260437u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kc3b6f199", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kc3b6f199__nm_init) }

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7() -> Tstd_Option_ac72a09a { __nm_konst(1988798879245599092u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7__nm_init) }

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kf6602664__nm_init() -> Tstrata_types_Result_fc0e846d {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_2: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_3: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_4: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_5: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_1 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_2 = k_std_map_empty_42b325fd();
t_3 = k_std_map_empty_7e58eb1a();
t_4 = k_std_set_empty_fb4c069a();
t_5 = Tstd_Tuple5_e5fdf935 { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
return Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_5)) };
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kf6602664() -> Tstrata_types_Result_fc0e846d { __nm_konst(12050205488047133528u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kf6602664", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kf6602664__nm_init) }

pub fn k_strata_kernel_settings_tenant_revision_e2978f36_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingId) -> u64 {
let mut v_0: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_3: u64 = 0u64;
let mut r_4: u64 = 0u64;
let mut r_5: u64 = 0u64;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_5 = 0u64;
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_9c42037d_u(t_1, v_0.f_1, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_4 = 0u64;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_3 = __f0;
r_4 = v_3;
}
_ => {
__nm_trap();
}
}
}
r_5 = r_4;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u(mut a0: Arc<String>, mut a1: Tstrata_types_Value) -> Tstd_Option_01f6520e {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut v_2: u8 = 0u8;
let mut v_3: i64 = 0i64;
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: i64 = 0i64;
let mut v_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_7: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_8: u8 = 0u8;
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_13: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_14: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_22: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: u8 = 0u8;
let mut v_25: u8 = 0u8;
let mut v_26: i64 = 0i64;
let mut v_27: Arc<String> = Arc::new(String::new());
let mut v_28: i64 = 0i64;
let mut v_29: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_30: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_31: u8 = 0u8;
let mut t_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_33: Arc<String> = Arc::new(String::new());
let mut t_34: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_35: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_36: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_37: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_45: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: u8 = 0u8;
let mut v_48: u8 = 0u8;
let mut v_49: i64 = 0i64;
let mut v_50: Arc<String> = Arc::new(String::new());
let mut v_51: i64 = 0i64;
let mut v_52: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_53: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_54: u8 = 0u8;
let mut t_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_58: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_59: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_60: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_68: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: u8 = 0u8;
let mut v_71: u8 = 0u8;
let mut v_72: i64 = 0i64;
let mut v_73: Arc<String> = Arc::new(String::new());
let mut v_74: i64 = 0i64;
let mut v_75: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_76: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_77: u8 = 0u8;
let mut t_78: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_81: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_82: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_83: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_91: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_92: Tstd_Option_19fb4d02 = Tstd_Option_19fb4d02::__nm_zero();
let mut t_93: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut v_96: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_97: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_98: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_99: Arc<String> = Arc::new(String::new());
let mut t_100: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_101: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_102: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_103: Arc<String> = Arc::new(String::new());
let mut t_104: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_105: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_106: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_107: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_108: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_109: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_110: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_111: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
t_0 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_2 = __f0.clone();
r_8 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_3 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_6 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_7 = __f0.clone();
r_8 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_8) != 0 {
t_9 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_12 = Tstd_Tuple2_72ac6b2c { f_0: t_11, f_1: v_10 };
r_13 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_13;
} else {
t_14 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_15 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9();
t_16 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_17 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff();
t_18 = __nm_cat(t_17, &*{a0});
t_19 = __nm_cat(t_16, &*{t_18});
t_20 = __nm_cat(t_15, &*{t_19});
t_21 = Tstd_Tuple2_72ac6b2c { f_0: t_14, f_1: t_20 };
r_22 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_21)) };
}
r_111 = r_22;
} else {
t_23 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4();
t_24 = __nm_seq(&*{a0.clone()}, &*{t_23});
if (t_24) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_25 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_26 = __f0.clone();
r_31 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_27 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_28 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_29 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_30 = __f0.clone();
r_31 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_31) != 0 {
t_32 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_36 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_33 = __f0;
t_34 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_35 = Tstd_Tuple2_72ac6b2c { f_0: t_34, f_1: v_33 };
r_36 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_35)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_36;
} else {
t_37 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_38 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9();
t_39 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_40 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff();
t_41 = __nm_cat(t_40, &*{a0});
t_42 = __nm_cat(t_39, &*{t_41});
t_43 = __nm_cat(t_38, &*{t_42});
t_44 = Tstd_Tuple2_72ac6b2c { f_0: t_37, f_1: t_43 };
r_45 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_44)) };
}
r_110 = r_45;
} else {
t_46 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383();
t_47 = __nm_seq(&*{a0.clone()}, &*{t_46});
if (t_47) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_48 = __f0.clone();
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_49 = __f0.clone();
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_50 = __f0.clone();
r_54 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_51 = __f0.clone();
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_52 = __f0.clone();
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_53 = __f0.clone();
r_54 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_54) != 0 {
t_55 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_59 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_56 = __f0;
t_57 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_58 = Tstd_Tuple2_72ac6b2c { f_0: t_57, f_1: v_56 };
r_59 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_58)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_59;
} else {
t_60 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_61 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9();
t_62 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_63 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff();
t_64 = __nm_cat(t_63, &*{a0});
t_65 = __nm_cat(t_62, &*{t_64});
t_66 = __nm_cat(t_61, &*{t_65});
t_67 = Tstd_Tuple2_72ac6b2c { f_0: t_60, f_1: t_66 };
r_68 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_67)) };
}
r_109 = r_68;
} else {
t_69 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c();
t_70 = __nm_seq(&*{a0.clone()}, &*{t_69});
if (t_70) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_71 = __f0.clone();
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_72 = __f0.clone();
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_73 = __f0.clone();
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_74 = __f0.clone();
r_77 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_75 = __f0.clone();
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_76 = __f0.clone();
r_77 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_77) != 0 {
t_78 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_82 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_79 = __f0;
t_80 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_81 = Tstd_Tuple2_72ac6b2c { f_0: t_80, f_1: v_79 };
r_82 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_81)) };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_82;
} else {
t_83 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_84 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9();
t_85 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_86 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff();
t_87 = __nm_cat(t_86, &*{a0});
t_88 = __nm_cat(t_85, &*{t_87});
t_89 = __nm_cat(t_84, &*{t_88});
t_90 = Tstd_Tuple2_72ac6b2c { f_0: t_83, f_1: t_89 };
r_91 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_90)) };
}
r_108 = r_91;
} else {
t_92 = k_strata_kernel_declared_types_lookup_5619b262(a0.clone());
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19fb4d02::C0 => {
t_93 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_94 = k_strata_kernel_settings_unknown_type_34f4eaeb(a0);
t_95 = Tstd_Tuple2_72ac6b2c { f_0: t_93, f_1: t_94 };
r_107 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_95)) };
}
__nm_Tstd_Option_19fb4d02::C1(__f0) => {
v_96 = __f0;
t_97 = k_strata_kernel_declared_types_value_probl_ddbc156d_u(v_96, a1.clone());
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_98 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_102 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_99 = __f0;
t_100 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_101 = Tstd_Tuple2_72ac6b2c { f_0: t_100, f_1: v_99 };
r_102 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_101)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_102;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_103 = __f0;
t_104 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_105 = Tstd_Tuple2_72ac6b2c { f_0: t_104, f_1: v_103 };
r_106 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_105)) };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_106;
}
_ => {
__nm_trap();
}
}
}
r_108 = r_107;
}
r_109 = r_108;
}
r_110 = r_109;
}
r_111 = r_110;
}
return r_111;
}

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383__nm_init() -> Arc<String> {
return Arc::new(String::from("string"));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383() -> Arc<String> { __nm_konst(17879189283242352381u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b__nm_init() -> Arc<String> {
return Arc::new(String::from("bool"));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b() -> Arc<String> { __nm_konst(1892131475710108671u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a value of type "));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff() -> Arc<String> { __nm_konst(10219615477496368650u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4__nm_init() -> Arc<String> {
return Arc::new(String::from("i64"));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4() -> Arc<String> { __nm_konst(2111805060209646632u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432() -> Tstrata_types_ErrorKind { __nm_konst(15668001000350112952u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9__nm_init() -> Arc<String> {
return Arc::new(String::from("a "));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9() -> Arc<String> { __nm_konst(9191766233748561461u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d() -> Tstrata_types_ErrorKind { __nm_konst(2937605135372268360u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d", k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590__nm_init() -> Tstd_Option_01f6520e {
return Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590() -> Tstd_Option_01f6520e { __nm_konst(5686928530742359705u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590", k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c__nm_init() -> Arc<String> {
return Arc::new(String::from("timestamp"));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c() -> Arc<String> { __nm_konst(16958707652976867934u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c", k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c__nm_init) }

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut r_9: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
r_9 = k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e();
} else {
t_2 = k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035();
t_3 = k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06();
t_4 = k_strata_kernel_declared_types_names_c08aecaf(0u8);
t_5 = k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = __nm_cat(t_3, &*{t_6});
t_8 = __nm_cat(a0, &*{t_7});
r_9 = __nm_cat(t_2, &*{t_8});
}
return r_9;
}

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69() -> Arc<String> { __nm_konst(16481556945514971462u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69", k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69__nm_init) }

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627__nm_init() -> Arc<String> {
return Arc::new(String::from("f64"));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627() -> Arc<String> { __nm_konst(14656252707253105503u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627", k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627__nm_init) }

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e__nm_init() -> Arc<String> {
return Arc::new(String::from("type f64 has no value in the kernel's value algebra, which holds no float"));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e() -> Arc<String> { __nm_konst(4028235093341273679u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e", k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e__nm_init) }

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035__nm_init() -> Arc<String> {
return Arc::new(String::from("type "));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035() -> Arc<String> { __nm_konst(16816417689536067577u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035", k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035__nm_init) }

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not one the kernel holds: bool, i64, string, timestamp, or a declared type ("));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06() -> Arc<String> { __nm_konst(2691686832747903662u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06", k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06__nm_init) }

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_UniqueDef) -> Tstrata_types_Result_6575a2b8 {
let mut t_0: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut t_3: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut t_4: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstd_Tuple2_9d87aac3 = Tstd_Tuple2_9d87aac3::__nm_zero();
let mut r_9: u8 = 0u8;
let mut t_10: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_17: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut t_20: u8 = 0u8;
let mut t_21: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_22: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut t_23: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_24: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
let mut v_28: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_29: Tstd_Tuple2_9d87aac3 = Tstd_Tuple2_9d87aac3::__nm_zero();
let mut t_30: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut r_31: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut r_32: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut r_33: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut v_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_35: Tstrata_types_Result_6575a2b8 = Tstrata_types_Result_6575a2b8::__nm_zero();
t_0 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_transition_duplicate_pair_0bd8848e_u_kf19dc3f9();
t_3 = t_2;
t_5 = 0u64;
t_6 = (v_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.transition.duplicate_pair");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = v_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0bd44c96::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_0bd44c96::C1(__f0) => {
v_8 = __f0.clone();
r_9 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_9) != 0 {
r_33 = t_3;
} else {
t_10 = k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k42e1a05b();
t_11 = t_10;
t_13 = 0u64;
t_14 = (a2.f_1.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.transition.duplicate_pair");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = a2.f_1[__nm_ix(t_13)].clone();
t_16 = k_strata_kernel_state_Record_get_4ef205d7_u(t_4.clone(), t_12);
{ let __v = t_16; __nm_push("strata.kernel.transition.duplicate_pair", &mut t_11, __v); }
t_13 = (t_13).wrapping_add(1u64);
}
x_17 = t_11;
t_19 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_transition_duplicate_pair_0bd8848e_u_l_18(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_20 = k_std_array_any_8ead2542_u(t_19, x_17.clone());
if (t_20) != 0 {
r_32 = t_3;
} else {
t_21 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_22 = k_std_cmp_array_d35884dd(t_21);
t_23 = k_std_map_get_15a76b45_u(t_22, t_3.f_1.clone(), x_17.clone());
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9c2dd50d::C0 => {
t_24 = k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k5c6c9c51();
t_25 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_26 = k_std_cmp_array_d35884dd(t_25);
t_27 = k_std_map_insert_6c5bc50d_u(t_26, t_3.f_1, x_17, t_4.f_0);
r_31 = Tstd_Tuple2_aeaa66a0 { f_0: t_24, f_1: t_27 };
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_28 = __f0;
t_29 = Tstd_Tuple2_9d87aac3 { f_0: v_28, f_1: t_4.f_0 };
t_30 = Tstd_Option_0bd44c96 { v: Arc::new(__nm_Tstd_Option_0bd44c96::C1(t_29)) };
r_31 = Tstd_Tuple2_aeaa66a0 { f_0: t_30, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_31;
}
r_33 = r_32;
}
t_3 = r_33;
t_5 = (t_5).wrapping_add(1u64);
}
r_35 = Tstrata_types_Result_6575a2b8 { v: Arc::new(__nm_Tstrata_types_Result_6575a2b8::C0(t_3.f_0)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_34 = __f0;
r_35 = Tstrata_types_Result_6575a2b8 { v: Arc::new(__nm_Tstrata_types_Result_6575a2b8::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k42e1a05b__nm_init() -> Arc<Vec<Tstrata_types_Value>> {
return Arc::new(Vec::<Tstrata_types_Value>::new());
}

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k42e1a05b() -> Arc<Vec<Tstrata_types_Value>> { __nm_konst(10716832649372751838u64, "k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k42e1a05b", k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k42e1a05b__nm_init) }

fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k5c6c9c51__nm_init() -> Tstd_Option_0bd44c96 {
return Tstd_Option_0bd44c96 { v: Arc::new(__nm_Tstd_Option_0bd44c96::C0) };
}

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k5c6c9c51() -> Tstd_Option_0bd44c96 { __nm_konst(18219638280882965643u64, "k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k5c6c9c51", k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k5c6c9c51__nm_init) }

fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_kf19dc3f9__nm_init() -> Tstd_Tuple2_aeaa66a0 {
let mut t_0: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_1: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
t_0 = Tstd_Option_0bd44c96 { v: Arc::new(__nm_Tstd_Option_0bd44c96::C0) };
t_1 = k_std_map_empty_caf3bf6a();
return Tstd_Tuple2_aeaa66a0 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_kf19dc3f9() -> Tstd_Tuple2_aeaa66a0 { __nm_konst(17345189623325517193u64, "k_strata_kernel_transition_duplicate_pair_0bd8848e_u_kf19dc3f9", k_strata_kernel_transition_duplicate_pair_0bd8848e_u_kf19dc3f9__nm_init) }

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_l_18(mut a0: Tstrata_types_Value) -> u8 {
return k_strata_kernel_types_Value_is_null_1f043704(a0);
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstrata_types_Timestamp) -> Tstrata_types_Result_7bb33e90 {
let mut x_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Tstd_Tuple4_28195099 = Tstd_Tuple4_28195099::__nm_zero();
let mut t_5: Tstrata_types_Result_0a4d4b50 = Tstrata_types_Result_0a4d4b50::__nm_zero();
let mut v_6: Tstd_Tuple3_d6c8d38b = Tstd_Tuple3_d6c8d38b::__nm_zero();
let mut x_7: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_13: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut x_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_15: Big = Big::default();
let mut t_16: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_17: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut t_18: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_19: u8 = 0u8;
let mut t_20: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut x_21: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut v_23: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut t_57: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a> = (Arc::new(|_p0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>);
let mut t_58: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut t_59: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut v_60: Tstd_Tuple2_8f05bd60 = Tstd_Tuple2_8f05bd60::__nm_zero();
let mut t_61: Tstrata_kernel_transition_Migration = Tstrata_kernel_transition_Migration::__nm_zero();
let mut v_62: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_63: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut v_64: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_65: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut v_66: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_67: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut t_68: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_75: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Check> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Check { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Check>);
let mut t_76: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_77: u64 = 0u64;
let mut t_78: u64 = 0u64;
let mut t_80: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_81: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_82: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut v_83: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_84: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
x_0 = a0.f_0.f_5.clone();
t_1 = Big::S(0i64);
t_2 = k_strata_kernel_transition_plan_migration_8c767184_u_k5bbc3958();
t_3 = k_strata_kernel_transition_plan_migration_8c767184_u_k70a3d6e7();
t_4 = Tstd_Tuple4_28195099 { f_0: t_1, f_1: x_0.clone(), f_2: t_2, f_3: t_3 };
t_5 = k_strata_kernel_transition_plan_migration__1be6636f_u(a1.clone(), t_4);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0a4d4b50::C0(__f0) => {
v_6 = __f0;
x_7 = k_strata_kernel_schema_TenantSchema_proble_9329b14f(v_6.f_0.clone());
t_8 = __nm_bofu((((x_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_beq(t_8, t_9);
if (t_10) != 0 {
t_11 = x_0.f_0.f_0.clone();
t_12 = (t_11).wrapping_add(1u64);
t_13 = Tstrata_types_SchemaVersion { f_0: t_12 };
x_14 = Tstrata_types_TenantSchema { f_0: t_13, ..v_6.f_0 };
t_15 = Big::S(0i64);
t_16 = k_std_set_empty_1d6acf2c();
t_17 = Tstd_Tuple2_4275d891 { f_0: t_15, f_1: t_16 };
t_18 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u(x_14.clone(), v_6.f_1, x_0.clone(), a1.clone(), a0.clone(), t_17);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_19 = __f0;
t_20 = k_strata_kernel_transition_touched_objects_1e17e29f_u(x_0.clone(), a1.clone());
x_21 = k_std_set_elements_f0e6db89(t_20);
t_22 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u(a0.clone(), a1.clone(), x_0.clone());
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_eb1aed80::C0(__f0) => {
v_23 = __f0;
t_57 = { let __c0 = x_21; let __c1 = x_14.clone(); let __c2 = x_0; let __c3 = a0; let __c4 = v_23; let __c5 = a2; let __c6 = a1; (Arc::new(move |_a0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { k_strata_kernel_transition_plan_migration_8c767184_u_l_24(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>) };
t_58 = k_strata_kernel_transition_plan_migration_8c767184_u_ke7021bf7();
t_59 = (&*(t_57))(t_58);
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_54386b6a::C0(__f0) => {
v_60 = __f0;
t_61 = Tstrata_kernel_transition_Migration { f_0: x_14, f_1: v_6.f_2, f_2: v_60.f_0, f_3: v_60.f_1 };
r_63 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C0(t_61)) };
}
__nm_Tstrata_types_Result_54386b6a::C1(__f0) => {
v_62 = __f0;
r_63 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(v_62)) };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_63;
}
__nm_Tstrata_types_Result_eb1aed80::C1(__f0) => {
v_64 = __f0;
r_65 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(v_64)) };
}
_ => {
__nm_trap();
}
}
}
r_67 = r_65;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_66 = __f0;
r_67 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(v_66)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_67;
} else {
t_68 = k_strata_kernel_transition_plan_migration_8c767184_u_k5e584b4e();
t_69 = Big::S(0i64);
t_70 = __nm_bofu((((x_7.len() as u64)) as u128));
if (((__nm_blt(t_69.clone(), Big::S(0i64))) | (__nm_ble(t_70, t_69.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_71 = x_7[__nm_ix(((__nm_btos(t_69)) as u64))].clone();
t_72 = k_strata_kernel_intent_DomainError_new_996df661_u(t_68, t_71);
t_75 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Check { k_strata_kernel_transition_plan_migration_8c767184_u_l_73(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Check>) };
t_76 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_77 = 0u64;
t_78 = (x_7.len() as u64);
'l_L_79: loop {
__nm_tick("strata.kernel.transition.plan_migration");
if ((((t_77) >= (t_78)) as u8)) != 0 {
break 'l_L_79;
} else {
}
{ let __v = (&*(t_75.clone()))(x_7[__nm_ix(t_77)].clone()); __nm_push("strata.kernel.transition.plan_migration", &mut t_76, __v); }
t_77 = (t_77).wrapping_add(1u64);
}
t_80 = k_std_array_concat_a022c4f7_u(v_6.f_1, t_76);
t_81 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_72, t_80);
r_82 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(t_81)) };
}
r_84 = r_82;
}
__nm_Tstrata_types_Result_0a4d4b50::C1(__f0) => {
v_83 = __f0;
r_84 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(v_83)) };
}
_ => {
__nm_trap();
}
}
}
return r_84;
}

fn k_strata_kernel_transition_plan_migration_8c767184_u_k5bbc3958__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_k5bbc3958() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(14778813949744052294u64, "k_strata_kernel_transition_plan_migration_8c767184_u_k5bbc3958", k_strata_kernel_transition_plan_migration_8c767184_u_k5bbc3958__nm_init) }

fn k_strata_kernel_transition_plan_migration_8c767184_u_k5e584b4e__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_k5e584b4e() -> Tstrata_types_ErrorKind { __nm_konst(14536281646389784302u64, "k_strata_kernel_transition_plan_migration_8c767184_u_k5e584b4e", k_strata_kernel_transition_plan_migration_8c767184_u_k5e584b4e__nm_init) }

fn k_strata_kernel_transition_plan_migration_8c767184_u_k70a3d6e7__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_k70a3d6e7() -> Arc<Vec<Arc<String>>> { __nm_konst(13469386344965613014u64, "k_strata_kernel_transition_plan_migration_8c767184_u_k70a3d6e7", k_strata_kernel_transition_plan_migration_8c767184_u_k70a3d6e7__nm_init) }

fn k_strata_kernel_transition_plan_migration_8c767184_u_k73482e5a__nm_init() -> Arc<String> {
return Arc::new(String::from("schema:consistency"));
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_k73482e5a() -> Arc<String> { __nm_konst(1909134829584247034u64, "k_strata_kernel_transition_plan_migration_8c767184_u_k73482e5a", k_strata_kernel_transition_plan_migration_8c767184_u_k73482e5a__nm_init) }

fn k_strata_kernel_transition_plan_migration_8c767184_u_ke7021bf7__nm_init() -> Tstd_Tuple3_9e400f66 {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = Arc::new(Vec::<Tstd_Tuple2_2095af4f>::new());
t_2 = Arc::new(Vec::<Tstrata_kernel_transition_Violation>::new());
return Tstd_Tuple3_9e400f66 { f_0: t_0, f_1: t_1, f_2: t_2 };
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_ke7021bf7() -> Tstd_Tuple3_9e400f66 { __nm_konst(4383824093735867078u64, "k_strata_kernel_transition_plan_migration_8c767184_u_ke7021bf7", k_strata_kernel_transition_plan_migration_8c767184_u_ke7021bf7__nm_init) }

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_l_24(mut cp_25: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut cp_32: Tstrata_types_TenantSchema, mut cp_39: Tstrata_types_TenantSchema, mut cp_41: Tstrata_kernel_rules_Lookup, mut cp_44: Tstd_Map_df6a16c2, mut cp_45: Tstrata_types_Timestamp, mut cp_46: Arc<Vec<Tstrata_types_SchemaChange>>, mut a0: Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a {
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Tstd_Tuple2_8f05bd60 = Tstd_Tuple2_8f05bd60::__nm_zero();
let mut t_29: Big = Big::default();
let mut x_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_31: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_33: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_40: u8 = 0u8;
let mut t_42: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_43: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_47: Big = Big::default();
let mut t_48: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut v_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_50: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut r_54: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut r_55: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut r_56: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut slf: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a> = (Arc::new(|_p0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>);
slf = { let __c0 = cp_25.clone(); let __c1 = cp_32.clone(); let __c2 = cp_39.clone(); let __c3 = cp_41.clone(); let __c4 = cp_44.clone(); let __c5 = cp_45.clone(); let __c6 = cp_46.clone(); (Arc::new(move |_a0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { k_strata_kernel_transition_plan_migration_8c767184_u_l_24(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>) };
t_26 = __nm_bofu((((cp_25.len() as u64)) as u128));
t_27 = __nm_ble(t_26, a0.f_0.clone());
if (t_27) != 0 {
t_28 = Tstd_Tuple2_8f05bd60 { f_0: a0.f_1, f_1: a0.f_2 };
r_56 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C0(t_28)) };
} else {
t_29 = __nm_bofu((((cp_25.len() as u64)) as u128));
if (((__nm_blt(a0.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_29, a0.f_0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_30 = {cp_25}[__nm_ix(((__nm_btos(a0.f_0.clone())) as u64))].clone();
t_31 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_33 = k_std_map_get_72d7be2b_u(t_31, cp_32.f_1.clone(), x_30.clone());
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_34 = Big::S(1i64);
t_35 = __nm_badd(a0.f_0, t_34);
t_36 = Tstd_Tuple3_9e400f66 { f_0: t_35, f_1: a0.f_1, f_2: a0.f_2 };
r_55 = (&*(slf))(t_36);
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_37 = __f0;
t_38 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_40 = k_std_map_has_603daa88_u(t_38, cp_39.f_1, x_30.clone());
if (t_40) != 0 {
t_42 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(cp_41.clone(), x_30.clone());
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_43 = __f0;
t_47 = Big::S(0i64);
t_48 = Tstd_Tuple3_9e400f66 { f_0: t_47, f_1: a0.f_1, f_2: a0.f_2 };
r_50 = k_strata_kernel_transition_plan_migration__17594677_u(v_43, v_37, x_30, a0.f_0, slf, cp_44, cp_32, cp_45, cp_46, cp_41, t_48);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_49 = __f0;
r_50 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(v_49)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_50;
} else {
t_51 = Big::S(1i64);
t_52 = __nm_badd(a0.f_0, t_51);
t_53 = Tstd_Tuple3_9e400f66 { f_0: t_52, f_1: a0.f_1, f_2: a0.f_2 };
r_54 = (&*(slf))(t_53);
}
r_55 = r_54;
}
_ => {
__nm_trap();
}
}
}
r_56 = r_55;
}
return r_56;
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_l_73(mut a0: Arc<String>) -> Tstrata_types_Check {
let mut t_74: Arc<String> = Arc::new(String::new());
t_74 = k_strata_kernel_transition_plan_migration_8c767184_u_k73482e5a();
return k_strata_kernel_intent_Check_fail_a37ca752_u(t_74, a0);
}

pub fn k_strata_kernel_transition_plan_migration__17594677_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_ObjectTypeId, mut a3: Big, mut a4: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>, mut a5: Tstd_Map_df6a16c2, mut a6: Tstrata_types_TenantSchema, mut a7: Tstrata_types_Timestamp, mut a8: Arc<Vec<Tstrata_types_SchemaChange>>, mut a9: Tstrata_kernel_rules_Lookup, mut a10: Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut t_5: Big = Big::default();
let mut x_6: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_8: u64 = 0u64;
let mut x_9: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_10: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_11: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_15: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_16: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_17: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut v_18: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_19: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_20: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_21: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_26: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_27: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_28: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_30: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_31: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_36: u8 = 0u8;
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_38: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_39: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_40: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_42: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut t_43: u8 = 0u8;
let mut x_44: u8 = 0u8;
let mut t_45: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_46: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut t_47: u8 = 0u8;
let mut t_48: u64 = 0u64;
let mut r_49: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_50: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_52: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut t_53: u8 = 0u8;
let mut t_54: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut r_55: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut x_56: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_57: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_58: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_59: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_60: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_64: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_65: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut x_66: u8 = 0u8;
let mut t_67: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_68: u64 = 0u64;
let mut r_69: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_70: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut t_75: Big = Big::default();
let mut t_76: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut r_77: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut r_78: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut x_79: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_80: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_81: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_82: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_83: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_84: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_85: Tstrata_kernel_rules_Failure = Tstrata_kernel_rules_Failure::__nm_zero();
let mut t_86: u64 = 0u64;
let mut t_87: u64 = 0u64;
let mut t_89: Tstrata_kernel_transition_Violation = Tstrata_kernel_transition_Violation::__nm_zero();
let mut x_90: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut t_93: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut v_94: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_95: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut v_96: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_97: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut v_98: Arc<String> = Arc::new(String::new());
let mut t_99: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_100: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_101: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut r_102: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut tcp_a1: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut tcp_a2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut tcp_a3: Big = Big::default();
let mut tcp_a4: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a> = (Arc::new(|_p0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>);
let mut tcp_a5: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut tcp_a6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut tcp_a7: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut tcp_a8: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut tcp_a9: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut tcp_a10: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop2");
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_ble(t_0, a10.f_0.clone());
if (t_1) != 0 {
t_2 = Big::S(1i64);
t_3 = __nm_badd(a3, t_2);
t_4 = Tstd_Tuple3_9e400f66 { f_0: t_3, f_1: a10.f_1, f_2: a10.f_2 };
r_102 = (&*(a4))(t_4);
} else {
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a10.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_5, a10.f_0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration/loop2", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_6 = a0[__nm_ix(((__nm_btos(a10.f_0.clone())) as u64))].clone();
x_7 = x_6.f_0.clone();
x_8 = x_6.f_2.clone();
x_9 = x_6.f_6.clone();
t_10 = k_strata_kernel_rewrite_carry_fields_53719a60_u(a8.clone(), a2.clone(), x_9.clone(), a7.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ff63fca::C0(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_13 = k_std_Tuple2_cmp_5f72b2af(t_12);
t_14 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_15 = (&*(t_13))(t_14);
t_16 = Tstd_Tuple2_da862ef4 { f_0: a2.clone(), f_1: x_7.clone() };
t_17 = k_std_map_get_d6db1857_u(t_15, a5.clone(), t_16);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7450b5e::C0 => {
r_26 = v_11;
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_18 = __f0;
t_19 = k_std_map_entries_53c3aff2(v_18);
t_20 = v_11;
t_22 = 0u64;
t_23 = (t_19.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop2");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_19[__nm_ix(t_22)].clone();
t_25 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_20 = k_std_map_insert_a112722b_u(t_25, t_20, t_21.f_0, t_21.f_1);
t_22 = (t_22).wrapping_add(1u64);
}
r_26 = t_20;
}
_ => {
__nm_trap();
}
}
}
x_27 = r_26;
t_28 = k_std_map_entries_53c3aff2(x_27);
t_29 = k_std_map_empty_4af37d18();
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop2");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
t_35 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_36 = k_std_map_has_e02d1ba1_u(t_35, a1.f_2.clone(), t_31.f_0.clone());
if (t_36) != 0 {
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_38 = k_std_map_insert_a112722b_u(t_37, t_30, t_31.f_0, t_31.f_1);
} else {
r_38 = t_30;
}
t_30 = r_38;
t_32 = (t_32).wrapping_add(1u64);
}
x_39 = t_30;
x_40 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(a1.clone(), x_39);
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_42 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_43 = k_std_Map_eq_827d1900_u(t_41, t_42, x_40.clone(), x_9.clone());
x_44 = ((t_43) ^ (1u8));
t_45 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_46 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_47 = k_std_Map_eq_827d1900_u(t_45, t_46, x_40.clone(), x_9.clone());
if (t_47) != 0 {
r_49 = x_6.clone();
} else {
t_48 = (x_8).wrapping_add(1u64);
r_49 = Tstrata_types_Record { f_0: x_6.f_0.clone(), f_1: x_6.f_1.clone(), f_2: t_48, f_3: x_6.f_3.clone(), f_4: x_6.f_4.clone(), f_5: a7.clone(), f_6: x_40.clone() };
}
x_50 = r_49;
t_51 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_52 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_53 = k_std_Map_eq_827d1900_u(t_51, t_52, x_40, x_9);
if (t_53) != 0 {
r_55 = a10.f_1;
} else {
t_54 = Tstd_Tuple2_2095af4f { f_0: x_6.clone(), f_1: x_50.clone() };
r_55 = { let mut __t = a10.f_1; let __v = t_54; __nm_push("strata.kernel.transition.plan_migration/loop2", &mut __t, __v); __t };
}
x_56 = r_55;
t_57 = k_strata_kernel_transition_plan_migration__17594677_u_k07d5b596();
t_58 = k_std_set_empty_1c7e9b02();
t_59 = k_strata_kernel_computed_values_d7eb0ede_u(a9.clone(), a1.clone(), x_50.clone(), t_57, t_58, a7.clone());
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_60 = __f0;
t_64 = { let __c0 = x_50.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_transition_plan_migration__17594677_u_l_61(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_65 = k_std_map_entries_53c3aff2(v_60.clone());
x_66 = k_std_array_all_ed145705_u(t_64, t_65);
if (x_66) != 0 {
r_69 = x_50;
} else {
t_67 = k_strata_kernel_computed_store_9b29c6db_u(x_50, v_60);
t_68 = (x_8).wrapping_add(1u64);
r_69 = Tstrata_types_Record { f_0: t_67.f_0, f_1: t_67.f_1, f_2: t_68, f_3: t_67.f_3, f_4: t_67.f_4, f_5: a7.clone(), f_6: t_67.f_6 };
}
x_70 = r_69;
if (x_66) != 0 {
r_78 = x_56;
} else {
if (x_44) != 0 {
t_71 = __nm_bofu((((x_56.len() as u64)) as u128));
t_72 = Big::S(1i64);
t_73 = __nm_bsub(t_71, t_72);
t_74 = Tstd_Tuple2_2095af4f { f_0: x_6, f_1: x_70.clone() };
t_75 = __nm_bofu((((x_56.len() as u64)) as u128));
if (((__nm_blt(t_73.clone(), Big::S(0i64))) | (__nm_ble(t_75, t_73.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration/loop2", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_77 = { let mut __t = x_56; let __i = __nm_ix(((__nm_btos(t_73)) as u64)); let __v = t_74; __nm_set("strata.kernel.transition.plan_migration/loop2", &mut __t, __i, __v); __t };
} else {
t_76 = Tstd_Tuple2_2095af4f { f_0: x_6, f_1: x_70.clone() };
r_77 = { let mut __t = x_56; let __v = t_76; __nm_push("strata.kernel.transition.plan_migration/loop2", &mut __t, __v); __t };
}
r_78 = r_77;
}
x_79 = r_78;
t_80 = k_strata_kernel_transition_plan_migration__17594677_u_k3646ca86();
t_81 = k_strata_kernel_transition_plan_migration__17594677_u_k07d5b596();
t_82 = k_strata_kernel_rules_validate_record_0aafab07_u(a9.clone(), a6.clone(), a1.clone(), x_70, t_80, t_81, a7.clone());
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_83 = __f0;
t_84 = a10.f_2;
t_86 = 0u64;
t_87 = (v_83.f_1.len() as u64);
'l_L_88: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop2");
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = v_83.f_1[__nm_ix(t_86)].clone();
t_89 = Tstrata_kernel_transition_Violation { f_0: a2.clone(), f_1: x_7.clone(), f_2: t_85.f_0, f_3: t_85.f_1 };
{ let __v = t_89; __nm_push("strata.kernel.transition.plan_migration/loop2", &mut t_84, __v); }
t_86 = (t_86).wrapping_add(1u64);
}
x_90 = t_84;
t_91 = Big::S(1i64);
t_92 = __nm_badd(a10.f_0, t_91);
t_93 = Tstd_Tuple3_9e400f66 { f_0: t_92, f_1: x_79, f_2: x_90 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = t_93;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
continue 'l_tail;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_94 = __f0;
r_95 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(v_94)) };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_95;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_96 = __f0;
r_97 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(v_96)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_97;
}
__nm_Tstrata_types_Result_8ff63fca::C1(__f0) => {
v_98 = __f0;
t_99 = k_strata_kernel_transition_plan_migration__17594677_u_kdc24fee7();
t_100 = k_strata_kernel_intent_DomainError_new_996df661_u(t_99, v_98);
r_101 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(t_100)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
return r_102;
}
}

fn k_strata_kernel_transition_plan_migration__17594677_u_k07d5b596__nm_init() -> Tstrata_types_Principal {
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
}

pub fn k_strata_kernel_transition_plan_migration__17594677_u_k07d5b596() -> Tstrata_types_Principal { __nm_konst(16862088643251579176u64, "k_strata_kernel_transition_plan_migration__17594677_u_k07d5b596", k_strata_kernel_transition_plan_migration__17594677_u_k07d5b596__nm_init) }

fn k_strata_kernel_transition_plan_migration__17594677_u_k3646ca86__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_transition_plan_migration__17594677_u_k3646ca86() -> Tstd_Option_f8e46209 { __nm_konst(12571399941539504369u64, "k_strata_kernel_transition_plan_migration__17594677_u_k3646ca86", k_strata_kernel_transition_plan_migration__17594677_u_k3646ca86__nm_init) }

fn k_strata_kernel_transition_plan_migration__17594677_u_kdc24fee7__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
}

pub fn k_strata_kernel_transition_plan_migration__17594677_u_kdc24fee7() -> Tstrata_types_ErrorKind { __nm_konst(8329224638720933330u64, "k_strata_kernel_transition_plan_migration__17594677_u_kdc24fee7", k_strata_kernel_transition_plan_migration__17594677_u_kdc24fee7__nm_init) }

pub fn k_strata_kernel_transition_plan_migration__17594677_u_l_61(mut cp_62: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_63: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_63 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_62, a0.f_0);
return k_strata_types_Value_eq_f48447d0_u(t_63, a0.f_1);
}

pub fn k_strata_kernel_transition_plan_migration__1be6636f_u(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>, mut a1: Tstd_Tuple4_28195099) -> Tstrata_types_Result_0a4d4b50 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Tuple3_d6c8d38b = Tstd_Tuple3_d6c8d38b::__nm_zero();
let mut t_3: Big = Big::default();
let mut x_4: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut x_5: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Tstd_Tuple4_28195099 = Tstd_Tuple4_28195099::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_21: Tstrata_types_Result_0a4d4b50 = Tstrata_types_Result_0a4d4b50::__nm_zero();
let mut r_22: Tstrata_types_Result_0a4d4b50 = Tstrata_types_Result_0a4d4b50::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut tcp_a1: Tstd_Tuple4_28195099 = Tstd_Tuple4_28195099::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop0");
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_ble(t_0, a1.f_0.clone());
if (t_1) != 0 {
t_2 = Tstd_Tuple3_d6c8d38b { f_0: a1.f_1, f_1: a1.f_2, f_2: a1.f_3 };
r_22 = Tstrata_types_Result_0a4d4b50 { v: Arc::new(__nm_Tstrata_types_Result_0a4d4b50::C0(t_2)) };
} else {
t_3 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.f_0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_4 = a0[__nm_ix(((__nm_btos(a1.f_0.clone())) as u64))].clone();
x_5 = k_strata_kernel_transition_apply_change_fec3a354_u(a1.f_1, x_4);
{ let __nm_s = x_5.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_6 = __f0;
t_7 = Big::S(1i64);
t_8 = __nm_badd(a1.f_0, t_7);
t_9 = k_strata_kernel_transition_plan_migration__1be6636f_u_kafe77fd0();
t_10 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_9, v_6.clone());
t_11 = { let mut __t = a1.f_2; let __v = t_10; __nm_push("strata.kernel.transition.plan_migration/loop0", &mut __t, __v); __t };
t_12 = { let mut __t = a1.f_3; let __v = v_6; __nm_push("strata.kernel.transition.plan_migration/loop0", &mut __t, __v); __t };
t_13 = Tstd_Tuple4_28195099 { f_0: t_8, f_1: x_5.f_1, f_2: t_11, f_3: t_12 };
tcp_a0 = a0;
tcp_a1 = t_13;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_14 = __f0;
t_15 = k_strata_kernel_transition_plan_migration__1be6636f_u_kd5e6dd14();
t_16 = k_strata_kernel_intent_DomainError_new_996df661_u(t_15, v_14.clone());
t_17 = k_strata_kernel_transition_plan_migration__1be6636f_u_kafe77fd0();
t_18 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_17, v_14);
t_19 = { let mut __t = a1.f_2; let __v = t_18; __nm_push("strata.kernel.transition.plan_migration/loop0", &mut __t, __v); __t };
t_20 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_16, t_19);
r_21 = Tstrata_types_Result_0a4d4b50 { v: Arc::new(__nm_Tstrata_types_Result_0a4d4b50::C1(t_20)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_21;
}
return r_22;
}
}

fn k_strata_kernel_transition_plan_migration__1be6636f_u_kafe77fd0__nm_init() -> Arc<String> {
return Arc::new(String::from("schema:change"));
}

pub fn k_strata_kernel_transition_plan_migration__1be6636f_u_kafe77fd0() -> Arc<String> { __nm_konst(8994999947124675336u64, "k_strata_kernel_transition_plan_migration__1be6636f_u_kafe77fd0", k_strata_kernel_transition_plan_migration__1be6636f_u_kafe77fd0__nm_init) }

fn k_strata_kernel_transition_plan_migration__1be6636f_u_kd5e6dd14__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
}

pub fn k_strata_kernel_transition_plan_migration__1be6636f_u_kd5e6dd14() -> Tstrata_types_ErrorKind { __nm_konst(2082731387992111562u64, "k_strata_kernel_transition_plan_migration__1be6636f_u_kd5e6dd14", k_strata_kernel_transition_plan_migration__1be6636f_u_kd5e6dd14__nm_init) }

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_TenantSchema, mut a3: Arc<Vec<Tstrata_types_SchemaChange>>, mut a4: Tstrata_kernel_rules_Lookup, mut a5: Tstd_Tuple2_4275d891) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut x_3: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_38: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_42: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_43: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_47: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_51: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_55: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_59: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_63: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_67: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_71: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_75: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_79: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_83: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_87: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_91: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_95: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_99: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_100: Big = Big::default();
let mut t_101: Big = Big::default();
let mut t_102: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_105: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_106: u8 = 0u8;
let mut t_107: u8 = 0u8;
let mut t_108: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_109: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>>);
let mut t_110: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_111: Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8e4bc183| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>);
let mut t_112: Tstd_Tuple2_8e4bc183 = Tstd_Tuple2_8e4bc183::__nm_zero();
let mut t_113: u8 = 0u8;
let mut t_114: u8 = 0u8;
let mut t_115: Big = Big::default();
let mut t_116: Big = Big::default();
let mut t_117: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut t_118: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_119: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>>);
let mut t_120: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_121: Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8e4bc183| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>);
let mut t_122: Tstd_Tuple2_8e4bc183 = Tstd_Tuple2_8e4bc183::__nm_zero();
let mut x_123: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_124: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_125: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_126: Big = Big::default();
let mut t_127: Big = Big::default();
let mut t_128: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut t_132: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_133: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_134: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_135: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
let mut t_136: Big = Big::default();
let mut t_137: Big = Big::default();
let mut t_138: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_139: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_140: Tstrata_types_Result_6575a2b8 = Tstrata_types_Result_6575a2b8::__nm_zero();
let mut v_141: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_142: Big = Big::default();
let mut t_143: Big = Big::default();
let mut t_144: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_145: Tstd_Tuple2_9d87aac3 = Tstd_Tuple2_9d87aac3::__nm_zero();
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut x_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: u64 = 0u64;
let mut t_154: Big = Big::default();
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: u64 = 0u64;
let mut t_160: Big = Big::default();
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_166: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_167: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_168: u64 = 0u64;
let mut t_169: u64 = 0u64;
let mut v_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut r_175: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_176: Arc<String> = Arc::new(String::new());
let mut r_177: Arc<String> = Arc::new(String::new());
let mut x_178: Arc<String> = Arc::new(String::new());
let mut t_179: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_184: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_185: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_186: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_187: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_188: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_189: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_190: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_191: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_192: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_193: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_194: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_195: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_196: Big = Big::default();
let mut t_197: Big = Big::default();
let mut t_198: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_199: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_203: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_204: Big = Big::default();
let mut t_205: Big = Big::default();
let mut t_206: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_207: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_208: Big = Big::default();
let mut t_209: Big = Big::default();
let mut t_210: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_211: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_212: Big = Big::default();
let mut t_213: Big = Big::default();
let mut t_214: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_215: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_216: Big = Big::default();
let mut t_217: Big = Big::default();
let mut t_218: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_219: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_220: Big = Big::default();
let mut t_221: Big = Big::default();
let mut t_222: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_223: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_224: Big = Big::default();
let mut t_225: Big = Big::default();
let mut t_226: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_227: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_228: Big = Big::default();
let mut t_229: Big = Big::default();
let mut t_230: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_231: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_232: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_233: Big = Big::default();
let mut t_234: Big = Big::default();
let mut t_235: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_236: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_237: Big = Big::default();
let mut t_238: Big = Big::default();
let mut t_239: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_240: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_241: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_242: Big = Big::default();
let mut t_243: Big = Big::default();
let mut t_244: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_245: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_246: Big = Big::default();
let mut t_247: Big = Big::default();
let mut t_248: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_249: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_250: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_251: Big = Big::default();
let mut t_252: Big = Big::default();
let mut t_253: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_254: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_255: Big = Big::default();
let mut t_256: Big = Big::default();
let mut t_257: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_258: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_259: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_260: Big = Big::default();
let mut t_261: Big = Big::default();
let mut t_262: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_263: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_264: Big = Big::default();
let mut t_265: Big = Big::default();
let mut t_266: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_267: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_268: u8 = 0u8;
let mut t_269: Big = Big::default();
let mut t_270: Big = Big::default();
let mut t_271: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_272: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_273: Big = Big::default();
let mut t_274: Big = Big::default();
let mut t_275: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_276: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_277: Big = Big::default();
let mut t_278: Big = Big::default();
let mut t_279: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_280: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_281: Big = Big::default();
let mut t_282: Big = Big::default();
let mut t_283: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_284: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_285: Big = Big::default();
let mut t_286: Big = Big::default();
let mut t_287: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_288: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_289: Big = Big::default();
let mut t_290: Big = Big::default();
let mut t_291: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_292: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_293: Big = Big::default();
let mut t_294: Big = Big::default();
let mut t_295: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_296: Arc<String> = Arc::new(String::new());
let mut t_297: Big = Big::default();
let mut t_298: Big = Big::default();
let mut t_299: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_300: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_301: Big = Big::default();
let mut t_302: Big = Big::default();
let mut t_303: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_304: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_305: Big = Big::default();
let mut t_306: Big = Big::default();
let mut t_307: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_308: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_309: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_310: Big = Big::default();
let mut t_311: Big = Big::default();
let mut t_312: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_313: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_314: Big = Big::default();
let mut t_315: Big = Big::default();
let mut t_316: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_317: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_318: Big = Big::default();
let mut t_319: Big = Big::default();
let mut t_320: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_321: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_322: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_323: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_324: Big = Big::default();
let mut t_325: Big = Big::default();
let mut t_326: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_327: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_328: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_329: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_330: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_331: Big = Big::default();
let mut t_332: Big = Big::default();
let mut t_333: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_334: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_335: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_336: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_337: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_338: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_339: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_340: Big = Big::default();
let mut t_341: Big = Big::default();
let mut t_342: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_343: Arc<String> = Arc::new(String::new());
let mut v_344: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_345: Big = Big::default();
let mut t_346: Big = Big::default();
let mut t_347: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_348: Arc<String> = Arc::new(String::new());
let mut t_349: Big = Big::default();
let mut t_350: Big = Big::default();
let mut t_351: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_352: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_353: Big = Big::default();
let mut t_354: Big = Big::default();
let mut t_355: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_356: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_357: Big = Big::default();
let mut t_358: Big = Big::default();
let mut t_359: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_360: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_361: Big = Big::default();
let mut t_362: Big = Big::default();
let mut t_363: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_364: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_365: Big = Big::default();
let mut t_366: Big = Big::default();
let mut t_367: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut r_368: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_369: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut tcp_a0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut tcp_a1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut tcp_a2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut tcp_a3: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut tcp_a4: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut tcp_a5: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop1");
t_0 = __nm_bofu((((a3.len() as u64)) as u128));
t_1 = __nm_ble(t_0, a5.f_0.clone());
if (t_1) != 0 {
r_369 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbdb037f9();
} else {
t_2 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(a5.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_2, a5.f_0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration/loop1", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_3 = a3[__nm_ix(((__nm_btos(a5.f_0.clone())) as u64))].clone();
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
t_6 = Big::S(1i64);
t_7 = __nm_badd(a5.f_0, t_6);
t_8 = Tstd_Tuple2_4275d891 { f_0: t_7, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_8;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_9 = __f0;
v_10 = __f1;
t_11 = Big::S(1i64);
t_12 = __nm_badd(a5.f_0, t_11);
t_13 = Tstd_Tuple2_4275d891 { f_0: t_12, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_13;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_14 = __f0;
v_15 = __f1;
v_16 = __f2;
v_17 = __f3;
v_18 = __f4;
v_19 = __f5;
t_20 = Big::S(1i64);
t_21 = __nm_badd(a5.f_0, t_20);
t_22 = Tstd_Tuple2_4275d891 { f_0: t_21, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_22;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_23 = __f0;
v_24 = __f1;
t_25 = Big::S(1i64);
t_26 = __nm_badd(a5.f_0, t_25);
t_27 = Tstd_Tuple2_4275d891 { f_0: t_26, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_27;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
t_30 = Big::S(1i64);
t_31 = __nm_badd(a5.f_0, t_30);
t_32 = Tstd_Tuple2_4275d891 { f_0: t_31, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_32;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_33 = __f0;
v_34 = __f1;
t_35 = Big::S(1i64);
t_36 = __nm_badd(a5.f_0, t_35);
t_37 = Tstd_Tuple2_4275d891 { f_0: t_36, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_37;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_38 = __f0;
t_39 = Big::S(1i64);
t_40 = __nm_badd(a5.f_0, t_39);
t_41 = Tstd_Tuple2_4275d891 { f_0: t_40, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_41;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_42 = __f0;
v_43 = __f1;
t_44 = Big::S(1i64);
t_45 = __nm_badd(a5.f_0, t_44);
t_46 = Tstd_Tuple2_4275d891 { f_0: t_45, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_46;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_47 = __f0;
t_48 = Big::S(1i64);
t_49 = __nm_badd(a5.f_0, t_48);
t_50 = Tstd_Tuple2_4275d891 { f_0: t_49, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_50;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_51 = __f0;
t_52 = Big::S(1i64);
t_53 = __nm_badd(a5.f_0, t_52);
t_54 = Tstd_Tuple2_4275d891 { f_0: t_53, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_54;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_55 = __f0;
t_56 = Big::S(1i64);
t_57 = __nm_badd(a5.f_0, t_56);
t_58 = Tstd_Tuple2_4275d891 { f_0: t_57, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_58;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_59 = __f0;
t_60 = Big::S(1i64);
t_61 = __nm_badd(a5.f_0, t_60);
t_62 = Tstd_Tuple2_4275d891 { f_0: t_61, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_62;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_63 = __f0;
t_64 = Big::S(1i64);
t_65 = __nm_badd(a5.f_0, t_64);
t_66 = Tstd_Tuple2_4275d891 { f_0: t_65, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_66;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_67 = __f0;
t_68 = Big::S(1i64);
t_69 = __nm_badd(a5.f_0, t_68);
t_70 = Tstd_Tuple2_4275d891 { f_0: t_69, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_70;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_71 = __f0;
t_72 = Big::S(1i64);
t_73 = __nm_badd(a5.f_0, t_72);
t_74 = Tstd_Tuple2_4275d891 { f_0: t_73, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_74;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_75 = __f0;
t_76 = Big::S(1i64);
t_77 = __nm_badd(a5.f_0, t_76);
t_78 = Tstd_Tuple2_4275d891 { f_0: t_77, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_78;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_79 = __f0;
t_80 = Big::S(1i64);
t_81 = __nm_badd(a5.f_0, t_80);
t_82 = Tstd_Tuple2_4275d891 { f_0: t_81, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_82;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_83 = __f0;
t_84 = Big::S(1i64);
t_85 = __nm_badd(a5.f_0, t_84);
t_86 = Tstd_Tuple2_4275d891 { f_0: t_85, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_86;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_87 = __f0;
t_88 = Big::S(1i64);
t_89 = __nm_badd(a5.f_0, t_88);
t_90 = Tstd_Tuple2_4275d891 { f_0: t_89, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_90;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_91 = __f0;
t_92 = Big::S(1i64);
t_93 = __nm_badd(a5.f_0, t_92);
t_94 = Tstd_Tuple2_4275d891 { f_0: t_93, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_94;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_95 = __f0;
t_96 = Big::S(1i64);
t_97 = __nm_badd(a5.f_0, t_96);
t_98 = Tstd_Tuple2_4275d891 { f_0: t_97, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_98;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_99 = __f0;
t_100 = Big::S(1i64);
t_101 = __nm_badd(a5.f_0, t_100);
t_102 = Tstd_Tuple2_4275d891 { f_0: t_101, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_102;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_103 = __f0;
v_104 = __f1;
t_105 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_106 = k_std_map_has_603daa88_u(t_105, a2.f_1.clone(), v_103.clone());
t_107 = ((t_106) ^ (1u8));
t_108 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_109 = k_std_Tuple2_cmp_f1d7ef96(t_108);
t_110 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_111 = (&*(t_109))(t_110);
t_112 = Tstd_Tuple2_8e4bc183 { f_0: v_103.clone(), f_1: v_104.f_0.clone() };
t_113 = k_std_set_has_4a22a819_u(t_111, a5.f_1.clone(), t_112);
t_114 = ((t_107) | (t_113));
if (t_114) != 0 {
t_115 = Big::S(1i64);
t_116 = __nm_badd(a5.f_0, t_115);
t_117 = Tstd_Tuple2_4275d891 { f_0: t_116, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_117;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
} else {
t_118 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_119 = k_std_Tuple2_cmp_f1d7ef96(t_118);
t_120 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_121 = (&*(t_119))(t_120);
t_122 = Tstd_Tuple2_8e4bc183 { f_0: v_103.clone(), f_1: v_104.f_0.clone() };
x_123 = k_std_set_insert_9f66e4b5_u(t_121, a5.f_1, t_122);
t_124 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_125 = k_std_map_get_72d7be2b_u(t_124, a0.f_1.clone(), v_103.clone());
{ let __nm_s = t_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_126 = Big::S(1i64);
t_127 = __nm_badd(a5.f_0, t_126);
t_128 = Tstd_Tuple2_4275d891 { f_0: t_127, f_1: x_123 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_128;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_129 = __f0;
{ let __nm_s = v_129.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c9be13ba::C0 => {
t_130 = Big::S(1i64);
t_131 = __nm_badd(a5.f_0, t_130);
t_132 = Tstd_Tuple2_4275d891 { f_0: t_131, f_1: x_123 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_132;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_133 = __f0;
t_134 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_135 = k_std_map_get_ef65bc55_u(t_134, v_133, v_104.f_0);
{ let __nm_s = t_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6ec737ea::C0 => {
t_136 = Big::S(1i64);
t_137 = __nm_badd(a5.f_0, t_136);
t_138 = Tstd_Tuple2_4275d891 { f_0: t_137, f_1: x_123 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_138;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Option_6ec737ea::C1(__f0) => {
v_139 = __f0;
t_140 = k_strata_kernel_transition_duplicate_pair_0bd8848e_u(a4.clone(), v_103.clone(), v_139.clone());
{ let __nm_s = t_140;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6575a2b8::C0(__f0) => {
v_141 = __f0;
{ let __nm_s = v_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0bd44c96::C0 => {
t_142 = Big::S(1i64);
t_143 = __nm_badd(a5.f_0, t_142);
t_144 = Tstd_Tuple2_4275d891 { f_0: t_143, f_1: x_123 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_144;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Option_0bd44c96::C1(__f0) => {
v_145 = __f0;
t_146 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kcdebe92b();
t_147 = __nm_cat(t_146, &*{v_103.f_0});
t_148 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k85d4bb0b();
t_149 = __nm_cat(t_147, &*{t_148});
t_150 = v_139.f_0.f_0;
x_151 = __nm_cat(t_149, &*{t_150});
t_152 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k0d3be017();
t_153 = v_145.f_0.f_0;
t_154 = __nm_bofu(((t_153) as u128));
t_155 = __nm_bdec(t_154);
t_156 = __nm_cat(t_152, &*{t_155});
t_157 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k7c6c4c0e();
t_158 = __nm_cat(t_156, &*{t_157});
t_159 = v_145.f_1.f_0;
t_160 = __nm_bofu(((t_159) as u128));
t_161 = __nm_bdec(t_160);
t_162 = __nm_cat(t_158, &*{t_161});
t_163 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kce7e9ae5();
t_164 = __nm_cat(t_162, &*{t_163});
t_165 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kd71a37b4();
t_166 = t_165;
t_168 = 0u64;
t_169 = (v_139.f_1.len() as u64);
'l_L_170: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop1");
if ((((t_168) >= (t_169)) as u8)) != 0 {
break 'l_L_170;
} else {
}
t_167 = v_139.f_1[__nm_ix(t_168)].clone();
{ let __nm_s = t_166;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_175 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_167.f_0)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_171 = __f0;
t_172 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k1217c2b5();
t_173 = __nm_cat(t_172, &*{t_167.f_0});
t_174 = __nm_cat(v_171, &*{t_173});
r_175 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_174)) };
}
_ => {
__nm_trap();
}
}
}
t_166 = r_175;
t_168 = (t_168).wrapping_add(1u64);
}
{ let __nm_s = t_166;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_177 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kc4916041();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_176 = __f0;
r_177 = v_176;
}
_ => {
__nm_trap();
}
}
}
x_178 = __nm_cat(t_164, &*{r_177});
t_179 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbb9210ae();
t_180 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k35eff0c9();
t_181 = __nm_cat(x_151.clone(), &*{t_180});
t_182 = __nm_cat(t_181, &*{x_178.clone()});
t_183 = k_strata_kernel_intent_DomainError_new_996df661_u(t_179, t_182);
t_184 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_151, x_178);
t_185 = { let mut __t = a1; let __v = t_184; __nm_push("strata.kernel.transition.plan_migration/loop1", &mut __t, __v); __t };
t_186 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_183, t_185);
r_187 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_186)) };
}
_ => {
__nm_trap();
}
}
}
r_189 = r_187;
}
__nm_Tstrata_types_Result_6575a2b8::C1(__f0) => {
v_188 = __f0;
r_189 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_188)) };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
}
_ => {
__nm_trap();
}
}
}
r_191 = r_190;
}
_ => {
__nm_trap();
}
}
}
r_192 = r_191;
}
_ => {
__nm_trap();
}
}
}
r_193 = r_192;
}
r_368 = r_193;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_194 = __f0;
v_195 = __f1;
t_196 = Big::S(1i64);
t_197 = __nm_badd(a5.f_0, t_196);
t_198 = Tstd_Tuple2_4275d891 { f_0: t_197, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_198;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_199 = __f0;
t_200 = Big::S(1i64);
t_201 = __nm_badd(a5.f_0, t_200);
t_202 = Tstd_Tuple2_4275d891 { f_0: t_201, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_202;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_203 = __f0;
t_204 = Big::S(1i64);
t_205 = __nm_badd(a5.f_0, t_204);
t_206 = Tstd_Tuple2_4275d891 { f_0: t_205, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_206;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_207 = __f0;
t_208 = Big::S(1i64);
t_209 = __nm_badd(a5.f_0, t_208);
t_210 = Tstd_Tuple2_4275d891 { f_0: t_209, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_210;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_211 = __f0;
t_212 = Big::S(1i64);
t_213 = __nm_badd(a5.f_0, t_212);
t_214 = Tstd_Tuple2_4275d891 { f_0: t_213, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_214;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_215 = __f0;
t_216 = Big::S(1i64);
t_217 = __nm_badd(a5.f_0, t_216);
t_218 = Tstd_Tuple2_4275d891 { f_0: t_217, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_218;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_219 = __f0;
t_220 = Big::S(1i64);
t_221 = __nm_badd(a5.f_0, t_220);
t_222 = Tstd_Tuple2_4275d891 { f_0: t_221, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_222;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_223 = __f0;
t_224 = Big::S(1i64);
t_225 = __nm_badd(a5.f_0, t_224);
t_226 = Tstd_Tuple2_4275d891 { f_0: t_225, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_226;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_227 = __f0;
t_228 = Big::S(1i64);
t_229 = __nm_badd(a5.f_0, t_228);
t_230 = Tstd_Tuple2_4275d891 { f_0: t_229, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_230;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_231 = __f0;
v_232 = __f1;
t_233 = Big::S(1i64);
t_234 = __nm_badd(a5.f_0, t_233);
t_235 = Tstd_Tuple2_4275d891 { f_0: t_234, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_235;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_236 = __f0;
t_237 = Big::S(1i64);
t_238 = __nm_badd(a5.f_0, t_237);
t_239 = Tstd_Tuple2_4275d891 { f_0: t_238, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_239;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_240 = __f0;
v_241 = __f1;
t_242 = Big::S(1i64);
t_243 = __nm_badd(a5.f_0, t_242);
t_244 = Tstd_Tuple2_4275d891 { f_0: t_243, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_244;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_245 = __f0;
t_246 = Big::S(1i64);
t_247 = __nm_badd(a5.f_0, t_246);
t_248 = Tstd_Tuple2_4275d891 { f_0: t_247, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_248;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_249 = __f0;
v_250 = __f1;
t_251 = Big::S(1i64);
t_252 = __nm_badd(a5.f_0, t_251);
t_253 = Tstd_Tuple2_4275d891 { f_0: t_252, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_253;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_254 = __f0;
t_255 = Big::S(1i64);
t_256 = __nm_badd(a5.f_0, t_255);
t_257 = Tstd_Tuple2_4275d891 { f_0: t_256, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_257;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_258 = __f0;
v_259 = __f1;
t_260 = Big::S(1i64);
t_261 = __nm_badd(a5.f_0, t_260);
t_262 = Tstd_Tuple2_4275d891 { f_0: t_261, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_262;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_263 = __f0;
t_264 = Big::S(1i64);
t_265 = __nm_badd(a5.f_0, t_264);
t_266 = Tstd_Tuple2_4275d891 { f_0: t_265, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_266;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_267 = __f0;
v_268 = __f1;
t_269 = Big::S(1i64);
t_270 = __nm_badd(a5.f_0, t_269);
t_271 = Tstd_Tuple2_4275d891 { f_0: t_270, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_271;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_272 = __f0;
t_273 = Big::S(1i64);
t_274 = __nm_badd(a5.f_0, t_273);
t_275 = Tstd_Tuple2_4275d891 { f_0: t_274, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_275;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_276 = __f0;
t_277 = Big::S(1i64);
t_278 = __nm_badd(a5.f_0, t_277);
t_279 = Tstd_Tuple2_4275d891 { f_0: t_278, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_279;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_280 = __f0;
t_281 = Big::S(1i64);
t_282 = __nm_badd(a5.f_0, t_281);
t_283 = Tstd_Tuple2_4275d891 { f_0: t_282, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_283;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_284 = __f0;
t_285 = Big::S(1i64);
t_286 = __nm_badd(a5.f_0, t_285);
t_287 = Tstd_Tuple2_4275d891 { f_0: t_286, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_287;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_288 = __f0;
t_289 = Big::S(1i64);
t_290 = __nm_badd(a5.f_0, t_289);
t_291 = Tstd_Tuple2_4275d891 { f_0: t_290, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_291;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_292 = __f0;
t_293 = Big::S(1i64);
t_294 = __nm_badd(a5.f_0, t_293);
t_295 = Tstd_Tuple2_4275d891 { f_0: t_294, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_295;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_296 = __f0;
t_297 = Big::S(1i64);
t_298 = __nm_badd(a5.f_0, t_297);
t_299 = Tstd_Tuple2_4275d891 { f_0: t_298, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_299;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_300 = __f0;
t_301 = Big::S(1i64);
t_302 = __nm_badd(a5.f_0, t_301);
t_303 = Tstd_Tuple2_4275d891 { f_0: t_302, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_303;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_304 = __f0;
t_305 = Big::S(1i64);
t_306 = __nm_badd(a5.f_0, t_305);
t_307 = Tstd_Tuple2_4275d891 { f_0: t_306, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_307;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_308 = __f0;
v_309 = __f1;
t_310 = Big::S(1i64);
t_311 = __nm_badd(a5.f_0, t_310);
t_312 = Tstd_Tuple2_4275d891 { f_0: t_311, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_312;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_313 = __f0;
t_314 = Big::S(1i64);
t_315 = __nm_badd(a5.f_0, t_314);
t_316 = Tstd_Tuple2_4275d891 { f_0: t_315, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_316;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_317 = __f0;
t_318 = Big::S(1i64);
t_319 = __nm_badd(a5.f_0, t_318);
t_320 = Tstd_Tuple2_4275d891 { f_0: t_319, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_320;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_321 = __f0;
v_322 = __f1;
v_323 = __f2;
t_324 = Big::S(1i64);
t_325 = __nm_badd(a5.f_0, t_324);
t_326 = Tstd_Tuple2_4275d891 { f_0: t_325, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_326;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_327 = __f0;
v_328 = __f1;
v_329 = __f2;
v_330 = __f3;
t_331 = Big::S(1i64);
t_332 = __nm_badd(a5.f_0, t_331);
t_333 = Tstd_Tuple2_4275d891 { f_0: t_332, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_333;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_334 = __f0;
v_335 = __f1;
v_336 = __f2;
v_337 = __f3;
v_338 = __f4;
v_339 = __f5;
t_340 = Big::S(1i64);
t_341 = __nm_badd(a5.f_0, t_340);
t_342 = Tstd_Tuple2_4275d891 { f_0: t_341, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_342;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_343 = __f0;
v_344 = __f1;
t_345 = Big::S(1i64);
t_346 = __nm_badd(a5.f_0, t_345);
t_347 = Tstd_Tuple2_4275d891 { f_0: t_346, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_347;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_348 = __f0;
t_349 = Big::S(1i64);
t_350 = __nm_badd(a5.f_0, t_349);
t_351 = Tstd_Tuple2_4275d891 { f_0: t_350, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_351;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_352 = __f0;
t_353 = Big::S(1i64);
t_354 = __nm_badd(a5.f_0, t_353);
t_355 = Tstd_Tuple2_4275d891 { f_0: t_354, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_355;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_356 = __f0;
t_357 = Big::S(1i64);
t_358 = __nm_badd(a5.f_0, t_357);
t_359 = Tstd_Tuple2_4275d891 { f_0: t_358, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_359;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_360 = __f0;
t_361 = Big::S(1i64);
t_362 = __nm_badd(a5.f_0, t_361);
t_363 = Tstd_Tuple2_4275d891 { f_0: t_362, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_363;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_364 = __f0;
t_365 = Big::S(1i64);
t_366 = __nm_badd(a5.f_0, t_365);
t_367 = Tstd_Tuple2_4275d891 { f_0: t_366, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_367;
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
r_369 = r_368;
}
return r_369;
}
}

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k0d3be017__nm_init() -> Arc<String> {
return Arc::new(String::from("records "));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k0d3be017() -> Arc<String> { __nm_konst(9863576948496301287u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k0d3be017", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k0d3be017__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k1217c2b5__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k1217c2b5() -> Arc<String> { __nm_konst(12289063183319599553u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k1217c2b5", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k1217c2b5__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k35eff0c9__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k35eff0c9() -> Arc<String> { __nm_konst(8723120500698530112u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k35eff0c9", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k35eff0c9__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k7c6c4c0e__nm_init() -> Arc<String> {
return Arc::new(String::from(" and "));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k7c6c4c0e() -> Arc<String> { __nm_konst(12428728656148445618u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k7c6c4c0e", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k7c6c4c0e__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k85d4bb0b__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k85d4bb0b() -> Arc<String> { __nm_konst(13366483050865376179u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k85d4bb0b", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k85d4bb0b__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbb9210ae__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C12) };
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbb9210ae() -> Tstrata_types_ErrorKind { __nm_konst(8101610480169711651u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbb9210ae", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbb9210ae__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbdb037f9__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbdb037f9() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(5954309977439604245u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbdb037f9", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbdb037f9__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kc4916041__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kc4916041() -> Arc<String> { __nm_konst(5924243215875574076u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kc4916041", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kc4916041__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kcdebe92b__nm_init() -> Arc<String> {
return Arc::new(String::from("unique:"));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kcdebe92b() -> Arc<String> { __nm_konst(8548714916833247262u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kcdebe92b", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kcdebe92b__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kce7e9ae5__nm_init() -> Arc<String> {
return Arc::new(String::from(" have the same values in "));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kce7e9ae5() -> Arc<String> { __nm_konst(15876283502971158168u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kce7e9ae5", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kce7e9ae5__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kd71a37b4__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kd71a37b4() -> Tstd_Option_ac72a09a { __nm_konst(18111955254913283410u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kd71a37b4", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kd71a37b4__nm_init) }

