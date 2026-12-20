#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc_1::*;
use nmv_std_char_cyc_2::*;
use nmv_std_char_cyc_3::*;
use nmv_std_char_cyc_4::*;
use nmv_std_char_cyc_5::*;
use nmv_std_char_cyc_6::*;
use nmv_std_char_cyc_7::*;
use nmv_std_char_cyc_8::*;
use nmv_std_cmp::*;
use nmv_std_crypto::*;
use nmv_std_eq::*;
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_kernel_agents_cyc_1::*;
use nmv_strata_kernel_agents_cyc_2::*;
use nmv_strata_kernel_agents_cyc_3::*;
use nmv_strata_kernel_aggregates::*;
use nmv_strata_kernel_approvals::*;
use nmv_strata_kernel_automation::*;
use nmv_strata_kernel_blocks::*;
use nmv_strata_kernel_canon::*;
use nmv_strata_kernel_capabilities::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_debug_cyc_2::*;
use nmv_strata_kernel_declared_types::*;
use nmv_strata_kernel_intent::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_ledger_policy::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_normalise::*;
use nmv_strata_kernel_products::*;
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
pub enum __nm_Tstd_Option_feeb1bd6 {
C0,
C1(Tstd_Set_af8caed9),
}
#[derive(Clone)]
pub struct Tstd_Option_feeb1bd6 { pub v: Arc<__nm_Tstd_Option_feeb1bd6> }

impl Tstd_Option_feeb1bd6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_feeb1bd6 { v: Arc::new(__nm_Tstd_Option_feeb1bd6::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_866c813d {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstd_Tuple2_8f02d251,
}

impl Tstd_Tuple2_866c813d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_866c813d { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::<str>::from("") })) }, f_1: Tstd_Tuple2_8f02d251 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_FieldId { f_0: Arc::<str>::from("") } } } }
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
pub struct Tstd_Tuple3_a2a81e51 {
pub f_0: Big,
pub f_1: Tstrata_types_TenantSchema,
pub f_2: Arc<Vec<Tstd_Tuple5_c2e1e322>>,
}

impl Tstd_Tuple3_a2a81e51 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_a2a81e51 { f_0: Big::default(), f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple5_c2e1e322 {
pub f_0: Arc<str>,
pub f_1: Tstrata_kernel_dependencies_ChangeClass,
pub f_2: Tstrata_kernel_dependencies_Footprint,
pub f_3: Tstd_Option_feeb1bd6,
pub f_4: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>,
}

impl Tstd_Tuple5_c2e1e322 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple5_c2e1e322 { f_0: Arc::<str>::from(""), f_1: Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) }, f_2: Tstrata_kernel_dependencies_Footprint { f_0: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) } }, f_3: Tstd_Option_feeb1bd6 { v: Arc::new(__nm_Tstd_Option_feeb1bd6::C0) }, f_4: Arc::new(Vec::new()) } }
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
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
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
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_023d3b52_u(t_2, t_10);
}

pub fn k_std_fst_29541ab1(mut a0: Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16 {
return a0.f_0.clone();
}

pub fn k_std_map_entries_3287d3e9(mut a0: Tstd_Map_f6f6da5f) -> Arc<Vec<Tstd_Tuple2_7892ccf0>> {
return a0.f_0.clone();
}

pub fn k_std_map_get_c5c3c554_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Tstd_Map_f6f6da5f, mut a2: Tstd_Tuple2_8c5ecf16) -> Tstd_Option_598fb299 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_7892ccf0 = Tstd_Tuple2_7892ccf0::__nm_zero();
let mut t_6: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut r_7: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
x_0 = k_std_map_search_07a28919_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_3287d3e9(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_598fb299 { v: Arc::new(__nm_Tstd_Option_598fb299::C1(t_6)) };
} else {
r_7 = Tstd_Option_598fb299 { v: Arc::new(__nm_Tstd_Option_598fb299::C0) };
}
return r_7;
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
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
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

pub fn k_strata_kernel_computed_store_9b29c6db_u(mut a0: Tstrata_types_Record, mut a1: Tstd_Map_53439446) -> Tstrata_types_Record {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_2: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_15: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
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
t_6 = t_2.f_1.clone();
t_7 = k_strata_kernel_types_Value_is_null_1f043704(t_6);
if (t_7) != 0 {
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_9 = t_1.f_6.clone();
t_10 = t_2.f_0.clone();
r_15 = k_std_map_remove_2e3a8cee_u(t_8, t_9, t_10);
} else {
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_12 = t_1.f_6.clone();
t_13 = t_2.f_0.clone();
t_14 = t_2.f_1.clone();
r_15 = k_std_map_insert_a112722b_u(t_11, t_12, t_13, t_14);
}
t_1 = Tstrata_types_Record { f_6: r_15, ..t_1 };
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
let mut t_6: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_8: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_9: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut t_10: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut t_11: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut v_15: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_16: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_18: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_23: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_24: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_50: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_52: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_53: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut r_54: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_56: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2)) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_3 = k_std_map_empty_a5915e25();
t_4 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_5 = Tstrata_kernel_expr_Env { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: a5, f_5: a3, f_6: a4, f_7: t_4 };
t_6 = a1.f_2.clone();
t_7 = k_std_map_values_e3472a93(t_6);
t_8 = k_std_map_empty_4af37d18();
t_9 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_8)) };
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_7.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.computed.values");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_7[__nm_ix(t_12)].clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_15 = __f0.clone();
t_16 = t_11.f_9.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_54 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(v_15)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_kernel_expr_eval_1a19cd7b_u(v_17.clone(), x_5.clone());
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_19 = __f0.clone();
t_20 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_21 = t_11.f_0.clone();
t_22 = k_std_map_insert_a112722b_u(t_20, v_15, t_21, v_19);
r_53 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_22)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_23 = __f0.clone();
t_24 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_17.clone(), x_5.clone());
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_25 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_26 = a1.f_0.clone();
t_27 = t_26.f_0.clone();
t_28 = t_11.f_0.clone();
t_29 = t_28.f_0.clone();
t_30 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_23.clone());
t_31 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_30));
t_32 = __nm_cat(&*(t_29), &*(t_31));
t_33 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_32));
t_34 = __nm_cat(&*(t_27), &*(t_33));
t_35 = __nm_cat(&*(Arc::<str>::from("computed ")), &*(t_34));
t_36 = k_strata_kernel_intent_DomainError_new_996df661_u(t_25, t_35);
t_37 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_38 = a1.f_0.clone();
t_39 = t_38.f_0.clone();
t_40 = t_11.f_0.clone();
t_41 = t_40.f_0.clone();
t_42 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_41));
t_43 = __nm_cat(&*(t_39), &*(t_42));
t_44 = __nm_cat(&*(Arc::<str>::from("computed:")), &*(t_43));
t_45 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_17);
t_46 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_23);
t_47 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_46));
t_48 = __nm_cat(&*(t_45), &*(t_47));
t_49 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_44, t_48);
t_50 = { let mut __t = t_37; let __v = t_49; __nm_push("strata.kernel.computed.values", &mut __t, __v); __t };
r_52 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_36, t_50);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_51 = __f0.clone();
r_52 = v_51;
}
_ => {
__nm_trap();
}
}
}
r_53 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C1(r_52)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_53;
}
_ => {
__nm_trap();
}
}
}
r_56 = r_54;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_55 = __f0.clone();
r_56 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C1(v_55)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_56;
t_12 = (t_12).wrapping_add(1u64);
}
return t_10;
}

pub fn k_strata_kernel_duties_apply_7a459ef0_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_15: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_18: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_21: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_23: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_27: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_28: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_29: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_30: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_31: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_32: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_33: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_34: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_35: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_36: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_37: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_38: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_39: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_40: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_41: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_42: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_43: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_44: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_45: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_46: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_47: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_48: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_49: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_52: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_53: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_54: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_57: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_60: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_61: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_62: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_64: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_65: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_66: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_67: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_68: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_69: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_72: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_73: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_74: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_75: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_76: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_79: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_81: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_84: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_86: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_89: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_91: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_94: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_96: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: u8 = 0u8;
let mut t_99: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_100: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_101: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_102: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_103: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_104: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_105: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_106: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_107: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_108: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_109: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_110: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_111: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_114: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_115: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_116: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_117: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_122: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_124: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_128: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_133: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_136: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_138: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_139: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_140: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_141: Arc<str> = Arc::<str>::from("");
let mut v_142: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_143: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_146: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_147: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_148: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_149: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_150: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_151: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_155: Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8> = (Arc::new(|_p0: Tstrata_kernel_duties_Separation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>);
let mut t_156: Arc<Vec<Tstrata_kernel_duties_Separation>> = Arc::new(Vec::new());
let mut t_157: u8 = 0u8;
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_161: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut v_162: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut r_163: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut x_164: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_168: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_169: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_170: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_171: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_172: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_173: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_174: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_175: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_176: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_177: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_178: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_179: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_180: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_181: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_182: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_183: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_184: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_185: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_186: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_187: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_188: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_189: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_190: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_191: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_192: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>);
let mut t_193: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_194: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_195: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_196: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_197: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_198: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_202: Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8> = (Arc::new(|_p0: Tstrata_kernel_duties_Separation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>);
let mut t_203: Arc<Vec<Tstrata_kernel_duties_Separation>> = Arc::new(Vec::new());
let mut t_204: u8 = 0u8;
let mut t_205: Arc<str> = Arc::<str>::from("");
let mut t_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_208: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_212: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_213: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>);
let mut t_214: u8 = 0u8;
let mut t_215: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>);
let mut x_216: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_220: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_221: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_222: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_223: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_224: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_225: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_226: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_227: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_228: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_229: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_230: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_231: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_232: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_233: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_234: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_235: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_236: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_237: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_238: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_239: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_240: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_241: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_242: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_243: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_244: Big = Big::default();
let mut t_245: Big = Big::default();
let mut t_246: u8 = 0u8;
let mut r_247: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_248: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut t_251: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_252: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_253: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_254: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_255: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_2, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
t_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_5, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
v_9 = __f3.clone();
v_10 = __f4.clone();
v_11 = __f5.clone();
t_12 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_12, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
t_15 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_15, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
t_18 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_18, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_21, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0.clone();
t_23 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_23, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_26, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_27 = __f0.clone();
t_28 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_28, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_29 = __f0.clone();
t_30 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_30, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_31 = __f0.clone();
t_32 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_32, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_33 = __f0.clone();
t_34 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_34, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_35 = __f0.clone();
t_36 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_36, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_37 = __f0.clone();
t_38 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_38, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_39 = __f0.clone();
t_40 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_40, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_41 = __f0.clone();
t_42 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_42, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_43 = __f0.clone();
t_44 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_44, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_45 = __f0.clone();
t_46 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_46, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_47 = __f0.clone();
t_48 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_48, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_49 = __f0.clone();
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_51 = __f0.clone();
t_52 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_52, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_53 = __f0.clone();
t_54 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_54, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_57 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_57, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_60, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_61 = __f0.clone();
t_62 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_62, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_63 = __f0.clone();
t_64 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_64, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_65 = __f0.clone();
t_66 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_66, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_67 = __f0.clone();
t_68 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_68, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_69 = __f0.clone();
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_71 = __f0.clone();
t_72 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_72, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_73 = __f0.clone();
t_74 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_74, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_75 = __f0.clone();
t_76 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_76, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
t_79 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_79, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_80 = __f0.clone();
t_81 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_81, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
t_84 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_84, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_85 = __f0.clone();
t_86 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_86, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
t_89 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_89, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_90 = __f0.clone();
t_91 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_91, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
t_94 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_94, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_95 = __f0.clone();
t_96 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_96, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
t_99 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_99, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_100 = __f0.clone();
t_101 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_101, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_102 = __f0.clone();
t_103 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_103, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_104 = __f0.clone();
t_105 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_105, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_106 = __f0.clone();
t_107 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_107, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_108 = __f0.clone();
t_109 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_109, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_110 = __f0.clone();
t_111 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_111, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_112 = __f0.clone();
t_113 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_113, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_114 = __f0.clone();
t_115 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_115, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_116 = __f0.clone();
t_117 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_117, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_118 = __f0.clone();
v_119 = __f1.clone();
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_121 = __f0.clone();
t_122 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_122, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_123 = __f0.clone();
t_124 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_124, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
v_127 = __f2.clone();
t_128 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_128, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_129 = __f0.clone();
v_130 = __f1.clone();
v_131 = __f2.clone();
v_132 = __f3.clone();
t_133 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_133, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
v_136 = __f2.clone();
v_137 = __f3.clone();
v_138 = __f4.clone();
v_139 = __f5.clone();
t_140 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_140, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
t_143 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_143, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_144 = __f0.clone();
t_145 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_145, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_146 = __f0.clone();
t_147 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_147, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_148 = __f0.clone();
t_149 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a separation"))) };
r_255 = Tstd_Tuple2_19b4253f { f_0: t_149, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_150 = __f0.clone();
t_151 = v_150.f_0.clone();
t_155 = { let __c0 = t_151.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_duties_Separation| -> u8 { k_strata_kernel_duties_apply_7a459ef0_u_l_152(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>) };
t_156 = k_strata_kernel_duties_SEPARATIONS_54ab75b5(0u8);
t_157 = k_std_array_any_59c014e0_u(t_155, t_156);
if (t_157) != 0 {
t_158 = t_151.f_0.clone();
t_159 = __nm_cat(&*(t_158), &*(Arc::<str>::from(" is a separation of the platform, which a tenant does not declare again")));
t_160 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_159)) };
r_197 = Tstd_Tuple2_19b4253f { f_0: t_160, f_1: a0 };
} else {
t_161 = a0.f_24.clone();
{ let __nm_s = t_161;
match &*__nm_s.v {
__nm_Tstd_Option_a89b1db4::C0 => {
r_163 = k_std_map_empty_e79d73a8();
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
v_162 = __f0.clone();
r_163 = v_162;
}
_ => {
__nm_trap();
}
}
}
x_164 = r_163;
t_165 = t_151.f_0.clone();
t_166 = __nm_cat(&*(Arc::<str>::from("define separation ")), &*(t_165));
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_166)) };
t_168 = a0.f_0.clone();
t_169 = a0.f_1.clone();
t_170 = a0.f_2.clone();
t_171 = a0.f_3.clone();
t_172 = a0.f_4.clone();
t_173 = a0.f_5.clone();
t_174 = a0.f_6.clone();
t_175 = a0.f_7.clone();
t_176 = a0.f_8.clone();
t_177 = a0.f_9.clone();
t_178 = a0.f_10.clone();
t_179 = a0.f_11.clone();
t_180 = a0.f_12.clone();
t_181 = a0.f_13.clone();
t_182 = a0.f_14.clone();
t_183 = a0.f_15.clone();
t_184 = a0.f_16.clone();
t_185 = a0.f_17.clone();
t_186 = a0.f_18.clone();
t_187 = a0.f_19.clone();
t_188 = a0.f_20.clone();
t_189 = a0.f_21.clone();
t_190 = a0.f_22.clone();
t_191 = a0.f_23.clone();
t_192 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { k_strata_types_SeparationId_cmp_674b3f4b(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>) };
t_193 = v_150.f_0.clone();
t_194 = k_std_map_insert_fcfffe62_u(t_192, x_164, t_193, v_150);
t_195 = Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C1(t_194)) };
t_196 = Tstrata_types_TenantSchema { f_0: t_168, f_1: t_169, f_2: t_170, f_3: t_171, f_4: t_172, f_5: t_173, f_6: t_174, f_7: t_175, f_8: t_176, f_9: t_177, f_10: t_178, f_11: t_179, f_12: t_180, f_13: t_181, f_14: t_182, f_15: t_183, f_16: t_184, f_17: t_185, f_18: t_186, f_19: t_187, f_20: t_188, f_21: t_189, f_22: t_190, f_23: t_191, f_24: t_195 };
r_197 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: t_196 };
}
r_255 = r_197;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_198 = __f0.clone();
t_202 = { let __c0 = v_198.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_duties_Separation| -> u8 { k_strata_kernel_duties_apply_7a459ef0_u_l_199(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>) };
t_203 = k_strata_kernel_duties_SEPARATIONS_54ab75b5(0u8);
t_204 = k_std_array_any_59c014e0_u(t_202, t_203);
if (t_204) != 0 {
t_205 = v_198.f_0.clone();
t_206 = __nm_cat(&*(t_205), &*(Arc::<str>::from(" is a separation of the platform, which is not removed")));
t_207 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_206)) };
r_254 = Tstd_Tuple2_19b4253f { f_0: t_207, f_1: a0 };
} else {
t_208 = a0.f_24.clone();
{ let __nm_s = t_208;
match &*__nm_s.v {
__nm_Tstd_Option_a89b1db4::C0 => {
t_209 = v_198.f_0.clone();
t_210 = __nm_cat(&*(Arc::<str>::from("no separation ")), &*(t_209));
t_211 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_210)) };
r_253 = Tstd_Tuple2_19b4253f { f_0: t_211, f_1: a0 };
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
v_212 = __f0.clone();
t_213 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { k_strata_types_SeparationId_cmp_674b3f4b(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>) };
t_214 = k_std_map_has_9bc28bfd_u(t_213, v_212.clone(), v_198.clone());
if (t_214) != 0 {
t_215 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { k_strata_types_SeparationId_cmp_674b3f4b(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>) };
x_216 = k_std_map_remove_01df0bef_u(t_215, v_212, v_198.clone());
t_217 = v_198.f_0.clone();
t_218 = __nm_cat(&*(Arc::<str>::from("remove separation ")), &*(t_217));
t_219 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_218)) };
t_220 = a0.f_0.clone();
t_221 = a0.f_1.clone();
t_222 = a0.f_2.clone();
t_223 = a0.f_3.clone();
t_224 = a0.f_4.clone();
t_225 = a0.f_5.clone();
t_226 = a0.f_6.clone();
t_227 = a0.f_7.clone();
t_228 = a0.f_8.clone();
t_229 = a0.f_9.clone();
t_230 = a0.f_10.clone();
t_231 = a0.f_11.clone();
t_232 = a0.f_12.clone();
t_233 = a0.f_13.clone();
t_234 = a0.f_14.clone();
t_235 = a0.f_15.clone();
t_236 = a0.f_16.clone();
t_237 = a0.f_17.clone();
t_238 = a0.f_18.clone();
t_239 = a0.f_19.clone();
t_240 = a0.f_20.clone();
t_241 = a0.f_21.clone();
t_242 = a0.f_22.clone();
t_243 = a0.f_23.clone();
t_244 = k_std_map_size_5f135411(x_216.clone());
t_245 = Big::S(0i64);
t_246 = __nm_beq(t_244, t_245);
if (t_246) != 0 {
r_247 = Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) };
} else {
r_247 = Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C1(x_216)) };
}
t_248 = Tstrata_types_TenantSchema { f_0: t_220, f_1: t_221, f_2: t_222, f_3: t_223, f_4: t_224, f_5: t_225, f_6: t_226, f_7: t_227, f_8: t_228, f_9: t_229, f_10: t_230, f_11: t_231, f_12: t_232, f_13: t_233, f_14: t_234, f_15: t_235, f_16: t_236, f_17: t_237, f_18: t_238, f_19: t_239, f_20: t_240, f_21: t_241, f_22: t_242, f_23: t_243, f_24: r_247 };
r_252 = Tstd_Tuple2_19b4253f { f_0: t_219, f_1: t_248 };
} else {
t_249 = v_198.f_0.clone();
t_250 = __nm_cat(&*(Arc::<str>::from("no separation ")), &*(t_249));
t_251 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_250)) };
r_252 = Tstd_Tuple2_19b4253f { f_0: t_251, f_1: a0 };
}
r_253 = r_252;
}
_ => {
__nm_trap();
}
}
}
r_254 = r_253;
}
r_255 = r_254;
}
_ => {
__nm_trap();
}
}
}
return r_255;
}

pub fn k_strata_kernel_duties_apply_7a459ef0_u_l_152(mut cp_154: Arc<str>, mut a0: Tstrata_kernel_duties_Separation) -> u8 {
let mut t_153: Arc<str> = Arc::<str>::from("");
t_153 = a0.f_0.clone();
return __nm_seq(&*(t_153), &*(cp_154));
}

pub fn k_strata_kernel_duties_apply_7a459ef0_u_l_199(mut cp_201: Arc<str>, mut a0: Tstrata_kernel_duties_Separation) -> u8 {
let mut t_200: Arc<str> = Arc::<str>::from("");
t_200 = a0.f_0.clone();
return __nm_seq(&*(t_200), &*(cp_201));
}

pub fn k_strata_kernel_evolution_PinBook_behind_999bc9a3_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId) -> Tstd_Map_e50d5185 {
let mut t_0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_2: Tstd_Option_cc8b1a0a = Tstd_Option_cc8b1a0a::__nm_zero();
let mut v_3: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_4: Arc<Vec<Tstd_Tuple2_8c5ecf16>> = Arc::new(Vec::new());
let mut t_5: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut t_6: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut t_7: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut x_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_16: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_18: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_19: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut r_22: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut r_23: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_d32902ca_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_cc8b1a0a::C0 => {
r_23 = k_std_map_empty_464ab4f9();
}
__nm_Tstd_Option_cc8b1a0a::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_std_map_entries_9d9193c6(v_3);
t_5 = k_std_map_empty_464ab4f9();
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.evolution.PinBook.behind");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
t_11 = t_7.f_0.clone();
x_12 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(a0.clone(), t_11);
t_13 = t_7.f_1.clone();
t_14 = (((t_13) < (x_12)) as u8);
if (t_14) != 0 {
t_15 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_16 = k_std_Tuple2_cmp_04ec56b6(t_15);
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_18 = (&*(t_16))(t_17);
t_19 = t_7.f_0.clone();
t_20 = t_7.f_1.clone();
t_21 = Tstd_Tuple2_e9b2764b { f_0: t_20, f_1: x_12 };
r_22 = k_std_map_insert_9d624f97_u(t_18, t_6, t_19, t_21);
} else {
r_22 = t_6;
}
t_6 = r_22;
t_8 = (t_8).wrapping_add(1u64);
}
r_23 = t_6;
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_kernel_evolution_PinBook_version_df4e9c58_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstd_Tuple2_8f02d251) -> u64 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_Tuple2_cmp_04ec56b6(t_0);
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = (&*(t_1))(t_2);
t_4 = a0.f_0.clone();
t_5 = Big::S(1i64);
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_5.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.PinBook.version", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_6 = ((__nm_btos(t_5)) as u64);
return k_std_map_get_or_71a43b17_u(t_3, t_4, a1, t_6);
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
let mut t_16: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut t_17: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut r_18: u8 = 0u8;
let mut x_19: u8 = 0u8;
let mut t_20: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_21: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_22: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_23: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut x_27: u64 = 0u64;
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_37: u8 = 0u8;
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_43: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_44: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_45: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_47: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_48: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_49: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_50: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_51: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_52: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_53: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_54: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_55: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_56: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_57: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_58: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_59: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_60: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_65: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_66: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_67: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_68: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_69: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_70: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_71: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_72: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_86: u8 = 0u8;
let mut v_87: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_88: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_89: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_90: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_91: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_92: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_93: Arc<str> = Arc::<str>::from("");
let mut v_94: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_95: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_97: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_101: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_105: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_106: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_108: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_109: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_112: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_113: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_114: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_115: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_116: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_117: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_118: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_119: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_120: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut t_121: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_122: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut v_123: Arc<str> = Arc::<str>::from("");
let mut v_124: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_125: Arc<str> = Arc::<str>::from("");
let mut v_126: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_127: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_128: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_129: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_130: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut x_131: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut t_132: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_133: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_134: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_135: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_136: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_137: Big = Big::default();
let mut t_138: u64 = 0u64;
let mut t_139: u64 = 0u64;
let mut x_140: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_141: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut r_142: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut x_143: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_144: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_145: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_146: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_147: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_148: u64 = 0u64;
let mut t_149: u64 = 0u64;
let mut t_151: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_152: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_153: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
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
__nm_fail("strata.kernel.evolution.advance", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_13 = a1[__nm_ix(((__nm_btos(t_8.clone())) as u64))].clone();
t_14 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_14, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.advance", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_15 = a2[__nm_ix(((__nm_btos(t_8)) as u64))].clone();
t_16 = x_15.f_0.clone();
t_17 = x_15.f_3.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_18 = 0u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_18 = 0u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_18 = 1u8;
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
if (x_19) != 0 {
t_20 = t_16.f_0.clone();
t_21 = k_std_set_elements_e635f88a(t_20);
t_22 = t_7;
t_24 = 0u64;
t_25 = (t_21.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.evolution.advance");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_21[__nm_ix(t_24)].clone();
x_27 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(t_22.clone(), t_23.clone());
{ let __nm_s = x_13.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
v_35 = __f3.clone();
v_36 = __f4.clone();
v_37 = __f5.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_44 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_47 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_48 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_49 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_50 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_51 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_52 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_53 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_54 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_55 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_56 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_57 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_58 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_59 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_60 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_65 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_66 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_67 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_68 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_69 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_70 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_71 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_72 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_75 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_78 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_81 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_84 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_87 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_88 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_89 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_90 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_91 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_92 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_93 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_94 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_95 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_96 = __f0.clone();
v_97 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_98 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_99 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
v_102 = __f2.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
v_105 = __f2.clone();
v_106 = __f3.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_107 = __f0.clone();
v_108 = __f1.clone();
v_109 = __f2.clone();
v_110 = __f3.clone();
v_111 = __f4.clone();
v_112 = __f5.clone();
t_113 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_114 = k_std_Tuple2_cmp_04ec56b6(t_113);
t_115 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_116 = (&*(t_114))(t_115);
t_117 = k_std_Tuple2_cmp_9a099497(t_116);
t_118 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_119 = (&*(t_117))(t_118);
t_120 = t_22.f_2.clone();
t_121 = Tstd_Tuple2_8c5ecf16 { f_0: t_23.clone(), f_1: x_27 };
t_122 = Tstrata_kernel_evolution_Projection { f_0: v_110, f_1: v_111, f_2: v_112 };
r_130 = k_std_map_insert_6436cdb0_u(t_119, t_120, t_121, t_122);
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_123 = __f0.clone();
v_124 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_125 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_126 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_127 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_128 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_129 = __f0.clone();
r_130 = t_22.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
x_131 = r_130;
t_132 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_133 = k_std_Tuple2_cmp_04ec56b6(t_132);
t_134 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_135 = (&*(t_133))(t_134);
t_136 = t_22.f_0.clone();
t_137 = Big::S(1i64);
if (((__nm_blt(t_137.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_137.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.advance", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_138 = ((__nm_btos(t_137)) as u64);
t_139 = (x_27).wrapping_add(t_138);
x_140 = k_std_map_insert_34d28360_u(t_135, t_136, t_23, t_139);
t_141 = t_22.f_1.clone();
t_22 = Tstrata_kernel_evolution_PinBook { f_0: x_140, f_1: t_141, f_2: x_131 };
t_24 = (t_24).wrapping_add(1u64);
}
r_142 = t_22;
} else {
r_142 = t_7;
}
x_143 = r_142;
t_144 = t_16.f_2.clone();
t_145 = k_std_set_elements_1e0e2f82(t_144);
t_146 = x_143;
t_148 = 0u64;
t_149 = (t_145.len() as u64);
'l_L_150: loop {
__nm_tick("strata.kernel.evolution.advance");
if ((((t_148) >= (t_149)) as u8)) != 0 {
break 'l_L_150;
} else {
}
t_147 = t_145[__nm_ix(t_148)].clone();
t_151 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_152 = t_146.f_1.clone();
t_153 = k_std_map_remove_0b98dd3d_u(t_151, t_152, t_147);
t_146 = Tstrata_kernel_evolution_PinBook { f_1: t_153, ..t_146 };
t_148 = (t_148).wrapping_add(1u64);
}
t_7 = t_146;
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
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: i64 = 0i64;
let mut v_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
let mut t_14: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_15: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_16: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut r_33: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut r_39: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_40: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_41: Arc<str> = Arc::<str>::from("");
let mut r_42: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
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
r_40 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
} else {
t_14 = k_strata_kernel_evolution_recode_6acddfe3_u(a0.clone(), t_2.clone(), a3.clone());
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_15 = __f0.clone();
t_16 = k_strata_kernel_evolution_recode_6acddfe3_u(a1.clone(), v_15.clone(), a3.clone());
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_types_Value_eq_f48447d0_u(v_17.clone(), t_2.clone());
if (t_18) != 0 {
r_27 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
} else {
t_19 = k_strata_kernel_debug_types_Value_e585e563(t_2);
t_20 = __nm_cat(&*(Arc::<str>::from("decode does not undo encode: ")), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(" encodes to ")));
t_22 = k_strata_kernel_debug_types_Value_e585e563(v_15);
t_23 = __nm_cat(&*(t_21), &*(t_22));
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(" and decodes to ")));
t_25 = k_strata_kernel_debug_types_Value_e585e563(v_17);
t_26 = __nm_cat(&*(t_24), &*(t_25));
r_27 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_26)) };
}
r_33 = r_27;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_28 = __f0.clone();
t_29 = k_strata_kernel_debug_types_Value_e585e563(v_15);
t_30 = __nm_cat(&*(Arc::<str>::from("decode of ")), &*(t_29));
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(": ")));
t_32 = __nm_cat(&*(t_31), &*(v_28));
r_33 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_32)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_33;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_34 = __f0.clone();
t_35 = k_strata_kernel_debug_types_Value_e585e563(t_2);
t_36 = __nm_cat(&*(Arc::<str>::from("encode of ")), &*(t_35));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(": ")));
t_38 = __nm_cat(&*(t_37), &*(v_34));
r_39 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_38)) };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_39;
}
r_42 = r_40;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_41 = __f0.clone();
r_42 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_42;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_kernel_dependencies_Assessment, mut a2: Tstrata_kernel_evolution_PinBook, mut a3: Tstrata_types_Timestamp) -> Tstrata_kernel_evolution_Verdict {
let mut t_0: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_5: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_8: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut x_12: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_39: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_40: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_42: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_51: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_53: Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_54: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_55: u64 = 0u64;
let mut t_56: u64 = 0u64;
let mut t_58: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_60: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>);
let mut t_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: u64 = 0u64;
let mut t_63: u64 = 0u64;
let mut t_65: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_66: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut v_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut r_74: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_75: Arc<str> = Arc::<str>::from("");
let mut r_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_111: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_112: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_113: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_115: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>);
let mut t_116: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_117: u64 = 0u64;
let mut t_118: u64 = 0u64;
let mut t_120: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_121: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: u64 = 0u64;
let mut t_124: u64 = 0u64;
let mut v_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut r_129: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_130: Arc<str> = Arc::<str>::from("");
let mut r_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Arc<str> = Arc::<str>::from("");
let mut v_136: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_137: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_138: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_140: Arc<str> = Arc::<str>::from("");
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
let mut v_199: Arc<str> = Arc::<str>::from("");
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
let mut v_219: Arc<str> = Arc::<str>::from("");
let mut v_220: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_221: Arc<str> = Arc::<str>::from("");
let mut v_222: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_223: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_224: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_225: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_226: u8 = 0u8;
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_229: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_231: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>);
let mut t_232: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_233: u64 = 0u64;
let mut t_234: u64 = 0u64;
let mut t_236: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_237: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: u64 = 0u64;
let mut t_240: u64 = 0u64;
let mut v_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut r_245: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_246: Arc<str> = Arc::<str>::from("");
let mut r_247: Arc<str> = Arc::<str>::from("");
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut r_251: Tstrata_kernel_evolution_Verdict = Tstrata_kernel_evolution_Verdict::__nm_zero();
let mut r_252: Tstrata_kernel_evolution_Verdict = Tstrata_kernel_evolution_Verdict::__nm_zero();
let mut r_253: Tstrata_kernel_evolution_Verdict = Tstrata_kernel_evolution_Verdict::__nm_zero();
t_0 = a1.f_0.clone();
t_4 = { let __c0 = a1.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_5 = k_strata_kernel_evolution_expired_pins_eeec7bb4_u(a2.clone(), a3.clone());
t_7 = { (Arc::new(move |_a0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_6(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>) };
t_8 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(t_5[__nm_ix(t_9)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
x_12 = k_std_array_filter_c2822460_u(t_4, t_8);
t_39 = { let __c0 = a2.f_1.clone(); let __c1 = a2.clone(); let __c2 = t_0.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_13(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_40 = a1.f_4.clone();
t_41 = k_std_set_elements_1e0e2f82(t_40);
x_42 = k_std_array_filter_c2822460_u(t_39, t_41);
t_43 = Big::S(0i64);
t_44 = __nm_bofu((((x_12.len() as u64)) as u128));
t_45 = __nm_blt(t_43, t_44);
if (t_45) != 0 {
t_46 = a1.f_2.clone();
t_50 = { let __c0 = a1.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_47(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_51 = k_strata_kernel_evolution_expired_pins_eeec7bb4_u(a2, a3);
t_53 = { (Arc::new(move |_a0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_52(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>) };
t_54 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_55 = 0u64;
t_56 = (t_51.len() as u64);
'l_L_57: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_55) >= (t_56)) as u8)) != 0 {
break 'l_L_57;
} else {
}
{ let __v = (&*(t_53.clone()))(t_51[__nm_ix(t_55)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_54, __v); }
t_55 = (t_55).wrapping_add(1u64);
}
t_58 = k_std_array_filter_c2822460_u(t_50, t_54);
t_60 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_59(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>) };
t_61 = Arc::new(Vec::<Arc<str>>::new());
t_62 = 0u64;
t_63 = (t_58.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
{ let __v = (&*(t_60.clone()))(t_58[__nm_ix(t_62)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_61, __v); }
t_62 = (t_62).wrapping_add(1u64);
}
t_65 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_66 = t_65;
t_68 = 0u64;
t_69 = (t_61.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_61[__nm_ix(t_68)].clone();
{ let __nm_s = t_66;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_74 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_67)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_71 = __f0.clone();
t_72 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_67));
t_73 = __nm_cat(&*(v_71), &*(t_72));
r_74 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_73)) };
}
_ => {
__nm_trap();
}
}
}
t_66 = r_74;
t_68 = (t_68).wrapping_add(1u64);
}
{ let __nm_s = t_66;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_76 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_75 = __f0.clone();
r_76 = v_75;
}
_ => {
__nm_trap();
}
}
}
t_77 = __nm_cat(&*(r_76), &*(Arc::<str>::from(" is held past its deprecation window (MIG-598)")));
t_78 = __nm_cat(&*(Arc::<str>::from(": the pin of ")), &*(t_77));
t_79 = __nm_cat(&*(t_46), &*(t_78));
r_253 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C1(t_79)) };
} else {
t_80 = Big::S(0i64);
t_81 = __nm_bofu((((x_42.len() as u64)) as u128));
t_82 = __nm_blt(t_80, t_81);
if (t_82) != 0 {
t_83 = a1.f_2.clone();
t_110 = { let __c0 = a2.f_1.clone(); let __c1 = a2.clone(); let __c2 = t_0.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_84(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_111 = a1.f_4.clone();
t_112 = k_std_set_elements_1e0e2f82(t_111);
t_113 = k_std_array_filter_c2822460_u(t_110, t_112);
t_115 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_114(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>) };
t_116 = Arc::new(Vec::<Arc<str>>::new());
t_117 = 0u64;
t_118 = (t_113.len() as u64);
'l_L_119: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_117) >= (t_118)) as u8)) != 0 {
break 'l_L_119;
} else {
}
{ let __v = (&*(t_115.clone()))(t_113[__nm_ix(t_117)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_116, __v); }
t_117 = (t_117).wrapping_add(1u64);
}
t_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_121 = t_120;
t_123 = 0u64;
t_124 = (t_116.len() as u64);
'l_L_125: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_123) >= (t_124)) as u8)) != 0 {
break 'l_L_125;
} else {
}
t_122 = t_116[__nm_ix(t_123)].clone();
{ let __nm_s = t_121;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_129 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_122)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_126 = __f0.clone();
t_127 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_122));
t_128 = __nm_cat(&*(v_126), &*(t_127));
r_129 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_128)) };
}
_ => {
__nm_trap();
}
}
}
t_121 = r_129;
t_123 = (t_123).wrapping_add(1u64);
}
{ let __nm_s = t_121;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_131 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_130 = __f0.clone();
r_131 = v_130;
}
_ => {
__nm_trap();
}
}
}
t_132 = __nm_cat(&*(Arc::<str>::from(" is a breaking change that reaches ")), &*(r_131));
t_133 = __nm_cat(&*(t_83), &*(t_132));
r_252 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C1(t_133)) };
} else {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_136 = __f0.clone();
v_137 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
v_140 = __f2.clone();
v_141 = __f3.clone();
v_142 = __f4.clone();
v_143 = __f5.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_144 = __f0.clone();
v_145 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_146 = __f0.clone();
v_147 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_148 = __f0.clone();
v_149 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_150 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_151 = __f0.clone();
v_152 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_153 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_154 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_155 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_156 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_157 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_158 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_159 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_160 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_161 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_162 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_163 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_164 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_165 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_166 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_167 = __f0.clone();
v_168 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_169 = __f0.clone();
v_170 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_171 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_172 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_173 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_174 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_175 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_176 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_177 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_178 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_179 = __f0.clone();
v_180 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_181 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_182 = __f0.clone();
v_183 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_184 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_185 = __f0.clone();
v_186 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_187 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_188 = __f0.clone();
v_189 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_190 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_191 = __f0.clone();
v_192 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_193 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_194 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_195 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_196 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_197 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_198 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_199 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_200 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_201 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_202 = __f0.clone();
v_203 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_204 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_205 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_206 = __f0.clone();
v_207 = __f1.clone();
v_208 = __f2.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_209 = __f0.clone();
v_210 = __f1.clone();
v_211 = __f2.clone();
v_212 = __f3.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_213 = __f0.clone();
v_214 = __f1.clone();
v_215 = __f2.clone();
v_216 = __f3.clone();
v_217 = __f4.clone();
v_218 = __f5.clone();
r_226 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_219 = __f0.clone();
v_220 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_221 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_222 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_223 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_224 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_225 = __f0.clone();
r_226 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_226) != 0 {
r_251 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C0) };
} else {
t_227 = a1.f_2.clone();
t_228 = a1.f_4.clone();
t_229 = k_std_set_elements_1e0e2f82(t_228);
t_231 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_230(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>) };
t_232 = Arc::new(Vec::<Arc<str>>::new());
t_233 = 0u64;
t_234 = (t_229.len() as u64);
'l_L_235: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_233) >= (t_234)) as u8)) != 0 {
break 'l_L_235;
} else {
}
{ let __v = (&*(t_231.clone()))(t_229[__nm_ix(t_233)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_232, __v); }
t_233 = (t_233).wrapping_add(1u64);
}
t_236 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_237 = t_236;
t_239 = 0u64;
t_240 = (t_232.len() as u64);
'l_L_241: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_239) >= (t_240)) as u8)) != 0 {
break 'l_L_241;
} else {
}
t_238 = t_232[__nm_ix(t_239)].clone();
{ let __nm_s = t_237;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_245 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_238)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_242 = __f0.clone();
t_243 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_238));
t_244 = __nm_cat(&*(v_242), &*(t_243));
r_245 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_244)) };
}
_ => {
__nm_trap();
}
}
}
t_237 = r_245;
t_239 = (t_239).wrapping_add(1u64);
}
{ let __nm_s = t_237;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_247 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_246 = __f0.clone();
r_247 = v_246;
}
_ => {
__nm_trap();
}
}
}
t_248 = __nm_cat(&*(r_247), &*(Arc::<str>::from(" end (MIG-599)")));
t_249 = __nm_cat(&*(Arc::<str>::from(" has no left inverse (MIG-557), so it is not projected and waits until the pins of ")), &*(t_248));
t_250 = __nm_cat(&*(t_227), &*(t_249));
r_251 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C1(t_250)) };
}
r_252 = r_251;
}
r_253 = r_252;
}
return r_253;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_1(mut cp_3: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
t_2 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
return k_std_set_has_e18df56a_u(t_2, cp_3, a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_114(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<str> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_13(mut cp_15: Tstd_Map_3fb0a56e, mut cp_34: Tstrata_kernel_evolution_PinBook, mut cp_36: Tstd_Set_bdc8c710, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_14: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_16: Tstd_Option_cc8b1a0a = Tstd_Option_cc8b1a0a::__nm_zero();
let mut v_17: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_37: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut r_38: u8 = 0u8;
t_14 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_16 = k_std_map_get_d32902ca_u(t_14, cp_15, a0);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_cc8b1a0a::C0 => {
r_38 = 1u8;
}
__nm_Tstd_Option_cc8b1a0a::C1(__f0) => {
v_17 = __f0.clone();
t_35 = { let __c0 = v_17; let __c1 = cp_34; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_18(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_37 = k_std_set_elements_e635f88a(cp_36);
r_38 = k_std_array_any_d95f9cce_u(t_35, t_37);
}
_ => {
__nm_trap();
}
}
}
return r_38;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_18(mut cp_23: Tstd_Map_59c400e5, mut cp_30: Tstrata_kernel_evolution_PinBook, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_19: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_22: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_24: u8 = 0u8;
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_28: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_29: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
t_19 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_20 = k_std_Tuple2_cmp_04ec56b6(t_19);
t_21 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_22 = (&*(t_20))(t_21);
t_24 = k_std_map_has_e7f2ba0f_u(t_22, cp_23.clone(), a0.clone());
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = k_std_Tuple2_cmp_04ec56b6(t_25);
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_28 = (&*(t_26))(t_27);
t_29 = k_std_map_get_or_71a43b17_u(t_28, cp_23, a0.clone(), 0u64);
t_31 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(cp_30, a0);
t_32 = (((t_29) == (t_31)) as u8);
t_33 = ((t_32) ^ (1u8));
return ((t_24) & (t_33));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_230(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<str> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_47(mut cp_49: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_48: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
t_48 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
return k_std_set_has_e18df56a_u(t_48, cp_49, a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_52(mut a0: Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0.clone();
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_59(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<str> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_6(mut a0: Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0.clone();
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
match &*__nm_s.v {
__nm_Tstd_Option_cc8b1a0a::C0 => {
r_109 = 1u8;
}
__nm_Tstd_Option_cc8b1a0a::C1(__f0) => {
v_88 = __f0.clone();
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
let mut t_0: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_4: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut t_9: Arc<Vec<Tstd_Tuple2_d518395d>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_11: Tstd_Tuple2_d518395d = Tstd_Tuple2_d518395d::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut t_36: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut t_37: u64 = 0u64;
let mut t_38: Big = Big::default();
let mut t_39: u64 = 0u64;
let mut t_40: Big = Big::default();
let mut t_41: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_42: u8 = 0u8;
let mut t_43: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_44: Tstd_Tuple2_866c813d = Tstd_Tuple2_866c813d::__nm_zero();
let mut r_45: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
t_1 = k_std_map_keys_6a130b9c(t_0);
t_2 = Arc::new(Vec::<Tstd_Tuple2_866c813d>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.evolution.expired_pins");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_evolution_PinBook_behind_999bc9a3_u(a0.clone(), t_4.clone());
t_9 = k_std_map_entries_ef1a3783(t_8);
t_10 = t_3;
t_12 = 0u64;
t_13 = (t_9.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.evolution.expired_pins");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_9[__nm_ix(t_12)].clone();
t_15 = t_11.f_1.clone();
t_36 = { let __c0 = a0.f_2.clone(); let __c1 = t_11.f_0.clone(); let __c2 = a1.f_0.clone(); (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_evolution_expired_pins_eeec7bb4_u_l_16(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
t_37 = t_15.f_0.clone();
t_38 = __nm_bofu(((t_37) as u128));
t_39 = t_15.f_1.clone();
t_40 = __nm_bofu(((t_39) as u128));
t_41 = k_std_array_range_b5e8a0dd_u(t_38, t_40);
t_42 = k_std_array_any_c5927897_u(t_36, t_41);
if (t_42) != 0 {
t_43 = t_11.f_0.clone();
t_44 = Tstd_Tuple2_866c813d { f_0: t_4.clone(), f_1: t_43 };
r_45 = { let mut __t = t_10; let __v = t_44; __nm_push("strata.kernel.evolution.expired_pins", &mut __t, __v); __t };
} else {
r_45 = t_10;
}
t_10 = r_45;
t_12 = (t_12).wrapping_add(1u64);
}
t_3 = t_10;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_evolution_expired_pins_eeec7bb4_u_l_16(mut cp_24: Tstd_Map_f6f6da5f, mut cp_25: Tstd_Tuple2_8f02d251, mut cp_33: i64, mut a0: Big) -> u8 {
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_18: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_21: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_22: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_23: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_26: u64 = 0u64;
let mut t_27: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_28: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
let mut v_29: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut t_30: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_31: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_32: i64 = 0i64;
let mut r_34: u8 = 0u8;
let mut r_35: u8 = 0u8;
t_17 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = k_std_Tuple2_cmp_04ec56b6(t_17);
t_19 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_20 = (&*(t_18))(t_19);
t_21 = k_std_Tuple2_cmp_9a099497(t_20);
t_22 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_23 = (&*(t_21))(t_22);
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), a0.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.expired_pins", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_26 = ((__nm_btos(a0)) as u64);
t_27 = Tstd_Tuple2_8c5ecf16 { f_0: cp_25, f_1: t_26 };
t_28 = k_std_map_get_c5c3c554_u(t_23, cp_24, t_27);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_598fb299::C0 => {
r_35 = 0u8;
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
v_29 = __f0.clone();
t_30 = v_29.f_2.clone();
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_34 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_31 = __f0.clone();
t_32 = v_31.f_0.clone();
r_34 = (((t_32) <= (cp_33)) as u8);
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

pub fn k_strata_kernel_evolution_recode_6acddfe3_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_Value, mut a2: Tstrata_types_Timestamp) -> Tstrata_types_Result_fb6d630f {
let mut t_0: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_5: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_8: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_10: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_11: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_12: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_13: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_14: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_15: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_16: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_17: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut x_18: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_20: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut r_22: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_23: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_26: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut r_28: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
t_0 = k_strata_kernel_model_FieldId_new_e8fb91f0(Arc::<str>::from("value"));
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(Arc::<str>::from("recode"));
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_3 = __f0.clone();
t_4 = Tstrata_types_RecordId { f_0: 0u64 };
t_5 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = k_std_map_empty_4af37d18();
t_8 = k_std_map_insert_a112722b_u(t_6, t_7, v_1, a1);
x_9 = Tstrata_types_Record { f_0: t_4, f_1: v_3, f_2: 1u64, f_3: t_5, f_4: a2.clone(), f_5: a2.clone(), f_6: t_8 };
t_10 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_9)) };
t_11 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_12 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_13 = k_std_map_empty_a5915e25();
t_14 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
t_15 = k_std_set_empty_1c7e9b02();
t_16 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
x_17 = Tstrata_kernel_expr_Env { f_0: t_10, f_1: t_11, f_2: t_12, f_3: t_13, f_4: a2, f_5: t_14, f_6: t_15, f_7: t_16 };
x_18 = k_strata_kernel_expr_eval_1a19cd7b_u(a0, x_17);
{ let __nm_s = x_18;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_19 = __f0.clone();
r_22 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(v_19)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_20 = __f0.clone();
t_21 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_20);
r_22 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_21)) };
}
_ => {
__nm_trap();
}
}
}
r_25 = r_22;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_23 = __f0.clone();
t_24 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_23);
r_25 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_24)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_25;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_26 = __f0.clone();
t_27 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_26);
r_28 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_27)) };
}
_ => {
__nm_trap();
}
}
}
return r_28;
}

pub fn k_strata_kernel_holds_apply_6e433a96_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_15: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_18: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_21: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_23: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_27: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_28: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_29: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_30: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_31: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_32: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_33: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_34: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_35: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_36: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_37: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_38: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_39: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_40: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_41: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_42: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_43: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_44: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_45: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_46: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_47: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_48: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_49: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_52: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_53: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_54: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_57: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_60: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_61: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_62: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_64: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_65: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_66: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_67: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_68: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_69: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_72: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_73: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_74: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_75: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_76: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_79: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_81: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_84: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_86: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_89: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_91: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_94: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_96: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: u8 = 0u8;
let mut t_99: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_100: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_101: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_102: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_103: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_104: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_105: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_106: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_107: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_108: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_109: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_110: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_111: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_114: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_115: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_116: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_117: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_122: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_124: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_128: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_133: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_136: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_138: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_139: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_140: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_141: Arc<str> = Arc::<str>::from("");
let mut v_142: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_143: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_146: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_147: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut v_148: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut r_149: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut x_150: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_151: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>);
let mut t_152: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut x_153: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_154: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut x_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_158: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_159: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_160: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut x_161: Arc<str> = Arc::<str>::from("");
let mut x_162: Arc<str> = Arc::<str>::from("");
let mut x_163: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut v_164: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_165: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>);
let mut r_166: u8 = 0u8;
let mut x_167: u8 = 0u8;
let mut v_168: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_169: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>);
let mut r_170: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut x_171: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_172: Big = Big::default();
let mut t_173: Big = Big::default();
let mut t_174: u8 = 0u8;
let mut r_175: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut x_176: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_179: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_180: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_181: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_182: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_183: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_184: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_185: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_186: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_2, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
t_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_5, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
v_9 = __f3.clone();
v_10 = __f4.clone();
v_11 = __f5.clone();
t_12 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_12, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
t_15 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_15, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
t_18 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_18, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_21, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0.clone();
t_23 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_23, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_26, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_27 = __f0.clone();
t_28 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_28, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_29 = __f0.clone();
t_30 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_30, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_31 = __f0.clone();
t_32 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_32, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_33 = __f0.clone();
t_34 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_34, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_35 = __f0.clone();
t_36 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_36, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_37 = __f0.clone();
t_38 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_38, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_39 = __f0.clone();
t_40 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_40, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_41 = __f0.clone();
t_42 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_42, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_43 = __f0.clone();
t_44 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_44, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_45 = __f0.clone();
t_46 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_46, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_47 = __f0.clone();
t_48 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_48, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_49 = __f0.clone();
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_51 = __f0.clone();
t_52 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_52, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_53 = __f0.clone();
t_54 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_54, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_57 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_57, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_60, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_61 = __f0.clone();
t_62 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_62, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_63 = __f0.clone();
t_64 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_64, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_65 = __f0.clone();
t_66 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_66, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_67 = __f0.clone();
t_68 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_68, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_69 = __f0.clone();
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_71 = __f0.clone();
t_72 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_72, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_73 = __f0.clone();
t_74 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_74, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_75 = __f0.clone();
t_76 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_76, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
t_79 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_79, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_80 = __f0.clone();
t_81 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_81, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
t_84 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_84, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_85 = __f0.clone();
t_86 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_86, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
t_89 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_89, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_90 = __f0.clone();
t_91 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_91, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
t_94 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_94, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_95 = __f0.clone();
t_96 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_96, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
t_99 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_99, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_100 = __f0.clone();
t_101 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_101, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_102 = __f0.clone();
t_103 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_103, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_104 = __f0.clone();
t_105 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_105, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_106 = __f0.clone();
t_107 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_107, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_108 = __f0.clone();
t_109 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_109, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_110 = __f0.clone();
t_111 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_111, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_112 = __f0.clone();
t_113 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_113, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_114 = __f0.clone();
t_115 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_115, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_116 = __f0.clone();
t_117 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_117, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_118 = __f0.clone();
v_119 = __f1.clone();
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_121 = __f0.clone();
t_122 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_122, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_123 = __f0.clone();
t_124 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_124, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
v_127 = __f2.clone();
t_128 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_128, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_129 = __f0.clone();
v_130 = __f1.clone();
v_131 = __f2.clone();
v_132 = __f3.clone();
t_133 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_133, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
v_136 = __f2.clone();
v_137 = __f3.clone();
v_138 = __f4.clone();
v_139 = __f5.clone();
t_140 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_140, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
t_143 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_143, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_144 = __f0.clone();
t_145 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_145, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_146 = __f0.clone();
t_147 = a0.f_22.clone();
{ let __nm_s = t_147;
match &*__nm_s.v {
__nm_Tstd_Option_ad3387a8::C0 => {
r_149 = k_std_map_empty_2c7b9743();
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_148 = __f0.clone();
r_149 = v_148;
}
_ => {
__nm_trap();
}
}
}
x_150 = r_149;
t_151 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { k_strata_types_HoldRuleId_cmp_8eca5ded(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>) };
t_152 = v_146.f_0.clone();
x_153 = k_std_map_insert_8b46477e_u(t_151, x_150, t_152, v_146.clone());
t_154 = v_146.f_0.clone();
t_155 = t_154.f_0.clone();
x_156 = __nm_cat(&*(Arc::<str>::from("define hold rule ")), &*(t_155));
t_157 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(x_156)) };
t_158 = Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C1(x_153)) };
t_159 = Tstrata_types_TenantSchema { f_22: t_158, ..a0 };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_157, f_1: t_159 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_160 = __f0.clone();
x_161 = v_160.f_0.clone();
x_162 = __nm_cat(&*(Arc::<str>::from("no hold rule ")), &*(x_161.clone()));
x_163 = a0.f_22.clone();
{ let __nm_s = x_163.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ad3387a8::C0 => {
r_166 = 0u8;
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_164 = __f0.clone();
t_165 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { k_strata_types_HoldRuleId_cmp_8eca5ded(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>) };
r_166 = k_std_map_has_549458a0_u(t_165, v_164, v_160.clone());
}
_ => {
__nm_trap();
}
}
}
x_167 = r_166;
{ let __nm_s = x_163;
match &*__nm_s.v {
__nm_Tstd_Option_ad3387a8::C0 => {
r_170 = k_std_map_empty_2c7b9743();
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_168 = __f0.clone();
t_169 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { k_strata_types_HoldRuleId_cmp_8eca5ded(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>) };
r_170 = k_std_map_remove_17d352f2_u(t_169, v_168, v_160);
}
_ => {
__nm_trap();
}
}
}
x_171 = r_170;
t_172 = Big::S(0i64);
t_173 = k_std_map_size_859c9dce(x_171.clone());
t_174 = __nm_blt(t_172, t_173);
if (t_174) != 0 {
r_175 = Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C1(x_171)) };
} else {
r_175 = Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) };
}
x_176 = r_175;
if (x_167) != 0 {
t_177 = __nm_cat(&*(Arc::<str>::from("remove hold rule ")), &*(x_161));
t_178 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_177)) };
t_179 = Tstrata_types_TenantSchema { f_22: x_176, ..a0 };
r_181 = Tstd_Tuple2_19b4253f { f_0: t_178, f_1: t_179 };
} else {
t_180 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(x_162)) };
r_181 = Tstd_Tuple2_19b4253f { f_0: t_180, f_1: a0 };
}
r_186 = r_181;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_182 = __f0.clone();
t_183 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_183, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_184 = __f0.clone();
t_185 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::<str>::from("not a change of a hold rule"))) };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_185, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_186;
}

pub fn k_strata_kernel_object_meta_removals_063464d0(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstd_Tuple2_168a05a7>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_15: u8 = 0u8;
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_23: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_24: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_25: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_26: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_27: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_28: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_29: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_30: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_31: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_32: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_33: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_34: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_35: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_36: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_37: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_38: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_40: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_43: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_44: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_45: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_46: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_47: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_48: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_49: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_50: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: u8 = 0u8;
let mut t_65: Tstd_Tuple2_168a05a7 = Tstd_Tuple2_168a05a7::__nm_zero();
let mut v_66: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_67: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_68: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_69: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_70: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_71: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_72: Arc<str> = Arc::<str>::from("");
let mut v_73: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_74: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_88: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_92: Arc<str> = Arc::<str>::from("");
let mut v_93: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_96: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_97: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_98: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_99: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_168a05a7>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.object_meta.removals");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
v_14 = __f4.clone();
v_15 = __f5.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_25 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_26 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_27 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_28 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_29 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_30 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_31 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_32 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_33 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_34 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_35 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_36 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_37 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_38 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_43 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_44 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_45 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_46 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_47 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_48 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_49 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_50 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_53 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_56 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_59 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_62 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
t_65 = Tstd_Tuple2_168a05a7 { f_0: v_63, f_1: v_64 };
r_99 = { let mut __t = t_1; let __v = t_65; __nm_push("strata.kernel.object_meta.removals", &mut __t, __v); __t };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_66 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_67 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_68 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_69 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_70 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_71 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_72 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_73 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_74 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_77 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_78 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
v_84 = __f2.clone();
v_85 = __f3.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
v_88 = __f2.clone();
v_89 = __f3.clone();
v_90 = __f4.clone();
v_91 = __f5.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_94 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_95 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_96 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_97 = __f0.clone();
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_98 = __f0.clone();
r_99 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_99;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_rewrite_carry_fields_53719a60_u(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Map_53439446, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_8ff63fca {
let mut t_0: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut t_1: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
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
let mut v_72: Arc<str> = Arc::<str>::from("");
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
let mut v_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut r_122: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_123: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_124: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_125: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_126: Arc<str> = Arc::<str>::from("");
let mut v_127: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_128: Arc<str> = Arc::<str>::from("");
let mut v_129: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_130: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_131: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_132: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_133: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_134: Arc<str> = Arc::<str>::from("");
let mut r_135: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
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
match &*__nm_s.v {
__nm_Tstrata_types_Result_8ff63fca::C0(__f0) => {
v_6 = __f0.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
v_14 = __f3.clone();
v_15 = __f4.clone();
v_16 = __f5.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_23 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_26 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_27 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_28 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_29 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_30 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_31 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_32 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_33 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_34 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_35 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_36 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_37 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_38 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_39 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_44 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_45 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_46 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_47 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_48 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_49 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_50 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_51 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_54 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_57 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_60 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_63 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_66 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_67 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_68 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_69 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_70 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_71 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_72 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_73 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_74 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_77 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_78 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
t_82 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_79, a1.clone());
t_83 = k_strata_types_FieldId_eq_929a38f5_u(v_80.clone(), v_81.clone());
t_84 = ((t_83) ^ (1u8));
t_85 = ((t_82) & (t_84));
if (t_85) != 0 {
t_86 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_87 = k_std_map_get_3d9cea3a_u(t_86, v_6.clone(), v_80.clone());
{ let __nm_s = t_87;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_93 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_88 = __f0.clone();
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
r_133 = r_94;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
v_97 = __f2.clone();
v_98 = __f3.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
v_101 = __f2.clone();
v_102 = __f3.clone();
v_103 = __f4.clone();
v_104 = __f5.clone();
t_105 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_99, a1.clone());
if (t_105) != 0 {
t_106 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_107 = k_std_map_get_3d9cea3a_u(t_106, v_6.clone(), v_100.clone());
{ let __nm_s = t_107;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_124 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_108 = __f0.clone();
t_109 = k_strata_kernel_types_Value_is_null_1f043704(v_108.clone());
if (t_109) != 0 {
r_123 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
} else {
t_110 = k_strata_kernel_evolution_recode_6acddfe3_u(v_102, v_108, a3.clone());
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_111 = __f0.clone();
t_112 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_113 = k_std_map_insert_a112722b_u(t_112, v_6, v_100, v_111);
r_122 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(t_113)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_114 = __f0.clone();
t_115 = a1.f_0.clone();
t_116 = v_100.f_0.clone();
t_117 = __nm_cat(&*(Arc::<str>::from(": ")), &*(v_114));
t_118 = __nm_cat(&*(t_116), &*(t_117));
t_119 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_118));
t_120 = __nm_cat(&*(t_115), &*(t_119));
t_121 = __nm_cat(&*(Arc::<str>::from("re-encoding ")), &*(t_120));
r_122 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C1(t_121)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
}
r_124 = r_123;
}
_ => {
__nm_trap();
}
}
}
r_125 = r_124;
} else {
r_125 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
r_133 = r_125;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_128 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_129 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_130 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_131 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_132 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_133;
}
__nm_Tstrata_types_Result_8ff63fca::C1(__f0) => {
v_134 = __f0.clone();
r_135 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C1(v_134)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_135;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_rewrite_moved_def_4230bcf2_u(mut a0: Tstrata_types_FieldDef, mut a1: Tstrata_types_FieldId) -> Tstrata_types_FieldDef {
return Tstrata_types_FieldDef { f_0: a1, ..a0 };
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstrata_types_TenantSchema) -> Tstrata_types_Result_eb1aed80 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut t_4: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut t_5: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_22: u8 = 0u8;
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_29: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_30: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_31: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_32: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_33: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_34: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_35: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_36: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_37: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_38: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_39: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_40: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_41: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_42: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_43: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_44: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_45: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_50: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_51: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_52: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_53: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_54: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_55: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_56: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_57: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_65: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_66: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: u8 = 0u8;
let mut v_72: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_73: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_74: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_75: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_76: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_77: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_78: Arc<str> = Arc::<str>::from("");
let mut v_79: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_80: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_86: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_87: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_90: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_91: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_207: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_208: Big = Big::default();
let mut t_209: Big = Big::default();
let mut t_210: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_211: u8 = 0u8;
let mut t_212: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_223: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_224: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_225: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_226: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_227: Tstd_Map_4e40862c = Tstd_Map_4e40862c::__nm_zero();
let mut t_228: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut t_229: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut t_230: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_231: u64 = 0u64;
let mut t_232: u64 = 0u64;
let mut v_234: Tstd_Map_4e40862c = Tstd_Map_4e40862c::__nm_zero();
let mut t_235: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_236: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_237: u8 = 0u8;
let mut t_238: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_242: u64 = 0u64;
let mut t_243: Big = Big::default();
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Arc<str> = Arc::<str>::from("");
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_261: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_262: u8 = 0u8;
let mut t_263: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_264: u8 = 0u8;
let mut t_265: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_269: u64 = 0u64;
let mut t_270: Big = Big::default();
let mut t_271: Arc<str> = Arc::<str>::from("");
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: Arc<str> = Arc::<str>::from("");
let mut t_278: Arc<str> = Arc::<str>::from("");
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: Arc<str> = Arc::<str>::from("");
let mut t_284: Arc<str> = Arc::<str>::from("");
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_288: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_289: i64 = 0i64;
let mut t_290: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_291: u8 = 0u8;
let mut t_292: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_296: u64 = 0u64;
let mut t_297: Big = Big::default();
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Arc<str> = Arc::<str>::from("");
let mut t_300: Arc<str> = Arc::<str>::from("");
let mut t_301: Arc<str> = Arc::<str>::from("");
let mut t_302: Arc<str> = Arc::<str>::from("");
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut t_306: Arc<str> = Arc::<str>::from("");
let mut t_307: Arc<str> = Arc::<str>::from("");
let mut t_308: Arc<str> = Arc::<str>::from("");
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_315: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_318: u8 = 0u8;
let mut t_319: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_320: Arc<str> = Arc::<str>::from("");
let mut t_321: Arc<str> = Arc::<str>::from("");
let mut t_322: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_323: u64 = 0u64;
let mut t_324: Big = Big::default();
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Arc<str> = Arc::<str>::from("");
let mut t_328: Arc<str> = Arc::<str>::from("");
let mut t_329: Arc<str> = Arc::<str>::from("");
let mut t_330: Arc<str> = Arc::<str>::from("");
let mut t_331: Arc<str> = Arc::<str>::from("");
let mut t_332: Arc<str> = Arc::<str>::from("");
let mut t_333: Arc<str> = Arc::<str>::from("");
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut t_335: Arc<str> = Arc::<str>::from("");
let mut t_336: Arc<str> = Arc::<str>::from("");
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Arc<str> = Arc::<str>::from("");
let mut t_339: Arc<str> = Arc::<str>::from("");
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_342: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_343: i64 = 0i64;
let mut t_344: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_345: u8 = 0u8;
let mut t_346: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_347: Arc<str> = Arc::<str>::from("");
let mut t_348: Arc<str> = Arc::<str>::from("");
let mut t_349: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_350: u64 = 0u64;
let mut t_351: Big = Big::default();
let mut t_352: Arc<str> = Arc::<str>::from("");
let mut t_353: Arc<str> = Arc::<str>::from("");
let mut t_354: Arc<str> = Arc::<str>::from("");
let mut t_355: Arc<str> = Arc::<str>::from("");
let mut t_356: Arc<str> = Arc::<str>::from("");
let mut t_357: Arc<str> = Arc::<str>::from("");
let mut t_358: Arc<str> = Arc::<str>::from("");
let mut t_359: Arc<str> = Arc::<str>::from("");
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut t_361: Arc<str> = Arc::<str>::from("");
let mut t_362: Arc<str> = Arc::<str>::from("");
let mut t_363: Arc<str> = Arc::<str>::from("");
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_369: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_370: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_371: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_372: Tstd_Option_f5777061 = Tstd_Option_f5777061::__nm_zero();
let mut t_373: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_374: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_375: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_376: Tstd_Tuple2_28aefa8c = Tstd_Tuple2_28aefa8c::__nm_zero();
let mut t_377: Tstd_Map_4e40862c = Tstd_Map_4e40862c::__nm_zero();
let mut v_378: Tstd_Tuple2_28aefa8c = Tstd_Tuple2_28aefa8c::__nm_zero();
let mut t_379: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_380: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_381: u8 = 0u8;
let mut t_382: u8 = 0u8;
let mut t_383: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_384: Arc<str> = Arc::<str>::from("");
let mut t_385: Arc<str> = Arc::<str>::from("");
let mut t_386: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_387: u64 = 0u64;
let mut t_388: Big = Big::default();
let mut t_389: Arc<str> = Arc::<str>::from("");
let mut t_390: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_391: u64 = 0u64;
let mut t_392: Big = Big::default();
let mut t_393: Arc<str> = Arc::<str>::from("");
let mut t_394: Arc<str> = Arc::<str>::from("");
let mut t_395: u64 = 0u64;
let mut t_396: Big = Big::default();
let mut t_397: Arc<str> = Arc::<str>::from("");
let mut t_398: Arc<str> = Arc::<str>::from("");
let mut t_399: Arc<str> = Arc::<str>::from("");
let mut t_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Arc<str> = Arc::<str>::from("");
let mut t_402: Arc<str> = Arc::<str>::from("");
let mut t_403: Arc<str> = Arc::<str>::from("");
let mut t_404: Arc<str> = Arc::<str>::from("");
let mut t_405: Arc<str> = Arc::<str>::from("");
let mut t_406: Arc<str> = Arc::<str>::from("");
let mut t_407: Arc<str> = Arc::<str>::from("");
let mut t_408: Arc<str> = Arc::<str>::from("");
let mut t_409: Arc<str> = Arc::<str>::from("");
let mut t_410: Arc<str> = Arc::<str>::from("");
let mut t_411: Arc<str> = Arc::<str>::from("");
let mut t_412: Arc<str> = Arc::<str>::from("");
let mut t_413: Arc<str> = Arc::<str>::from("");
let mut t_414: Arc<str> = Arc::<str>::from("");
let mut t_415: Arc<str> = Arc::<str>::from("");
let mut t_416: Arc<str> = Arc::<str>::from("");
let mut t_417: Arc<str> = Arc::<str>::from("");
let mut t_418: Arc<str> = Arc::<str>::from("");
let mut t_419: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_420: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut r_421: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_422: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_423: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_424: u8 = 0u8;
let mut t_425: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_426: Arc<str> = Arc::<str>::from("");
let mut t_427: Arc<str> = Arc::<str>::from("");
let mut t_428: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_429: u64 = 0u64;
let mut t_430: Big = Big::default();
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut t_434: Arc<str> = Arc::<str>::from("");
let mut t_435: Arc<str> = Arc::<str>::from("");
let mut t_436: Arc<str> = Arc::<str>::from("");
let mut t_437: Arc<str> = Arc::<str>::from("");
let mut t_438: Arc<str> = Arc::<str>::from("");
let mut t_439: Arc<str> = Arc::<str>::from("");
let mut t_440: Arc<str> = Arc::<str>::from("");
let mut t_441: Arc<str> = Arc::<str>::from("");
let mut t_442: Arc<str> = Arc::<str>::from("");
let mut t_443: Arc<str> = Arc::<str>::from("");
let mut t_444: Arc<str> = Arc::<str>::from("");
let mut t_445: Arc<str> = Arc::<str>::from("");
let mut t_446: Arc<str> = Arc::<str>::from("");
let mut t_447: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_448: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut r_449: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_450: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_451: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_452: Tstd_Map_4e40862c = Tstd_Map_4e40862c::__nm_zero();
let mut t_453: Arc<Vec<Tstd_Tuple2_77d97577>> = Arc::new(Vec::new());
let mut t_454: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut t_455: Tstd_Tuple2_77d97577 = Tstd_Tuple2_77d97577::__nm_zero();
let mut t_456: u64 = 0u64;
let mut t_457: u64 = 0u64;
let mut t_459: Tstd_Tuple2_28aefa8c = Tstd_Tuple2_28aefa8c::__nm_zero();
let mut t_460: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_461: u8 = 0u8;
let mut t_462: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_463: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_464: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_465: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_466: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_467: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_468: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_469: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_470: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_471: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_472: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_473: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_474: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_475: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_476: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_477: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_478: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_479: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut v_480: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_481: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut v_482: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_483: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut r_484: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut r_485: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut v_486: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_487: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_488: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_489: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_490: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_491: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_492: Arc<str> = Arc::<str>::from("");
let mut v_493: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_494: Arc<str> = Arc::<str>::from("");
let mut v_495: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_496: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_497: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_498: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_499: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut v_500: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_501: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a1.len() as u64)) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = k_std_map_empty_a7660f87();
t_4 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(t_3)) };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_2.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.rewrite.plan_moves");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_2[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_eb1aed80::C0(__f0) => {
v_10 = __f0.clone();
t_11 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_6.clone())))) != 0 {
__nm_fail("strata.kernel.rewrite.plan_moves", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_12 = a1[__nm_ix(((__nm_btos(t_6.clone())) as u64))].clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
v_20 = __f3.clone();
v_21 = __f4.clone();
v_22 = __f5.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_29 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_32 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_33 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_34 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_35 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_36 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_37 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_38 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_39 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_40 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_41 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_42 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_43 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_44 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_45 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_50 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_51 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_52 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_53 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_54 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_55 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_56 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_57 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_60 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_63 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_66 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_69 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_72 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_73 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_74 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_75 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_76 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_77 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_78 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_79 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_80 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_83 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_84 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
v_87 = __f2.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
v_90 = __f2.clone();
v_91 = __f3.clone();
t_207 = { let __c0 = v_88.clone(); let __c1 = v_89.clone(); let __c2 = v_90.clone(); (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_rewrite_plan_moves_853e1f6c_u_l_92(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_208 = Big::S(0i64);
t_209 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_208.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), Big::S(0i64))) | (((__nm_blt(t_209.clone(), t_208.clone())) | (__nm_blt(__nm_bsub(t_209.clone(), t_208.clone()), t_6.clone())))))))) != 0 {
__nm_fail("strata.kernel.rewrite.plan_moves", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_210 = __nm_arr_slice("strata.kernel.rewrite.plan_moves", a1.clone(), ((__nm_btos(t_208)) as u64), ((__nm_btos(t_6)) as u64));
t_211 = k_std_array_any_fdb59c1b_u(t_207, t_210);
if (t_211) != 0 {
t_212 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_213 = v_88.f_0.clone();
t_214 = v_89.f_0.clone();
t_215 = v_90.f_0.clone();
t_216 = __nm_cat(&*(t_215), &*(Arc::<str>::from("; make the move a change of its own")));
t_217 = __nm_cat(&*(Arc::<str>::from(": an earlier change of the list renames, moves or retypes it or ")), &*(t_216));
t_218 = __nm_cat(&*(t_214), &*(t_217));
t_219 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_218));
t_220 = __nm_cat(&*(t_213), &*(t_219));
t_221 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_220));
t_222 = k_strata_kernel_intent_DomainError_new_996df661_u(t_212, t_221);
r_485 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C1(t_222)) };
} else {
t_223 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a2.clone(), v_88.clone(), v_90.clone());
{ let __nm_s = t_223;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_484 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_224 = __f0.clone();
t_225 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0.clone(), v_88.clone());
{ let __nm_s = t_225;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_226 = __f0.clone();
t_227 = k_std_map_empty_07745ef7();
t_228 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(t_227)) };
t_229 = t_228;
t_231 = 0u64;
t_232 = (v_226.len() as u64);
'l_L_233: loop {
__nm_tick("strata.kernel.rewrite.plan_moves");
if ((((t_231) >= (t_232)) as u8)) != 0 {
break 'l_L_233;
} else {
}
t_230 = v_226[__nm_ix(t_231)].clone();
{ let __nm_s = t_229;
match &*__nm_s.v {
__nm_Tstrata_types_Result_de2120fa::C0(__f0) => {
v_234 = __f0.clone();
t_235 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_90.clone());
{ let __nm_s = t_235;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_236 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_237 = k_strata_kernel_types_Value_is_null_1f043704(t_236);
if (t_237) != 0 {
r_261 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
} else {
t_238 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_239 = v_88.f_0.clone();
t_240 = v_89.f_0.clone();
t_241 = t_230.f_0.clone();
t_242 = t_241.f_0.clone();
t_243 = __nm_bofu(((t_242) as u128));
t_244 = __nm_bdec(t_243);
t_245 = v_88.f_0.clone();
t_246 = v_90.f_0.clone();
t_247 = v_224.f_0.clone();
t_248 = __nm_cat(&*(t_247), &*(Arc::<str>::from("; the value would be lost")));
t_249 = __nm_cat(&*(Arc::<str>::from(" points at no ")), &*(t_248));
t_250 = __nm_cat(&*(t_246), &*(t_249));
t_251 = __nm_cat(&*(Arc::<str>::from(" holds a value but ")), &*(t_250));
t_252 = __nm_cat(&*(t_245), &*(t_251));
t_253 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_252));
t_254 = __nm_cat(&*(t_244), &*(t_253));
t_255 = __nm_cat(&*(Arc::<str>::from(": record ")), &*(t_254));
t_256 = __nm_cat(&*(t_240), &*(t_255));
t_257 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_256));
t_258 = __nm_cat(&*(t_239), &*(t_257));
t_259 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_258));
t_260 = k_strata_kernel_intent_DomainError_new_996df661_u(t_238, t_259);
r_261 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_260)) };
}
r_449 = r_261;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_262 = __f0.clone();
t_263 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_264 = k_strata_kernel_types_Value_is_null_1f043704(t_263);
if (t_264) != 0 {
r_288 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
} else {
t_265 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_266 = v_88.f_0.clone();
t_267 = v_89.f_0.clone();
t_268 = t_230.f_0.clone();
t_269 = t_268.f_0.clone();
t_270 = __nm_bofu(((t_269) as u128));
t_271 = __nm_bdec(t_270);
t_272 = v_88.f_0.clone();
t_273 = v_90.f_0.clone();
t_274 = v_224.f_0.clone();
t_275 = __nm_cat(&*(t_274), &*(Arc::<str>::from("; the value would be lost")));
t_276 = __nm_cat(&*(Arc::<str>::from(" points at no ")), &*(t_275));
t_277 = __nm_cat(&*(t_273), &*(t_276));
t_278 = __nm_cat(&*(Arc::<str>::from(" holds a value but ")), &*(t_277));
t_279 = __nm_cat(&*(t_272), &*(t_278));
t_280 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_279));
t_281 = __nm_cat(&*(t_271), &*(t_280));
t_282 = __nm_cat(&*(Arc::<str>::from(": record ")), &*(t_281));
t_283 = __nm_cat(&*(t_267), &*(t_282));
t_284 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_283));
t_285 = __nm_cat(&*(t_266), &*(t_284));
t_286 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_285));
t_287 = k_strata_kernel_intent_DomainError_new_996df661_u(t_265, t_286);
r_288 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_287)) };
}
r_449 = r_288;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_289 = __f0.clone();
t_290 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_291 = k_strata_kernel_types_Value_is_null_1f043704(t_290);
if (t_291) != 0 {
r_315 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
} else {
t_292 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_293 = v_88.f_0.clone();
t_294 = v_89.f_0.clone();
t_295 = t_230.f_0.clone();
t_296 = t_295.f_0.clone();
t_297 = __nm_bofu(((t_296) as u128));
t_298 = __nm_bdec(t_297);
t_299 = v_88.f_0.clone();
t_300 = v_90.f_0.clone();
t_301 = v_224.f_0.clone();
t_302 = __nm_cat(&*(t_301), &*(Arc::<str>::from("; the value would be lost")));
t_303 = __nm_cat(&*(Arc::<str>::from(" points at no ")), &*(t_302));
t_304 = __nm_cat(&*(t_300), &*(t_303));
t_305 = __nm_cat(&*(Arc::<str>::from(" holds a value but ")), &*(t_304));
t_306 = __nm_cat(&*(t_299), &*(t_305));
t_307 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_306));
t_308 = __nm_cat(&*(t_298), &*(t_307));
t_309 = __nm_cat(&*(Arc::<str>::from(": record ")), &*(t_308));
t_310 = __nm_cat(&*(t_294), &*(t_309));
t_311 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_310));
t_312 = __nm_cat(&*(t_293), &*(t_311));
t_313 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_312));
t_314 = k_strata_kernel_intent_DomainError_new_996df661_u(t_292, t_313);
r_315 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_314)) };
}
r_449 = r_315;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_316 = __f0.clone();
t_317 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_318 = k_strata_kernel_types_Value_is_null_1f043704(t_317);
if (t_318) != 0 {
r_342 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
} else {
t_319 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_320 = v_88.f_0.clone();
t_321 = v_89.f_0.clone();
t_322 = t_230.f_0.clone();
t_323 = t_322.f_0.clone();
t_324 = __nm_bofu(((t_323) as u128));
t_325 = __nm_bdec(t_324);
t_326 = v_88.f_0.clone();
t_327 = v_90.f_0.clone();
t_328 = v_224.f_0.clone();
t_329 = __nm_cat(&*(t_328), &*(Arc::<str>::from("; the value would be lost")));
t_330 = __nm_cat(&*(Arc::<str>::from(" points at no ")), &*(t_329));
t_331 = __nm_cat(&*(t_327), &*(t_330));
t_332 = __nm_cat(&*(Arc::<str>::from(" holds a value but ")), &*(t_331));
t_333 = __nm_cat(&*(t_326), &*(t_332));
t_334 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_333));
t_335 = __nm_cat(&*(t_325), &*(t_334));
t_336 = __nm_cat(&*(Arc::<str>::from(": record ")), &*(t_335));
t_337 = __nm_cat(&*(t_321), &*(t_336));
t_338 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_337));
t_339 = __nm_cat(&*(t_320), &*(t_338));
t_340 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_339));
t_341 = k_strata_kernel_intent_DomainError_new_996df661_u(t_319, t_340);
r_342 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_341)) };
}
r_449 = r_342;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_343 = __f0.clone();
t_344 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_345 = k_strata_kernel_types_Value_is_null_1f043704(t_344);
if (t_345) != 0 {
r_369 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
} else {
t_346 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_347 = v_88.f_0.clone();
t_348 = v_89.f_0.clone();
t_349 = t_230.f_0.clone();
t_350 = t_349.f_0.clone();
t_351 = __nm_bofu(((t_350) as u128));
t_352 = __nm_bdec(t_351);
t_353 = v_88.f_0.clone();
t_354 = v_90.f_0.clone();
t_355 = v_224.f_0.clone();
t_356 = __nm_cat(&*(t_355), &*(Arc::<str>::from("; the value would be lost")));
t_357 = __nm_cat(&*(Arc::<str>::from(" points at no ")), &*(t_356));
t_358 = __nm_cat(&*(t_354), &*(t_357));
t_359 = __nm_cat(&*(Arc::<str>::from(" holds a value but ")), &*(t_358));
t_360 = __nm_cat(&*(t_353), &*(t_359));
t_361 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_360));
t_362 = __nm_cat(&*(t_352), &*(t_361));
t_363 = __nm_cat(&*(Arc::<str>::from(": record ")), &*(t_362));
t_364 = __nm_cat(&*(t_348), &*(t_363));
t_365 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_364));
t_366 = __nm_cat(&*(t_347), &*(t_365));
t_367 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_366));
t_368 = k_strata_kernel_intent_DomainError_new_996df661_u(t_346, t_367);
r_369 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_368)) };
}
r_449 = r_369;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_370 = __f0.clone();
t_371 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_372 = k_std_map_get_7dc84755_u(t_371, v_234.clone(), v_370.clone());
{ let __nm_s = t_372;
match &*__nm_s.v {
__nm_Tstd_Option_f5777061::C0 => {
t_373 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_374 = t_230.f_0.clone();
t_375 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230, v_89.clone());
t_376 = Tstd_Tuple2_28aefa8c { f_0: t_374, f_1: t_375 };
t_377 = k_std_map_insert_36b08cea_u(t_373, v_234, v_370, t_376);
r_421 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(t_377)) };
}
__nm_Tstd_Option_f5777061::C1(__f0) => {
v_378 = __f0.clone();
t_379 = v_378.f_1.clone();
t_380 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_381 = k_strata_types_Value_eq_f48447d0_u(t_379, t_380);
t_382 = ((t_381) ^ (1u8));
if (t_382) != 0 {
t_383 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_384 = v_88.f_0.clone();
t_385 = v_89.f_0.clone();
t_386 = v_378.f_0.clone();
t_387 = t_386.f_0.clone();
t_388 = __nm_bofu(((t_387) as u128));
t_389 = __nm_bdec(t_388);
t_390 = t_230.f_0.clone();
t_391 = t_390.f_0.clone();
t_392 = __nm_bofu(((t_391) as u128));
t_393 = __nm_bdec(t_392);
t_394 = v_88.f_0.clone();
t_395 = v_370.f_0.clone();
t_396 = __nm_bofu(((t_395) as u128));
t_397 = __nm_bdec(t_396);
t_398 = v_224.f_0.clone();
t_399 = v_224.f_0.clone();
t_400 = v_91.f_0.clone();
t_401 = __nm_cat(&*(t_400), &*(Arc::<str>::from(" holds one")));
t_402 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_401));
t_403 = __nm_cat(&*(t_399), &*(t_402));
t_404 = __nm_cat(&*(Arc::<str>::from(" with different values, and ")), &*(t_403));
t_405 = __nm_cat(&*(t_398), &*(t_404));
t_406 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_405));
t_407 = __nm_cat(&*(t_397), &*(t_406));
t_408 = __nm_cat(&*(Arc::<str>::from(" point at record ")), &*(t_407));
t_409 = __nm_cat(&*(t_394), &*(t_408));
t_410 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_409));
t_411 = __nm_cat(&*(t_393), &*(t_410));
t_412 = __nm_cat(&*(Arc::<str>::from(" and ")), &*(t_411));
t_413 = __nm_cat(&*(t_389), &*(t_412));
t_414 = __nm_cat(&*(Arc::<str>::from(": records ")), &*(t_413));
t_415 = __nm_cat(&*(t_385), &*(t_414));
t_416 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_415));
t_417 = __nm_cat(&*(t_384), &*(t_416));
t_418 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_417));
t_419 = k_strata_kernel_intent_DomainError_new_996df661_u(t_383, t_418);
r_420 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_419)) };
} else {
r_420 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
}
r_421 = r_420;
}
_ => {
__nm_trap();
}
}
}
r_449 = r_421;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_422 = __f0.clone();
t_423 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_424 = k_strata_kernel_types_Value_is_null_1f043704(t_423);
if (t_424) != 0 {
r_448 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
} else {
t_425 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_426 = v_88.f_0.clone();
t_427 = v_89.f_0.clone();
t_428 = t_230.f_0.clone();
t_429 = t_428.f_0.clone();
t_430 = __nm_bofu(((t_429) as u128));
t_431 = __nm_bdec(t_430);
t_432 = v_88.f_0.clone();
t_433 = v_90.f_0.clone();
t_434 = v_224.f_0.clone();
t_435 = __nm_cat(&*(t_434), &*(Arc::<str>::from("; the value would be lost")));
t_436 = __nm_cat(&*(Arc::<str>::from(" points at no ")), &*(t_435));
t_437 = __nm_cat(&*(t_433), &*(t_436));
t_438 = __nm_cat(&*(Arc::<str>::from(" holds a value but ")), &*(t_437));
t_439 = __nm_cat(&*(t_432), &*(t_438));
t_440 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_439));
t_441 = __nm_cat(&*(t_431), &*(t_440));
t_442 = __nm_cat(&*(Arc::<str>::from(": record ")), &*(t_441));
t_443 = __nm_cat(&*(t_427), &*(t_442));
t_444 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_443));
t_445 = __nm_cat(&*(t_426), &*(t_444));
t_446 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_445));
t_447 = k_strata_kernel_intent_DomainError_new_996df661_u(t_425, t_446);
r_448 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_447)) };
}
r_449 = r_448;
}
_ => {
__nm_trap();
}
}
}
r_451 = r_449;
}
__nm_Tstrata_types_Result_de2120fa::C1(__f0) => {
v_450 = __f0.clone();
r_451 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(v_450)) };
}
_ => {
__nm_trap();
}
}
}
t_229 = r_451;
t_231 = (t_231).wrapping_add(1u64);
}
{ let __nm_s = t_229;
match &*__nm_s.v {
__nm_Tstrata_types_Result_de2120fa::C0(__f0) => {
v_452 = __f0.clone();
t_453 = k_std_map_entries_5af3ba97(v_452);
t_454 = v_10;
t_456 = 0u64;
t_457 = (t_453.len() as u64);
'l_L_458: loop {
__nm_tick("strata.kernel.rewrite.plan_moves");
if ((((t_456) >= (t_457)) as u8)) != 0 {
break 'l_L_458;
} else {
}
t_455 = t_453[__nm_ix(t_456)].clone();
t_459 = t_455.f_1.clone();
t_460 = t_459.f_1.clone();
t_461 = k_strata_kernel_types_Value_is_null_1f043704(t_460);
if (t_461) != 0 {
r_479 = t_454;
} else {
t_462 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_463 = k_std_Tuple2_cmp_5f72b2af(t_462);
t_464 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_465 = (&*(t_463))(t_464);
t_466 = t_455.f_0.clone();
t_467 = Tstd_Tuple2_da862ef4 { f_0: v_224.clone(), f_1: t_466 };
t_468 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_469 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_470 = k_std_Tuple2_cmp_5f72b2af(t_469);
t_471 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_472 = (&*(t_470))(t_471);
t_473 = t_455.f_0.clone();
t_474 = Tstd_Tuple2_da862ef4 { f_0: v_224.clone(), f_1: t_473 };
t_475 = k_std_map_empty_4af37d18();
t_476 = k_std_map_get_or_94cb4c6c_u(t_472, t_454.clone(), t_474, t_475);
t_477 = t_459.f_1.clone();
t_478 = k_std_map_insert_a112722b_u(t_468, t_476, v_91.clone(), t_477);
r_479 = k_std_map_insert_9df93aa1_u(t_465, t_454, t_467, t_478);
}
t_454 = r_479;
t_456 = (t_456).wrapping_add(1u64);
}
r_481 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(t_454)) };
}
__nm_Tstrata_types_Result_de2120fa::C1(__f0) => {
v_480 = __f0.clone();
r_481 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C1(v_480)) };
}
_ => {
__nm_trap();
}
}
}
r_483 = r_481;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_482 = __f0.clone();
r_483 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C1(v_482)) };
}
_ => {
__nm_trap();
}
}
}
r_484 = r_483;
}
_ => {
__nm_trap();
}
}
}
r_485 = r_484;
}
r_499 = r_485;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_486 = __f0.clone();
v_487 = __f1.clone();
v_488 = __f2.clone();
v_489 = __f3.clone();
v_490 = __f4.clone();
v_491 = __f5.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_492 = __f0.clone();
v_493 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_494 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_495 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_496 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_497 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_498 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
_ => {
__nm_trap();
}
}
}
r_501 = r_499;
}
__nm_Tstrata_types_Result_eb1aed80::C1(__f0) => {
v_500 = __f0.clone();
r_501 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C1(v_500)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_501;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_l_92(mut cp_168: Tstrata_types_ObjectTypeId, mut cp_170: Tstrata_types_FieldId, mut cp_172: Tstrata_types_FieldId, mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_99: Arc<str> = Arc::<str>::from("");
let mut v_100: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_101: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_102: u8 = 0u8;
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_106: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_108: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_109: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_110: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_111: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_112: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_113: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_114: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_115: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_116: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_117: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_118: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_119: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_120: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_121: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_122: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_123: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_124: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_125: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_128: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_129: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_130: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_131: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_132: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_133: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_134: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_135: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_136: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_137: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_138: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_139: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_144: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_145: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_149: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_150: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_151: u8 = 0u8;
let mut v_152: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_153: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_154: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_155: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_156: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_157: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_158: Arc<str> = Arc::<str>::from("");
let mut v_159: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_160: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_161: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_162: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_163: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_164: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_165: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_166: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_167: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_169: u8 = 0u8;
let mut t_171: u8 = 0u8;
let mut t_173: u8 = 0u8;
let mut t_174: u8 = 0u8;
let mut t_175: u8 = 0u8;
let mut t_176: u8 = 0u8;
let mut t_177: u8 = 0u8;
let mut t_178: u8 = 0u8;
let mut v_179: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_180: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_181: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_182: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_183: u8 = 0u8;
let mut t_184: u8 = 0u8;
let mut t_185: u8 = 0u8;
let mut t_186: u8 = 0u8;
let mut t_187: u8 = 0u8;
let mut t_188: u8 = 0u8;
let mut v_189: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_190: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_191: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_192: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_193: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_194: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_195: u8 = 0u8;
let mut t_196: u8 = 0u8;
let mut t_197: u8 = 0u8;
let mut t_198: u8 = 0u8;
let mut v_199: Arc<str> = Arc::<str>::from("");
let mut v_200: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_201: Arc<str> = Arc::<str>::from("");
let mut v_202: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_203: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_204: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_205: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_206: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
v_100 = __f3.clone();
v_101 = __f4.clone();
v_102 = __f5.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_107 = __f0.clone();
v_108 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_109 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_110 = __f0.clone();
v_111 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_112 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_113 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_114 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_115 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_116 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_117 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_118 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_119 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_120 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_121 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_122 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_123 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_124 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_125 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_130 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_131 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_132 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_133 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_134 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_135 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_136 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_137 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_140 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_143 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_144 = __f0.clone();
v_145 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_146 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_147 = __f0.clone();
v_148 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_149 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_150 = __f0.clone();
v_151 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_152 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_153 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_154 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_155 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_156 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_157 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_158 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_159 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_160 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_161 = __f0.clone();
v_162 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_163 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_164 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_165 = __f0.clone();
v_166 = __f1.clone();
v_167 = __f2.clone();
t_169 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_165, cp_168);
t_171 = k_strata_types_FieldId_eq_929a38f5_u(v_166.clone(), cp_170.clone());
t_173 = k_strata_types_FieldId_eq_929a38f5_u(v_166, cp_172.clone());
t_174 = ((t_171) | (t_173));
t_175 = k_strata_types_FieldId_eq_929a38f5_u(v_167.clone(), cp_170);
t_176 = ((t_174) | (t_175));
t_177 = k_strata_types_FieldId_eq_929a38f5_u(v_167, cp_172);
t_178 = ((t_176) | (t_177));
r_206 = ((t_169) & (t_178));
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_179 = __f0.clone();
v_180 = __f1.clone();
v_181 = __f2.clone();
v_182 = __f3.clone();
t_183 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_179, cp_168);
t_184 = k_strata_types_FieldId_eq_929a38f5_u(v_180.clone(), cp_170);
t_185 = k_strata_types_FieldId_eq_929a38f5_u(v_180, cp_172.clone());
t_186 = ((t_184) | (t_185));
t_187 = k_strata_types_FieldId_eq_929a38f5_u(v_181, cp_172);
t_188 = ((t_186) | (t_187));
r_206 = ((t_183) & (t_188));
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_189 = __f0.clone();
v_190 = __f1.clone();
v_191 = __f2.clone();
v_192 = __f3.clone();
v_193 = __f4.clone();
v_194 = __f5.clone();
t_195 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_189, cp_168);
t_196 = k_strata_types_FieldId_eq_929a38f5_u(v_190.clone(), cp_170);
t_197 = k_strata_types_FieldId_eq_929a38f5_u(v_190, cp_172);
t_198 = ((t_196) | (t_197));
r_206 = ((t_195) & (t_198));
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_199 = __f0.clone();
v_200 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_201 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_202 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_203 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_204 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_205 = __f0.clone();
r_206 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_206;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstd_Tuple2_5af82ece {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut t_4: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_5: u8 = 0u8;
let mut x_6: Tstrata_kernel_rewrite_Sub = Tstrata_kernel_rewrite_Sub::__nm_zero();
let mut t_7: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_9: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_11: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_13: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_15: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_17: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_18: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_19: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_20: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_21: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_27: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_29: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_32: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut v_36: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_37: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_40: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_41: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_46: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_47: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_49: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_53: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_56: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_57: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_59: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_60: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_61: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_62: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_63: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_64: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_65: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_66: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_67: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_69: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_70: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_71: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_72: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_73: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_74: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_75: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_76: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_80: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut r_84: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_85: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_86: Arc<str> = Arc::<str>::from("");
let mut r_87: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_88: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_89: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_90: u64 = 0u64;
let mut t_91: u64 = 0u64;
let mut v_93: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_94: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_97: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_98: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_100: u8 = 0u8;
let mut t_101: u8 = 0u8;
let mut t_102: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_103: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_104: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_106: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_107: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_108: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_109: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_110: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_111: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_112: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_113: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_114: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_115: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_116: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_117: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_118: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_119: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_120: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_121: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_122: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_123: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_124: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_127: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_128: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_129: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_130: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_131: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_132: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_133: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_136: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_137: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut r_141: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_142: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_143: Arc<str> = Arc::<str>::from("");
let mut r_144: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_145: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_146: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_147: u64 = 0u64;
let mut t_148: u64 = 0u64;
let mut v_150: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_151: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_152: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_154: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_155: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_156: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_157: u8 = 0u8;
let mut t_158: u8 = 0u8;
let mut t_159: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_160: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_161: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_162: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_163: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_164: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_165: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_166: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_167: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_168: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_169: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_170: Tstd_Option_67697896 = Tstd_Option_67697896::__nm_zero();
let mut v_171: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_172: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_173: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_174: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut r_175: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_176: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_177: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_178: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_179: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_180: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_181: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_182: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_183: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_184: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_185: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_186: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_187: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_188: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_189: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_192: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_193: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut r_197: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_198: Arc<str> = Arc::<str>::from("");
let mut r_199: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut x_200: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_201: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_202: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_203: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_204: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_205: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_206: u64 = 0u64;
let mut t_207: u64 = 0u64;
let mut v_209: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_210: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_211: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_212: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_213: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_214: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_215: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_216: u8 = 0u8;
let mut t_217: u8 = 0u8;
let mut t_218: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_219: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_220: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_221: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_222: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_223: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_224: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_225: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_226: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_227: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut x_228: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_229: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_230: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_231: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
let mut v_232: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_233: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_234: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_235: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut r_236: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut r_237: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_238: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_239: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_240: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_241: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_242: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_243: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_244: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_245: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_246: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_247: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_248: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_249: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_250: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_251: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_254: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_255: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut r_259: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_260: Arc<str> = Arc::<str>::from("");
let mut r_261: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_262: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_263: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_264: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_265: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_266: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_267: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_268: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_269: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_270: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_271: Arc<str> = Arc::<str>::from("");
let mut r_272: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_273: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_274: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_275: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_276: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_277: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_278: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_279: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_280: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_281: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_282: Arc<str> = Arc::<str>::from("");
let mut r_283: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_284: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_285: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_286: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_287: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_288: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_289: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_290: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_291: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_292: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_293: Arc<str> = Arc::<str>::from("");
let mut r_294: Tstrata_types_Result_b0cdcc13 = Tstrata_types_Result_b0cdcc13::__nm_zero();
let mut r_295: Tstrata_types_Result_b0cdcc13 = Tstrata_types_Result_b0cdcc13::__nm_zero();
let mut v_296: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_297: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_298: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut v_299: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_300: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_301: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_302: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_303: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_304: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_305: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_306: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_307: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_308: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_309: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_310: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_311: Arc<str> = Arc::<str>::from("");
let mut r_312: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_313: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_314: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_315: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_316: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_317: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_318: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_319: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_320: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_321: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_322: Arc<str> = Arc::<str>::from("");
let mut r_323: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_324: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_325: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Arc<str> = Arc::<str>::from("");
let mut t_328: Arc<str> = Arc::<str>::from("");
let mut t_329: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_330: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_331: Tstd_Option_95a49c0d = Tstd_Option_95a49c0d::__nm_zero();
let mut t_332: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_333: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut v_334: Arc<str> = Arc::<str>::from("");
let mut r_335: Tstrata_types_Result_af4f4cf7 = Tstrata_types_Result_af4f4cf7::__nm_zero();
let mut v_336: Arc<str> = Arc::<str>::from("");
let mut r_337: Tstrata_types_Result_af4f4cf7 = Tstrata_types_Result_af4f4cf7::__nm_zero();
let mut v_338: Arc<str> = Arc::<str>::from("");
let mut r_339: Tstrata_types_Result_af4f4cf7 = Tstrata_types_Result_af4f4cf7::__nm_zero();
let mut r_340: Tstrata_types_Result_af4f4cf7 = Tstrata_types_Result_af4f4cf7::__nm_zero();
let mut v_341: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_342: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_343: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_344: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_345: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_346: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_347: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_348: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_349: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_350: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_351: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_352: u32 = 0u32;
let mut t_353: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_354: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_355: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_356: Arc<str> = Arc::<str>::from("");
let mut r_357: Tstrata_types_Result_a483b3ec = Tstrata_types_Result_a483b3ec::__nm_zero();
let mut r_358: Tstrata_types_Result_a483b3ec = Tstrata_types_Result_a483b3ec::__nm_zero();
let mut r_359: Tstrata_types_Result_a483b3ec = Tstrata_types_Result_a483b3ec::__nm_zero();
let mut v_360: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_361: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_362: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_363: u8 = 0u8;
let mut t_364: u8 = 0u8;
let mut t_365: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_366: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_367: u8 = 0u8;
let mut t_368: u8 = 0u8;
let mut t_369: u8 = 0u8;
let mut t_370: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_371: Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_FieldId>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>>);
let mut t_372: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_373: u8 = 0u8;
let mut t_374: u8 = 0u8;
let mut t_375: u8 = 0u8;
let mut t_376: Arc<dyn Fn(Tstrata_types_PublicationDef) -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>> = (Arc::new(|_p0: Tstrata_types_PublicationDef| -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PublicationDef) -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>>);
let mut t_377: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_378: u8 = 0u8;
let mut t_379: u8 = 0u8;
let mut t_380: u8 = 0u8;
let mut t_381: Arc<dyn Fn(Tstrata_types_RetentionRule) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8>> = (Arc::new(|_p0: Tstrata_types_RetentionRule| -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RetentionRule) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8>>);
let mut t_382: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_383: u8 = 0u8;
let mut t_384: u8 = 0u8;
let mut t_385: u8 = 0u8;
let mut t_386: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_387: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_388: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_389: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_390: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_391: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_392: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_393: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_394: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_395: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_396: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_397: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_398: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_399: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_400: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_401: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_402: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_403: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_404: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_405: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_406: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_407: Arc<str> = Arc::<str>::from("");
let mut t_408: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_409: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_410: Arc<str> = Arc::<str>::from("");
let mut t_411: Arc<str> = Arc::<str>::from("");
let mut t_412: Arc<str> = Arc::<str>::from("");
let mut r_413: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_414: Arc<str> = Arc::<str>::from("");
let mut t_415: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_416: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_417: Arc<str> = Arc::<str>::from("");
let mut t_418: Arc<str> = Arc::<str>::from("");
let mut t_419: Arc<str> = Arc::<str>::from("");
let mut r_420: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_421: Arc<str> = Arc::<str>::from("");
let mut t_422: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_423: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_424: Arc<str> = Arc::<str>::from("");
let mut t_425: Arc<str> = Arc::<str>::from("");
let mut t_426: Arc<str> = Arc::<str>::from("");
let mut r_427: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_428: Arc<str> = Arc::<str>::from("");
let mut t_429: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_430: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut r_434: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_435: Arc<str> = Arc::<str>::from("");
let mut t_436: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_437: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_438: Arc<str> = Arc::<str>::from("");
let mut t_439: Arc<str> = Arc::<str>::from("");
let mut t_440: Arc<str> = Arc::<str>::from("");
let mut r_441: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_442: Arc<str> = Arc::<str>::from("");
let mut r_443: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_444: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_445: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_446: u64 = 0u64;
let mut t_447: u64 = 0u64;
let mut v_449: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_450: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_451: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_452: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_453: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_454: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_455: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_456: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_457: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_458: u8 = 0u8;
let mut t_459: u8 = 0u8;
let mut t_460: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_461: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_462: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_463: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_464: Tstd_Option_827ff9e5 = Tstd_Option_827ff9e5::__nm_zero();
let mut v_465: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_466: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_467: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_468: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut r_469: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_470: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_471: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_472: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_473: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_474: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_475: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_476: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_477: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_478: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_479: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_480: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_481: Arc<str> = Arc::<str>::from("");
let mut t_482: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_483: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_484: Arc<str> = Arc::<str>::from("");
let mut t_485: Arc<str> = Arc::<str>::from("");
let mut t_486: Arc<str> = Arc::<str>::from("");
let mut r_487: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_488: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_489: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_490: Arc<str> = Arc::<str>::from("");
let mut r_491: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_492: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_493: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_494: u64 = 0u64;
let mut t_495: u64 = 0u64;
let mut v_497: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_498: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_499: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_500: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_501: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_502: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_503: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_504: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut t_505: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut t_506: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_507: u64 = 0u64;
let mut t_508: u64 = 0u64;
let mut v_510: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_511: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_512: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_513: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_514: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_515: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_516: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_517: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_518: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_519: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_520: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_521: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_522: Arc<str> = Arc::<str>::from("");
let mut t_523: Arc<str> = Arc::<str>::from("");
let mut t_524: Arc<str> = Arc::<str>::from("");
let mut t_525: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_526: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut v_527: Arc<str> = Arc::<str>::from("");
let mut r_528: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut v_529: Arc<str> = Arc::<str>::from("");
let mut r_530: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut v_531: Arc<str> = Arc::<str>::from("");
let mut r_532: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut v_533: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_534: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_535: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_536: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_537: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_538: u8 = 0u8;
let mut t_539: u8 = 0u8;
let mut t_540: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_541: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_542: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_543: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_544: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_545: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_546: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_547: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_548: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_549: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_550: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_551: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_552: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_553: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_554: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_555: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_556: Arc<str> = Arc::<str>::from("");
let mut t_557: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_558: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_559: Arc<str> = Arc::<str>::from("");
let mut t_560: Arc<str> = Arc::<str>::from("");
let mut t_561: Arc<str> = Arc::<str>::from("");
let mut r_562: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_563: Arc<str> = Arc::<str>::from("");
let mut t_564: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_565: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_566: Arc<str> = Arc::<str>::from("");
let mut t_567: Arc<str> = Arc::<str>::from("");
let mut t_568: Arc<str> = Arc::<str>::from("");
let mut r_569: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_570: Arc<str> = Arc::<str>::from("");
let mut r_571: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_572: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_573: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_574: u64 = 0u64;
let mut t_575: u64 = 0u64;
let mut v_577: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_578: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_579: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_580: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_581: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_582: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_583: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_584: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_585: Tstrata_types_Result_0debdeea = Tstrata_types_Result_0debdeea::__nm_zero();
let mut t_586: Tstrata_types_Result_0debdeea = Tstrata_types_Result_0debdeea::__nm_zero();
let mut t_587: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_588: u64 = 0u64;
let mut t_589: u64 = 0u64;
let mut v_591: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_592: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_593: Arc<str> = Arc::<str>::from("");
let mut t_594: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_595: Arc<str> = Arc::<str>::from("");
let mut t_596: u8 = 0u8;
let mut t_597: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_598: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut v_599: Arc<str> = Arc::<str>::from("");
let mut r_600: Tstrata_types_Result_0debdeea = Tstrata_types_Result_0debdeea::__nm_zero();
let mut v_601: Arc<str> = Arc::<str>::from("");
let mut r_602: Tstrata_types_Result_0debdeea = Tstrata_types_Result_0debdeea::__nm_zero();
let mut v_603: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_604: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_605: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_606: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_607: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_608: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut t_609: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut t_610: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_611: u64 = 0u64;
let mut t_612: u64 = 0u64;
let mut v_614: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_615: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_616: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_617: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_618: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_619: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_620: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_621: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_622: Arc<str> = Arc::<str>::from("");
let mut r_623: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_624: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_625: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_626: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_627: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_628: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_629: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_630: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_631: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_632: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_633: Arc<str> = Arc::<str>::from("");
let mut r_634: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_635: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_636: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_637: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_638: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_639: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_640: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_641: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_642: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_643: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_644: Arc<str> = Arc::<str>::from("");
let mut r_645: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_646: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_647: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_648: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_649: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_650: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_651: u8 = 0u8;
let mut t_652: u32 = 0u32;
let mut t_653: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_654: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_655: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_656: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut v_657: Arc<str> = Arc::<str>::from("");
let mut r_658: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut v_659: Arc<str> = Arc::<str>::from("");
let mut r_660: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut v_661: Arc<str> = Arc::<str>::from("");
let mut r_662: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut v_663: Arc<str> = Arc::<str>::from("");
let mut r_664: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut v_665: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_666: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_667: Arc<str> = Arc::<str>::from("");
let mut r_668: Tstrata_types_Result_358e0e88 = Tstrata_types_Result_358e0e88::__nm_zero();
let mut r_669: Tstrata_types_Result_358e0e88 = Tstrata_types_Result_358e0e88::__nm_zero();
let mut v_670: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_671: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_672: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_673: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_674: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_675: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_676: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_677: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_678: Arc<str> = Arc::<str>::from("");
let mut r_679: Tstrata_types_Result_b0cdcc13 = Tstrata_types_Result_b0cdcc13::__nm_zero();
let mut r_680: Tstrata_types_Result_b0cdcc13 = Tstrata_types_Result_b0cdcc13::__nm_zero();
let mut v_681: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_682: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_683: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_684: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_685: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_686: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut x_687: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_688: u8 = 0u8;
let mut t_689: u8 = 0u8;
let mut t_690: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_691: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_692: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_693: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_694: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_695: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_696: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_697: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_698: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_699: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_700: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_701: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_702: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_703: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_704: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_705: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_706: Arc<str> = Arc::<str>::from("");
let mut t_707: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_708: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_709: Arc<str> = Arc::<str>::from("");
let mut t_710: Arc<str> = Arc::<str>::from("");
let mut t_711: Arc<str> = Arc::<str>::from("");
let mut r_712: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_713: Arc<str> = Arc::<str>::from("");
let mut t_714: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_715: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_716: Arc<str> = Arc::<str>::from("");
let mut t_717: Arc<str> = Arc::<str>::from("");
let mut t_718: Arc<str> = Arc::<str>::from("");
let mut r_719: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_720: Arc<str> = Arc::<str>::from("");
let mut t_721: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_722: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_723: Arc<str> = Arc::<str>::from("");
let mut t_724: Arc<str> = Arc::<str>::from("");
let mut t_725: Arc<str> = Arc::<str>::from("");
let mut r_726: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_727: Arc<str> = Arc::<str>::from("");
let mut t_728: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_729: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_730: Arc<str> = Arc::<str>::from("");
let mut t_731: Arc<str> = Arc::<str>::from("");
let mut t_732: Arc<str> = Arc::<str>::from("");
let mut r_733: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_734: Arc<str> = Arc::<str>::from("");
let mut r_735: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_736: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_737: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_738: u64 = 0u64;
let mut t_739: u64 = 0u64;
let mut v_741: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_742: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_743: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_744: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_745: Tstrata_types_Result_9fde56c7 = Tstrata_types_Result_9fde56c7::__nm_zero();
let mut t_746: Tstrata_types_Result_9fde56c7 = Tstrata_types_Result_9fde56c7::__nm_zero();
let mut t_747: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_748: u64 = 0u64;
let mut t_749: u64 = 0u64;
let mut v_751: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_752: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_753: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_754: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_755: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_756: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_757: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut v_758: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_759: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_760: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_761: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_762: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_763: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_764: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_765: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_766: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_767: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_768: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_769: u8 = 0u8;
let mut t_770: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut t_771: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut t_772: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut t_773: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut v_774: Arc<str> = Arc::<str>::from("");
let mut r_775: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut v_776: Arc<str> = Arc::<str>::from("");
let mut r_777: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut r_778: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut v_779: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_780: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_781: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_782: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_783: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut t_784: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut t_785: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_786: u64 = 0u64;
let mut t_787: u64 = 0u64;
let mut v_789: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_790: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut v_791: Arc<str> = Arc::<str>::from("");
let mut v_792: Arc<str> = Arc::<str>::from("");
let mut v_793: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_794: Arc<str> = Arc::<str>::from("");
let mut v_795: Arc<str> = Arc::<str>::from("");
let mut t_796: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_797: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_798: Tstd_Option_52fe7aae = Tstd_Option_52fe7aae::__nm_zero();
let mut v_799: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_800: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_801: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_802: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_803: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_804: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_805: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_806: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_807: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_808: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_809: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_810: Arc<str> = Arc::<str>::from("");
let mut t_811: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_812: Arc<str> = Arc::<str>::from("");
let mut t_813: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut t_814: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut v_815: Arc<str> = Arc::<str>::from("");
let mut r_816: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut r_817: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut v_818: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_819: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut v_820: Arc<str> = Arc::<str>::from("");
let mut r_821: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut v_822: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_823: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_824: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_825: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_826: u8 = 0u8;
let mut t_827: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut t_828: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut t_829: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut t_830: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut v_831: Arc<str> = Arc::<str>::from("");
let mut r_832: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut v_833: Arc<str> = Arc::<str>::from("");
let mut r_834: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut v_835: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_836: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_837: Arc<str> = Arc::<str>::from("");
let mut t_838: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut v_839: Arc<str> = Arc::<str>::from("");
let mut r_840: Tstrata_types_Result_9fde56c7 = Tstrata_types_Result_9fde56c7::__nm_zero();
let mut v_841: Arc<str> = Arc::<str>::from("");
let mut r_842: Tstrata_types_Result_9fde56c7 = Tstrata_types_Result_9fde56c7::__nm_zero();
let mut v_843: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_844: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_845: Arc<str> = Arc::<str>::from("");
let mut t_846: Arc<str> = Arc::<str>::from("");
let mut t_847: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_848: Arc<str> = Arc::<str>::from("");
let mut r_849: Tstrata_types_Result_cc5ebdc6 = Tstrata_types_Result_cc5ebdc6::__nm_zero();
let mut v_850: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_851: u8 = 0u8;
let mut t_852: u8 = 0u8;
let mut t_853: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_854: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_855: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_856: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_857: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_858: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_859: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_860: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_861: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_862: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_863: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_864: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_865: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_866: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_867: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_868: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_869: Arc<str> = Arc::<str>::from("");
let mut t_870: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_871: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_872: Arc<str> = Arc::<str>::from("");
let mut t_873: Arc<str> = Arc::<str>::from("");
let mut t_874: Arc<str> = Arc::<str>::from("");
let mut r_875: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_876: Arc<str> = Arc::<str>::from("");
let mut r_877: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut x_878: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_879: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_880: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_881: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_882: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_883: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_884: u64 = 0u64;
let mut t_885: u64 = 0u64;
let mut v_887: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_888: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut v_889: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_890: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_891: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_892: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_893: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_894: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_895: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_896: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_897: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_898: Arc<str> = Arc::<str>::from("");
let mut v_899: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_900: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_901: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_902: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_903: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_904: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_905: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_906: u8 = 0u8;
let mut t_907: u8 = 0u8;
let mut t_908: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_909: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_910: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut x_911: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_912: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_913: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_914: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut v_915: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_916: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_917: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_918: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_919: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_920: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_921: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_922: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_923: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_924: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_925: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_926: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_927: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_928: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_929: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_930: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_931: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_932: Arc<str> = Arc::<str>::from("");
let mut t_933: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_934: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_935: Arc<str> = Arc::<str>::from("");
let mut t_936: Arc<str> = Arc::<str>::from("");
let mut t_937: Arc<str> = Arc::<str>::from("");
let mut r_938: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_939: Arc<str> = Arc::<str>::from("");
let mut r_940: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_941: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut x_942: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_943: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_944: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_945: Arc<Vec<Tstrata_types_AutomationDef>> = Arc::new(Vec::new());
let mut t_946: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_947: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_948: u64 = 0u64;
let mut t_949: u64 = 0u64;
let mut v_951: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_952: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_953: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_954: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_955: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_956: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_957: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_958: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_959: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_960: Tstrata_types_Result_db3949fc = Tstrata_types_Result_db3949fc::__nm_zero();
let mut t_961: Tstrata_types_Result_db3949fc = Tstrata_types_Result_db3949fc::__nm_zero();
let mut t_962: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_963: u64 = 0u64;
let mut t_964: u64 = 0u64;
let mut v_966: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_967: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_968: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_969: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_970: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_971: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_972: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_973: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_974: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_975: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_976: Arc<str> = Arc::<str>::from("");
let mut r_977: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_978: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_979: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_980: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_981: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_982: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_983: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_984: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_985: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_986: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_987: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_988: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_989: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_990: Arc<str> = Arc::<str>::from("");
let mut r_991: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_992: Arc<str> = Arc::<str>::from("");
let mut r_993: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_994: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_995: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_996: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_997: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_998: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_999: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1000: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1001: Arc<str> = Arc::<str>::from("");
let mut r_1002: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_1003: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_1004: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_1005: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_1006: Arc<str> = Arc::<str>::from("");
let mut t_1007: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1008: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_1009: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1010: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1011: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_1012: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1013: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1014: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_1015: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1016: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_1017: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_1018: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1019: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_1020: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_1021: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_1022: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_1023: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_1024: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_1025: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1026: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1027: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_1028: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_1029: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1030: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_1031: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1032: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1033: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1034: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_1035: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_1036: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1037: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_1038: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_1039: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1040: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1041: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_1042: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_1043: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1044: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1045: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_1046: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_1047: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_1048: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_1049: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1050: Arc<str> = Arc::<str>::from("");
let mut r_1051: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_1052: Arc<str> = Arc::<str>::from("");
let mut r_1053: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut r_1054: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_1055: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_1056: u32 = 0u32;
let mut v_1057: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_1058: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1059: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_1060: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_1061: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_1062: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_1063: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_1064: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1065: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1066: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_1067: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut r_1068: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_1069: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_1070: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_1071: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_1072: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut t_1073: Tstd_Option_8bec8ae4 = Tstd_Option_8bec8ae4::__nm_zero();
let mut t_1074: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut t_1075: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut t_1076: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_1077: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut v_1078: Arc<str> = Arc::<str>::from("");
let mut r_1079: Tstrata_types_Result_db3949fc = Tstrata_types_Result_db3949fc::__nm_zero();
let mut v_1080: Arc<str> = Arc::<str>::from("");
let mut r_1081: Tstrata_types_Result_db3949fc = Tstrata_types_Result_db3949fc::__nm_zero();
let mut v_1082: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_1083: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1084: Arc<str> = Arc::<str>::from("");
let mut t_1085: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut t_1086: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_1087: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_1088: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_1089: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_1090: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut x_1091: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_1092: u8 = 0u8;
let mut t_1093: u8 = 0u8;
let mut t_1094: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1095: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_1096: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_1097: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_1098: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1099: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut r_1100: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_1101: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1102: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_1103: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_1104: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1105: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_1106: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_1107: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_1108: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1109: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_1110: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_1111: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_1112: Arc<str> = Arc::<str>::from("");
let mut t_1113: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1114: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_1115: Arc<str> = Arc::<str>::from("");
let mut t_1116: Arc<str> = Arc::<str>::from("");
let mut t_1117: Arc<str> = Arc::<str>::from("");
let mut r_1118: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_1119: Arc<str> = Arc::<str>::from("");
let mut t_1120: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1121: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_1122: Arc<str> = Arc::<str>::from("");
let mut t_1123: Arc<str> = Arc::<str>::from("");
let mut t_1124: Arc<str> = Arc::<str>::from("");
let mut r_1125: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_1126: Arc<str> = Arc::<str>::from("");
let mut r_1127: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_1128: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_1129: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_1130: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_1131: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_1132: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut t_1133: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1134: Arc<str> = Arc::<str>::from("");
let mut t_1135: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut r_1136: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut v_1137: Arc<str> = Arc::<str>::from("");
let mut t_1138: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut r_1139: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut r_1140: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
t_0 = k_strata_kernel_rewrite_is_rewriting_185c9bca(a0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
t_2 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_3 = Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C0(t_2)) };
r_1140 = Tstd_Tuple2_5af82ece { f_0: t_3, f_1: a1 };
} else {
t_4 = k_strata_kernel_rewrite_check_2872f9ec_u(a0.clone(), a1.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_5 = __f0.clone();
x_6 = Tstrata_kernel_rewrite_Sub { f_0: a0, f_1: a1.clone() };
t_7 = a1.f_9.clone();
t_8 = k_std_map_values_24f5f66b(t_7);
t_9 = a1.f_8.clone();
t_10 = k_std_map_values_2725ca6a(t_9);
t_11 = a1.f_7.clone();
t_12 = k_std_map_values_c92b1204(t_11);
t_13 = a1.f_6.clone();
t_14 = k_std_map_values_8f64977d(t_13);
t_15 = a1.f_1.clone();
t_16 = k_std_map_values_0e7cc881(t_15);
t_17 = k_std_set_empty_d71be67b();
t_18 = Tstd_Tuple2_4e5103a2 { f_0: a1.clone(), f_1: t_17 };
t_19 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_18)) };
t_20 = t_19;
t_22 = 0u64;
t_23 = (t_16.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_16[__nm_ix(t_22)].clone();
t_25 = t_21.f_3.clone();
t_26 = k_std_map_values_8ee93d36(t_25);
t_27 = t_21.f_2.clone();
t_28 = k_std_map_values_e3472a93(t_27);
t_29 = t_21.f_2.clone();
t_30 = k_std_map_values_e3472a93(t_29);
t_31 = t_20;
t_33 = 0u64;
t_34 = (t_30.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_30[__nm_ix(t_33)].clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_36 = __f0.clone();
t_37 = t_32.f_6.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_85 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_36)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_38 = __f0.clone();
t_39 = t_21.f_0.clone();
t_40 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_39)) };
t_41 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_6.clone(), t_40, v_38.clone());
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_42 = __f0.clone();
t_43 = k_strata_types_Expr_eq_d8adcf0d_u(v_42.clone(), v_38);
t_44 = ((t_43) ^ (1u8));
if (t_44) != 0 {
t_45 = v_36.f_0.clone();
x_46 = t_45.f_1.clone();
t_47 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_48 = t_21.f_0.clone();
t_49 = k_std_map_get_72d7be2b_u(t_47, x_46.clone(), t_48);
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_64 = x_46;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_50 = __f0.clone();
t_51 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_52 = t_21.f_0.clone();
x_53 = v_50.f_2.clone();
t_54 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_55 = t_32.f_0.clone();
t_56 = k_std_map_get_57f6cd71_u(t_54, x_53.clone(), t_55);
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_62 = x_53;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_57 = __f0.clone();
t_58 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_59 = t_32.f_0.clone();
t_60 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(v_42)) };
t_61 = Tstrata_types_FieldDef { f_6: t_60, ..v_57 };
r_62 = k_std_map_insert_26864234_u(t_58, x_53, t_59, t_61);
}
_ => {
__nm_trap();
}
}
}
t_63 = Tstrata_types_ObjectTypeDef { f_2: r_62, ..v_50 };
r_64 = k_std_map_insert_45005843_u(t_51, x_46, t_52, t_63);
}
_ => {
__nm_trap();
}
}
}
t_65 = Tstrata_types_TenantSchema { f_1: r_64, ..t_45 };
t_66 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_67 = v_36.f_1.clone();
t_68 = t_21.f_0.clone();
t_69 = t_32.f_0.clone();
t_70 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_68, t_69)) };
t_71 = k_std_set_insert_a9d5ad60_u(t_66, t_67, t_70);
t_72 = Tstd_Tuple2_4e5103a2 { f_0: t_65, f_1: t_71 };
r_76 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_72)) };
} else {
t_73 = v_36.f_0.clone();
t_74 = v_36.f_1.clone();
t_75 = Tstd_Tuple2_4e5103a2 { f_0: t_73, f_1: t_74 };
r_76 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_75)) };
}
r_84 = r_76;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_77 = __f0.clone();
t_78 = t_21.f_0.clone();
t_79 = t_32.f_0.clone();
t_80 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_78, t_79)) };
t_81 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_80);
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(": ")));
t_83 = __nm_cat(&*(t_82), &*(v_77));
r_84 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_83)) };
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
r_87 = r_85;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_86 = __f0.clone();
r_87 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_86)) };
}
_ => {
__nm_trap();
}
}
}
t_31 = r_87;
t_33 = (t_33).wrapping_add(1u64);
}
t_88 = t_31;
t_90 = 0u64;
t_91 = (t_28.len() as u64);
'l_L_92: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_90) >= (t_91)) as u8)) != 0 {
break 'l_L_92;
} else {
}
t_89 = t_28[__nm_ix(t_90)].clone();
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_93 = __f0.clone();
t_94 = t_89.f_9.clone();
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_142 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_93)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_95 = __f0.clone();
t_96 = t_21.f_0.clone();
t_97 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_96)) };
t_98 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_6.clone(), t_97, v_95.clone());
{ let __nm_s = t_98;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_99 = __f0.clone();
t_100 = k_strata_types_Expr_eq_d8adcf0d_u(v_99.clone(), v_95);
t_101 = ((t_100) ^ (1u8));
if (t_101) != 0 {
t_102 = v_93.f_0.clone();
x_103 = t_102.f_1.clone();
t_104 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_105 = t_21.f_0.clone();
t_106 = k_std_map_get_72d7be2b_u(t_104, x_103.clone(), t_105);
{ let __nm_s = t_106;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_121 = x_103;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_107 = __f0.clone();
t_108 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_109 = t_21.f_0.clone();
x_110 = v_107.f_2.clone();
t_111 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_112 = t_89.f_0.clone();
t_113 = k_std_map_get_57f6cd71_u(t_111, x_110.clone(), t_112);
{ let __nm_s = t_113;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_119 = x_110;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_114 = __f0.clone();
t_115 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_116 = t_89.f_0.clone();
t_117 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(v_99)) };
t_118 = Tstrata_types_FieldDef { f_9: t_117, ..v_114 };
r_119 = k_std_map_insert_26864234_u(t_115, x_110, t_116, t_118);
}
_ => {
__nm_trap();
}
}
}
t_120 = Tstrata_types_ObjectTypeDef { f_2: r_119, ..v_107 };
r_121 = k_std_map_insert_45005843_u(t_108, x_103, t_109, t_120);
}
_ => {
__nm_trap();
}
}
}
t_122 = Tstrata_types_TenantSchema { f_1: r_121, ..t_102 };
t_123 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_124 = v_93.f_1.clone();
t_125 = t_21.f_0.clone();
t_126 = t_89.f_0.clone();
t_127 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C9(t_125, t_126)) };
t_128 = k_std_set_insert_a9d5ad60_u(t_123, t_124, t_127);
t_129 = Tstd_Tuple2_4e5103a2 { f_0: t_122, f_1: t_128 };
r_133 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_129)) };
} else {
t_130 = v_93.f_0.clone();
t_131 = v_93.f_1.clone();
t_132 = Tstd_Tuple2_4e5103a2 { f_0: t_130, f_1: t_131 };
r_133 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_132)) };
}
r_141 = r_133;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_134 = __f0.clone();
t_135 = t_21.f_0.clone();
t_136 = t_89.f_0.clone();
t_137 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C9(t_135, t_136)) };
t_138 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_137);
t_139 = __nm_cat(&*(t_138), &*(Arc::<str>::from(": ")));
t_140 = __nm_cat(&*(t_139), &*(v_134));
r_141 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_140)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_141;
}
_ => {
__nm_trap();
}
}
}
r_144 = r_142;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_143 = __f0.clone();
r_144 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_143)) };
}
_ => {
__nm_trap();
}
}
}
t_88 = r_144;
t_90 = (t_90).wrapping_add(1u64);
}
t_145 = t_88;
t_147 = 0u64;
t_148 = (t_26.len() as u64);
'l_L_149: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_147) >= (t_148)) as u8)) != 0 {
break 'l_L_149;
} else {
}
t_146 = t_26[__nm_ix(t_147)].clone();
{ let __nm_s = t_145;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_150 = __f0.clone();
t_151 = t_21.f_0.clone();
t_152 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_151)) };
t_153 = t_146.f_1.clone();
t_154 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_6.clone(), t_152, t_153);
{ let __nm_s = t_154;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_155 = __f0.clone();
t_156 = t_146.f_1.clone();
t_157 = k_strata_types_Expr_eq_d8adcf0d_u(v_155.clone(), t_156);
t_158 = ((t_157) ^ (1u8));
if (t_158) != 0 {
t_159 = v_150.f_0.clone();
x_160 = t_159.f_1.clone();
t_161 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_162 = t_21.f_0.clone();
t_163 = k_std_map_get_72d7be2b_u(t_161, x_160.clone(), t_162);
{ let __nm_s = t_163;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_177 = x_160;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_164 = __f0.clone();
t_165 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_166 = t_21.f_0.clone();
x_167 = v_164.f_3.clone();
t_168 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_169 = t_146.f_0.clone();
t_170 = k_std_map_get_6fda1a24_u(t_168, x_167.clone(), t_169);
{ let __nm_s = t_170;
match &*__nm_s.v {
__nm_Tstd_Option_67697896::C0 => {
r_175 = x_167;
}
__nm_Tstd_Option_67697896::C1(__f0) => {
v_171 = __f0.clone();
t_172 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_173 = t_146.f_0.clone();
t_174 = Tstrata_types_ConstraintDef { f_1: v_155, ..v_171 };
r_175 = k_std_map_insert_80dcbb37_u(t_172, x_167, t_173, t_174);
}
_ => {
__nm_trap();
}
}
}
t_176 = Tstrata_types_ObjectTypeDef { f_3: r_175, ..v_164 };
r_177 = k_std_map_insert_45005843_u(t_165, x_160, t_166, t_176);
}
_ => {
__nm_trap();
}
}
}
t_178 = Tstrata_types_TenantSchema { f_1: r_177, ..t_159 };
t_179 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_180 = v_150.f_1.clone();
t_181 = t_21.f_0.clone();
t_182 = t_146.f_0.clone();
t_183 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(t_181, t_182)) };
t_184 = k_std_set_insert_a9d5ad60_u(t_179, t_180, t_183);
t_185 = Tstd_Tuple2_4e5103a2 { f_0: t_178, f_1: t_184 };
r_189 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_185)) };
} else {
t_186 = v_150.f_0.clone();
t_187 = v_150.f_1.clone();
t_188 = Tstd_Tuple2_4e5103a2 { f_0: t_186, f_1: t_187 };
r_189 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_188)) };
}
r_197 = r_189;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_190 = __f0.clone();
t_191 = t_21.f_0.clone();
t_192 = t_146.f_0.clone();
t_193 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(t_191, t_192)) };
t_194 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_193);
t_195 = __nm_cat(&*(t_194), &*(Arc::<str>::from(": ")));
t_196 = __nm_cat(&*(t_195), &*(v_190));
r_197 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_196)) };
}
_ => {
__nm_trap();
}
}
}
r_199 = r_197;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_198 = __f0.clone();
r_199 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_198)) };
}
_ => {
__nm_trap();
}
}
}
t_145 = r_199;
t_147 = (t_147).wrapping_add(1u64);
}
x_200 = t_145;
t_201 = t_21.f_8.clone();
{ let __nm_s = t_201;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_262 = x_200;
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_202 = __f0.clone();
t_203 = k_std_map_values_1c697a39(v_202);
t_204 = x_200;
t_206 = 0u64;
t_207 = (t_203.len() as u64);
'l_L_208: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_206) >= (t_207)) as u8)) != 0 {
break 'l_L_208;
} else {
}
t_205 = t_203[__nm_ix(t_206)].clone();
{ let __nm_s = t_204;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_209 = __f0.clone();
t_210 = t_21.f_0.clone();
t_211 = t_205.f_1.clone();
t_212 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_6.clone(), t_210, t_211);
{ let __nm_s = t_212;
match &*__nm_s.v {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_213 = __f0.clone();
t_214 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_215 = t_205.f_1.clone();
t_216 = k_std_eq_array_2a1b7027_u(t_214, v_213.clone(), t_215);
t_217 = ((t_216) ^ (1u8));
if (t_217) != 0 {
t_218 = v_209.f_0.clone();
x_219 = t_218.f_1.clone();
t_220 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_221 = t_21.f_0.clone();
t_222 = k_std_map_get_72d7be2b_u(t_220, x_219.clone(), t_221);
{ let __nm_s = t_222;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_239 = x_219;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_223 = __f0.clone();
t_224 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_225 = t_21.f_0.clone();
t_226 = v_223.f_8.clone();
{ let __nm_s = t_226;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_237 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) };
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_227 = __f0.clone();
x_228 = v_227;
t_229 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_230 = t_205.f_0.clone();
t_231 = k_std_map_get_ef65bc55_u(t_229, x_228.clone(), t_230);
{ let __nm_s = t_231;
match &*__nm_s.v {
__nm_Tstd_Option_6ec737ea::C0 => {
r_236 = x_228;
}
__nm_Tstd_Option_6ec737ea::C1(__f0) => {
v_232 = __f0.clone();
t_233 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_234 = t_205.f_0.clone();
t_235 = Tstrata_types_UniqueDef { f_1: v_213, ..v_232 };
r_236 = k_std_map_insert_15326956_u(t_233, x_228, t_234, t_235);
}
_ => {
__nm_trap();
}
}
}
r_237 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C1(r_236)) };
}
_ => {
__nm_trap();
}
}
}
t_238 = Tstrata_types_ObjectTypeDef { f_8: r_237, ..v_223 };
r_239 = k_std_map_insert_45005843_u(t_224, x_219, t_225, t_238);
}
_ => {
__nm_trap();
}
}
}
t_240 = Tstrata_types_TenantSchema { f_1: r_239, ..t_218 };
t_241 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_242 = v_209.f_1.clone();
t_243 = t_21.f_0.clone();
t_244 = t_205.f_0.clone();
t_245 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(t_243, t_244)) };
t_246 = k_std_set_insert_a9d5ad60_u(t_241, t_242, t_245);
t_247 = Tstd_Tuple2_4e5103a2 { f_0: t_240, f_1: t_246 };
r_251 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_247)) };
} else {
t_248 = v_209.f_0.clone();
t_249 = v_209.f_1.clone();
t_250 = Tstd_Tuple2_4e5103a2 { f_0: t_248, f_1: t_249 };
r_251 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_250)) };
}
r_259 = r_251;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_252 = __f0.clone();
t_253 = t_21.f_0.clone();
t_254 = t_205.f_0.clone();
t_255 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(t_253, t_254)) };
t_256 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_255);
t_257 = __nm_cat(&*(t_256), &*(Arc::<str>::from(": ")));
t_258 = __nm_cat(&*(t_257), &*(v_252));
r_259 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_258)) };
}
_ => {
__nm_trap();
}
}
}
r_261 = r_259;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_260 = __f0.clone();
r_261 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_260)) };
}
_ => {
__nm_trap();
}
}
}
t_204 = r_261;
t_206 = (t_206).wrapping_add(1u64);
}
r_262 = t_204;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_262;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_263 = __f0.clone();
t_264 = t_21.f_6.clone();
{ let __nm_s = t_264;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_265 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_273 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_265)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_266 = __f0.clone();
t_267 = t_21.f_0.clone();
t_268 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_267, v_266);
{ let __nm_s = t_268;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_269 = __f0.clone();
t_270 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_269)) };
r_272 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_270)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_271 = __f0.clone();
r_272 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_271)) };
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
{ let __nm_s = r_273;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_274 = __f0.clone();
t_275 = t_21.f_7.clone();
{ let __nm_s = t_275;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_276 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_284 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_276)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_277 = __f0.clone();
t_278 = t_21.f_0.clone();
t_279 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_278, v_277);
{ let __nm_s = t_279;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_280 = __f0.clone();
t_281 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_280)) };
r_283 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_281)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_282 = __f0.clone();
r_283 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_282)) };
}
_ => {
__nm_trap();
}
}
}
r_284 = r_283;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_284;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_285 = __f0.clone();
t_286 = t_21.f_9.clone();
{ let __nm_s = t_286;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
t_287 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
r_295 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_287)) };
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_288 = __f0.clone();
t_289 = t_21.f_0.clone();
t_290 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_6.clone(), t_289, v_288);
{ let __nm_s = t_290;
match &*__nm_s.v {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_291 = __f0.clone();
t_292 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(v_291)) };
r_294 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_292)) };
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_293 = __f0.clone();
r_294 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C1(v_293)) };
}
_ => {
__nm_trap();
}
}
}
r_295 = r_294;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_295;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
v_296 = __f0.clone();
t_297 = t_21.f_5.clone();
{ let __nm_s = t_297;
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
t_298 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) };
r_340 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C0(t_298)) };
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_299 = __f0.clone();
t_300 = t_21.f_0.clone();
t_301 = v_299.f_0.clone();
t_302 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_300, t_301);
{ let __nm_s = t_302;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_303 = __f0.clone();
t_304 = v_299.f_6.clone();
{ let __nm_s = t_304;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_305 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_313 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_305)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_306 = __f0.clone();
t_307 = t_21.f_0.clone();
t_308 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_307, v_306);
{ let __nm_s = t_308;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_309 = __f0.clone();
t_310 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_309)) };
r_312 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_310)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_311 = __f0.clone();
r_312 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_311)) };
}
_ => {
__nm_trap();
}
}
}
r_313 = r_312;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_313;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_314 = __f0.clone();
t_315 = v_299.f_8.clone();
{ let __nm_s = t_315;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_316 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_324 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_316)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_317 = __f0.clone();
t_318 = t_21.f_0.clone();
t_319 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_318, v_317);
{ let __nm_s = t_319;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_320 = __f0.clone();
t_321 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_320)) };
r_323 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_321)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_322 = __f0.clone();
r_323 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_322)) };
}
_ => {
__nm_trap();
}
}
}
r_324 = r_323;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_324;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_325 = __f0.clone();
t_326 = v_299.f_1.clone();
t_327 = v_299.f_2.clone();
t_328 = v_299.f_3.clone();
t_329 = v_299.f_4.clone();
t_330 = v_299.f_5.clone();
t_331 = v_299.f_7.clone();
t_332 = Tstrata_types_PublicationDef { f_0: v_303, f_1: t_326, f_2: t_327, f_3: t_328, f_4: t_329, f_5: t_330, f_6: v_314, f_7: t_331, f_8: v_325 };
t_333 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C1(t_332)) };
r_335 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C0(t_333)) };
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_334 = __f0.clone();
r_335 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C1(v_334)) };
}
_ => {
__nm_trap();
}
}
}
r_337 = r_335;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_336 = __f0.clone();
r_337 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C1(v_336)) };
}
_ => {
__nm_trap();
}
}
}
r_339 = r_337;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_338 = __f0.clone();
r_339 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C1(v_338)) };
}
_ => {
__nm_trap();
}
}
}
r_340 = r_339;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_340;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af4f4cf7::C0(__f0) => {
v_341 = __f0.clone();
t_342 = t_21.f_4.clone();
{ let __nm_s = t_342;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
t_343 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) };
r_359 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_343)) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_344 = __f0.clone();
t_345 = v_344.f_1.clone();
{ let __nm_s = t_345;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
t_346 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C1(v_344)) };
r_358 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_346)) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
t_347 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C1(v_344)) };
r_358 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_347)) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_348 = __f0.clone();
t_349 = t_21.f_0.clone();
t_350 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_349, v_348);
{ let __nm_s = t_350;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_351 = __f0.clone();
t_352 = v_344.f_0.clone();
t_353 = Tstrata_types_RetentionStart { v: Arc::new(__nm_Tstrata_types_RetentionStart::C2(v_351)) };
t_354 = Tstrata_types_RetentionRule { f_0: t_352, f_1: t_353 };
t_355 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C1(t_354)) };
r_357 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_355)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_356 = __f0.clone();
r_357 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C1(v_356)) };
}
_ => {
__nm_trap();
}
}
}
r_358 = r_357;
}
_ => {
__nm_trap();
}
}
}
r_359 = r_358;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_359;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a483b3ec::C0(__f0) => {
v_360 = __f0.clone();
t_361 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_362 = t_21.f_6.clone();
t_363 = k_std_Option_eq_b3ca4b85_u(t_361, v_274.clone(), t_362);
t_364 = ((t_363) ^ (1u8));
t_365 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_366 = t_21.f_7.clone();
t_367 = k_std_Option_eq_b3ca4b85_u(t_365, v_285.clone(), t_366);
t_368 = ((t_367) ^ (1u8));
t_369 = ((t_364) | (t_368));
t_370 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_371 = k_std_eq_array_2a1b7027(t_370);
t_372 = t_21.f_9.clone();
t_373 = k_std_Option_eq_58e64cba_u(t_371, v_296.clone(), t_372);
t_374 = ((t_373) ^ (1u8));
t_375 = ((t_369) | (t_374));
t_376 = { (Arc::new(move |_a0: Tstrata_types_PublicationDef| -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8> { k_strata_types_PublicationDef_eq_026cc2e1(_a0) }) as Arc<dyn Fn(Tstrata_types_PublicationDef) -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>>) };
t_377 = t_21.f_5.clone();
t_378 = k_std_Option_eq_ee7e3575_u(t_376, v_341.clone(), t_377);
t_379 = ((t_378) ^ (1u8));
t_380 = ((t_375) | (t_379));
t_381 = { (Arc::new(move |_a0: Tstrata_types_RetentionRule| -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8> { k_strata_types_RetentionRule_eq_1598f730(_a0) }) as Arc<dyn Fn(Tstrata_types_RetentionRule) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8>>) };
t_382 = t_21.f_4.clone();
t_383 = k_std_Option_eq_fdf739c5_u(t_381, v_360.clone(), t_382);
t_384 = ((t_383) ^ (1u8));
t_385 = ((t_380) | (t_384));
if (t_385) != 0 {
t_386 = v_263.f_0.clone();
x_387 = t_386.f_1.clone();
t_388 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_389 = t_21.f_0.clone();
t_390 = k_std_map_get_72d7be2b_u(t_388, x_387.clone(), t_389);
{ let __nm_s = t_390;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_395 = x_387;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_391 = __f0.clone();
t_392 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_393 = t_21.f_0.clone();
t_394 = Tstrata_types_ObjectTypeDef { f_4: v_360, f_5: v_341, f_6: v_274, f_7: v_285, f_9: v_296, ..v_391 };
r_395 = k_std_map_insert_45005843_u(t_392, x_387, t_393, t_394);
}
_ => {
__nm_trap();
}
}
}
t_396 = Tstrata_types_TenantSchema { f_1: r_395, ..t_386 };
t_397 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_398 = v_263.f_1.clone();
t_399 = t_21.f_0.clone();
t_400 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_399)) };
t_401 = k_std_set_insert_a9d5ad60_u(t_397, t_398, t_400);
t_402 = Tstd_Tuple2_4e5103a2 { f_0: t_396, f_1: t_401 };
r_406 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_402)) };
} else {
t_403 = v_263.f_0.clone();
t_404 = v_263.f_1.clone();
t_405 = Tstd_Tuple2_4e5103a2 { f_0: t_403, f_1: t_404 };
r_406 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_405)) };
}
r_413 = r_406;
}
__nm_Tstrata_types_Result_a483b3ec::C1(__f0) => {
v_407 = __f0.clone();
t_408 = t_21.f_0.clone();
t_409 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_408)) };
t_410 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_409);
t_411 = __nm_cat(&*(t_410), &*(Arc::<str>::from(": ")));
t_412 = __nm_cat(&*(t_411), &*(v_407));
r_413 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_412)) };
}
_ => {
__nm_trap();
}
}
}
r_420 = r_413;
}
__nm_Tstrata_types_Result_af4f4cf7::C1(__f0) => {
v_414 = __f0.clone();
t_415 = t_21.f_0.clone();
t_416 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_415)) };
t_417 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_416);
t_418 = __nm_cat(&*(t_417), &*(Arc::<str>::from(": ")));
t_419 = __nm_cat(&*(t_418), &*(v_414));
r_420 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_419)) };
}
_ => {
__nm_trap();
}
}
}
r_427 = r_420;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
v_421 = __f0.clone();
t_422 = t_21.f_0.clone();
t_423 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_422)) };
t_424 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_423);
t_425 = __nm_cat(&*(t_424), &*(Arc::<str>::from(": ")));
t_426 = __nm_cat(&*(t_425), &*(v_421));
r_427 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_426)) };
}
_ => {
__nm_trap();
}
}
}
r_434 = r_427;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_428 = __f0.clone();
t_429 = t_21.f_0.clone();
t_430 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_429)) };
t_431 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_430);
t_432 = __nm_cat(&*(t_431), &*(Arc::<str>::from(": ")));
t_433 = __nm_cat(&*(t_432), &*(v_428));
r_434 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_433)) };
}
_ => {
__nm_trap();
}
}
}
r_441 = r_434;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_435 = __f0.clone();
t_436 = t_21.f_0.clone();
t_437 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_436)) };
t_438 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_437);
t_439 = __nm_cat(&*(t_438), &*(Arc::<str>::from(": ")));
t_440 = __nm_cat(&*(t_439), &*(v_435));
r_441 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_440)) };
}
_ => {
__nm_trap();
}
}
}
r_443 = r_441;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_442 = __f0.clone();
r_443 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_442)) };
}
_ => {
__nm_trap();
}
}
}
t_20 = r_443;
t_22 = (t_22).wrapping_add(1u64);
}
t_444 = t_20;
t_446 = 0u64;
t_447 = (t_14.len() as u64);
'l_L_448: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_446) >= (t_447)) as u8)) != 0 {
break 'l_L_448;
} else {
}
t_445 = t_14[__nm_ix(t_446)].clone();
{ let __nm_s = t_444;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_449 = __f0.clone();
t_450 = t_445.f_2.clone();
{ let __nm_s = t_450;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_451 = __f0.clone();
t_452 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_451)) };
t_453 = t_445.f_4.clone();
t_454 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_6.clone(), t_452, t_453);
{ let __nm_s = t_454;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_455 = __f0.clone();
t_456 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_457 = t_445.f_4.clone();
t_458 = k_std_Option_eq_bcc6a724_u(t_456, v_455.clone(), t_457);
t_459 = ((t_458) ^ (1u8));
if (t_459) != 0 {
t_460 = v_449.f_0.clone();
x_461 = t_460.f_6.clone();
t_462 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_463 = t_445.f_0.clone();
t_464 = k_std_map_get_6d22c7d4_u(t_462, x_461.clone(), t_463);
{ let __nm_s = t_464;
match &*__nm_s.v {
__nm_Tstd_Option_827ff9e5::C0 => {
r_469 = x_461;
}
__nm_Tstd_Option_827ff9e5::C1(__f0) => {
v_465 = __f0.clone();
t_466 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_467 = t_445.f_0.clone();
t_468 = Tstrata_types_PolicyDef { f_4: v_455, ..v_465 };
r_469 = k_std_map_insert_aa836071_u(t_466, x_461, t_467, t_468);
}
_ => {
__nm_trap();
}
}
}
t_470 = Tstrata_types_TenantSchema { f_6: r_469, ..t_460 };
t_471 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_472 = v_449.f_1.clone();
t_473 = t_445.f_0.clone();
t_474 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(t_473)) };
t_475 = k_std_set_insert_a9d5ad60_u(t_471, t_472, t_474);
t_476 = Tstd_Tuple2_4e5103a2 { f_0: t_470, f_1: t_475 };
r_480 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_476)) };
} else {
t_477 = v_449.f_0.clone();
t_478 = v_449.f_1.clone();
t_479 = Tstd_Tuple2_4e5103a2 { f_0: t_477, f_1: t_478 };
r_480 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_479)) };
}
r_487 = r_480;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_481 = __f0.clone();
t_482 = t_445.f_0.clone();
t_483 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(t_482)) };
t_484 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_483);
t_485 = __nm_cat(&*(t_484), &*(Arc::<str>::from(": ")));
t_486 = __nm_cat(&*(t_485), &*(v_481));
r_487 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_486)) };
}
_ => {
__nm_trap();
}
}
}
r_489 = r_487;
}
__nm_Tstrata_types_Resource::C1 => {
r_489 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_449)) };
}
__nm_Tstrata_types_Resource::C2 => {
r_489 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_449)) };
}
__nm_Tstrata_types_Resource::C3 => {
r_489 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_449)) };
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_488 = __f0.clone();
r_489 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_449)) };
}
_ => {
__nm_trap();
}
}
}
r_491 = r_489;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_490 = __f0.clone();
r_491 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_490)) };
}
_ => {
__nm_trap();
}
}
}
t_444 = r_491;
t_446 = (t_446).wrapping_add(1u64);
}
t_492 = t_444;
t_494 = 0u64;
t_495 = (t_12.len() as u64);
'l_L_496: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_494) >= (t_495)) as u8)) != 0 {
break 'l_L_496;
} else {
}
t_493 = t_12[__nm_ix(t_494)].clone();
{ let __nm_s = t_492;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_497 = __f0.clone();
t_498 = t_493.f_1.clone();
t_499 = t_493.f_2.clone();
t_500 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_498, t_499);
{ let __nm_s = t_500;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_501 = __f0.clone();
t_502 = t_493.f_4.clone();
t_503 = Arc::new(Vec::<Tstrata_types_WorkflowTransition>::new());
t_504 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C0(t_503)) };
t_505 = t_504;
t_507 = 0u64;
t_508 = (t_502.len() as u64);
'l_L_509: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_507) >= (t_508)) as u8)) != 0 {
break 'l_L_509;
} else {
}
t_506 = t_502[__nm_ix(t_507)].clone();
{ let __nm_s = t_505;
match &*__nm_s.v {
__nm_Tstrata_types_Result_68a988c6::C0(__f0) => {
v_510 = __f0.clone();
t_511 = t_493.f_1.clone();
t_512 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_511)) };
t_513 = t_506.f_3.clone();
t_514 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_6.clone(), t_512, t_513);
{ let __nm_s = t_514;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_515 = __f0.clone();
t_516 = t_493.f_1.clone();
t_517 = t_493.f_1.clone();
t_518 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_517)) };
t_519 = t_506.f_4.clone();
t_520 = k_strata_kernel_rewrite_Sub_keys_e509b134_u(x_6.clone(), t_516, t_518, t_519);
{ let __nm_s = t_520;
match &*__nm_s.v {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
v_521 = __f0.clone();
t_522 = t_506.f_0.clone();
t_523 = t_506.f_1.clone();
t_524 = t_506.f_2.clone();
t_525 = Tstrata_types_WorkflowTransition { f_0: t_522, f_1: t_523, f_2: t_524, f_3: v_515, f_4: v_521 };
t_526 = { let mut __t = v_510; let __v = t_525; __nm_push("strata.kernel.rewrite.rewrite_schema", &mut __t, __v); __t };
r_528 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C0(t_526)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
v_527 = __f0.clone();
r_528 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(v_527)) };
}
_ => {
__nm_trap();
}
}
}
r_530 = r_528;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_529 = __f0.clone();
r_530 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(v_529)) };
}
_ => {
__nm_trap();
}
}
}
r_532 = r_530;
}
__nm_Tstrata_types_Result_68a988c6::C1(__f0) => {
v_531 = __f0.clone();
r_532 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(v_531)) };
}
_ => {
__nm_trap();
}
}
}
t_505 = r_532;
t_507 = (t_507).wrapping_add(1u64);
}
{ let __nm_s = t_505;
match &*__nm_s.v {
__nm_Tstrata_types_Result_68a988c6::C0(__f0) => {
v_533 = __f0.clone();
t_534 = t_493.f_0.clone();
t_535 = t_493.f_1.clone();
t_536 = t_493.f_3.clone();
x_537 = Tstrata_types_WorkflowDef { f_0: t_534, f_1: t_535, f_2: v_501, f_3: t_536, f_4: v_533 };
t_538 = k_strata_types_WorkflowDef_eq_55e65b68_u(x_537.clone(), t_493.clone());
t_539 = ((t_538) ^ (1u8));
if (t_539) != 0 {
t_540 = v_497.f_0.clone();
t_541 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_542 = t_540.f_7.clone();
t_543 = t_493.f_0.clone();
t_544 = k_std_map_insert_55485417_u(t_541, t_542, t_543, x_537);
t_545 = Tstrata_types_TenantSchema { f_7: t_544, ..t_540 };
t_546 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_547 = v_497.f_1.clone();
t_548 = t_493.f_0.clone();
t_549 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_548)) };
t_550 = k_std_set_insert_a9d5ad60_u(t_546, t_547, t_549);
t_551 = Tstd_Tuple2_4e5103a2 { f_0: t_545, f_1: t_550 };
r_555 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_551)) };
} else {
t_552 = v_497.f_0.clone();
t_553 = v_497.f_1.clone();
t_554 = Tstd_Tuple2_4e5103a2 { f_0: t_552, f_1: t_553 };
r_555 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_554)) };
}
r_562 = r_555;
}
__nm_Tstrata_types_Result_68a988c6::C1(__f0) => {
v_556 = __f0.clone();
t_557 = t_493.f_0.clone();
t_558 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_557)) };
t_559 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_558);
t_560 = __nm_cat(&*(t_559), &*(Arc::<str>::from(": ")));
t_561 = __nm_cat(&*(t_560), &*(v_556));
r_562 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_561)) };
}
_ => {
__nm_trap();
}
}
}
r_569 = r_562;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_563 = __f0.clone();
t_564 = t_493.f_0.clone();
t_565 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_564)) };
t_566 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_565);
t_567 = __nm_cat(&*(t_566), &*(Arc::<str>::from(": ")));
t_568 = __nm_cat(&*(t_567), &*(v_563));
r_569 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_568)) };
}
_ => {
__nm_trap();
}
}
}
r_571 = r_569;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_570 = __f0.clone();
r_571 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_570)) };
}
_ => {
__nm_trap();
}
}
}
t_492 = r_571;
t_494 = (t_494).wrapping_add(1u64);
}
t_572 = t_492;
t_574 = 0u64;
t_575 = (t_10.len() as u64);
'l_L_576: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_574) >= (t_575)) as u8)) != 0 {
break 'l_L_576;
} else {
}
t_573 = t_10[__nm_ix(t_574)].clone();
{ let __nm_s = t_572;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_577 = __f0.clone();
t_578 = t_573.f_1.clone();
t_579 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_578)) };
t_580 = t_573.f_2.clone();
t_581 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_6.clone(), t_579, t_580);
{ let __nm_s = t_581;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_582 = __f0.clone();
t_583 = t_573.f_4.clone();
t_584 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_585 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C0(t_584)) };
t_586 = t_585;
t_588 = 0u64;
t_589 = (t_583.len() as u64);
'l_L_590: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_588) >= (t_589)) as u8)) != 0 {
break 'l_L_590;
} else {
}
t_587 = t_583[__nm_ix(t_588)].clone();
{ let __nm_s = t_586;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
v_591 = __f0.clone();
t_592 = t_573.f_1.clone();
t_593 = t_587.f_0.clone();
t_594 = k_strata_kernel_rewrite_Sub_text_a353f413_u(x_6.clone(), t_592, t_593);
{ let __nm_s = t_594;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_595 = __f0.clone();
t_596 = t_587.f_1.clone();
t_597 = Tstrata_types_OrderKey { f_0: v_595, f_1: t_596 };
t_598 = { let mut __t = v_591; let __v = t_597; __nm_push("strata.kernel.rewrite.rewrite_schema", &mut __t, __v); __t };
r_600 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C0(t_598)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_599 = __f0.clone();
r_600 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(v_599)) };
}
_ => {
__nm_trap();
}
}
}
r_602 = r_600;
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
v_601 = __f0.clone();
r_602 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(v_601)) };
}
_ => {
__nm_trap();
}
}
}
t_586 = r_602;
t_588 = (t_588).wrapping_add(1u64);
}
{ let __nm_s = t_586;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
v_603 = __f0.clone();
t_604 = t_573.f_6.clone();
{ let __nm_s = t_604;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
t_605 = Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) };
r_669 = Tstrata_types_Result_358e0e88 { v: Arc::new(__nm_Tstrata_types_Result_358e0e88::C0(t_605)) };
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_606 = __f0.clone();
t_607 = Arc::new(Vec::<Tstrata_types_AggregateDef>::new());
t_608 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C0(t_607)) };
t_609 = t_608;
t_611 = 0u64;
t_612 = (v_606.len() as u64);
'l_L_613: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_611) >= (t_612)) as u8)) != 0 {
break 'l_L_613;
} else {
}
t_610 = v_606[__nm_ix(t_611)].clone();
{ let __nm_s = t_609;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5a91c367::C0(__f0) => {
v_614 = __f0.clone();
t_615 = t_610.f_2.clone();
{ let __nm_s = t_615;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_616 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_624 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_616)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_617 = __f0.clone();
t_618 = t_573.f_1.clone();
t_619 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_618, v_617);
{ let __nm_s = t_619;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_620 = __f0.clone();
t_621 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_620)) };
r_623 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_621)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_622 = __f0.clone();
r_623 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_622)) };
}
_ => {
__nm_trap();
}
}
}
r_624 = r_623;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_624;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_625 = __f0.clone();
t_626 = t_610.f_3.clone();
{ let __nm_s = t_626;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_627 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_635 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_627)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_628 = __f0.clone();
t_629 = t_573.f_1.clone();
t_630 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_629, v_628);
{ let __nm_s = t_630;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_631 = __f0.clone();
t_632 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_631)) };
r_634 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_632)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_633 = __f0.clone();
r_634 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_633)) };
}
_ => {
__nm_trap();
}
}
}
r_635 = r_634;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_635;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_636 = __f0.clone();
t_637 = t_610.f_4.clone();
{ let __nm_s = t_637;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_638 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
r_646 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_638)) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_639 = __f0.clone();
t_640 = t_573.f_1.clone();
t_641 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_6.clone(), t_640, v_639);
{ let __nm_s = t_641;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_642 = __f0.clone();
t_643 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_642)) };
r_645 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_643)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_644 = __f0.clone();
r_645 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_644)) };
}
_ => {
__nm_trap();
}
}
}
r_646 = r_645;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_646;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_647 = __f0.clone();
t_648 = t_610.f_0.clone();
t_649 = t_610.f_1.clone();
t_650 = t_610.f_5.clone();
t_651 = t_610.f_6.clone();
t_652 = t_610.f_7.clone();
t_653 = t_610.f_8.clone();
t_654 = t_610.f_9.clone();
t_655 = Tstrata_types_AggregateDef { f_0: t_648, f_1: t_649, f_2: v_625, f_3: v_636, f_4: v_647, f_5: t_650, f_6: t_651, f_7: t_652, f_8: t_653, f_9: t_654 };
t_656 = { let mut __t = v_614; let __v = t_655; __nm_push("strata.kernel.rewrite.rewrite_schema", &mut __t, __v); __t };
r_658 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C0(t_656)) };
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_657 = __f0.clone();
r_658 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_657)) };
}
_ => {
__nm_trap();
}
}
}
r_660 = r_658;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_659 = __f0.clone();
r_660 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_659)) };
}
_ => {
__nm_trap();
}
}
}
r_662 = r_660;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_661 = __f0.clone();
r_662 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_661)) };
}
_ => {
__nm_trap();
}
}
}
r_664 = r_662;
}
__nm_Tstrata_types_Result_5a91c367::C1(__f0) => {
v_663 = __f0.clone();
r_664 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_663)) };
}
_ => {
__nm_trap();
}
}
}
t_609 = r_664;
t_611 = (t_611).wrapping_add(1u64);
}
{ let __nm_s = t_609;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5a91c367::C0(__f0) => {
v_665 = __f0.clone();
t_666 = Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C1(v_665)) };
r_668 = Tstrata_types_Result_358e0e88 { v: Arc::new(__nm_Tstrata_types_Result_358e0e88::C0(t_666)) };
}
__nm_Tstrata_types_Result_5a91c367::C1(__f0) => {
v_667 = __f0.clone();
r_668 = Tstrata_types_Result_358e0e88 { v: Arc::new(__nm_Tstrata_types_Result_358e0e88::C1(v_667)) };
}
_ => {
__nm_trap();
}
}
}
r_669 = r_668;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_669;
match &*__nm_s.v {
__nm_Tstrata_types_Result_358e0e88::C0(__f0) => {
v_670 = __f0.clone();
t_671 = t_573.f_7.clone();
{ let __nm_s = t_671;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
t_672 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
r_680 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_672)) };
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_673 = __f0.clone();
t_674 = t_573.f_1.clone();
t_675 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_6.clone(), t_674, v_673);
{ let __nm_s = t_675;
match &*__nm_s.v {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_676 = __f0.clone();
t_677 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(v_676)) };
r_679 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_677)) };
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_678 = __f0.clone();
r_679 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C1(v_678)) };
}
_ => {
__nm_trap();
}
}
}
r_680 = r_679;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_680;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
v_681 = __f0.clone();
t_682 = t_573.f_0.clone();
t_683 = t_573.f_1.clone();
t_684 = t_573.f_3.clone();
t_685 = t_573.f_5.clone();
t_686 = t_573.f_8.clone();
x_687 = Tstrata_types_QueryDef { f_0: t_682, f_1: t_683, f_2: v_582, f_3: t_684, f_4: v_603, f_5: t_685, f_6: v_670, f_7: v_681, f_8: t_686 };
t_688 = k_strata_types_QueryDef_eq_7e1e37d1_u(x_687.clone(), t_573.clone());
t_689 = ((t_688) ^ (1u8));
if (t_689) != 0 {
t_690 = v_577.f_0.clone();
t_691 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_692 = t_690.f_8.clone();
t_693 = t_573.f_0.clone();
t_694 = k_std_map_insert_484331b6_u(t_691, t_692, t_693, x_687);
t_695 = Tstrata_types_TenantSchema { f_8: t_694, ..t_690 };
t_696 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_697 = v_577.f_1.clone();
t_698 = t_573.f_0.clone();
t_699 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_698)) };
t_700 = k_std_set_insert_a9d5ad60_u(t_696, t_697, t_699);
t_701 = Tstd_Tuple2_4e5103a2 { f_0: t_695, f_1: t_700 };
r_705 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_701)) };
} else {
t_702 = v_577.f_0.clone();
t_703 = v_577.f_1.clone();
t_704 = Tstd_Tuple2_4e5103a2 { f_0: t_702, f_1: t_703 };
r_705 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_704)) };
}
r_712 = r_705;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
v_706 = __f0.clone();
t_707 = t_573.f_0.clone();
t_708 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_707)) };
t_709 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_708);
t_710 = __nm_cat(&*(t_709), &*(Arc::<str>::from(": ")));
t_711 = __nm_cat(&*(t_710), &*(v_706));
r_712 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_711)) };
}
_ => {
__nm_trap();
}
}
}
r_719 = r_712;
}
__nm_Tstrata_types_Result_358e0e88::C1(__f0) => {
v_713 = __f0.clone();
t_714 = t_573.f_0.clone();
t_715 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_714)) };
t_716 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_715);
t_717 = __nm_cat(&*(t_716), &*(Arc::<str>::from(": ")));
t_718 = __nm_cat(&*(t_717), &*(v_713));
r_719 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_718)) };
}
_ => {
__nm_trap();
}
}
}
r_726 = r_719;
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
v_720 = __f0.clone();
t_721 = t_573.f_0.clone();
t_722 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_721)) };
t_723 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_722);
t_724 = __nm_cat(&*(t_723), &*(Arc::<str>::from(": ")));
t_725 = __nm_cat(&*(t_724), &*(v_720));
r_726 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_725)) };
}
_ => {
__nm_trap();
}
}
}
r_733 = r_726;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_727 = __f0.clone();
t_728 = t_573.f_0.clone();
t_729 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_728)) };
t_730 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_729);
t_731 = __nm_cat(&*(t_730), &*(Arc::<str>::from(": ")));
t_732 = __nm_cat(&*(t_731), &*(v_727));
r_733 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_732)) };
}
_ => {
__nm_trap();
}
}
}
r_735 = r_733;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_734 = __f0.clone();
r_735 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_734)) };
}
_ => {
__nm_trap();
}
}
}
t_572 = r_735;
t_574 = (t_574).wrapping_add(1u64);
}
t_736 = t_572;
t_738 = 0u64;
t_739 = (t_8.len() as u64);
'l_L_740: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_738) >= (t_739)) as u8)) != 0 {
break 'l_L_740;
} else {
}
t_737 = t_8[__nm_ix(t_738)].clone();
{ let __nm_s = t_736;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_741 = __f0.clone();
t_742 = t_737.f_3.clone();
t_743 = k_std_map_entries_c42aab45(t_742);
t_744 = k_std_map_empty_2f84ad61();
t_745 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C0(t_744)) };
t_746 = t_745;
t_748 = 0u64;
t_749 = (t_743.len() as u64);
'l_L_750: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_748) >= (t_749)) as u8)) != 0 {
break 'l_L_750;
} else {
}
t_747 = t_743[__nm_ix(t_748)].clone();
{ let __nm_s = t_746;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
v_751 = __f0.clone();
t_752 = t_747.f_1.clone();
t_753 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_754 = a1.f_8.clone();
t_755 = t_752.f_0.clone();
t_756 = k_std_map_get_44a7418e_u(t_753, t_754, t_755);
{ let __nm_s = t_756;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
t_757 = t_747.f_1.clone();
r_778 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_757)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_758 = __f0.clone();
t_759 = v_758.f_1.clone();
t_760 = t_752.f_2.clone();
t_761 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_6.clone(), t_759, t_760);
{ let __nm_s = t_761;
match &*__nm_s.v {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_762 = __f0.clone();
t_763 = v_758.f_1.clone();
t_764 = t_752.f_3.clone();
t_765 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_6.clone(), t_763, t_764);
{ let __nm_s = t_765;
match &*__nm_s.v {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_766 = __f0.clone();
t_767 = t_752.f_0.clone();
t_768 = t_752.f_1.clone();
t_769 = t_752.f_4.clone();
t_770 = t_752.f_5.clone();
t_771 = t_752.f_6.clone();
t_772 = t_752.f_7.clone();
t_773 = Tstrata_types_ViewSection { f_0: t_767, f_1: t_768, f_2: v_762, f_3: v_766, f_4: t_769, f_5: t_770, f_6: t_771, f_7: t_772 };
r_775 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_773)) };
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_774 = __f0.clone();
r_775 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_774)) };
}
_ => {
__nm_trap();
}
}
}
r_777 = r_775;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_776 = __f0.clone();
r_777 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_776)) };
}
_ => {
__nm_trap();
}
}
}
r_778 = r_777;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_778;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ef75d7ff::C0(__f0) => {
v_779 = __f0.clone();
t_780 = v_779.f_1.clone();
t_781 = k_std_map_entries_1d1ceaac(t_780);
t_782 = v_779.f_1.clone();
t_783 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(t_782)) };
t_784 = t_783;
t_786 = 0u64;
t_787 = (t_781.len() as u64);
'l_L_788: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_786) >= (t_787)) as u8)) != 0 {
break 'l_L_788;
} else {
}
t_785 = t_781[__nm_ix(t_786)].clone();
{ let __nm_s = t_784;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
v_789 = __f0.clone();
t_790 = t_785.f_1.clone();
{ let __nm_s = t_790;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_791 = __f0.clone();
r_819 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_789)) };
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_792 = __f0.clone();
r_819 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_789)) };
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_793 = __f0.clone();
r_819 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_789)) };
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_794 = __f0.clone();
v_795 = __f1.clone();
t_796 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_797 = t_737.f_3.clone();
t_798 = k_std_map_get_ab55f9eb_u(t_796, t_797, v_794.clone());
{ let __nm_s = t_798;
match &*__nm_s.v {
__nm_Tstd_Option_52fe7aae::C0 => {
r_807 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_52fe7aae::C1(__f0) => {
v_799 = __f0.clone();
t_800 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_801 = a1.f_8.clone();
t_802 = v_799.f_0.clone();
t_803 = k_std_map_get_44a7418e_u(t_800, t_801, t_802);
{ let __nm_s = t_803;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_806 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_804 = __f0.clone();
t_805 = v_804.f_1.clone();
r_806 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_805)) };
}
_ => {
__nm_trap();
}
}
}
r_807 = r_806;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_807;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_817 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_789)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_808 = __f0.clone();
t_809 = k_strata_kernel_rewrite_Sub_text_a353f413_u(x_6.clone(), v_808, v_795);
{ let __nm_s = t_809;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_810 = __f0.clone();
t_811 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_812 = t_785.f_0.clone();
t_813 = Tstrata_types_ArgSource { v: Arc::new(__nm_Tstrata_types_ArgSource::C3(v_794, v_810)) };
t_814 = k_std_map_insert_7d730fc7_u(t_811, v_789, t_812, t_813);
r_816 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(t_814)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_815 = __f0.clone();
r_816 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_815)) };
}
_ => {
__nm_trap();
}
}
}
r_817 = r_816;
}
_ => {
__nm_trap();
}
}
}
r_819 = r_817;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_818 = __f0.clone();
r_819 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_789)) };
}
__nm_Tstrata_types_ArgSource::C5 => {
r_819 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_789)) };
}
_ => {
__nm_trap();
}
}
}
r_821 = r_819;
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
v_820 = __f0.clone();
r_821 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_820)) };
}
_ => {
__nm_trap();
}
}
}
t_784 = r_821;
t_786 = (t_786).wrapping_add(1u64);
}
{ let __nm_s = t_784;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
v_822 = __f0.clone();
t_823 = v_779.f_0.clone();
t_824 = v_779.f_2.clone();
t_825 = v_779.f_3.clone();
t_826 = v_779.f_4.clone();
t_827 = v_779.f_5.clone();
t_828 = v_779.f_6.clone();
t_829 = v_779.f_7.clone();
t_830 = Tstrata_types_ViewSection { f_0: t_823, f_1: v_822, f_2: t_824, f_3: t_825, f_4: t_826, f_5: t_827, f_6: t_828, f_7: t_829 };
r_832 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_830)) };
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
v_831 = __f0.clone();
r_832 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_831)) };
}
_ => {
__nm_trap();
}
}
}
r_834 = r_832;
}
__nm_Tstrata_types_Result_ef75d7ff::C1(__f0) => {
v_833 = __f0.clone();
r_834 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_833)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_834;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ef75d7ff::C0(__f0) => {
v_835 = __f0.clone();
t_836 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_837 = t_747.f_0.clone();
t_838 = k_std_map_insert_0e6b8331_u(t_836, v_751, t_837, v_835);
r_840 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C0(t_838)) };
}
__nm_Tstrata_types_Result_ef75d7ff::C1(__f0) => {
v_839 = __f0.clone();
r_840 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(v_839)) };
}
_ => {
__nm_trap();
}
}
}
r_842 = r_840;
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
v_841 = __f0.clone();
r_842 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(v_841)) };
}
_ => {
__nm_trap();
}
}
}
t_746 = r_842;
t_748 = (t_748).wrapping_add(1u64);
}
{ let __nm_s = t_746;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
v_843 = __f0.clone();
t_844 = t_737.f_0.clone();
t_845 = t_737.f_1.clone();
t_846 = t_737.f_2.clone();
t_847 = Tstrata_types_ViewDef { f_0: t_844, f_1: t_845, f_2: t_846, f_3: v_843 };
r_849 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C0(t_847)) };
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
v_848 = __f0.clone();
r_849 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_848)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_849;
match &*__nm_s.v {
__nm_Tstrata_types_Result_cc5ebdc6::C0(__f0) => {
v_850 = __f0.clone();
t_851 = k_strata_types_ViewDef_eq_a25380da_u(v_850.clone(), t_737.clone());
t_852 = ((t_851) ^ (1u8));
if (t_852) != 0 {
t_853 = v_741.f_0.clone();
t_854 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_855 = t_853.f_9.clone();
t_856 = t_737.f_0.clone();
t_857 = k_std_map_insert_7a2e7165_u(t_854, t_855, t_856, v_850);
t_858 = Tstrata_types_TenantSchema { f_9: t_857, ..t_853 };
t_859 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_860 = v_741.f_1.clone();
t_861 = t_737.f_0.clone();
t_862 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(t_861)) };
t_863 = k_std_set_insert_a9d5ad60_u(t_859, t_860, t_862);
t_864 = Tstd_Tuple2_4e5103a2 { f_0: t_858, f_1: t_863 };
r_868 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_864)) };
} else {
t_865 = v_741.f_0.clone();
t_866 = v_741.f_1.clone();
t_867 = Tstd_Tuple2_4e5103a2 { f_0: t_865, f_1: t_866 };
r_868 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_867)) };
}
r_875 = r_868;
}
__nm_Tstrata_types_Result_cc5ebdc6::C1(__f0) => {
v_869 = __f0.clone();
t_870 = t_737.f_0.clone();
t_871 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(t_870)) };
t_872 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_871);
t_873 = __nm_cat(&*(t_872), &*(Arc::<str>::from(": ")));
t_874 = __nm_cat(&*(t_873), &*(v_869));
r_875 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_874)) };
}
_ => {
__nm_trap();
}
}
}
r_877 = r_875;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_876 = __f0.clone();
r_877 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_876)) };
}
_ => {
__nm_trap();
}
}
}
t_736 = r_877;
t_738 = (t_738).wrapping_add(1u64);
}
x_878 = t_736;
t_879 = a1.f_10.clone();
{ let __nm_s = t_879;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_941 = x_878;
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_880 = __f0.clone();
t_881 = k_std_map_values_bef05adb(v_880);
t_882 = x_878;
t_884 = 0u64;
t_885 = (t_881.len() as u64);
'l_L_886: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_884) >= (t_885)) as u8)) != 0 {
break 'l_L_886;
} else {
}
t_883 = t_881[__nm_ix(t_884)].clone();
{ let __nm_s = t_882;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_887 = __f0.clone();
t_888 = t_883.f_1.clone();
{ let __nm_s = t_888;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_889 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_889)) };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_890 = __f0.clone();
v_891 = __f1.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_890)) };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_892 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_892)) };
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_893 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_894 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_895 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_896 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_897 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_898 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_899 = __f0.clone();
r_900 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
_ => {
__nm_trap();
}
}
}
t_901 = t_883.f_2.clone();
t_902 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_6.clone(), r_900, t_901);
{ let __nm_s = t_902;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_903 = __f0.clone();
t_904 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_905 = t_883.f_2.clone();
t_906 = k_std_Option_eq_bcc6a724_u(t_904, v_903.clone(), t_905);
t_907 = ((t_906) ^ (1u8));
if (t_907) != 0 {
t_908 = v_887.f_0.clone();
t_909 = t_908.f_10.clone();
{ let __nm_s = t_909;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_920 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) };
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_910 = __f0.clone();
x_911 = v_910;
t_912 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_913 = t_883.f_0.clone();
t_914 = k_std_map_get_09e8d271_u(t_912, x_911.clone(), t_913);
{ let __nm_s = t_914;
match &*__nm_s.v {
__nm_Tstd_Option_39bada3f::C0 => {
r_919 = x_911;
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
v_915 = __f0.clone();
t_916 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_917 = t_883.f_0.clone();
t_918 = Tstrata_types_TriggerDef { f_2: v_903, ..v_915 };
r_919 = k_std_map_insert_c0c5a642_u(t_916, x_911, t_917, t_918);
}
_ => {
__nm_trap();
}
}
}
r_920 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C1(r_919)) };
}
_ => {
__nm_trap();
}
}
}
t_921 = Tstrata_types_TenantSchema { f_10: r_920, ..t_908 };
t_922 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_923 = v_887.f_1.clone();
t_924 = t_883.f_0.clone();
t_925 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(t_924)) };
t_926 = k_std_set_insert_a9d5ad60_u(t_922, t_923, t_925);
t_927 = Tstd_Tuple2_4e5103a2 { f_0: t_921, f_1: t_926 };
r_931 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_927)) };
} else {
t_928 = v_887.f_0.clone();
t_929 = v_887.f_1.clone();
t_930 = Tstd_Tuple2_4e5103a2 { f_0: t_928, f_1: t_929 };
r_931 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_930)) };
}
r_938 = r_931;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_932 = __f0.clone();
t_933 = t_883.f_0.clone();
t_934 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(t_933)) };
t_935 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_934);
t_936 = __nm_cat(&*(t_935), &*(Arc::<str>::from(": ")));
t_937 = __nm_cat(&*(t_936), &*(v_932));
r_938 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_937)) };
}
_ => {
__nm_trap();
}
}
}
r_940 = r_938;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_939 = __f0.clone();
r_940 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_939)) };
}
_ => {
__nm_trap();
}
}
}
t_882 = r_940;
t_884 = (t_884).wrapping_add(1u64);
}
r_941 = t_882;
}
_ => {
__nm_trap();
}
}
}
x_942 = r_941;
t_943 = a1.f_11.clone();
{ let __nm_s = t_943;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_1128 = x_942;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_944 = __f0.clone();
t_945 = k_std_map_values_e7ba4442(v_944);
t_946 = x_942;
t_948 = 0u64;
t_949 = (t_945.len() as u64);
'l_L_950: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_948) >= (t_949)) as u8)) != 0 {
break 'l_L_950;
} else {
}
t_947 = t_945[__nm_ix(t_948)].clone();
{ let __nm_s = t_946;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_951 = __f0.clone();
t_952 = t_947.f_0.clone();
t_953 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_952);
t_954 = t_947.f_3.clone();
t_955 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_6.clone(), t_953, t_954);
{ let __nm_s = t_955;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_956 = __f0.clone();
t_957 = t_947.f_5.clone();
t_958 = k_std_map_entries_34121954(t_957);
t_959 = t_947.f_5.clone();
t_960 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C0(t_959)) };
t_961 = t_960;
t_963 = 0u64;
t_964 = (t_958.len() as u64);
'l_L_965: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_963) >= (t_964)) as u8)) != 0 {
break 'l_L_965;
} else {
}
t_962 = t_958[__nm_ix(t_963)].clone();
{ let __nm_s = t_961;
match &*__nm_s.v {
__nm_Tstrata_types_Result_db3949fc::C0(__f0) => {
v_966 = __f0.clone();
t_967 = t_962.f_1.clone();
t_968 = t_967.f_0.clone();
{ let __nm_s = t_968;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_969 = __f0.clone();
v_970 = __f1.clone();
t_971 = t_947.f_0.clone();
t_972 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_971);
t_973 = k_strata_kernel_rewrite_Sub_keys_e509b134_u(x_6.clone(), v_969.clone(), t_972, v_970);
{ let __nm_s = t_973;
match &*__nm_s.v {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
v_974 = __f0.clone();
t_975 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C0(v_969, v_974)) };
r_977 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_975)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
v_976 = __f0.clone();
r_977 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_976)) };
}
_ => {
__nm_trap();
}
}
}
r_1068 = r_977;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_978 = __f0.clone();
v_979 = __f1.clone();
v_980 = __f2.clone();
t_981 = t_947.f_0.clone();
t_982 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_981);
t_983 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_6.clone(), t_982, v_979);
{ let __nm_s = t_983;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_984 = __f0.clone();
t_985 = t_947.f_0.clone();
t_986 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_985);
t_987 = k_strata_kernel_rewrite_Sub_keys_e509b134_u(x_6.clone(), v_978.clone(), t_986, v_980);
{ let __nm_s = t_987;
match &*__nm_s.v {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
v_988 = __f0.clone();
t_989 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C1(v_978, v_984, v_988)) };
r_991 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_989)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
v_990 = __f0.clone();
r_991 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_990)) };
}
_ => {
__nm_trap();
}
}
}
r_993 = r_991;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_992 = __f0.clone();
r_993 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_992)) };
}
_ => {
__nm_trap();
}
}
}
r_1068 = r_993;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_994 = __f0.clone();
v_995 = __f1.clone();
t_996 = t_947.f_0.clone();
t_997 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_996);
t_998 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_6.clone(), t_997, v_995);
{ let __nm_s = t_998;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_999 = __f0.clone();
t_1000 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C2(v_994, v_999)) };
r_1002 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1000)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_1001 = __f0.clone();
r_1002 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_1001)) };
}
_ => {
__nm_trap();
}
}
}
r_1068 = r_1002;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_1003 = __f0.clone();
v_1004 = __f1.clone();
v_1005 = __f2.clone();
v_1006 = __f3.clone();
t_1007 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1007)) };
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_1008 = __f0.clone();
v_1009 = __f1.clone();
v_1010 = __f2.clone();
v_1011 = __f3.clone();
v_1012 = __f4.clone();
t_1013 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1013)) };
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_1014 = __f0.clone();
v_1015 = __f1.clone();
v_1016 = __f2.clone();
v_1017 = __f3.clone();
t_1018 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1018)) };
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_1019 = __f0.clone();
v_1020 = __f1.clone();
v_1021 = __f2.clone();
v_1022 = __f3.clone();
v_1023 = __f4.clone();
v_1024 = __f5.clone();
v_1025 = __f6.clone();
t_1026 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1026)) };
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_1027 = __f0.clone();
v_1028 = __f1.clone();
t_1029 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1029)) };
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_1030 = __f0.clone();
t_1031 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1031)) };
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_1032 = __f0.clone();
t_1033 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1033)) };
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_1034 = __f0.clone();
v_1035 = __f1.clone();
v_1036 = __f2.clone();
v_1037 = __f3.clone();
v_1038 = __f4.clone();
{ let __nm_s = v_1035;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_1039 = t_967.f_0.clone();
r_1054 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1039)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_1040 = __f0.clone();
t_1041 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_1040.clone())) };
t_1042 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_6.clone(), t_1041, v_1034);
{ let __nm_s = t_1042;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_1043 = __f0.clone();
t_1044 = t_947.f_0.clone();
t_1045 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_1044);
t_1046 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_6.clone(), t_1045, v_1036);
{ let __nm_s = t_1046;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_1047 = __f0.clone();
t_1048 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_1040)) };
t_1049 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C10(v_1043, t_1048, v_1047, v_1037, v_1038)) };
r_1051 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1049)) };
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_1050 = __f0.clone();
r_1051 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_1050)) };
}
_ => {
__nm_trap();
}
}
}
r_1053 = r_1051;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_1052 = __f0.clone();
r_1053 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_1052)) };
}
_ => {
__nm_trap();
}
}
}
r_1054 = r_1053;
}
_ => {
__nm_trap();
}
}
}
r_1068 = r_1054;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_1055 = __f0.clone();
v_1056 = __f1.clone();
v_1057 = __f2.clone();
t_1058 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1058)) };
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_1059 = __f0.clone();
v_1060 = __f1.clone();
v_1061 = __f2.clone();
v_1062 = __f3.clone();
t_1063 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1063)) };
}
__nm_Tstrata_types_AutomationStep::C13 => {
t_1064 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1064)) };
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_1065 = __f0.clone();
v_1066 = __f1.clone();
t_1067 = t_967.f_0.clone();
r_1068 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_1067)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1068;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11cfdfbe::C0(__f0) => {
v_1069 = __f0.clone();
t_1070 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_1071 = t_962.f_0.clone();
t_1072 = t_967.f_1.clone();
t_1073 = t_967.f_2.clone();
t_1074 = t_967.f_3.clone();
t_1075 = t_967.f_4.clone();
t_1076 = Tstrata_types_AutomationStepDef { f_0: v_1069, f_1: t_1072, f_2: t_1073, f_3: t_1074, f_4: t_1075 };
t_1077 = k_std_map_insert_98859d7c_u(t_1070, v_966, t_1071, t_1076);
r_1079 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C0(t_1077)) };
}
__nm_Tstrata_types_Result_11cfdfbe::C1(__f0) => {
v_1078 = __f0.clone();
r_1079 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(v_1078)) };
}
_ => {
__nm_trap();
}
}
}
r_1081 = r_1079;
}
__nm_Tstrata_types_Result_db3949fc::C1(__f0) => {
v_1080 = __f0.clone();
r_1081 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(v_1080)) };
}
_ => {
__nm_trap();
}
}
}
t_961 = r_1081;
t_963 = (t_963).wrapping_add(1u64);
}
{ let __nm_s = t_961;
match &*__nm_s.v {
__nm_Tstrata_types_Result_db3949fc::C0(__f0) => {
v_1082 = __f0.clone();
t_1083 = t_947.f_0.clone();
t_1084 = t_947.f_1.clone();
t_1085 = t_947.f_2.clone();
t_1086 = t_947.f_4.clone();
t_1087 = t_947.f_6.clone();
t_1088 = t_947.f_7.clone();
t_1089 = t_947.f_8.clone();
t_1090 = t_947.f_9.clone();
x_1091 = Tstrata_types_AutomationDef { f_0: t_1083, f_1: t_1084, f_2: t_1085, f_3: v_956, f_4: t_1086, f_5: v_1082, f_6: t_1087, f_7: t_1088, f_8: t_1089, f_9: t_1090 };
t_1092 = k_strata_types_AutomationDef_eq_f187706c_u(x_1091.clone(), t_947.clone());
t_1093 = ((t_1092) ^ (1u8));
if (t_1093) != 0 {
t_1094 = v_951.f_0.clone();
t_1095 = t_1094.f_11.clone();
{ let __nm_s = t_1095;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_1100 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_1096 = __f0.clone();
t_1097 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_1098 = t_947.f_0.clone();
t_1099 = k_std_map_insert_7e1520b1_u(t_1097, v_1096, t_1098, x_1091);
r_1100 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(t_1099)) };
}
_ => {
__nm_trap();
}
}
}
t_1101 = Tstrata_types_TenantSchema { f_11: r_1100, ..t_1094 };
t_1102 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_1103 = v_951.f_1.clone();
t_1104 = t_947.f_0.clone();
t_1105 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_1104)) };
t_1106 = k_std_set_insert_a9d5ad60_u(t_1102, t_1103, t_1105);
t_1107 = Tstd_Tuple2_4e5103a2 { f_0: t_1101, f_1: t_1106 };
r_1111 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_1107)) };
} else {
t_1108 = v_951.f_0.clone();
t_1109 = v_951.f_1.clone();
t_1110 = Tstd_Tuple2_4e5103a2 { f_0: t_1108, f_1: t_1109 };
r_1111 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_1110)) };
}
r_1118 = r_1111;
}
__nm_Tstrata_types_Result_db3949fc::C1(__f0) => {
v_1112 = __f0.clone();
t_1113 = t_947.f_0.clone();
t_1114 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_1113)) };
t_1115 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_1114);
t_1116 = __nm_cat(&*(t_1115), &*(Arc::<str>::from(": ")));
t_1117 = __nm_cat(&*(t_1116), &*(v_1112));
r_1118 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_1117)) };
}
_ => {
__nm_trap();
}
}
}
r_1125 = r_1118;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_1119 = __f0.clone();
t_1120 = t_947.f_0.clone();
t_1121 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_1120)) };
t_1122 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_1121);
t_1123 = __nm_cat(&*(t_1122), &*(Arc::<str>::from(": ")));
t_1124 = __nm_cat(&*(t_1123), &*(v_1119));
r_1125 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_1124)) };
}
_ => {
__nm_trap();
}
}
}
r_1127 = r_1125;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_1126 = __f0.clone();
r_1127 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_1126)) };
}
_ => {
__nm_trap();
}
}
}
t_946 = r_1127;
t_948 = (t_948).wrapping_add(1u64);
}
r_1128 = t_946;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1128;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_1129 = __f0.clone();
t_1130 = v_1129.f_1.clone();
t_1131 = k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u(a1, t_1130);
t_1132 = Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C0(t_1131)) };
t_1133 = v_1129.f_0.clone();
r_1136 = Tstd_Tuple2_5af82ece { f_0: t_1132, f_1: t_1133 };
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_1134 = __f0.clone();
t_1135 = Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C1(v_1134)) };
r_1136 = Tstd_Tuple2_5af82ece { f_0: t_1135, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_1139 = r_1136;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_1137 = __f0.clone();
t_1138 = Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C1(v_1137)) };
r_1139 = Tstd_Tuple2_5af82ece { f_0: t_1138, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_1140 = r_1139;
}
return r_1140;
}

pub fn k_strata_kernel_rules_Lookup_all_of_217610a1_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_ead41353 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_6: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_7: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_8: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_10: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(a1.clone())) };
t_2 = a0.f_1.clone();
t_3 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_5 = t_0.f_7.clone();
x_6 = k_std_map_get_c0f25c9a_u(t_4, t_5, a1);
{ let __nm_s = x_6;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_8 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_7 = __f0.clone();
r_8 = k_std_map_values_f3310c06(v_7);
}
_ => {
__nm_trap();
}
}
}
r_10 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(r_8)) };
} else {
t_9 = k_strata_kernel_rules_insufficient_f1fa08ec(x_1);
r_10 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_9)) };
}
return r_10;
}

pub fn k_strata_kernel_settings_overrides_of_40b54414_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingId) -> Arc<Vec<Tstrata_types_SettingOverride>> {
let mut t_0: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_1: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_SettingOverride) -> u8> = (Arc::new(|_p0: Tstrata_types_SettingOverride| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingOverride) -> u8>);
let mut t_6: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_SettingOverride>> = Arc::new(Vec::new());
let mut r_8: Arc<Vec<Tstrata_types_SettingOverride>> = Arc::new(Vec::new());
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_8 = Arc::new(Vec::<Tstrata_types_SettingOverride>::new());
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_1 = __f0.clone();
t_5 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_SettingOverride| -> u8 { k_strata_kernel_settings_overrides_of_40b54414_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingOverride) -> u8>) };
t_6 = v_1.f_0.clone();
t_7 = k_std_map_values_b3d83791(t_6);
r_8 = k_std_array_filter_2c63bb01_u(t_5, t_7);
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_settings_overrides_of_40b54414_u_l_2(mut cp_4: Tstrata_types_SettingId, mut a0: Tstrata_types_SettingOverride) -> u8 {
let mut t_3: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
t_3 = a0.f_0.clone();
return k_strata_types_SettingId_eq_2c123bba_u(t_3, cp_4);
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_types_Result_7e8a13cb {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_2: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_3: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_4: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_5: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut t_6: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut t_7: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut t_8: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut v_12: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_17: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_18: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_19: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_20: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_25: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_26: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_27: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_28: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_34: u8 = 0u8;
let mut t_35: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_37: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_38: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_39: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_40: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_45: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_46: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_47: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_48: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_51: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_53: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_54: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_55: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_56: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_59: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_61: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_62: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_63: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_64: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_65: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_67: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_68: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_69: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_70: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_71: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_72: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_73: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_74: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_75: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_76: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_77: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_78: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_79: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_80: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_81: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_82: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_83: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_84: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_85: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_86: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_87: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_89: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_90: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_91: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_92: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_93: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_94: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_95: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_96: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_97: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_98: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_99: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_100: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_101: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_102: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_103: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_104: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_105: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_106: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_107: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_108: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_109: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_110: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_111: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_112: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_113: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_114: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_115: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_116: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_117: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_118: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_119: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_120: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_121: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_122: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_124: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_125: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_126: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_127: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_128: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_129: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_130: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_131: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_132: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_133: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_134: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_135: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_136: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_137: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_138: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_139: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_140: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_141: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_142: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_143: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_144: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_145: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_146: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_147: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_148: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_149: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_150: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_151: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_153: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_154: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_155: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_156: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_157: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_158: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_159: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_160: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_161: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_162: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_163: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_164: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_165: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_166: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_167: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_168: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_169: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_170: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_171: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_172: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_173: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_174: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_175: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_176: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_177: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_178: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_179: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_180: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_181: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_182: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_183: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_184: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_185: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_186: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_187: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_188: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_189: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_190: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_191: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_192: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_193: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_194: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut x_195: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_196: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut x_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_199: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_200: Tstd_Option_8996bc76 = Tstd_Option_8996bc76::__nm_zero();
let mut t_201: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_202: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_203: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_204: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_205: Arc<str> = Arc::<str>::from("");
let mut r_206: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_207: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_208: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_209: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_210: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_211: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_212: u8 = 0u8;
let mut t_213: u8 = 0u8;
let mut t_214: Big = Big::default();
let mut t_215: Arc<Vec<Tstrata_types_SettingOverride>> = Arc::new(Vec::new());
let mut t_216: Big = Big::default();
let mut t_217: u8 = 0u8;
let mut t_218: u8 = 0u8;
let mut v_219: Arc<str> = Arc::<str>::from("");
let mut t_220: u8 = 0u8;
let mut t_221: u8 = 0u8;
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Arc<str> = Arc::<str>::from("");
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut r_229: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_230: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_231: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_232: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_233: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_234: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_235: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_236: u64 = 0u64;
let mut r_237: u64 = 0u64;
let mut x_238: u64 = 0u64;
let mut t_239: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_240: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut x_241: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_242: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_243: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_244: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut x_247: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_248: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_249: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_250: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_251: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_252: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_253: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_254: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_255: Arc<str> = Arc::<str>::from("");
let mut r_256: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut v_257: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_258: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_259: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_260: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_261: u64 = 0u64;
let mut r_262: u64 = 0u64;
let mut x_263: u64 = 0u64;
let mut t_264: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_265: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut x_266: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_267: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_268: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_269: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut x_272: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_273: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_274: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_275: u8 = 0u8;
let mut t_276: Arc<Vec<Tstrata_types_SettingOverride>> = Arc::new(Vec::new());
let mut t_277: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_278: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_279: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_280: u64 = 0u64;
let mut t_281: u64 = 0u64;
let mut t_283: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_284: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_287: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_288: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_289: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_290: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_291: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_292: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_293: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_294: u8 = 0u8;
let mut t_295: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_296: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut r_297: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_298: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_299: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_300: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_301: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_302: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_303: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_304: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_305: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_306: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_307: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_308: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_309: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_310: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_311: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_312: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_313: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_314: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_315: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_316: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_317: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_318: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_319: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_320: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_321: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_322: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_323: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_324: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_325: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_326: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_327: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_328: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_329: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_330: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_331: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_332: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_333: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_334: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_335: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_336: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_337: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_338: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_339: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_340: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_341: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_342: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_343: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_344: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_345: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_346: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_347: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_348: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_349: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_350: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_351: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_352: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_353: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_354: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_355: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_356: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_357: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_358: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_359: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_360: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_361: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_362: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_363: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_364: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_365: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_366: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_367: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_368: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_369: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_370: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_371: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_372: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_373: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_374: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_375: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_376: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_377: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_378: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_379: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_380: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_381: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_382: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_383: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_384: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_385: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_386: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_387: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_388: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_389: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_390: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_391: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_392: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_393: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_394: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_395: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_396: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_397: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_398: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_399: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_400: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_401: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_402: u8 = 0u8;
let mut t_403: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_404: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_405: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_406: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_407: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_408: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_409: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_410: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_411: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_412: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_413: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_414: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_415: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_416: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_417: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_418: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_419: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_420: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_421: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_422: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_423: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_424: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_425: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_426: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_427: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_428: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_429: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_430: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_431: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_432: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_433: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_434: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_435: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_436: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_437: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_438: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_439: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_440: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_441: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_442: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_443: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_444: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_445: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_446: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_447: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_448: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_449: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_450: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_451: Arc<str> = Arc::<str>::from("");
let mut t_452: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_453: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_454: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_455: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_456: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_457: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_458: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_459: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_460: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_461: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_462: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_463: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_464: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_465: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_466: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_467: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_468: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_469: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_470: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_471: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_472: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_473: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_474: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_475: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_476: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_477: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_478: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_479: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_480: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_481: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_482: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_483: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_484: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_485: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_486: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_487: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_488: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_489: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_490: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_491: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_492: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_493: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_494: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_495: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_496: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_497: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_498: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_499: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_500: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_501: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_502: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_503: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_504: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_505: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_506: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_507: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_508: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_509: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_510: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_511: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_512: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_513: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_514: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_515: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_516: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_517: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_518: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_519: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_520: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_521: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_522: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_523: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_524: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_525: Arc<str> = Arc::<str>::from("");
let mut v_526: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_527: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_528: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_529: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_530: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_531: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_532: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_533: Arc<str> = Arc::<str>::from("");
let mut t_534: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_535: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_536: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_537: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_538: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_539: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_540: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_541: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_542: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_543: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_544: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_545: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_546: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_547: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_548: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_549: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_550: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_551: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_552: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_553: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_554: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_555: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_556: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_557: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_558: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_559: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_560: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_561: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_562: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_563: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_564: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_565: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_566: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_567: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut r_568: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut v_569: Arc<str> = Arc::<str>::from("");
let mut r_570: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut v_571: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut t_572: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_573: Arc<Vec<Tstd_Tuple2_b1f478a3>> = Arc::new(Vec::new());
let mut t_574: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_575: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_576: Tstd_Tuple2_b1f478a3 = Tstd_Tuple2_b1f478a3::__nm_zero();
let mut t_577: u64 = 0u64;
let mut t_578: u64 = 0u64;
let mut t_580: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_581: u64 = 0u64;
let mut t_582: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_583: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_584: Tstrata_kernel_settings_SchemaEffects = Tstrata_kernel_settings_SchemaEffects::__nm_zero();
let mut v_585: Arc<str> = Arc::<str>::from("");
let mut r_586: Tstrata_types_Result_7e8a13cb = Tstrata_types_Result_7e8a13cb::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_1 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_2 = k_std_map_empty_42b325fd();
t_3 = k_std_map_empty_7e58eb1a();
t_4 = k_std_set_empty_fb4c069a();
t_5 = Tstd_Tuple5_e5fdf935 { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
t_6 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_5)) };
t_7 = t_6;
t_9 = 0u64;
t_10 = (a1.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.settings.schema_change_effects");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a1[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fc0e846d::C0(__f0) => {
v_12 = __f0.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
t_15 = v_12.f_0.clone();
t_16 = v_12.f_1.clone();
t_17 = v_12.f_2.clone();
t_18 = v_12.f_3.clone();
t_19 = v_12.f_4.clone();
t_20 = Tstd_Tuple5_e5fdf935 { f_0: t_15, f_1: t_16, f_2: t_17, f_3: t_18, f_4: t_19 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_20)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
t_23 = v_12.f_0.clone();
t_24 = v_12.f_1.clone();
t_25 = v_12.f_2.clone();
t_26 = v_12.f_3.clone();
t_27 = v_12.f_4.clone();
t_28 = Tstd_Tuple5_e5fdf935 { f_0: t_23, f_1: t_24, f_2: t_25, f_3: t_26, f_4: t_27 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_28)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
v_32 = __f3.clone();
v_33 = __f4.clone();
v_34 = __f5.clone();
t_35 = v_12.f_0.clone();
t_36 = v_12.f_1.clone();
t_37 = v_12.f_2.clone();
t_38 = v_12.f_3.clone();
t_39 = v_12.f_4.clone();
t_40 = Tstd_Tuple5_e5fdf935 { f_0: t_35, f_1: t_36, f_2: t_37, f_3: t_38, f_4: t_39 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_40)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
t_43 = v_12.f_0.clone();
t_44 = v_12.f_1.clone();
t_45 = v_12.f_2.clone();
t_46 = v_12.f_3.clone();
t_47 = v_12.f_4.clone();
t_48 = Tstd_Tuple5_e5fdf935 { f_0: t_43, f_1: t_44, f_2: t_45, f_3: t_46, f_4: t_47 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_48)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
t_51 = v_12.f_0.clone();
t_52 = v_12.f_1.clone();
t_53 = v_12.f_2.clone();
t_54 = v_12.f_3.clone();
t_55 = v_12.f_4.clone();
t_56 = Tstd_Tuple5_e5fdf935 { f_0: t_51, f_1: t_52, f_2: t_53, f_3: t_54, f_4: t_55 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_56)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
t_59 = v_12.f_0.clone();
t_60 = v_12.f_1.clone();
t_61 = v_12.f_2.clone();
t_62 = v_12.f_3.clone();
t_63 = v_12.f_4.clone();
t_64 = Tstd_Tuple5_e5fdf935 { f_0: t_59, f_1: t_60, f_2: t_61, f_3: t_62, f_4: t_63 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_64)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_65 = __f0.clone();
t_66 = v_12.f_0.clone();
t_67 = v_12.f_1.clone();
t_68 = v_12.f_2.clone();
t_69 = v_12.f_3.clone();
t_70 = v_12.f_4.clone();
t_71 = Tstd_Tuple5_e5fdf935 { f_0: t_66, f_1: t_67, f_2: t_68, f_3: t_69, f_4: t_70 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_71)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
t_74 = v_12.f_0.clone();
t_75 = v_12.f_1.clone();
t_76 = v_12.f_2.clone();
t_77 = v_12.f_3.clone();
t_78 = v_12.f_4.clone();
t_79 = Tstd_Tuple5_e5fdf935 { f_0: t_74, f_1: t_75, f_2: t_76, f_3: t_77, f_4: t_78 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_79)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_80 = __f0.clone();
t_81 = v_12.f_0.clone();
t_82 = v_12.f_1.clone();
t_83 = v_12.f_2.clone();
t_84 = v_12.f_3.clone();
t_85 = v_12.f_4.clone();
t_86 = Tstd_Tuple5_e5fdf935 { f_0: t_81, f_1: t_82, f_2: t_83, f_3: t_84, f_4: t_85 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_86)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_87 = __f0.clone();
t_88 = v_12.f_0.clone();
t_89 = v_12.f_1.clone();
t_90 = v_12.f_2.clone();
t_91 = v_12.f_3.clone();
t_92 = v_12.f_4.clone();
t_93 = Tstd_Tuple5_e5fdf935 { f_0: t_88, f_1: t_89, f_2: t_90, f_3: t_91, f_4: t_92 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_93)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_94 = __f0.clone();
t_95 = v_12.f_0.clone();
t_96 = v_12.f_1.clone();
t_97 = v_12.f_2.clone();
t_98 = v_12.f_3.clone();
t_99 = v_12.f_4.clone();
t_100 = Tstd_Tuple5_e5fdf935 { f_0: t_95, f_1: t_96, f_2: t_97, f_3: t_98, f_4: t_99 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_100)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_101 = __f0.clone();
t_102 = v_12.f_0.clone();
t_103 = v_12.f_1.clone();
t_104 = v_12.f_2.clone();
t_105 = v_12.f_3.clone();
t_106 = v_12.f_4.clone();
t_107 = Tstd_Tuple5_e5fdf935 { f_0: t_102, f_1: t_103, f_2: t_104, f_3: t_105, f_4: t_106 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_107)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_108 = __f0.clone();
t_109 = v_12.f_0.clone();
t_110 = v_12.f_1.clone();
t_111 = v_12.f_2.clone();
t_112 = v_12.f_3.clone();
t_113 = v_12.f_4.clone();
t_114 = Tstd_Tuple5_e5fdf935 { f_0: t_109, f_1: t_110, f_2: t_111, f_3: t_112, f_4: t_113 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_114)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_115 = __f0.clone();
t_116 = v_12.f_0.clone();
t_117 = v_12.f_1.clone();
t_118 = v_12.f_2.clone();
t_119 = v_12.f_3.clone();
t_120 = v_12.f_4.clone();
t_121 = Tstd_Tuple5_e5fdf935 { f_0: t_116, f_1: t_117, f_2: t_118, f_3: t_119, f_4: t_120 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_121)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_122 = __f0.clone();
t_123 = v_12.f_0.clone();
t_124 = v_12.f_1.clone();
t_125 = v_12.f_2.clone();
t_126 = v_12.f_3.clone();
t_127 = v_12.f_4.clone();
t_128 = Tstd_Tuple5_e5fdf935 { f_0: t_123, f_1: t_124, f_2: t_125, f_3: t_126, f_4: t_127 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_128)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_129 = __f0.clone();
t_130 = v_12.f_0.clone();
t_131 = v_12.f_1.clone();
t_132 = v_12.f_2.clone();
t_133 = v_12.f_3.clone();
t_134 = v_12.f_4.clone();
t_135 = Tstd_Tuple5_e5fdf935 { f_0: t_130, f_1: t_131, f_2: t_132, f_3: t_133, f_4: t_134 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_135)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_136 = __f0.clone();
t_137 = v_12.f_0.clone();
t_138 = v_12.f_1.clone();
t_139 = v_12.f_2.clone();
t_140 = v_12.f_3.clone();
t_141 = v_12.f_4.clone();
t_142 = Tstd_Tuple5_e5fdf935 { f_0: t_137, f_1: t_138, f_2: t_139, f_3: t_140, f_4: t_141 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_142)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_143 = __f0.clone();
t_144 = v_12.f_0.clone();
t_145 = v_12.f_1.clone();
t_146 = v_12.f_2.clone();
t_147 = v_12.f_3.clone();
t_148 = v_12.f_4.clone();
t_149 = Tstd_Tuple5_e5fdf935 { f_0: t_144, f_1: t_145, f_2: t_146, f_3: t_147, f_4: t_148 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_149)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_150 = __f0.clone();
t_151 = v_12.f_0.clone();
t_152 = v_12.f_1.clone();
t_153 = v_12.f_2.clone();
t_154 = v_12.f_3.clone();
t_155 = v_12.f_4.clone();
t_156 = Tstd_Tuple5_e5fdf935 { f_0: t_151, f_1: t_152, f_2: t_153, f_3: t_154, f_4: t_155 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_156)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_157 = __f0.clone();
t_158 = v_12.f_0.clone();
t_159 = v_12.f_1.clone();
t_160 = v_12.f_2.clone();
t_161 = v_12.f_3.clone();
t_162 = v_12.f_4.clone();
t_163 = Tstd_Tuple5_e5fdf935 { f_0: t_158, f_1: t_159, f_2: t_160, f_3: t_161, f_4: t_162 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_163)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_164 = __f0.clone();
t_165 = v_12.f_0.clone();
t_166 = v_12.f_1.clone();
t_167 = v_12.f_2.clone();
t_168 = v_12.f_3.clone();
t_169 = v_12.f_4.clone();
t_170 = Tstd_Tuple5_e5fdf935 { f_0: t_165, f_1: t_166, f_2: t_167, f_3: t_168, f_4: t_169 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_170)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_171 = __f0.clone();
t_172 = v_12.f_0.clone();
t_173 = v_12.f_1.clone();
t_174 = v_12.f_2.clone();
t_175 = v_12.f_3.clone();
t_176 = v_12.f_4.clone();
t_177 = Tstd_Tuple5_e5fdf935 { f_0: t_172, f_1: t_173, f_2: t_174, f_3: t_175, f_4: t_176 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_177)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_178 = __f0.clone();
v_179 = __f1.clone();
t_180 = v_12.f_0.clone();
t_181 = v_12.f_1.clone();
t_182 = v_12.f_2.clone();
t_183 = v_12.f_3.clone();
t_184 = v_12.f_4.clone();
t_185 = Tstd_Tuple5_e5fdf935 { f_0: t_180, f_1: t_181, f_2: t_182, f_3: t_183, f_4: t_184 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_185)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_186 = __f0.clone();
v_187 = __f1.clone();
t_188 = v_12.f_0.clone();
t_189 = v_12.f_1.clone();
t_190 = v_12.f_2.clone();
t_191 = v_12.f_3.clone();
t_192 = v_12.f_4.clone();
t_193 = Tstd_Tuple5_e5fdf935 { f_0: t_188, f_1: t_189, f_2: t_190, f_3: t_191, f_4: t_192 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_193)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_194 = __f0.clone();
x_195 = v_194.f_0.clone();
t_196 = v_194.f_2.clone();
x_197 = t_196.f_0.clone();
t_198 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_199 = v_12.f_3.clone();
t_200 = k_std_map_get_2cc4e412_u(t_198, t_199, x_195.clone());
{ let __nm_s = t_200;
match &*__nm_s.v {
__nm_Tstd_Option_8996bc76::C0 => {
t_201 = a0.f_5.clone();
t_202 = k_strata_kernel_settings_definition_4873b07d_u(t_201, x_195.clone());
{ let __nm_s = t_202;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
r_206 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_203 = __f0.clone();
t_204 = v_203.f_2.clone();
t_205 = t_204.f_0.clone();
r_206 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_205)) };
}
_ => {
__nm_trap();
}
}
}
r_208 = r_206;
}
__nm_Tstd_Option_8996bc76::C1(__f0) => {
v_207 = __f0.clone();
r_208 = v_207;
}
_ => {
__nm_trap();
}
}
}
x_209 = r_208;
t_210 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_211 = v_12.f_4.clone();
t_212 = k_std_set_has_518234f8_u(t_210, t_211, x_195.clone());
t_213 = ((t_212) ^ (1u8));
t_214 = Big::S(0i64);
t_215 = k_strata_kernel_settings_overrides_of_40b54414_u(a0.clone(), x_195.clone());
t_216 = __nm_bofu((((t_215.len() as u64)) as u128));
t_217 = __nm_blt(t_214, t_216);
t_218 = ((t_213) & (t_217));
if (t_218) != 0 {
{ let __nm_s = x_209;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_230 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_219 = __f0.clone();
t_220 = __nm_seq(&*(v_219.clone()), &*(x_197.clone()));
t_221 = ((t_220) ^ (1u8));
if (t_221) != 0 {
t_222 = x_195.f_0.clone();
t_223 = __nm_cat(&*(x_197.clone()), &*(Arc::<str>::from(" while overrides of it exist (SET-004)")));
t_224 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_223));
t_225 = __nm_cat(&*(v_219), &*(t_224));
t_226 = __nm_cat(&*(Arc::<str>::from(": the type changes from ")), &*(t_225));
t_227 = __nm_cat(&*(t_222), &*(t_226));
t_228 = __nm_cat(&*(Arc::<str>::from("setting ")), &*(t_227));
r_229 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_228)) };
} else {
r_229 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_230 = r_229;
}
_ => {
__nm_trap();
}
}
}
r_231 = r_230;
} else {
r_231 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
x_232 = r_231;
{ let __nm_s = x_232;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_233 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_234 = v_12.f_2.clone();
t_235 = k_std_map_get_9c42037d_u(t_233, t_234, x_195.clone());
{ let __nm_s = t_235;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_237 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0.clone(), x_195.clone());
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_236 = __f0.clone();
r_237 = v_236;
}
_ => {
__nm_trap();
}
}
}
x_238 = (r_237).wrapping_add(1u64);
t_239 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_240 = v_12.f_2.clone();
x_241 = k_std_map_insert_29616172_u(t_239, t_240, x_195.clone(), x_238);
t_242 = v_12.f_1.clone();
t_243 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_244 = a0.f_0.clone();
t_245 = t_244.f_0.clone();
t_246 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C7(x_195.clone(), t_243, t_245)) };
x_247 = { let mut __t = t_242; let __v = t_246; __nm_push("strata.kernel.settings.schema_change_effects", &mut __t, __v); __t };
t_248 = v_12.f_0.clone();
t_249 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_250 = v_12.f_3.clone();
t_251 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_197)) };
t_252 = k_std_map_insert_7ede08ac_u(t_249, t_250, x_195, t_251);
t_253 = v_12.f_4.clone();
t_254 = Tstd_Tuple5_e5fdf935 { f_0: t_248, f_1: x_247, f_2: x_241, f_3: t_252, f_4: t_253 };
r_256 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_254)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_255 = __f0.clone();
r_256 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C1(v_255)) };
}
_ => {
__nm_trap();
}
}
}
r_568 = r_256;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_257 = __f0.clone();
t_258 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_259 = v_12.f_2.clone();
t_260 = k_std_map_get_9c42037d_u(t_258, t_259, v_257.clone());
{ let __nm_s = t_260;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_262 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0.clone(), v_257.clone());
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_261 = __f0.clone();
r_262 = v_261;
}
_ => {
__nm_trap();
}
}
}
x_263 = (r_262).wrapping_add(1u64);
t_264 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_265 = v_12.f_2.clone();
x_266 = k_std_map_insert_29616172_u(t_264, t_265, v_257.clone(), x_263);
t_267 = v_12.f_1.clone();
t_268 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_269 = a0.f_0.clone();
t_270 = t_269.f_0.clone();
t_271 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C7(v_257.clone(), t_268, t_270)) };
x_272 = { let mut __t = t_267; let __v = t_271; __nm_push("strata.kernel.settings.schema_change_effects", &mut __t, __v); __t };
t_273 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_274 = v_12.f_4.clone();
t_275 = k_std_set_has_518234f8_u(t_273, t_274, v_257.clone());
if (t_275) != 0 {
r_287 = v_12.f_0.clone();
} else {
t_276 = k_strata_kernel_settings_overrides_of_40b54414_u(a0.clone(), v_257.clone());
t_277 = v_12.f_0.clone();
t_278 = t_277;
t_280 = 0u64;
t_281 = (t_276.len() as u64);
'l_L_282: loop {
__nm_tick("strata.kernel.settings.schema_change_effects");
if ((((t_280) >= (t_281)) as u8)) != 0 {
break 'l_L_282;
} else {
}
t_279 = t_276[__nm_ix(t_280)].clone();
t_283 = t_279.f_0.clone();
t_284 = t_279.f_1.clone();
t_285 = t_279.f_2.clone();
t_286 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C6(t_283, t_284, t_285)) };
{ let __v = t_286; __nm_push("strata.kernel.settings.schema_change_effects", &mut t_278, __v); }
t_280 = (t_280).wrapping_add(1u64);
}
r_287 = t_278;
}
t_288 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_289 = v_12.f_3.clone();
t_290 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_291 = k_std_map_insert_7ede08ac_u(t_288, t_289, v_257.clone(), t_290);
t_292 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_293 = v_12.f_4.clone();
t_294 = k_std_set_has_518234f8_u(t_292, t_293, v_257.clone());
if (t_294) != 0 {
r_297 = v_12.f_4.clone();
} else {
t_295 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_296 = v_12.f_4.clone();
r_297 = k_std_set_insert_b2ba1b2d_u(t_295, t_296, v_257);
}
t_298 = Tstd_Tuple5_e5fdf935 { f_0: r_287, f_1: x_272, f_2: x_266, f_3: t_291, f_4: r_297 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_298)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_299 = __f0.clone();
t_300 = v_12.f_0.clone();
t_301 = v_12.f_1.clone();
t_302 = v_12.f_2.clone();
t_303 = v_12.f_3.clone();
t_304 = v_12.f_4.clone();
t_305 = Tstd_Tuple5_e5fdf935 { f_0: t_300, f_1: t_301, f_2: t_302, f_3: t_303, f_4: t_304 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_305)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_306 = __f0.clone();
t_307 = v_12.f_0.clone();
t_308 = v_12.f_1.clone();
t_309 = v_12.f_2.clone();
t_310 = v_12.f_3.clone();
t_311 = v_12.f_4.clone();
t_312 = Tstd_Tuple5_e5fdf935 { f_0: t_307, f_1: t_308, f_2: t_309, f_3: t_310, f_4: t_311 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_312)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_313 = __f0.clone();
t_314 = v_12.f_0.clone();
t_315 = v_12.f_1.clone();
t_316 = v_12.f_2.clone();
t_317 = v_12.f_3.clone();
t_318 = v_12.f_4.clone();
t_319 = Tstd_Tuple5_e5fdf935 { f_0: t_314, f_1: t_315, f_2: t_316, f_3: t_317, f_4: t_318 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_319)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_320 = __f0.clone();
t_321 = v_12.f_0.clone();
t_322 = v_12.f_1.clone();
t_323 = v_12.f_2.clone();
t_324 = v_12.f_3.clone();
t_325 = v_12.f_4.clone();
t_326 = Tstd_Tuple5_e5fdf935 { f_0: t_321, f_1: t_322, f_2: t_323, f_3: t_324, f_4: t_325 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_326)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_327 = __f0.clone();
t_328 = v_12.f_0.clone();
t_329 = v_12.f_1.clone();
t_330 = v_12.f_2.clone();
t_331 = v_12.f_3.clone();
t_332 = v_12.f_4.clone();
t_333 = Tstd_Tuple5_e5fdf935 { f_0: t_328, f_1: t_329, f_2: t_330, f_3: t_331, f_4: t_332 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_333)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_334 = __f0.clone();
t_335 = v_12.f_0.clone();
t_336 = v_12.f_1.clone();
t_337 = v_12.f_2.clone();
t_338 = v_12.f_3.clone();
t_339 = v_12.f_4.clone();
t_340 = Tstd_Tuple5_e5fdf935 { f_0: t_335, f_1: t_336, f_2: t_337, f_3: t_338, f_4: t_339 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_340)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_341 = __f0.clone();
v_342 = __f1.clone();
t_343 = v_12.f_0.clone();
t_344 = v_12.f_1.clone();
t_345 = v_12.f_2.clone();
t_346 = v_12.f_3.clone();
t_347 = v_12.f_4.clone();
t_348 = Tstd_Tuple5_e5fdf935 { f_0: t_343, f_1: t_344, f_2: t_345, f_3: t_346, f_4: t_347 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_348)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_349 = __f0.clone();
t_350 = v_12.f_0.clone();
t_351 = v_12.f_1.clone();
t_352 = v_12.f_2.clone();
t_353 = v_12.f_3.clone();
t_354 = v_12.f_4.clone();
t_355 = Tstd_Tuple5_e5fdf935 { f_0: t_350, f_1: t_351, f_2: t_352, f_3: t_353, f_4: t_354 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_355)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_356 = __f0.clone();
v_357 = __f1.clone();
t_358 = v_12.f_0.clone();
t_359 = v_12.f_1.clone();
t_360 = v_12.f_2.clone();
t_361 = v_12.f_3.clone();
t_362 = v_12.f_4.clone();
t_363 = Tstd_Tuple5_e5fdf935 { f_0: t_358, f_1: t_359, f_2: t_360, f_3: t_361, f_4: t_362 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_363)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_364 = __f0.clone();
t_365 = v_12.f_0.clone();
t_366 = v_12.f_1.clone();
t_367 = v_12.f_2.clone();
t_368 = v_12.f_3.clone();
t_369 = v_12.f_4.clone();
t_370 = Tstd_Tuple5_e5fdf935 { f_0: t_365, f_1: t_366, f_2: t_367, f_3: t_368, f_4: t_369 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_370)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_371 = __f0.clone();
v_372 = __f1.clone();
t_373 = v_12.f_0.clone();
t_374 = v_12.f_1.clone();
t_375 = v_12.f_2.clone();
t_376 = v_12.f_3.clone();
t_377 = v_12.f_4.clone();
t_378 = Tstd_Tuple5_e5fdf935 { f_0: t_373, f_1: t_374, f_2: t_375, f_3: t_376, f_4: t_377 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_378)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_379 = __f0.clone();
t_380 = v_12.f_0.clone();
t_381 = v_12.f_1.clone();
t_382 = v_12.f_2.clone();
t_383 = v_12.f_3.clone();
t_384 = v_12.f_4.clone();
t_385 = Tstd_Tuple5_e5fdf935 { f_0: t_380, f_1: t_381, f_2: t_382, f_3: t_383, f_4: t_384 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_385)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_386 = __f0.clone();
v_387 = __f1.clone();
t_388 = v_12.f_0.clone();
t_389 = v_12.f_1.clone();
t_390 = v_12.f_2.clone();
t_391 = v_12.f_3.clone();
t_392 = v_12.f_4.clone();
t_393 = Tstd_Tuple5_e5fdf935 { f_0: t_388, f_1: t_389, f_2: t_390, f_3: t_391, f_4: t_392 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_393)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_394 = __f0.clone();
t_395 = v_12.f_0.clone();
t_396 = v_12.f_1.clone();
t_397 = v_12.f_2.clone();
t_398 = v_12.f_3.clone();
t_399 = v_12.f_4.clone();
t_400 = Tstd_Tuple5_e5fdf935 { f_0: t_395, f_1: t_396, f_2: t_397, f_3: t_398, f_4: t_399 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_400)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_401 = __f0.clone();
v_402 = __f1.clone();
t_403 = v_12.f_0.clone();
t_404 = v_12.f_1.clone();
t_405 = v_12.f_2.clone();
t_406 = v_12.f_3.clone();
t_407 = v_12.f_4.clone();
t_408 = Tstd_Tuple5_e5fdf935 { f_0: t_403, f_1: t_404, f_2: t_405, f_3: t_406, f_4: t_407 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_408)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_409 = __f0.clone();
t_410 = v_12.f_0.clone();
t_411 = v_12.f_1.clone();
t_412 = v_12.f_2.clone();
t_413 = v_12.f_3.clone();
t_414 = v_12.f_4.clone();
t_415 = Tstd_Tuple5_e5fdf935 { f_0: t_410, f_1: t_411, f_2: t_412, f_3: t_413, f_4: t_414 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_415)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_416 = __f0.clone();
t_417 = v_12.f_0.clone();
t_418 = v_12.f_1.clone();
t_419 = v_12.f_2.clone();
t_420 = v_12.f_3.clone();
t_421 = v_12.f_4.clone();
t_422 = Tstd_Tuple5_e5fdf935 { f_0: t_417, f_1: t_418, f_2: t_419, f_3: t_420, f_4: t_421 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_422)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_423 = __f0.clone();
t_424 = v_12.f_0.clone();
t_425 = v_12.f_1.clone();
t_426 = v_12.f_2.clone();
t_427 = v_12.f_3.clone();
t_428 = v_12.f_4.clone();
t_429 = Tstd_Tuple5_e5fdf935 { f_0: t_424, f_1: t_425, f_2: t_426, f_3: t_427, f_4: t_428 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_429)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_430 = __f0.clone();
t_431 = v_12.f_0.clone();
t_432 = v_12.f_1.clone();
t_433 = v_12.f_2.clone();
t_434 = v_12.f_3.clone();
t_435 = v_12.f_4.clone();
t_436 = Tstd_Tuple5_e5fdf935 { f_0: t_431, f_1: t_432, f_2: t_433, f_3: t_434, f_4: t_435 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_436)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_437 = __f0.clone();
t_438 = v_12.f_0.clone();
t_439 = v_12.f_1.clone();
t_440 = v_12.f_2.clone();
t_441 = v_12.f_3.clone();
t_442 = v_12.f_4.clone();
t_443 = Tstd_Tuple5_e5fdf935 { f_0: t_438, f_1: t_439, f_2: t_440, f_3: t_441, f_4: t_442 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_443)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_444 = __f0.clone();
t_445 = v_12.f_0.clone();
t_446 = v_12.f_1.clone();
t_447 = v_12.f_2.clone();
t_448 = v_12.f_3.clone();
t_449 = v_12.f_4.clone();
t_450 = Tstd_Tuple5_e5fdf935 { f_0: t_445, f_1: t_446, f_2: t_447, f_3: t_448, f_4: t_449 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_450)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_451 = __f0.clone();
t_452 = v_12.f_0.clone();
t_453 = v_12.f_1.clone();
t_454 = v_12.f_2.clone();
t_455 = v_12.f_3.clone();
t_456 = v_12.f_4.clone();
t_457 = Tstd_Tuple5_e5fdf935 { f_0: t_452, f_1: t_453, f_2: t_454, f_3: t_455, f_4: t_456 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_457)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_458 = __f0.clone();
t_459 = v_12.f_0.clone();
t_460 = v_12.f_1.clone();
t_461 = v_12.f_2.clone();
t_462 = v_12.f_3.clone();
t_463 = v_12.f_4.clone();
t_464 = Tstd_Tuple5_e5fdf935 { f_0: t_459, f_1: t_460, f_2: t_461, f_3: t_462, f_4: t_463 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_464)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_465 = __f0.clone();
t_466 = v_12.f_0.clone();
t_467 = v_12.f_1.clone();
t_468 = v_12.f_2.clone();
t_469 = v_12.f_3.clone();
t_470 = v_12.f_4.clone();
t_471 = Tstd_Tuple5_e5fdf935 { f_0: t_466, f_1: t_467, f_2: t_468, f_3: t_469, f_4: t_470 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_471)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_472 = __f0.clone();
v_473 = __f1.clone();
t_474 = v_12.f_0.clone();
t_475 = v_12.f_1.clone();
t_476 = v_12.f_2.clone();
t_477 = v_12.f_3.clone();
t_478 = v_12.f_4.clone();
t_479 = Tstd_Tuple5_e5fdf935 { f_0: t_474, f_1: t_475, f_2: t_476, f_3: t_477, f_4: t_478 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_479)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_480 = __f0.clone();
t_481 = v_12.f_0.clone();
t_482 = v_12.f_1.clone();
t_483 = v_12.f_2.clone();
t_484 = v_12.f_3.clone();
t_485 = v_12.f_4.clone();
t_486 = Tstd_Tuple5_e5fdf935 { f_0: t_481, f_1: t_482, f_2: t_483, f_3: t_484, f_4: t_485 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_486)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_487 = __f0.clone();
t_488 = v_12.f_0.clone();
t_489 = v_12.f_1.clone();
t_490 = v_12.f_2.clone();
t_491 = v_12.f_3.clone();
t_492 = v_12.f_4.clone();
t_493 = Tstd_Tuple5_e5fdf935 { f_0: t_488, f_1: t_489, f_2: t_490, f_3: t_491, f_4: t_492 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_493)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_494 = __f0.clone();
v_495 = __f1.clone();
v_496 = __f2.clone();
t_497 = v_12.f_0.clone();
t_498 = v_12.f_1.clone();
t_499 = v_12.f_2.clone();
t_500 = v_12.f_3.clone();
t_501 = v_12.f_4.clone();
t_502 = Tstd_Tuple5_e5fdf935 { f_0: t_497, f_1: t_498, f_2: t_499, f_3: t_500, f_4: t_501 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_502)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_503 = __f0.clone();
v_504 = __f1.clone();
v_505 = __f2.clone();
v_506 = __f3.clone();
t_507 = v_12.f_0.clone();
t_508 = v_12.f_1.clone();
t_509 = v_12.f_2.clone();
t_510 = v_12.f_3.clone();
t_511 = v_12.f_4.clone();
t_512 = Tstd_Tuple5_e5fdf935 { f_0: t_507, f_1: t_508, f_2: t_509, f_3: t_510, f_4: t_511 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_512)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_513 = __f0.clone();
v_514 = __f1.clone();
v_515 = __f2.clone();
v_516 = __f3.clone();
v_517 = __f4.clone();
v_518 = __f5.clone();
t_519 = v_12.f_0.clone();
t_520 = v_12.f_1.clone();
t_521 = v_12.f_2.clone();
t_522 = v_12.f_3.clone();
t_523 = v_12.f_4.clone();
t_524 = Tstd_Tuple5_e5fdf935 { f_0: t_519, f_1: t_520, f_2: t_521, f_3: t_522, f_4: t_523 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_524)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_525 = __f0.clone();
v_526 = __f1.clone();
t_527 = v_12.f_0.clone();
t_528 = v_12.f_1.clone();
t_529 = v_12.f_2.clone();
t_530 = v_12.f_3.clone();
t_531 = v_12.f_4.clone();
t_532 = Tstd_Tuple5_e5fdf935 { f_0: t_527, f_1: t_528, f_2: t_529, f_3: t_530, f_4: t_531 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_532)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_533 = __f0.clone();
t_534 = v_12.f_0.clone();
t_535 = v_12.f_1.clone();
t_536 = v_12.f_2.clone();
t_537 = v_12.f_3.clone();
t_538 = v_12.f_4.clone();
t_539 = Tstd_Tuple5_e5fdf935 { f_0: t_534, f_1: t_535, f_2: t_536, f_3: t_537, f_4: t_538 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_539)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_540 = __f0.clone();
t_541 = v_12.f_0.clone();
t_542 = v_12.f_1.clone();
t_543 = v_12.f_2.clone();
t_544 = v_12.f_3.clone();
t_545 = v_12.f_4.clone();
t_546 = Tstd_Tuple5_e5fdf935 { f_0: t_541, f_1: t_542, f_2: t_543, f_3: t_544, f_4: t_545 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_546)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_547 = __f0.clone();
t_548 = v_12.f_0.clone();
t_549 = v_12.f_1.clone();
t_550 = v_12.f_2.clone();
t_551 = v_12.f_3.clone();
t_552 = v_12.f_4.clone();
t_553 = Tstd_Tuple5_e5fdf935 { f_0: t_548, f_1: t_549, f_2: t_550, f_3: t_551, f_4: t_552 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_553)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_554 = __f0.clone();
t_555 = v_12.f_0.clone();
t_556 = v_12.f_1.clone();
t_557 = v_12.f_2.clone();
t_558 = v_12.f_3.clone();
t_559 = v_12.f_4.clone();
t_560 = Tstd_Tuple5_e5fdf935 { f_0: t_555, f_1: t_556, f_2: t_557, f_3: t_558, f_4: t_559 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_560)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_561 = __f0.clone();
t_562 = v_12.f_0.clone();
t_563 = v_12.f_1.clone();
t_564 = v_12.f_2.clone();
t_565 = v_12.f_3.clone();
t_566 = v_12.f_4.clone();
t_567 = Tstd_Tuple5_e5fdf935 { f_0: t_562, f_1: t_563, f_2: t_564, f_3: t_565, f_4: t_566 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_567)) };
}
_ => {
__nm_trap();
}
}
}
r_570 = r_568;
}
__nm_Tstrata_types_Result_fc0e846d::C1(__f0) => {
v_569 = __f0.clone();
r_570 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C1(v_569)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_570;
t_9 = (t_9).wrapping_add(1u64);
}
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fc0e846d::C0(__f0) => {
v_571 = __f0.clone();
t_572 = v_571.f_2.clone();
t_573 = k_std_map_entries_25629316(t_572);
t_574 = v_571.f_0.clone();
t_575 = t_574;
t_577 = 0u64;
t_578 = (t_573.len() as u64);
'l_L_579: loop {
__nm_tick("strata.kernel.settings.schema_change_effects");
if ((((t_577) >= (t_578)) as u8)) != 0 {
break 'l_L_579;
} else {
}
t_576 = t_573[__nm_ix(t_577)].clone();
t_580 = t_576.f_0.clone();
t_581 = t_576.f_1.clone();
t_582 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C7(t_580, t_581)) };
{ let __v = t_582; __nm_push("strata.kernel.settings.schema_change_effects", &mut t_575, __v); }
t_577 = (t_577).wrapping_add(1u64);
}
t_583 = v_571.f_1.clone();
t_584 = Tstrata_kernel_settings_SchemaEffects { f_0: t_575, f_1: t_583 };
r_586 = Tstrata_types_Result_7e8a13cb { v: Arc::new(__nm_Tstrata_types_Result_7e8a13cb::C0(t_584)) };
}
__nm_Tstrata_types_Result_fc0e846d::C1(__f0) => {
v_585 = __f0.clone();
r_586 = Tstrata_types_Result_7e8a13cb { v: Arc::new(__nm_Tstrata_types_Result_7e8a13cb::C1(v_585)) };
}
_ => {
__nm_trap();
}
}
}
return r_586;
}

pub fn k_strata_kernel_settings_tenant_revision_e2978f36_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingId) -> u64 {
let mut t_0: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_1: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_4: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_5: u64 = 0u64;
let mut r_6: u64 = 0u64;
let mut r_7: u64 = 0u64;
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_7 = 0u64;
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_3 = v_1.f_1.clone();
t_4 = k_std_map_get_9c42037d_u(t_2, t_3, a1);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_6 = 0u64;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5;
}
_ => {
__nm_trap();
}
}
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_4: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_5: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_6: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_7: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_8: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_9: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_10: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_11: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_12: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_13: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_15: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_16: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_18: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_19: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_23: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_24: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_25: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_26: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_27: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_28: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_29: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_30: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_31: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_32: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_33: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_34: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_35: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_36: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_37: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_38: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_39: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_40: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_41: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_42: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_43: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_44: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_45: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_46: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_47: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_50: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_53: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_54: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_55: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_56: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_57: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_59: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_63: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_64: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_65: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_66: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_67: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_68: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_69: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_70: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_71: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut v_77: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut r_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_87: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_90: Arc<str> = Arc::<str>::from("");
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_92: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_93: u8 = 0u8;
let mut t_94: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_96: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_97: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_98: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_99: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_100: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_101: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut x_102: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_103: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_104: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_105: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_106: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_109: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_110: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_111: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_112: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_113: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_114: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_115: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_116: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_117: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_129: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_130: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_132: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_133: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_134: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_135: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_136: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_143: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_144: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_145: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_146: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_150: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_151: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_152: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_153: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_154: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_155: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_156: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_157: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_158: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_165: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_168: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_169: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_170: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_171: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_172: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_173: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_174: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_175: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut x_176: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_180: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_181: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_182: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_183: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_184: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_185: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_186: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_187: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_188: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_198: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_199: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_200: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_201: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_202: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_203: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_204: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_205: u8 = 0u8;
let mut t_206: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_207: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut x_208: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_209: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_212: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_213: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_214: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_215: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_216: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_217: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_218: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_219: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_220: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_233: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_236: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_237: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_238: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_239: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_240: u8 = 0u8;
let mut t_241: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_242: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_243: u8 = 0u8;
let mut t_244: u8 = 0u8;
let mut t_245: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Arc<str> = Arc::<str>::from("");
let mut t_248: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_249: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_250: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_251: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_252: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_253: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_257: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_258: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_259: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_260: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_261: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_262: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_263: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_264: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_265: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_266: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_267: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_268: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_269: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_270: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_271: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_272: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_273: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_274: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_275: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_276: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_277: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_278: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_279: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_280: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_281: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_282: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_283: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_284: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_285: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_286: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_287: u8 = 0u8;
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut t_289: Arc<str> = Arc::<str>::from("");
let mut t_290: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_291: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_292: Arc<str> = Arc::<str>::from("");
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_295: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_296: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_297: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_298: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_299: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut x_300: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_301: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_302: Arc<str> = Arc::<str>::from("");
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_305: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_306: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_307: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_308: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_309: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_310: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_311: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_312: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_313: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_314: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_315: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_316: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_317: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_318: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_319: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_320: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_321: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_322: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_323: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_324: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_325: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_326: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_327: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_328: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_329: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_330: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_331: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_332: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_333: u8 = 0u8;
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut t_335: Arc<str> = Arc::<str>::from("");
let mut t_336: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_337: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_338: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_339: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_340: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_341: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_342: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_343: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_344: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_345: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_346: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_347: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_348: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_349: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_350: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_351: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_352: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_353: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_354: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_355: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_356: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_357: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_358: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_359: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_360: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_361: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_362: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_363: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_364: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_368: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_369: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_370: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_371: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_372: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut x_373: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_374: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_375: Arc<str> = Arc::<str>::from("");
let mut t_376: Arc<str> = Arc::<str>::from("");
let mut t_377: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_378: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_379: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_380: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_381: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_382: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_383: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_384: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_385: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_386: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_387: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_388: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_389: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_390: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_391: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_392: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_393: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_394: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_395: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_396: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_397: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_398: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_399: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_400: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_401: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_402: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_403: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_404: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_405: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_406: u8 = 0u8;
let mut t_407: Arc<str> = Arc::<str>::from("");
let mut t_408: Arc<str> = Arc::<str>::from("");
let mut t_409: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_410: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_411: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_412: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_413: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_414: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_415: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_416: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_417: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_418: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_419: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_420: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_421: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_422: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_423: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_424: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_425: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_426: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_427: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_428: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_429: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_430: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_431: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_432: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_433: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_434: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_435: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_436: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_437: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_438: Arc<str> = Arc::<str>::from("");
let mut t_439: Arc<str> = Arc::<str>::from("");
let mut t_440: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_441: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_442: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_443: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_444: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_445: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_446: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_447: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_448: Arc<str> = Arc::<str>::from("");
let mut t_449: Arc<str> = Arc::<str>::from("");
let mut t_450: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_451: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_452: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_453: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_454: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_455: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_456: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_457: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_458: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_459: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_460: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_461: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_462: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_463: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_464: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_465: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_466: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_467: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_468: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_469: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_470: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_471: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_472: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_473: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_474: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_475: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_476: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_477: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_478: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_479: u8 = 0u8;
let mut t_480: Arc<str> = Arc::<str>::from("");
let mut t_481: Arc<str> = Arc::<str>::from("");
let mut t_482: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_483: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_484: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_485: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_486: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_487: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_488: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_489: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_490: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_491: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_492: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_493: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_494: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_495: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_496: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_497: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_498: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_499: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_500: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_501: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_502: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_503: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_504: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_505: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_506: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_507: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_508: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_509: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_510: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_511: Arc<str> = Arc::<str>::from("");
let mut t_512: Arc<str> = Arc::<str>::from("");
let mut t_513: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_514: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_515: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_516: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_517: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_518: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut x_519: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_520: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_521: Arc<str> = Arc::<str>::from("");
let mut t_522: Arc<str> = Arc::<str>::from("");
let mut t_523: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_524: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_525: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_526: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_527: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_528: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_529: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_530: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_531: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_532: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_533: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_534: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_535: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_536: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_537: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_538: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_539: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_540: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_541: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_542: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_543: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_544: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_545: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_546: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_547: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_548: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_549: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_550: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_551: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_552: u8 = 0u8;
let mut t_553: Arc<str> = Arc::<str>::from("");
let mut t_554: Arc<str> = Arc::<str>::from("");
let mut t_555: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_556: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_557: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_558: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_559: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_560: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_561: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_562: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_563: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_564: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_565: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_566: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_567: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_568: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_569: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_570: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_571: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_572: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_573: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_574: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_575: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_576: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_577: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_578: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_579: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_580: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_581: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_582: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_583: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_584: Arc<str> = Arc::<str>::from("");
let mut t_585: Arc<str> = Arc::<str>::from("");
let mut t_586: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_587: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_588: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_589: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_590: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_591: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_592: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_593: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut v_594: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_595: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_596: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_597: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_598: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut x_599: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_600: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_601: Arc<str> = Arc::<str>::from("");
let mut t_602: Arc<str> = Arc::<str>::from("");
let mut t_603: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_604: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_605: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_606: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_607: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_608: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_609: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_610: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_611: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_612: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_613: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_614: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_615: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_616: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_617: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_618: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_619: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_620: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_621: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_622: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_623: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_624: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_625: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_626: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_627: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_628: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_629: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_630: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_631: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_632: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut r_633: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut x_634: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut t_635: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_636: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_637: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut x_638: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_639: Big = Big::default();
let mut t_640: Big = Big::default();
let mut t_641: u8 = 0u8;
let mut r_642: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut r_643: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut x_644: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_645: Arc<str> = Arc::<str>::from("");
let mut t_646: Arc<str> = Arc::<str>::from("");
let mut t_647: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_648: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_649: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_650: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_651: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_652: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_653: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_654: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_655: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_656: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_657: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_658: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_659: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_660: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_661: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_662: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_663: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_664: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_665: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_666: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_667: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_668: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_669: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_670: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_671: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_672: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_673: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_674: Arc<str> = Arc::<str>::from("");
let mut t_675: Arc<str> = Arc::<str>::from("");
let mut t_676: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_677: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_678: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_679: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_680: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_681: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_682: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_683: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_684: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_685: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_686: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_687: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_688: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_689: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_690: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_691: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_692: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_693: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_694: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_695: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_696: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_697: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_698: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_699: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_700: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_701: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_702: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_703: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_704: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_705: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_706: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_707: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_708: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut v_709: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_710: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_711: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_712: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut r_713: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut x_714: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_715: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_716: Arc<str> = Arc::<str>::from("");
let mut t_717: Arc<str> = Arc::<str>::from("");
let mut t_718: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_719: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_720: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_721: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_722: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_723: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_724: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_725: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_726: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_727: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_728: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_729: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_730: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_731: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_732: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_733: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_734: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_735: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_736: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_737: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_738: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_739: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_740: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_741: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_742: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_743: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_744: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_745: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_746: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_747: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_748: u8 = 0u8;
let mut t_749: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_750: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_751: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_752: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut t_753: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut t_754: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_755: u64 = 0u64;
let mut t_756: u64 = 0u64;
let mut t_758: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_759: u8 = 0u8;
let mut r_760: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut v_761: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_762: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut x_763: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut t_764: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_765: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_766: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_767: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut x_768: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut t_769: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_770: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_771: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut x_772: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_773: Big = Big::default();
let mut t_774: Big = Big::default();
let mut t_775: u8 = 0u8;
let mut r_776: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut r_777: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut x_778: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_779: Arc<str> = Arc::<str>::from("");
let mut t_780: Arc<str> = Arc::<str>::from("");
let mut t_781: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_782: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_783: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_784: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_785: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_786: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_787: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_788: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_789: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_790: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_791: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_792: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_793: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_794: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_795: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_796: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_797: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_798: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_799: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_800: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_801: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_802: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_803: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_804: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_805: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_806: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_807: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_808: Arc<str> = Arc::<str>::from("");
let mut t_809: Arc<str> = Arc::<str>::from("");
let mut t_810: Arc<str> = Arc::<str>::from("");
let mut t_811: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_812: Arc<str> = Arc::<str>::from("");
let mut t_813: Arc<str> = Arc::<str>::from("");
let mut t_814: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_815: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_816: Arc<str> = Arc::<str>::from("");
let mut t_817: Arc<str> = Arc::<str>::from("");
let mut t_818: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_819: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_820: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_821: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_822: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_823: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_824: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_825: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut v_826: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_827: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_828: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_829: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut r_830: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut x_831: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_832: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_833: Arc<str> = Arc::<str>::from("");
let mut t_834: Arc<str> = Arc::<str>::from("");
let mut t_835: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_836: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_837: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_838: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_839: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_840: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_841: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_842: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_843: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_844: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_845: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_846: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_847: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_848: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_849: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_850: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_851: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_852: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_853: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_854: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_855: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_856: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_857: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_858: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_859: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_860: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_861: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_862: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_863: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_864: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_865: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut x_866: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut t_867: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_868: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_869: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut x_870: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_871: Big = Big::default();
let mut t_872: Big = Big::default();
let mut t_873: u8 = 0u8;
let mut r_874: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut r_875: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut x_876: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_877: Arc<str> = Arc::<str>::from("");
let mut t_878: Arc<str> = Arc::<str>::from("");
let mut t_879: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_880: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_881: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_882: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_883: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_884: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_885: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_886: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_887: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_888: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_889: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_890: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_891: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_892: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_893: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_894: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_895: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_896: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_897: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_898: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_899: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_900: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_901: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_902: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_903: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_904: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_905: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_906: Arc<str> = Arc::<str>::from("");
let mut t_907: Arc<str> = Arc::<str>::from("");
let mut t_908: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_909: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_910: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_911: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_912: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_913: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_914: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_915: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_916: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_917: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_918: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_919: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_920: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_921: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_922: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_923: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_924: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_925: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_926: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_927: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_928: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_929: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_930: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_931: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_932: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_933: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_934: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_935: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_936: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_937: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_938: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_939: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_940: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_941: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_942: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_943: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut v_944: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_945: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_946: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_947: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut r_948: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut x_949: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_950: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_951: Arc<str> = Arc::<str>::from("");
let mut t_952: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_953: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_954: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_955: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_956: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_957: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_958: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_959: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_960: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_961: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_962: Arc<str> = Arc::<str>::from("");
let mut t_963: Arc<str> = Arc::<str>::from("");
let mut t_964: Arc<str> = Arc::<str>::from("");
let mut t_965: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_966: Arc<str> = Arc::<str>::from("");
let mut t_967: Arc<str> = Arc::<str>::from("");
let mut t_968: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_969: Arc<str> = Arc::<str>::from("");
let mut t_970: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_971: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_972: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_973: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_974: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_975: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_976: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_977: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_978: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut r_979: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
let mut x_980: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
let mut t_981: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_982: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_983: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut x_984: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_985: Big = Big::default();
let mut t_986: Big = Big::default();
let mut t_987: u8 = 0u8;
let mut r_988: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut r_989: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut x_990: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_991: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_992: Arc<str> = Arc::<str>::from("");
let mut t_993: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_994: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_995: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_996: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_997: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_998: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_999: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_1000: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_1001: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_1002: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1003: Arc<str> = Arc::<str>::from("");
let mut t_1004: Arc<str> = Arc::<str>::from("");
let mut t_1005: Arc<str> = Arc::<str>::from("");
let mut t_1006: Arc<str> = Arc::<str>::from("");
let mut t_1007: Arc<str> = Arc::<str>::from("");
let mut t_1008: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1009: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_1010: Arc<str> = Arc::<str>::from("");
let mut t_1011: Arc<str> = Arc::<str>::from("");
let mut t_1012: Arc<str> = Arc::<str>::from("");
let mut t_1013: Arc<str> = Arc::<str>::from("");
let mut t_1014: Arc<str> = Arc::<str>::from("");
let mut t_1015: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_1016: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1017: Arc<str> = Arc::<str>::from("");
let mut t_1018: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_1019: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1020: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_1021: Tstd_Tuple2_9bbf397c = Tstd_Tuple2_9bbf397c::__nm_zero();
let mut t_1022: Arc<str> = Arc::<str>::from("");
let mut t_1023: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1024: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1025: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_1026: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1027: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1028: Arc<str> = Arc::<str>::from("");
let mut t_1029: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1030: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1031: Arc<str> = Arc::<str>::from("");
let mut t_1032: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1033: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1034: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1035: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_1036: Tstd_Tuple2_9bbf397c = Tstd_Tuple2_9bbf397c::__nm_zero();
let mut t_1037: Arc<str> = Arc::<str>::from("");
let mut t_1038: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1039: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1040: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_1041: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1042: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1043: Arc<str> = Arc::<str>::from("");
let mut t_1044: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1045: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1046: Arc<str> = Arc::<str>::from("");
let mut t_1047: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1048: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1049: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1050: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_1051: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1052: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1053: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1054: Arc<str> = Arc::<str>::from("");
let mut t_1055: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1056: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1057: Arc<str> = Arc::<str>::from("");
let mut t_1058: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1059: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1060: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1061: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_1062: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1063: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1064: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1065: Arc<str> = Arc::<str>::from("");
let mut t_1066: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1067: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1068: Arc<str> = Arc::<str>::from("");
let mut t_1069: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1070: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1071: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1072: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_1073: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1074: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1075: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1076: Arc<str> = Arc::<str>::from("");
let mut t_1077: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1078: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1079: Arc<str> = Arc::<str>::from("");
let mut t_1080: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1081: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1082: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1083: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_1084: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1085: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1086: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1087: Arc<str> = Arc::<str>::from("");
let mut t_1088: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1089: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1090: Arc<str> = Arc::<str>::from("");
let mut t_1091: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1092: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1093: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1094: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1095: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_1096: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1097: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1098: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1099: Arc<str> = Arc::<str>::from("");
let mut t_1100: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1101: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1102: Arc<str> = Arc::<str>::from("");
let mut t_1103: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1104: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1105: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1106: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1107: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1108: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1109: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1110: Arc<str> = Arc::<str>::from("");
let mut t_1111: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1112: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1113: Arc<str> = Arc::<str>::from("");
let mut t_1114: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1115: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1116: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1117: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1118: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_1119: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1120: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1121: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1122: Arc<str> = Arc::<str>::from("");
let mut t_1123: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1124: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1125: Arc<str> = Arc::<str>::from("");
let mut t_1126: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1127: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1128: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1130: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1131: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1132: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1133: Arc<str> = Arc::<str>::from("");
let mut t_1134: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1135: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1136: Arc<str> = Arc::<str>::from("");
let mut t_1137: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1138: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1139: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1141: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1142: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1143: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1144: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1145: Arc<str> = Arc::<str>::from("");
let mut t_1146: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1147: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1148: Arc<str> = Arc::<str>::from("");
let mut t_1149: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1150: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1151: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1152: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1153: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1154: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1155: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1156: Arc<str> = Arc::<str>::from("");
let mut t_1157: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1158: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1159: Arc<str> = Arc::<str>::from("");
let mut t_1160: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1161: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1162: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1163: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1164: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1165: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1166: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1168: Arc<str> = Arc::<str>::from("");
let mut t_1169: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1170: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1171: Arc<str> = Arc::<str>::from("");
let mut t_1172: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1173: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1174: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1175: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1176: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1177: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1178: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1179: Arc<str> = Arc::<str>::from("");
let mut t_1180: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1181: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1182: Arc<str> = Arc::<str>::from("");
let mut t_1183: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1184: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1185: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1186: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1187: u8 = 0u8;
let mut t_1188: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1189: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1190: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1191: Arc<str> = Arc::<str>::from("");
let mut t_1192: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1193: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1194: Arc<str> = Arc::<str>::from("");
let mut t_1195: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1196: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1197: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1198: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_1199: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1200: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1201: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1202: Arc<str> = Arc::<str>::from("");
let mut t_1203: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1204: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1205: Arc<str> = Arc::<str>::from("");
let mut t_1206: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1207: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1208: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1209: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_1210: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1211: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1212: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1213: Arc<str> = Arc::<str>::from("");
let mut t_1214: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1215: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1216: Arc<str> = Arc::<str>::from("");
let mut t_1217: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1218: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1219: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1220: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_1221: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1222: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1223: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1224: Arc<str> = Arc::<str>::from("");
let mut t_1225: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1226: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1227: Arc<str> = Arc::<str>::from("");
let mut t_1228: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1229: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1230: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1231: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_1232: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1233: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1234: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1235: Arc<str> = Arc::<str>::from("");
let mut t_1236: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1237: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1238: Arc<str> = Arc::<str>::from("");
let mut t_1239: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1240: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1241: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1242: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_1243: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1244: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1245: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1246: Arc<str> = Arc::<str>::from("");
let mut t_1247: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1248: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1249: Arc<str> = Arc::<str>::from("");
let mut t_1250: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1251: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1252: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1253: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_1254: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1255: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1256: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1257: Arc<str> = Arc::<str>::from("");
let mut t_1258: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1259: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1260: Arc<str> = Arc::<str>::from("");
let mut t_1261: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1262: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1263: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1264: Arc<str> = Arc::<str>::from("");
let mut t_1265: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1266: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1267: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1268: Arc<str> = Arc::<str>::from("");
let mut t_1269: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1270: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1271: Arc<str> = Arc::<str>::from("");
let mut t_1272: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1273: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1274: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1275: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_1276: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1277: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1278: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1279: Arc<str> = Arc::<str>::from("");
let mut t_1280: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1281: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1282: Arc<str> = Arc::<str>::from("");
let mut t_1283: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1284: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1285: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1286: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_1287: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1288: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1289: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1290: Arc<str> = Arc::<str>::from("");
let mut t_1291: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1292: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1293: Arc<str> = Arc::<str>::from("");
let mut t_1294: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1295: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1296: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1297: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1298: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_1299: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1300: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1301: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1302: Arc<str> = Arc::<str>::from("");
let mut t_1303: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1304: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1305: Arc<str> = Arc::<str>::from("");
let mut t_1306: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1307: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1308: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1309: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1310: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1311: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1312: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1313: Arc<str> = Arc::<str>::from("");
let mut t_1314: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1315: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1316: Arc<str> = Arc::<str>::from("");
let mut t_1317: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1318: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1319: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1320: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1321: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1322: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1323: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1324: Arc<str> = Arc::<str>::from("");
let mut t_1325: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1326: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1327: Arc<str> = Arc::<str>::from("");
let mut t_1328: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1329: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1330: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1331: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1332: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_1333: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1334: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1335: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut t_1336: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut v_1337: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_1338: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1339: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_1340: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1341: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1342: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1343: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_1344: Arc<str> = Arc::<str>::from("");
let mut t_1345: Arc<str> = Arc::<str>::from("");
let mut t_1346: Arc<str> = Arc::<str>::from("");
let mut t_1347: Arc<str> = Arc::<str>::from("");
let mut t_1348: Arc<str> = Arc::<str>::from("");
let mut t_1349: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1350: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1351: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1352: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1353: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_1354: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1355: Arc<str> = Arc::<str>::from("");
let mut t_1356: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_1357: u8 = 0u8;
let mut t_1358: u8 = 0u8;
let mut t_1359: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_1360: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_1361: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_1362: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_1363: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut x_1364: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1365: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_1366: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1367: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1368: Arc<str> = Arc::<str>::from("");
let mut t_1369: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_1370: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_1371: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_1372: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1373: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1374: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_1375: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_1376: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_1377: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1378: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_1379: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1380: Arc<str> = Arc::<str>::from("");
let mut t_1381: Arc<str> = Arc::<str>::from("");
let mut t_1382: Arc<str> = Arc::<str>::from("");
let mut t_1383: Arc<str> = Arc::<str>::from("");
let mut t_1384: Arc<str> = Arc::<str>::from("");
let mut t_1385: Arc<str> = Arc::<str>::from("");
let mut t_1386: Arc<str> = Arc::<str>::from("");
let mut t_1387: Arc<str> = Arc::<str>::from("");
let mut t_1388: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_1389: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1390: Arc<str> = Arc::<str>::from("");
let mut t_1391: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1392: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1393: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1394: Arc<str> = Arc::<str>::from("");
let mut t_1395: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1396: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1397: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1398: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1399: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_1400: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_1401: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1402: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1403: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut t_1404: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut v_1405: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_1406: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1407: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1408: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1409: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_1410: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1411: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1412: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1413: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_1414: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1415: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_1416: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_1417: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_1418: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_1419: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_1420: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_1421: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_1422: Arc<str> = Arc::<str>::from("");
let mut t_1423: Arc<str> = Arc::<str>::from("");
let mut t_1424: Arc<str> = Arc::<str>::from("");
let mut t_1425: Arc<str> = Arc::<str>::from("");
let mut t_1426: Arc<str> = Arc::<str>::from("");
let mut t_1427: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1428: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1429: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1430: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1431: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_1432: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1433: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1434: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1435: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_1436: Arc<str> = Arc::<str>::from("");
let mut t_1437: Arc<str> = Arc::<str>::from("");
let mut t_1438: Arc<str> = Arc::<str>::from("");
let mut t_1439: Arc<str> = Arc::<str>::from("");
let mut t_1440: Arc<str> = Arc::<str>::from("");
let mut t_1441: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1442: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1443: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1444: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1445: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_1446: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1447: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1448: Arc<str> = Arc::<str>::from("");
let mut t_1449: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_1450: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_1451: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_1452: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1453: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1454: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_1455: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_1456: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_1457: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1458: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_1459: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1460: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_1461: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1462: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1463: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1464: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_1465: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1466: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1467: Arc<str> = Arc::<str>::from("");
let mut t_1468: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_1469: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_1470: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_1471: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1472: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1473: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_1474: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_1475: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_1476: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_1477: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1478: Arc<str> = Arc::<str>::from("");
let mut t_1479: Arc<str> = Arc::<str>::from("");
let mut t_1480: Arc<str> = Arc::<str>::from("");
let mut t_1481: Arc<str> = Arc::<str>::from("");
let mut t_1482: Arc<str> = Arc::<str>::from("");
let mut t_1483: Arc<str> = Arc::<str>::from("");
let mut t_1484: Arc<str> = Arc::<str>::from("");
let mut t_1485: Arc<str> = Arc::<str>::from("");
let mut t_1486: Arc<str> = Arc::<str>::from("");
let mut t_1487: Arc<str> = Arc::<str>::from("");
let mut t_1488: Arc<str> = Arc::<str>::from("");
let mut t_1489: Arc<str> = Arc::<str>::from("");
let mut t_1490: Arc<str> = Arc::<str>::from("");
let mut t_1491: Arc<str> = Arc::<str>::from("");
let mut t_1492: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1493: Arc<str> = Arc::<str>::from("");
let mut t_1494: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_1495: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_1496: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1497: Arc<str> = Arc::<str>::from("");
let mut t_1498: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1499: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1500: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_1501: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1502: Arc<str> = Arc::<str>::from("");
let mut t_1503: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1504: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1505: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1506: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1507: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_1508: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_1509: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_1510: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_1511: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_1512: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_1513: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1514: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1515: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1516: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_1517: Arc<str> = Arc::<str>::from("");
let mut t_1518: Arc<str> = Arc::<str>::from("");
let mut t_1519: Arc<str> = Arc::<str>::from("");
let mut t_1520: Arc<str> = Arc::<str>::from("");
let mut t_1521: Arc<str> = Arc::<str>::from("");
let mut t_1522: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1523: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1524: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1525: Arc<str> = Arc::<str>::from("");
let mut t_1526: u8 = 0u8;
let mut t_1527: u8 = 0u8;
let mut t_1528: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_1529: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_1530: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_1531: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_1532: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut x_1533: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1534: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1535: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_1536: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1537: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1538: Arc<str> = Arc::<str>::from("");
let mut t_1539: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_1540: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_1541: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_1542: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1543: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1544: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_1545: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_1546: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_1547: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_1548: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1549: Arc<str> = Arc::<str>::from("");
let mut t_1550: Arc<str> = Arc::<str>::from("");
let mut t_1551: Arc<str> = Arc::<str>::from("");
let mut t_1552: Arc<str> = Arc::<str>::from("");
let mut t_1553: Arc<str> = Arc::<str>::from("");
let mut t_1554: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_1555: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1556: Arc<str> = Arc::<str>::from("");
let mut t_1557: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_1558: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1559: Arc<str> = Arc::<str>::from("");
let mut v_1560: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_1561: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1562: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1563: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1564: Arc<str> = Arc::<str>::from("");
let mut t_1565: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1566: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1567: Arc<str> = Arc::<str>::from("");
let mut t_1568: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1569: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1570: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1571: Arc<str> = Arc::<str>::from("");
let mut t_1572: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1573: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1574: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1575: Arc<str> = Arc::<str>::from("");
let mut t_1576: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1577: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1578: Arc<str> = Arc::<str>::from("");
let mut t_1579: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1580: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1581: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1582: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_1583: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1584: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1585: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1586: Arc<str> = Arc::<str>::from("");
let mut t_1587: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1588: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1589: Arc<str> = Arc::<str>::from("");
let mut t_1590: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1591: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1592: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1593: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_1594: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1595: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1596: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1597: Arc<str> = Arc::<str>::from("");
let mut t_1598: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1599: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1600: Arc<str> = Arc::<str>::from("");
let mut t_1601: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1602: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1603: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1604: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_1605: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1606: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1607: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1608: Arc<str> = Arc::<str>::from("");
let mut t_1609: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1610: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1611: Arc<str> = Arc::<str>::from("");
let mut t_1612: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1613: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1614: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1615: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_1616: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1617: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1618: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1619: Arc<str> = Arc::<str>::from("");
let mut t_1620: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1621: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1622: Arc<str> = Arc::<str>::from("");
let mut t_1623: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1624: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1625: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_1626: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = a0.f_1.clone();
t_4 = k_std_map_get_72d7be2b_u(t_2, t_3, v_0.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_5 = k_std_map_empty_709d5aea();
t_6 = k_std_map_empty_6209f230();
t_7 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) };
t_8 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) };
t_9 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
t_10 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
t_11 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) };
t_12 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
t_13 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
r_15 = Tstrata_types_ObjectTypeDef { f_0: v_0.clone(), f_1: v_1, f_2: t_5, f_3: t_6, f_4: t_7, f_5: t_8, f_6: t_9, f_7: t_10, f_8: t_11, f_9: t_12, f_10: t_13 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_14 = __f0.clone();
r_15 = Tstrata_types_ObjectTypeDef { f_1: v_1, ..v_14 };
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
t_17 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = a0.f_1.clone();
x_19 = k_std_map_insert_45005843_u(t_17, t_18, v_0.clone(), x_16);
t_20 = v_0.f_0.clone();
t_21 = __nm_cat(&*(Arc::<str>::from("define object ")), &*(t_20));
t_22 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_21)) };
t_23 = a0.f_0.clone();
t_24 = a0.f_2.clone();
t_25 = a0.f_3.clone();
t_26 = a0.f_4.clone();
t_27 = a0.f_5.clone();
t_28 = a0.f_6.clone();
t_29 = a0.f_7.clone();
t_30 = a0.f_8.clone();
t_31 = a0.f_9.clone();
t_32 = a0.f_10.clone();
t_33 = a0.f_11.clone();
t_34 = a0.f_12.clone();
t_35 = a0.f_13.clone();
t_36 = a0.f_14.clone();
t_37 = a0.f_15.clone();
t_38 = a0.f_16.clone();
t_39 = a0.f_17.clone();
t_40 = a0.f_18.clone();
t_41 = a0.f_19.clone();
t_42 = a0.f_20.clone();
t_43 = a0.f_21.clone();
t_44 = a0.f_22.clone();
t_45 = a0.f_23.clone();
t_46 = a0.f_24.clone();
t_47 = Tstrata_types_TenantSchema { f_0: t_23, f_1: x_19, f_2: t_24, f_3: t_25, f_4: t_26, f_5: t_27, f_6: t_28, f_7: t_29, f_8: t_30, f_9: t_31, f_10: t_32, f_11: t_33, f_12: t_34, f_13: t_35, f_14: t_36, f_15: t_37, f_16: t_38, f_17: t_39, f_18: t_40, f_19: t_41, f_20: t_42, f_21: t_43, f_22: t_44, f_23: t_45, f_24: t_46 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_22, f_1: t_47 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
t_50 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_48.clone());
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_51 = __f0.clone();
t_52 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_53 = v_51.f_2.clone();
t_54 = v_49.f_0.clone();
x_55 = k_std_map_get_57f6cd71_u(t_52, t_53, t_54);
t_56 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_57 = v_51.f_2.clone();
t_58 = v_49.f_0.clone();
x_59 = k_std_map_insert_26864234_u(t_56, t_57, t_58, v_49.clone());
t_60 = v_51.f_0.clone();
t_61 = v_51.f_1.clone();
t_62 = v_51.f_3.clone();
t_63 = v_51.f_4.clone();
t_64 = v_51.f_5.clone();
t_65 = v_51.f_6.clone();
t_66 = v_51.f_7.clone();
t_67 = v_51.f_8.clone();
t_68 = v_51.f_9.clone();
t_69 = v_51.f_10.clone();
x_70 = Tstrata_types_ObjectTypeDef { f_0: t_60, f_1: t_61, f_2: x_59, f_3: t_62, f_4: t_63, f_5: t_64, f_6: t_65, f_7: t_66, f_8: t_67, f_9: t_68, f_10: t_69 };
x_71 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_48.clone(), x_70);
{ let __nm_s = x_55;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_72 = v_48.f_0.clone();
t_73 = __nm_cat(&*(Arc::<str>::from("define field ")), &*(t_72));
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(".")));
t_75 = v_49.f_0.clone();
t_76 = t_75.f_0.clone();
r_83 = __nm_cat(&*(t_74), &*(t_76));
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_77 = __f0.clone();
t_78 = v_48.f_0.clone();
t_79 = __nm_cat(&*(Arc::<str>::from("redefine field ")), &*(t_78));
t_80 = __nm_cat(&*(t_79), &*(Arc::<str>::from(".")));
t_81 = v_49.f_0.clone();
t_82 = t_81.f_0.clone();
r_83 = __nm_cat(&*(t_80), &*(t_82));
}
_ => {
__nm_trap();
}
}
}
t_84 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(r_83)) };
r_87 = Tstd_Tuple2_19b4253f { f_0: t_84, f_1: x_71 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_85 = __f0.clone();
t_86 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_85)) };
r_87 = Tstd_Tuple2_19b4253f { f_0: t_86, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_87;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
v_90 = __f2.clone();
v_91 = __f3.clone();
v_92 = __f4.clone();
v_93 = __f5.clone();
t_94 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_88.clone());
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_95 = __f0.clone();
t_96 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(v_91.clone(), v_92)) };
t_97 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_98 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_99 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_100 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_101 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
x_102 = Tstrata_types_FieldDef { f_0: v_89.clone(), f_1: v_90, f_2: t_96, f_3: v_93, f_4: 0u8, f_5: t_97, f_6: t_98, f_7: t_99, f_8: t_100, f_9: t_101 };
t_103 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_104 = v_95.f_2.clone();
x_105 = k_std_map_insert_26864234_u(t_103, t_104, v_89.clone(), x_102);
t_106 = v_95.f_0.clone();
t_107 = v_95.f_1.clone();
t_108 = v_95.f_3.clone();
t_109 = v_95.f_4.clone();
t_110 = v_95.f_5.clone();
t_111 = v_95.f_6.clone();
t_112 = v_95.f_7.clone();
t_113 = v_95.f_8.clone();
t_114 = v_95.f_9.clone();
t_115 = v_95.f_10.clone();
x_116 = Tstrata_types_ObjectTypeDef { f_0: t_106, f_1: t_107, f_2: x_105, f_3: t_108, f_4: t_109, f_5: t_110, f_6: t_111, f_7: t_112, f_8: t_113, f_9: t_114, f_10: t_115 };
x_117 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_88.clone(), x_116);
t_118 = v_88.f_0.clone();
t_119 = __nm_cat(&*(Arc::<str>::from("define relationship ")), &*(t_118));
t_120 = __nm_cat(&*(t_119), &*(Arc::<str>::from(".")));
t_121 = v_89.f_0.clone();
t_122 = __nm_cat(&*(t_120), &*(t_121));
t_123 = __nm_cat(&*(t_122), &*(Arc::<str>::from(" -> ")));
t_124 = v_91.f_0.clone();
t_125 = __nm_cat(&*(t_123), &*(t_124));
t_126 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_125)) };
r_129 = Tstd_Tuple2_19b4253f { f_0: t_126, f_1: x_117 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_127 = __f0.clone();
t_128 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_127)) };
r_129 = Tstd_Tuple2_19b4253f { f_0: t_128, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_129;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
t_132 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_130.clone());
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_133 = __f0.clone();
t_134 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_135 = v_133.f_2.clone();
t_136 = k_std_map_get_57f6cd71_u(t_134, t_135, v_131.clone());
{ let __nm_s = t_136;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_137 = v_130.f_0.clone();
t_138 = __nm_cat(&*(Arc::<str>::from("no field ")), &*(t_137));
t_139 = __nm_cat(&*(t_138), &*(Arc::<str>::from(".")));
t_140 = v_131.f_0.clone();
t_141 = __nm_cat(&*(t_139), &*(t_140));
t_142 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_141)) };
r_165 = Tstd_Tuple2_19b4253f { f_0: t_142, f_1: a0 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_143 = __f0.clone();
t_144 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_145 = v_133.f_2.clone();
x_146 = k_std_map_remove_d05eee02_u(t_144, t_145, v_131.clone());
t_147 = v_133.f_0.clone();
t_148 = v_133.f_1.clone();
t_149 = v_133.f_3.clone();
t_150 = v_133.f_4.clone();
t_151 = v_133.f_5.clone();
t_152 = v_133.f_6.clone();
t_153 = v_133.f_7.clone();
t_154 = v_133.f_8.clone();
t_155 = v_133.f_9.clone();
t_156 = v_133.f_10.clone();
x_157 = Tstrata_types_ObjectTypeDef { f_0: t_147, f_1: t_148, f_2: x_146, f_3: t_149, f_4: t_150, f_5: t_151, f_6: t_152, f_7: t_153, f_8: t_154, f_9: t_155, f_10: t_156 };
x_158 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_130.clone(), x_157);
t_159 = v_130.f_0.clone();
t_160 = __nm_cat(&*(Arc::<str>::from("remove field ")), &*(t_159));
t_161 = __nm_cat(&*(t_160), &*(Arc::<str>::from(".")));
t_162 = v_131.f_0.clone();
t_163 = __nm_cat(&*(t_161), &*(t_162));
t_164 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_163)) };
r_165 = Tstd_Tuple2_19b4253f { f_0: t_164, f_1: x_158 };
}
_ => {
__nm_trap();
}
}
}
r_168 = r_165;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_166 = __f0.clone();
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_166)) };
r_168 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_168;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_169 = __f0.clone();
v_170 = __f1.clone();
t_171 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_169.clone());
{ let __nm_s = t_171;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_172 = __f0.clone();
t_173 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_174 = v_172.f_3.clone();
t_175 = v_170.f_0.clone();
x_176 = k_std_map_insert_80dcbb37_u(t_173, t_174, t_175, v_170.clone());
t_177 = v_172.f_0.clone();
t_178 = v_172.f_1.clone();
t_179 = v_172.f_2.clone();
t_180 = v_172.f_4.clone();
t_181 = v_172.f_5.clone();
t_182 = v_172.f_6.clone();
t_183 = v_172.f_7.clone();
t_184 = v_172.f_8.clone();
t_185 = v_172.f_9.clone();
t_186 = v_172.f_10.clone();
x_187 = Tstrata_types_ObjectTypeDef { f_0: t_177, f_1: t_178, f_2: t_179, f_3: x_176, f_4: t_180, f_5: t_181, f_6: t_182, f_7: t_183, f_8: t_184, f_9: t_185, f_10: t_186 };
x_188 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_169.clone(), x_187);
t_189 = v_169.f_0.clone();
t_190 = __nm_cat(&*(Arc::<str>::from("define constraint ")), &*(t_189));
t_191 = __nm_cat(&*(t_190), &*(Arc::<str>::from(".")));
t_192 = v_170.f_0.clone();
t_193 = t_192.f_0.clone();
t_194 = __nm_cat(&*(t_191), &*(t_193));
t_195 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_194)) };
r_198 = Tstd_Tuple2_19b4253f { f_0: t_195, f_1: x_188 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_196 = __f0.clone();
t_197 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_196)) };
r_198 = Tstd_Tuple2_19b4253f { f_0: t_197, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_198;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_199 = __f0.clone();
v_200 = __f1.clone();
t_201 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_199.clone());
{ let __nm_s = t_201;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_202 = __f0.clone();
t_203 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_204 = v_202.f_3.clone();
t_205 = k_std_map_has_30de03b5_u(t_203, t_204, v_200.clone());
if (t_205) != 0 {
t_206 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_207 = v_202.f_3.clone();
x_208 = k_std_map_remove_86c1510a_u(t_206, t_207, v_200.clone());
t_209 = v_202.f_0.clone();
t_210 = v_202.f_1.clone();
t_211 = v_202.f_2.clone();
t_212 = v_202.f_4.clone();
t_213 = v_202.f_5.clone();
t_214 = v_202.f_6.clone();
t_215 = v_202.f_7.clone();
t_216 = v_202.f_8.clone();
t_217 = v_202.f_9.clone();
t_218 = v_202.f_10.clone();
x_219 = Tstrata_types_ObjectTypeDef { f_0: t_209, f_1: t_210, f_2: t_211, f_3: x_208, f_4: t_212, f_5: t_213, f_6: t_214, f_7: t_215, f_8: t_216, f_9: t_217, f_10: t_218 };
x_220 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_199.clone(), x_219);
t_221 = v_199.f_0.clone();
t_222 = __nm_cat(&*(Arc::<str>::from("remove constraint ")), &*(t_221));
t_223 = __nm_cat(&*(t_222), &*(Arc::<str>::from(".")));
t_224 = v_200.f_0.clone();
t_225 = __nm_cat(&*(t_223), &*(t_224));
t_226 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_225)) };
r_233 = Tstd_Tuple2_19b4253f { f_0: t_226, f_1: x_220 };
} else {
t_227 = v_199.f_0.clone();
t_228 = __nm_cat(&*(Arc::<str>::from("no constraint ")), &*(t_227));
t_229 = __nm_cat(&*(t_228), &*(Arc::<str>::from(".")));
t_230 = v_200.f_0.clone();
t_231 = __nm_cat(&*(t_229), &*(t_230));
t_232 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_231)) };
r_233 = Tstd_Tuple2_19b4253f { f_0: t_232, f_1: a0 };
}
r_236 = r_233;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_234 = __f0.clone();
t_235 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_234)) };
r_236 = Tstd_Tuple2_19b4253f { f_0: t_235, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_236;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_237 = __f0.clone();
t_238 = v_237.f_0.clone();
t_239 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_240 = k_strata_types_RoleId_eq_72a603d0_u(t_238, t_239);
t_241 = v_237.f_0.clone();
t_242 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_243 = k_strata_types_RoleId_eq_72a603d0_u(t_241, t_242);
t_244 = ((t_240) | (t_243));
if (t_244) != 0 {
t_245 = v_237.f_0.clone();
t_246 = t_245.f_0.clone();
t_247 = __nm_cat(&*(t_246), &*(Arc::<str>::from(" is built in")));
t_248 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_247)) };
r_282 = Tstd_Tuple2_19b4253f { f_0: t_248, f_1: a0 };
} else {
t_249 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_250 = a0.f_2.clone();
t_251 = v_237.f_0.clone();
x_252 = k_std_map_insert_db10e161_u(t_249, t_250, t_251, v_237.clone());
t_253 = v_237.f_0.clone();
t_254 = t_253.f_0.clone();
t_255 = __nm_cat(&*(Arc::<str>::from("define role ")), &*(t_254));
t_256 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_255)) };
t_257 = a0.f_0.clone();
t_258 = a0.f_1.clone();
t_259 = a0.f_3.clone();
t_260 = a0.f_4.clone();
t_261 = a0.f_5.clone();
t_262 = a0.f_6.clone();
t_263 = a0.f_7.clone();
t_264 = a0.f_8.clone();
t_265 = a0.f_9.clone();
t_266 = a0.f_10.clone();
t_267 = a0.f_11.clone();
t_268 = a0.f_12.clone();
t_269 = a0.f_13.clone();
t_270 = a0.f_14.clone();
t_271 = a0.f_15.clone();
t_272 = a0.f_16.clone();
t_273 = a0.f_17.clone();
t_274 = a0.f_18.clone();
t_275 = a0.f_19.clone();
t_276 = a0.f_20.clone();
t_277 = a0.f_21.clone();
t_278 = a0.f_22.clone();
t_279 = a0.f_23.clone();
t_280 = a0.f_24.clone();
t_281 = Tstrata_types_TenantSchema { f_0: t_257, f_1: t_258, f_2: x_252, f_3: t_259, f_4: t_260, f_5: t_261, f_6: t_262, f_7: t_263, f_8: t_264, f_9: t_265, f_10: t_266, f_11: t_267, f_12: t_268, f_13: t_269, f_14: t_270, f_15: t_271, f_16: t_272, f_17: t_273, f_18: t_274, f_19: t_275, f_20: t_276, f_21: t_277, f_22: t_278, f_23: t_279, f_24: t_280 };
r_282 = Tstd_Tuple2_19b4253f { f_0: t_256, f_1: t_281 };
}
r_1626 = r_282;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_283 = __f0.clone();
v_284 = __f1.clone();
t_285 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_286 = a0.f_2.clone();
t_287 = k_std_map_has_17017063_u(t_285, t_286, v_283.clone());
if (t_287) != 0 {
t_288 = v_283.f_0.clone();
t_289 = __nm_cat(&*(Arc::<str>::from("define permissions of role ")), &*(t_288));
t_290 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_289)) };
t_291 = k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u(a0, v_283, v_284);
r_295 = Tstd_Tuple2_19b4253f { f_0: t_290, f_1: t_291 };
} else {
t_292 = v_283.f_0.clone();
t_293 = __nm_cat(&*(Arc::<str>::from("no role ")), &*(t_292));
t_294 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_293)) };
r_295 = Tstd_Tuple2_19b4253f { f_0: t_294, f_1: a0 };
}
r_1626 = r_295;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_296 = __f0.clone();
t_297 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_298 = a0.f_6.clone();
t_299 = v_296.f_0.clone();
x_300 = k_std_map_insert_aa836071_u(t_297, t_298, t_299, v_296.clone());
t_301 = v_296.f_0.clone();
t_302 = t_301.f_0.clone();
t_303 = __nm_cat(&*(Arc::<str>::from("define policy ")), &*(t_302));
t_304 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_303)) };
t_305 = a0.f_0.clone();
t_306 = a0.f_1.clone();
t_307 = a0.f_2.clone();
t_308 = a0.f_3.clone();
t_309 = a0.f_4.clone();
t_310 = a0.f_5.clone();
t_311 = a0.f_7.clone();
t_312 = a0.f_8.clone();
t_313 = a0.f_9.clone();
t_314 = a0.f_10.clone();
t_315 = a0.f_11.clone();
t_316 = a0.f_12.clone();
t_317 = a0.f_13.clone();
t_318 = a0.f_14.clone();
t_319 = a0.f_15.clone();
t_320 = a0.f_16.clone();
t_321 = a0.f_17.clone();
t_322 = a0.f_18.clone();
t_323 = a0.f_19.clone();
t_324 = a0.f_20.clone();
t_325 = a0.f_21.clone();
t_326 = a0.f_22.clone();
t_327 = a0.f_23.clone();
t_328 = a0.f_24.clone();
t_329 = Tstrata_types_TenantSchema { f_0: t_305, f_1: t_306, f_2: t_307, f_3: t_308, f_4: t_309, f_5: t_310, f_6: x_300, f_7: t_311, f_8: t_312, f_9: t_313, f_10: t_314, f_11: t_315, f_12: t_316, f_13: t_317, f_14: t_318, f_15: t_319, f_16: t_320, f_17: t_321, f_18: t_322, f_19: t_323, f_20: t_324, f_21: t_325, f_22: t_326, f_23: t_327, f_24: t_328 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_304, f_1: t_329 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_330 = __f0.clone();
t_331 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_332 = a0.f_6.clone();
t_333 = k_std_map_has_de378564_u(t_331, t_332, v_330.clone());
if (t_333) != 0 {
t_334 = v_330.f_0.clone();
t_335 = __nm_cat(&*(Arc::<str>::from("remove policy ")), &*(t_334));
t_336 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_335)) };
t_337 = a0.f_0.clone();
t_338 = a0.f_1.clone();
t_339 = a0.f_2.clone();
t_340 = a0.f_3.clone();
t_341 = a0.f_4.clone();
t_342 = a0.f_5.clone();
t_343 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_344 = a0.f_6.clone();
t_345 = k_std_map_remove_fc451507_u(t_343, t_344, v_330);
t_346 = a0.f_7.clone();
t_347 = a0.f_8.clone();
t_348 = a0.f_9.clone();
t_349 = a0.f_10.clone();
t_350 = a0.f_11.clone();
t_351 = a0.f_12.clone();
t_352 = a0.f_13.clone();
t_353 = a0.f_14.clone();
t_354 = a0.f_15.clone();
t_355 = a0.f_16.clone();
t_356 = a0.f_17.clone();
t_357 = a0.f_18.clone();
t_358 = a0.f_19.clone();
t_359 = a0.f_20.clone();
t_360 = a0.f_21.clone();
t_361 = a0.f_22.clone();
t_362 = a0.f_23.clone();
t_363 = a0.f_24.clone();
t_364 = Tstrata_types_TenantSchema { f_0: t_337, f_1: t_338, f_2: t_339, f_3: t_340, f_4: t_341, f_5: t_342, f_6: t_345, f_7: t_346, f_8: t_347, f_9: t_348, f_10: t_349, f_11: t_350, f_12: t_351, f_13: t_352, f_14: t_353, f_15: t_354, f_16: t_355, f_17: t_356, f_18: t_357, f_19: t_358, f_20: t_359, f_21: t_360, f_22: t_361, f_23: t_362, f_24: t_363 };
r_368 = Tstd_Tuple2_19b4253f { f_0: t_336, f_1: t_364 };
} else {
t_365 = v_330.f_0.clone();
t_366 = __nm_cat(&*(Arc::<str>::from("no policy ")), &*(t_365));
t_367 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_366)) };
r_368 = Tstd_Tuple2_19b4253f { f_0: t_367, f_1: a0 };
}
r_1626 = r_368;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_369 = __f0.clone();
t_370 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_371 = a0.f_7.clone();
t_372 = v_369.f_0.clone();
x_373 = k_std_map_insert_55485417_u(t_370, t_371, t_372, v_369.clone());
t_374 = v_369.f_0.clone();
t_375 = t_374.f_0.clone();
t_376 = __nm_cat(&*(Arc::<str>::from("define workflow ")), &*(t_375));
t_377 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_376)) };
t_378 = a0.f_0.clone();
t_379 = a0.f_1.clone();
t_380 = a0.f_2.clone();
t_381 = a0.f_3.clone();
t_382 = a0.f_4.clone();
t_383 = a0.f_5.clone();
t_384 = a0.f_6.clone();
t_385 = a0.f_8.clone();
t_386 = a0.f_9.clone();
t_387 = a0.f_10.clone();
t_388 = a0.f_11.clone();
t_389 = a0.f_12.clone();
t_390 = a0.f_13.clone();
t_391 = a0.f_14.clone();
t_392 = a0.f_15.clone();
t_393 = a0.f_16.clone();
t_394 = a0.f_17.clone();
t_395 = a0.f_18.clone();
t_396 = a0.f_19.clone();
t_397 = a0.f_20.clone();
t_398 = a0.f_21.clone();
t_399 = a0.f_22.clone();
t_400 = a0.f_23.clone();
t_401 = a0.f_24.clone();
t_402 = Tstrata_types_TenantSchema { f_0: t_378, f_1: t_379, f_2: t_380, f_3: t_381, f_4: t_382, f_5: t_383, f_6: t_384, f_7: x_373, f_8: t_385, f_9: t_386, f_10: t_387, f_11: t_388, f_12: t_389, f_13: t_390, f_14: t_391, f_15: t_392, f_16: t_393, f_17: t_394, f_18: t_395, f_19: t_396, f_20: t_397, f_21: t_398, f_22: t_399, f_23: t_400, f_24: t_401 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_377, f_1: t_402 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_403 = __f0.clone();
t_404 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_405 = a0.f_7.clone();
t_406 = k_std_map_has_7cb01060_u(t_404, t_405, v_403.clone());
if (t_406) != 0 {
t_407 = v_403.f_0.clone();
t_408 = __nm_cat(&*(Arc::<str>::from("remove workflow ")), &*(t_407));
t_409 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_408)) };
t_410 = a0.f_0.clone();
t_411 = a0.f_1.clone();
t_412 = a0.f_2.clone();
t_413 = a0.f_3.clone();
t_414 = a0.f_4.clone();
t_415 = a0.f_5.clone();
t_416 = a0.f_6.clone();
t_417 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_418 = a0.f_7.clone();
t_419 = k_std_map_remove_42f33e69_u(t_417, t_418, v_403);
t_420 = a0.f_8.clone();
t_421 = a0.f_9.clone();
t_422 = a0.f_10.clone();
t_423 = a0.f_11.clone();
t_424 = a0.f_12.clone();
t_425 = a0.f_13.clone();
t_426 = a0.f_14.clone();
t_427 = a0.f_15.clone();
t_428 = a0.f_16.clone();
t_429 = a0.f_17.clone();
t_430 = a0.f_18.clone();
t_431 = a0.f_19.clone();
t_432 = a0.f_20.clone();
t_433 = a0.f_21.clone();
t_434 = a0.f_22.clone();
t_435 = a0.f_23.clone();
t_436 = a0.f_24.clone();
t_437 = Tstrata_types_TenantSchema { f_0: t_410, f_1: t_411, f_2: t_412, f_3: t_413, f_4: t_414, f_5: t_415, f_6: t_416, f_7: t_419, f_8: t_420, f_9: t_421, f_10: t_422, f_11: t_423, f_12: t_424, f_13: t_425, f_14: t_426, f_15: t_427, f_16: t_428, f_17: t_429, f_18: t_430, f_19: t_431, f_20: t_432, f_21: t_433, f_22: t_434, f_23: t_435, f_24: t_436 };
r_441 = Tstd_Tuple2_19b4253f { f_0: t_409, f_1: t_437 };
} else {
t_438 = v_403.f_0.clone();
t_439 = __nm_cat(&*(Arc::<str>::from("no workflow ")), &*(t_438));
t_440 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_439)) };
r_441 = Tstd_Tuple2_19b4253f { f_0: t_440, f_1: a0 };
}
r_1626 = r_441;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_442 = __f0.clone();
t_443 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_444 = a0.f_8.clone();
t_445 = v_442.f_0.clone();
x_446 = k_std_map_insert_484331b6_u(t_443, t_444, t_445, v_442.clone());
t_447 = v_442.f_0.clone();
t_448 = t_447.f_0.clone();
t_449 = __nm_cat(&*(Arc::<str>::from("define query ")), &*(t_448));
t_450 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_449)) };
t_451 = a0.f_0.clone();
t_452 = a0.f_1.clone();
t_453 = a0.f_2.clone();
t_454 = a0.f_3.clone();
t_455 = a0.f_4.clone();
t_456 = a0.f_5.clone();
t_457 = a0.f_6.clone();
t_458 = a0.f_7.clone();
t_459 = a0.f_9.clone();
t_460 = a0.f_10.clone();
t_461 = a0.f_11.clone();
t_462 = a0.f_12.clone();
t_463 = a0.f_13.clone();
t_464 = a0.f_14.clone();
t_465 = a0.f_15.clone();
t_466 = a0.f_16.clone();
t_467 = a0.f_17.clone();
t_468 = a0.f_18.clone();
t_469 = a0.f_19.clone();
t_470 = a0.f_20.clone();
t_471 = a0.f_21.clone();
t_472 = a0.f_22.clone();
t_473 = a0.f_23.clone();
t_474 = a0.f_24.clone();
t_475 = Tstrata_types_TenantSchema { f_0: t_451, f_1: t_452, f_2: t_453, f_3: t_454, f_4: t_455, f_5: t_456, f_6: t_457, f_7: t_458, f_8: x_446, f_9: t_459, f_10: t_460, f_11: t_461, f_12: t_462, f_13: t_463, f_14: t_464, f_15: t_465, f_16: t_466, f_17: t_467, f_18: t_468, f_19: t_469, f_20: t_470, f_21: t_471, f_22: t_472, f_23: t_473, f_24: t_474 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_450, f_1: t_475 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_476 = __f0.clone();
t_477 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_478 = a0.f_8.clone();
t_479 = k_std_map_has_68c960c3_u(t_477, t_478, v_476.clone());
if (t_479) != 0 {
t_480 = v_476.f_0.clone();
t_481 = __nm_cat(&*(Arc::<str>::from("remove query ")), &*(t_480));
t_482 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_481)) };
t_483 = a0.f_0.clone();
t_484 = a0.f_1.clone();
t_485 = a0.f_2.clone();
t_486 = a0.f_3.clone();
t_487 = a0.f_4.clone();
t_488 = a0.f_5.clone();
t_489 = a0.f_6.clone();
t_490 = a0.f_7.clone();
t_491 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_492 = a0.f_8.clone();
t_493 = k_std_map_remove_efe48f0d_u(t_491, t_492, v_476);
t_494 = a0.f_9.clone();
t_495 = a0.f_10.clone();
t_496 = a0.f_11.clone();
t_497 = a0.f_12.clone();
t_498 = a0.f_13.clone();
t_499 = a0.f_14.clone();
t_500 = a0.f_15.clone();
t_501 = a0.f_16.clone();
t_502 = a0.f_17.clone();
t_503 = a0.f_18.clone();
t_504 = a0.f_19.clone();
t_505 = a0.f_20.clone();
t_506 = a0.f_21.clone();
t_507 = a0.f_22.clone();
t_508 = a0.f_23.clone();
t_509 = a0.f_24.clone();
t_510 = Tstrata_types_TenantSchema { f_0: t_483, f_1: t_484, f_2: t_485, f_3: t_486, f_4: t_487, f_5: t_488, f_6: t_489, f_7: t_490, f_8: t_493, f_9: t_494, f_10: t_495, f_11: t_496, f_12: t_497, f_13: t_498, f_14: t_499, f_15: t_500, f_16: t_501, f_17: t_502, f_18: t_503, f_19: t_504, f_20: t_505, f_21: t_506, f_22: t_507, f_23: t_508, f_24: t_509 };
r_514 = Tstd_Tuple2_19b4253f { f_0: t_482, f_1: t_510 };
} else {
t_511 = v_476.f_0.clone();
t_512 = __nm_cat(&*(Arc::<str>::from("no query ")), &*(t_511));
t_513 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_512)) };
r_514 = Tstd_Tuple2_19b4253f { f_0: t_513, f_1: a0 };
}
r_1626 = r_514;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_515 = __f0.clone();
t_516 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_517 = a0.f_9.clone();
t_518 = v_515.f_0.clone();
x_519 = k_std_map_insert_7a2e7165_u(t_516, t_517, t_518, v_515.clone());
t_520 = v_515.f_0.clone();
t_521 = t_520.f_0.clone();
t_522 = __nm_cat(&*(Arc::<str>::from("define view ")), &*(t_521));
t_523 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_522)) };
t_524 = a0.f_0.clone();
t_525 = a0.f_1.clone();
t_526 = a0.f_2.clone();
t_527 = a0.f_3.clone();
t_528 = a0.f_4.clone();
t_529 = a0.f_5.clone();
t_530 = a0.f_6.clone();
t_531 = a0.f_7.clone();
t_532 = a0.f_8.clone();
t_533 = a0.f_10.clone();
t_534 = a0.f_11.clone();
t_535 = a0.f_12.clone();
t_536 = a0.f_13.clone();
t_537 = a0.f_14.clone();
t_538 = a0.f_15.clone();
t_539 = a0.f_16.clone();
t_540 = a0.f_17.clone();
t_541 = a0.f_18.clone();
t_542 = a0.f_19.clone();
t_543 = a0.f_20.clone();
t_544 = a0.f_21.clone();
t_545 = a0.f_22.clone();
t_546 = a0.f_23.clone();
t_547 = a0.f_24.clone();
t_548 = Tstrata_types_TenantSchema { f_0: t_524, f_1: t_525, f_2: t_526, f_3: t_527, f_4: t_528, f_5: t_529, f_6: t_530, f_7: t_531, f_8: t_532, f_9: x_519, f_10: t_533, f_11: t_534, f_12: t_535, f_13: t_536, f_14: t_537, f_15: t_538, f_16: t_539, f_17: t_540, f_18: t_541, f_19: t_542, f_20: t_543, f_21: t_544, f_22: t_545, f_23: t_546, f_24: t_547 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_523, f_1: t_548 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_549 = __f0.clone();
t_550 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_551 = a0.f_9.clone();
t_552 = k_std_map_has_eacd6021_u(t_550, t_551, v_549.clone());
if (t_552) != 0 {
t_553 = v_549.f_0.clone();
t_554 = __nm_cat(&*(Arc::<str>::from("remove view ")), &*(t_553));
t_555 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_554)) };
t_556 = a0.f_0.clone();
t_557 = a0.f_1.clone();
t_558 = a0.f_2.clone();
t_559 = a0.f_3.clone();
t_560 = a0.f_4.clone();
t_561 = a0.f_5.clone();
t_562 = a0.f_6.clone();
t_563 = a0.f_7.clone();
t_564 = a0.f_8.clone();
t_565 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_566 = a0.f_9.clone();
t_567 = k_std_map_remove_bd8bf77f_u(t_565, t_566, v_549);
t_568 = a0.f_10.clone();
t_569 = a0.f_11.clone();
t_570 = a0.f_12.clone();
t_571 = a0.f_13.clone();
t_572 = a0.f_14.clone();
t_573 = a0.f_15.clone();
t_574 = a0.f_16.clone();
t_575 = a0.f_17.clone();
t_576 = a0.f_18.clone();
t_577 = a0.f_19.clone();
t_578 = a0.f_20.clone();
t_579 = a0.f_21.clone();
t_580 = a0.f_22.clone();
t_581 = a0.f_23.clone();
t_582 = a0.f_24.clone();
t_583 = Tstrata_types_TenantSchema { f_0: t_556, f_1: t_557, f_2: t_558, f_3: t_559, f_4: t_560, f_5: t_561, f_6: t_562, f_7: t_563, f_8: t_564, f_9: t_567, f_10: t_568, f_11: t_569, f_12: t_570, f_13: t_571, f_14: t_572, f_15: t_573, f_16: t_574, f_17: t_575, f_18: t_576, f_19: t_577, f_20: t_578, f_21: t_579, f_22: t_580, f_23: t_581, f_24: t_582 };
r_587 = Tstd_Tuple2_19b4253f { f_0: t_555, f_1: t_583 };
} else {
t_584 = v_549.f_0.clone();
t_585 = __nm_cat(&*(Arc::<str>::from("no view ")), &*(t_584));
t_586 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_585)) };
r_587 = Tstd_Tuple2_19b4253f { f_0: t_586, f_1: a0 };
}
r_1626 = r_587;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_588 = __f0.clone();
t_589 = a0.f_10.clone();
{ let __nm_s = t_589;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
t_590 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_591 = k_std_map_empty_2954f082();
t_592 = v_588.f_0.clone();
t_593 = k_std_map_insert_c0c5a642_u(t_590, t_591, t_592, v_588.clone());
r_598 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C1(t_593)) };
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_594 = __f0.clone();
t_595 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_596 = v_588.f_0.clone();
t_597 = k_std_map_insert_c0c5a642_u(t_595, v_594, t_596, v_588.clone());
r_598 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C1(t_597)) };
}
_ => {
__nm_trap();
}
}
}
x_599 = r_598;
t_600 = v_588.f_0.clone();
t_601 = t_600.f_0.clone();
t_602 = __nm_cat(&*(Arc::<str>::from("define trigger ")), &*(t_601));
t_603 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_602)) };
t_604 = a0.f_0.clone();
t_605 = a0.f_1.clone();
t_606 = a0.f_2.clone();
t_607 = a0.f_3.clone();
t_608 = a0.f_4.clone();
t_609 = a0.f_5.clone();
t_610 = a0.f_6.clone();
t_611 = a0.f_7.clone();
t_612 = a0.f_8.clone();
t_613 = a0.f_9.clone();
t_614 = a0.f_11.clone();
t_615 = a0.f_12.clone();
t_616 = a0.f_13.clone();
t_617 = a0.f_14.clone();
t_618 = a0.f_15.clone();
t_619 = a0.f_16.clone();
t_620 = a0.f_17.clone();
t_621 = a0.f_18.clone();
t_622 = a0.f_19.clone();
t_623 = a0.f_20.clone();
t_624 = a0.f_21.clone();
t_625 = a0.f_22.clone();
t_626 = a0.f_23.clone();
t_627 = a0.f_24.clone();
t_628 = Tstrata_types_TenantSchema { f_0: t_604, f_1: t_605, f_2: t_606, f_3: t_607, f_4: t_608, f_5: t_609, f_6: t_610, f_7: t_611, f_8: t_612, f_9: t_613, f_10: x_599, f_11: t_614, f_12: t_615, f_13: t_616, f_14: t_617, f_15: t_618, f_16: t_619, f_17: t_620, f_18: t_621, f_19: t_622, f_20: t_623, f_21: t_624, f_22: t_625, f_23: t_626, f_24: t_627 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_603, f_1: t_628 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_629 = __f0.clone();
t_630 = a0.f_10.clone();
{ let __nm_s = t_630;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_633 = Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C0) };
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_631 = __f0.clone();
t_632 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
r_633 = k_std_map_get_09e8d271_u(t_632, v_631, v_629.clone());
}
_ => {
__nm_trap();
}
}
}
x_634 = r_633;
t_635 = a0.f_10.clone();
{ let __nm_s = t_635;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_643 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) };
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_636 = __f0.clone();
t_637 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
x_638 = k_std_map_remove_9b64e575_u(t_637, v_636, v_629.clone());
t_639 = k_std_map_size_8d6fbd6d(x_638.clone());
t_640 = Big::S(0i64);
t_641 = __nm_beq(t_639, t_640);
if (t_641) != 0 {
r_642 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) };
} else {
r_642 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C1(x_638)) };
}
r_643 = r_642;
}
_ => {
__nm_trap();
}
}
}
x_644 = r_643;
{ let __nm_s = x_634;
match &*__nm_s.v {
__nm_Tstd_Option_39bada3f::C0 => {
t_645 = v_629.f_0.clone();
t_646 = __nm_cat(&*(Arc::<str>::from("no trigger ")), &*(t_645));
t_647 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_646)) };
t_648 = a0.f_0.clone();
t_649 = a0.f_1.clone();
t_650 = a0.f_2.clone();
t_651 = a0.f_3.clone();
t_652 = a0.f_4.clone();
t_653 = a0.f_5.clone();
t_654 = a0.f_6.clone();
t_655 = a0.f_7.clone();
t_656 = a0.f_8.clone();
t_657 = a0.f_9.clone();
t_658 = a0.f_11.clone();
t_659 = a0.f_12.clone();
t_660 = a0.f_13.clone();
t_661 = a0.f_14.clone();
t_662 = a0.f_15.clone();
t_663 = a0.f_16.clone();
t_664 = a0.f_17.clone();
t_665 = a0.f_18.clone();
t_666 = a0.f_19.clone();
t_667 = a0.f_20.clone();
t_668 = a0.f_21.clone();
t_669 = a0.f_22.clone();
t_670 = a0.f_23.clone();
t_671 = a0.f_24.clone();
t_672 = Tstrata_types_TenantSchema { f_0: t_648, f_1: t_649, f_2: t_650, f_3: t_651, f_4: t_652, f_5: t_653, f_6: t_654, f_7: t_655, f_8: t_656, f_9: t_657, f_10: x_644, f_11: t_658, f_12: t_659, f_13: t_660, f_14: t_661, f_15: t_662, f_16: t_663, f_17: t_664, f_18: t_665, f_19: t_666, f_20: t_667, f_21: t_668, f_22: t_669, f_23: t_670, f_24: t_671 };
r_702 = Tstd_Tuple2_19b4253f { f_0: t_647, f_1: t_672 };
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
v_673 = __f0.clone();
t_674 = v_629.f_0.clone();
t_675 = __nm_cat(&*(Arc::<str>::from("remove trigger ")), &*(t_674));
t_676 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_675)) };
t_677 = a0.f_0.clone();
t_678 = a0.f_1.clone();
t_679 = a0.f_2.clone();
t_680 = a0.f_3.clone();
t_681 = a0.f_4.clone();
t_682 = a0.f_5.clone();
t_683 = a0.f_6.clone();
t_684 = a0.f_7.clone();
t_685 = a0.f_8.clone();
t_686 = a0.f_9.clone();
t_687 = a0.f_11.clone();
t_688 = a0.f_12.clone();
t_689 = a0.f_13.clone();
t_690 = a0.f_14.clone();
t_691 = a0.f_15.clone();
t_692 = a0.f_16.clone();
t_693 = a0.f_17.clone();
t_694 = a0.f_18.clone();
t_695 = a0.f_19.clone();
t_696 = a0.f_20.clone();
t_697 = a0.f_21.clone();
t_698 = a0.f_22.clone();
t_699 = a0.f_23.clone();
t_700 = a0.f_24.clone();
t_701 = Tstrata_types_TenantSchema { f_0: t_677, f_1: t_678, f_2: t_679, f_3: t_680, f_4: t_681, f_5: t_682, f_6: t_683, f_7: t_684, f_8: t_685, f_9: t_686, f_10: x_644, f_11: t_687, f_12: t_688, f_13: t_689, f_14: t_690, f_15: t_691, f_16: t_692, f_17: t_693, f_18: t_694, f_19: t_695, f_20: t_696, f_21: t_697, f_22: t_698, f_23: t_699, f_24: t_700 };
r_702 = Tstd_Tuple2_19b4253f { f_0: t_676, f_1: t_701 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_702;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_703 = __f0.clone();
t_704 = a0.f_11.clone();
{ let __nm_s = t_704;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
t_705 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_706 = k_std_map_empty_6e5998d2();
t_707 = v_703.f_0.clone();
t_708 = k_std_map_insert_7e1520b1_u(t_705, t_706, t_707, v_703.clone());
r_713 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(t_708)) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_709 = __f0.clone();
t_710 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_711 = v_703.f_0.clone();
t_712 = k_std_map_insert_7e1520b1_u(t_710, v_709, t_711, v_703.clone());
r_713 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(t_712)) };
}
_ => {
__nm_trap();
}
}
}
x_714 = r_713;
t_715 = v_703.f_0.clone();
t_716 = t_715.f_0.clone();
t_717 = __nm_cat(&*(Arc::<str>::from("define automation ")), &*(t_716));
t_718 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_717)) };
t_719 = a0.f_0.clone();
t_720 = a0.f_1.clone();
t_721 = a0.f_2.clone();
t_722 = a0.f_3.clone();
t_723 = a0.f_4.clone();
t_724 = a0.f_5.clone();
t_725 = a0.f_6.clone();
t_726 = a0.f_7.clone();
t_727 = a0.f_8.clone();
t_728 = a0.f_9.clone();
t_729 = a0.f_10.clone();
t_730 = a0.f_12.clone();
t_731 = a0.f_13.clone();
t_732 = a0.f_14.clone();
t_733 = a0.f_15.clone();
t_734 = a0.f_16.clone();
t_735 = a0.f_17.clone();
t_736 = a0.f_18.clone();
t_737 = a0.f_19.clone();
t_738 = a0.f_20.clone();
t_739 = a0.f_21.clone();
t_740 = a0.f_22.clone();
t_741 = a0.f_23.clone();
t_742 = a0.f_24.clone();
t_743 = Tstrata_types_TenantSchema { f_0: t_719, f_1: t_720, f_2: t_721, f_3: t_722, f_4: t_723, f_5: t_724, f_6: t_725, f_7: t_726, f_8: t_727, f_9: t_728, f_10: t_729, f_11: x_714, f_12: t_730, f_13: t_731, f_14: t_732, f_15: t_733, f_16: t_734, f_17: t_735, f_18: t_736, f_19: t_737, f_20: t_738, f_21: t_739, f_22: t_740, f_23: t_741, f_24: t_742 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_718, f_1: t_743 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_744 = __f0.clone();
t_745 = a0.f_11.clone();
{ let __nm_s = t_745;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_748 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_746 = __f0.clone();
t_747 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_748 = k_std_map_has_c4ce051a_u(t_747, v_746, v_744.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_748) != 0 {
t_749 = a0.f_10.clone();
{ let __nm_s = t_749;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_751 = Arc::new(Vec::<Tstrata_types_TriggerDef>::new());
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_750 = __f0.clone();
r_751 = k_std_map_values_bef05adb(v_750);
}
_ => {
__nm_trap();
}
}
}
t_752 = Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C0) };
t_753 = t_752;
t_755 = 0u64;
t_756 = (r_751.len() as u64);
'l_L_757: loop {
__nm_tick("strata.kernel.transition.apply_change");
if ((((t_755) >= (t_756)) as u8)) != 0 {
break 'l_L_757;
} else {
}
t_754 = r_751[__nm_ix(t_755)].clone();
{ let __nm_s = t_753.clone();
match &*__nm_s.v {
__nm_Tstd_Option_39bada3f::C0 => {
t_758 = t_754.f_3.clone();
t_759 = k_strata_types_WorkflowId_eq_48098d37_u(t_758, v_744.clone());
if (t_759) != 0 {
r_760 = Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C1(t_754)) };
} else {
r_760 = Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C0) };
}
r_762 = r_760;
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
v_761 = __f0.clone();
r_762 = t_753;
}
_ => {
__nm_trap();
}
}
}
t_753 = r_762;
t_755 = (t_755).wrapping_add(1u64);
}
x_763 = t_753;
{ let __nm_s = x_763;
match &*__nm_s.v {
__nm_Tstd_Option_39bada3f::C0 => {
t_764 = a0.f_11.clone();
{ let __nm_s = t_764;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_767 = Tstd_Option_83b42bd5 { v: Arc::new(__nm_Tstd_Option_83b42bd5::C0) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_765 = __f0.clone();
t_766 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_767 = k_std_map_get_6bbdd595_u(t_766, v_765, v_744.clone());
}
_ => {
__nm_trap();
}
}
}
x_768 = r_767;
t_769 = a0.f_11.clone();
{ let __nm_s = t_769;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_777 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_770 = __f0.clone();
t_771 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
x_772 = k_std_map_remove_5366be11_u(t_771, v_770, v_744.clone());
t_773 = k_std_map_size_af0dfc35(x_772.clone());
t_774 = Big::S(0i64);
t_775 = __nm_beq(t_773, t_774);
if (t_775) != 0 {
r_776 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) };
} else {
r_776 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(x_772)) };
}
r_777 = r_776;
}
_ => {
__nm_trap();
}
}
}
x_778 = r_777;
t_779 = v_744.f_0.clone();
t_780 = __nm_cat(&*(Arc::<str>::from("remove automation ")), &*(t_779));
t_781 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_780)) };
t_782 = a0.f_0.clone();
t_783 = a0.f_1.clone();
t_784 = a0.f_2.clone();
t_785 = a0.f_3.clone();
t_786 = a0.f_4.clone();
t_787 = a0.f_5.clone();
t_788 = a0.f_6.clone();
t_789 = a0.f_7.clone();
t_790 = a0.f_8.clone();
t_791 = a0.f_9.clone();
t_792 = a0.f_10.clone();
t_793 = a0.f_12.clone();
t_794 = a0.f_13.clone();
t_795 = a0.f_14.clone();
t_796 = a0.f_15.clone();
t_797 = a0.f_16.clone();
t_798 = a0.f_17.clone();
t_799 = a0.f_18.clone();
t_800 = a0.f_19.clone();
t_801 = a0.f_20.clone();
t_802 = a0.f_21.clone();
t_803 = a0.f_22.clone();
t_804 = a0.f_23.clone();
t_805 = a0.f_24.clone();
t_806 = Tstrata_types_TenantSchema { f_0: t_782, f_1: t_783, f_2: t_784, f_3: t_785, f_4: t_786, f_5: t_787, f_6: t_788, f_7: t_789, f_8: t_790, f_9: t_791, f_10: t_792, f_11: x_778, f_12: t_793, f_13: t_794, f_14: t_795, f_15: t_796, f_16: t_797, f_17: t_798, f_18: t_799, f_19: t_800, f_20: t_801, f_21: t_802, f_22: t_803, f_23: t_804, f_24: t_805 };
r_815 = Tstd_Tuple2_19b4253f { f_0: t_781, f_1: t_806 };
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
v_807 = __f0.clone();
t_808 = v_744.f_0.clone();
t_809 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_808));
t_810 = __nm_cat(&*(t_809), &*(Arc::<str>::from(" is named by trigger ")));
t_811 = v_807.f_0.clone();
t_812 = t_811.f_0.clone();
t_813 = __nm_cat(&*(t_810), &*(t_812));
t_814 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_813)) };
r_815 = Tstd_Tuple2_19b4253f { f_0: t_814, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_819 = r_815;
} else {
t_816 = v_744.f_0.clone();
t_817 = __nm_cat(&*(Arc::<str>::from("no automation ")), &*(t_816));
t_818 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_817)) };
r_819 = Tstd_Tuple2_19b4253f { f_0: t_818, f_1: a0 };
}
r_1626 = r_819;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_820 = __f0.clone();
t_821 = a0.f_12.clone();
{ let __nm_s = t_821;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
t_822 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_823 = k_std_map_empty_40674507();
t_824 = v_820.f_0.clone();
t_825 = k_std_map_insert_80c0a0e4_u(t_822, t_823, t_824, v_820.clone());
r_830 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C1(t_825)) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_826 = __f0.clone();
t_827 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_828 = v_820.f_0.clone();
t_829 = k_std_map_insert_80c0a0e4_u(t_827, v_826, t_828, v_820.clone());
r_830 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C1(t_829)) };
}
_ => {
__nm_trap();
}
}
}
x_831 = r_830;
t_832 = v_820.f_0.clone();
t_833 = t_832.f_0.clone();
t_834 = __nm_cat(&*(Arc::<str>::from("define operation ")), &*(t_833));
t_835 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_834)) };
t_836 = a0.f_0.clone();
t_837 = a0.f_1.clone();
t_838 = a0.f_2.clone();
t_839 = a0.f_3.clone();
t_840 = a0.f_4.clone();
t_841 = a0.f_5.clone();
t_842 = a0.f_6.clone();
t_843 = a0.f_7.clone();
t_844 = a0.f_8.clone();
t_845 = a0.f_9.clone();
t_846 = a0.f_10.clone();
t_847 = a0.f_11.clone();
t_848 = a0.f_13.clone();
t_849 = a0.f_14.clone();
t_850 = a0.f_15.clone();
t_851 = a0.f_16.clone();
t_852 = a0.f_17.clone();
t_853 = a0.f_18.clone();
t_854 = a0.f_19.clone();
t_855 = a0.f_20.clone();
t_856 = a0.f_21.clone();
t_857 = a0.f_22.clone();
t_858 = a0.f_23.clone();
t_859 = a0.f_24.clone();
t_860 = Tstrata_types_TenantSchema { f_0: t_836, f_1: t_837, f_2: t_838, f_3: t_839, f_4: t_840, f_5: t_841, f_6: t_842, f_7: t_843, f_8: t_844, f_9: t_845, f_10: t_846, f_11: t_847, f_12: x_831, f_13: t_848, f_14: t_849, f_15: t_850, f_16: t_851, f_17: t_852, f_18: t_853, f_19: t_854, f_20: t_855, f_21: t_856, f_22: t_857, f_23: t_858, f_24: t_859 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_835, f_1: t_860 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_861 = __f0.clone();
t_862 = a0.f_12.clone();
{ let __nm_s = t_862;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_865 = Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_863 = __f0.clone();
t_864 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_865 = k_std_map_get_086d788b_u(t_864, v_863, v_861.clone());
}
_ => {
__nm_trap();
}
}
}
x_866 = r_865;
t_867 = a0.f_12.clone();
{ let __nm_s = t_867;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_875 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_868 = __f0.clone();
t_869 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
x_870 = k_std_map_remove_d0bd5da1_u(t_869, v_868, v_861.clone());
t_871 = k_std_map_size_cb0e5958(x_870.clone());
t_872 = Big::S(0i64);
t_873 = __nm_beq(t_871, t_872);
if (t_873) != 0 {
r_874 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) };
} else {
r_874 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C1(x_870)) };
}
r_875 = r_874;
}
_ => {
__nm_trap();
}
}
}
x_876 = r_875;
{ let __nm_s = x_866;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
t_877 = v_861.f_0.clone();
t_878 = __nm_cat(&*(Arc::<str>::from("no operation ")), &*(t_877));
t_879 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_878)) };
t_880 = a0.f_0.clone();
t_881 = a0.f_1.clone();
t_882 = a0.f_2.clone();
t_883 = a0.f_3.clone();
t_884 = a0.f_4.clone();
t_885 = a0.f_5.clone();
t_886 = a0.f_6.clone();
t_887 = a0.f_7.clone();
t_888 = a0.f_8.clone();
t_889 = a0.f_9.clone();
t_890 = a0.f_10.clone();
t_891 = a0.f_11.clone();
t_892 = a0.f_13.clone();
t_893 = a0.f_14.clone();
t_894 = a0.f_15.clone();
t_895 = a0.f_16.clone();
t_896 = a0.f_17.clone();
t_897 = a0.f_18.clone();
t_898 = a0.f_19.clone();
t_899 = a0.f_20.clone();
t_900 = a0.f_21.clone();
t_901 = a0.f_22.clone();
t_902 = a0.f_23.clone();
t_903 = a0.f_24.clone();
t_904 = Tstrata_types_TenantSchema { f_0: t_880, f_1: t_881, f_2: t_882, f_3: t_883, f_4: t_884, f_5: t_885, f_6: t_886, f_7: t_887, f_8: t_888, f_9: t_889, f_10: t_890, f_11: t_891, f_12: x_876, f_13: t_892, f_14: t_893, f_15: t_894, f_16: t_895, f_17: t_896, f_18: t_897, f_19: t_898, f_20: t_899, f_21: t_900, f_22: t_901, f_23: t_902, f_24: t_903 };
r_934 = Tstd_Tuple2_19b4253f { f_0: t_879, f_1: t_904 };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_905 = __f0.clone();
t_906 = v_861.f_0.clone();
t_907 = __nm_cat(&*(Arc::<str>::from("remove operation ")), &*(t_906));
t_908 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_907)) };
t_909 = a0.f_0.clone();
t_910 = a0.f_1.clone();
t_911 = a0.f_2.clone();
t_912 = a0.f_3.clone();
t_913 = a0.f_4.clone();
t_914 = a0.f_5.clone();
t_915 = a0.f_6.clone();
t_916 = a0.f_7.clone();
t_917 = a0.f_8.clone();
t_918 = a0.f_9.clone();
t_919 = a0.f_10.clone();
t_920 = a0.f_11.clone();
t_921 = a0.f_13.clone();
t_922 = a0.f_14.clone();
t_923 = a0.f_15.clone();
t_924 = a0.f_16.clone();
t_925 = a0.f_17.clone();
t_926 = a0.f_18.clone();
t_927 = a0.f_19.clone();
t_928 = a0.f_20.clone();
t_929 = a0.f_21.clone();
t_930 = a0.f_22.clone();
t_931 = a0.f_23.clone();
t_932 = a0.f_24.clone();
t_933 = Tstrata_types_TenantSchema { f_0: t_909, f_1: t_910, f_2: t_911, f_3: t_912, f_4: t_913, f_5: t_914, f_6: t_915, f_7: t_916, f_8: t_917, f_9: t_918, f_10: t_919, f_11: t_920, f_12: x_876, f_13: t_921, f_14: t_922, f_15: t_923, f_16: t_924, f_17: t_925, f_18: t_926, f_19: t_927, f_20: t_928, f_21: t_929, f_22: t_930, f_23: t_931, f_24: t_932 };
r_934 = Tstd_Tuple2_19b4253f { f_0: t_908, f_1: t_933 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_934;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_935 = __f0.clone();
v_936 = __f1.clone();
t_937 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_935.clone());
{ let __nm_s = t_937;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_938 = __f0.clone();
t_939 = v_938.f_8.clone();
{ let __nm_s = t_939;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
t_940 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_941 = k_std_map_empty_74140bed();
t_942 = v_936.f_0.clone();
t_943 = k_std_map_insert_15326956_u(t_940, t_941, t_942, v_936.clone());
r_948 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C1(t_943)) };
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_944 = __f0.clone();
t_945 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_946 = v_936.f_0.clone();
t_947 = k_std_map_insert_15326956_u(t_945, v_944, t_946, v_936.clone());
r_948 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C1(t_947)) };
}
_ => {
__nm_trap();
}
}
}
x_949 = r_948;
t_950 = v_938.f_0.clone();
t_951 = v_938.f_1.clone();
t_952 = v_938.f_2.clone();
t_953 = v_938.f_3.clone();
t_954 = v_938.f_4.clone();
t_955 = v_938.f_5.clone();
t_956 = v_938.f_6.clone();
t_957 = v_938.f_7.clone();
t_958 = v_938.f_9.clone();
t_959 = v_938.f_10.clone();
x_960 = Tstrata_types_ObjectTypeDef { f_0: t_950, f_1: t_951, f_2: t_952, f_3: t_953, f_4: t_954, f_5: t_955, f_6: t_956, f_7: t_957, f_8: x_949, f_9: t_958, f_10: t_959 };
x_961 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_935.clone(), x_960);
t_962 = v_935.f_0.clone();
t_963 = __nm_cat(&*(Arc::<str>::from("define unique constraint ")), &*(t_962));
t_964 = __nm_cat(&*(t_963), &*(Arc::<str>::from(".")));
t_965 = v_936.f_0.clone();
t_966 = t_965.f_0.clone();
t_967 = __nm_cat(&*(t_964), &*(t_966));
t_968 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_967)) };
r_971 = Tstd_Tuple2_19b4253f { f_0: t_968, f_1: x_961 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_969 = __f0.clone();
t_970 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_969)) };
r_971 = Tstd_Tuple2_19b4253f { f_0: t_970, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_971;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_972 = __f0.clone();
v_973 = __f1.clone();
t_974 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_972.clone());
{ let __nm_s = t_974;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_975 = __f0.clone();
t_976 = v_975.f_8.clone();
{ let __nm_s = t_976;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_979 = Tstd_Option_6ec737ea { v: Arc::new(__nm_Tstd_Option_6ec737ea::C0) };
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_977 = __f0.clone();
t_978 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
r_979 = k_std_map_get_ef65bc55_u(t_978, v_977, v_973.clone());
}
_ => {
__nm_trap();
}
}
}
x_980 = r_979;
t_981 = v_975.f_8.clone();
{ let __nm_s = t_981;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_989 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) };
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_982 = __f0.clone();
t_983 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
x_984 = k_std_map_remove_2919062d_u(t_983, v_982, v_973.clone());
t_985 = k_std_map_size_bda0d391(x_984.clone());
t_986 = Big::S(0i64);
t_987 = __nm_beq(t_985, t_986);
if (t_987) != 0 {
r_988 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) };
} else {
r_988 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C1(x_984)) };
}
r_989 = r_988;
}
_ => {
__nm_trap();
}
}
}
x_990 = r_989;
t_991 = v_975.f_0.clone();
t_992 = v_975.f_1.clone();
t_993 = v_975.f_2.clone();
t_994 = v_975.f_3.clone();
t_995 = v_975.f_4.clone();
t_996 = v_975.f_5.clone();
t_997 = v_975.f_6.clone();
t_998 = v_975.f_7.clone();
t_999 = v_975.f_9.clone();
t_1000 = v_975.f_10.clone();
x_1001 = Tstrata_types_ObjectTypeDef { f_0: t_991, f_1: t_992, f_2: t_993, f_3: t_994, f_4: t_995, f_5: t_996, f_6: t_997, f_7: t_998, f_8: x_990, f_9: t_999, f_10: t_1000 };
x_1002 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_972.clone(), x_1001);
{ let __nm_s = x_980;
match &*__nm_s.v {
__nm_Tstd_Option_6ec737ea::C0 => {
t_1003 = v_972.f_0.clone();
t_1004 = __nm_cat(&*(Arc::<str>::from("no unique constraint ")), &*(t_1003));
t_1005 = __nm_cat(&*(t_1004), &*(Arc::<str>::from(".")));
t_1006 = v_973.f_0.clone();
t_1007 = __nm_cat(&*(t_1005), &*(t_1006));
t_1008 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_1007)) };
r_1016 = Tstd_Tuple2_19b4253f { f_0: t_1008, f_1: x_1002 };
}
__nm_Tstd_Option_6ec737ea::C1(__f0) => {
v_1009 = __f0.clone();
t_1010 = v_972.f_0.clone();
t_1011 = __nm_cat(&*(Arc::<str>::from("remove unique constraint ")), &*(t_1010));
t_1012 = __nm_cat(&*(t_1011), &*(Arc::<str>::from(".")));
t_1013 = v_973.f_0.clone();
t_1014 = __nm_cat(&*(t_1012), &*(t_1013));
t_1015 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1014)) };
r_1016 = Tstd_Tuple2_19b4253f { f_0: t_1015, f_1: x_1002 };
}
_ => {
__nm_trap();
}
}
}
r_1019 = r_1016;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_1017 = __f0.clone();
t_1018 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1017)) };
r_1019 = Tstd_Tuple2_19b4253f { f_0: t_1018, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1019;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_1020 = __f0.clone();
t_1021 = k_strata_kernel_settings_apply_define_dee309ea_u(a0, v_1020);
t_1022 = t_1021.f_0.clone();
t_1023 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1022)) };
t_1024 = t_1021.f_1.clone();
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_1023, f_1: t_1024 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_1025 = __f0.clone();
t_1026 = k_strata_kernel_settings_apply_remove_481ecef8_u(a0, v_1025);
t_1027 = t_1026.f_0.clone();
{ let __nm_s = t_1027;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1028 = __f0.clone();
t_1029 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1028)) };
t_1030 = t_1026.f_1.clone();
r_1034 = Tstd_Tuple2_19b4253f { f_0: t_1029, f_1: t_1030 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1031 = __f0.clone();
t_1032 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1031)) };
t_1033 = t_1026.f_1.clone();
r_1034 = Tstd_Tuple2_19b4253f { f_0: t_1032, f_1: t_1033 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1034;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_1035 = __f0.clone();
t_1036 = k_strata_kernel_capabilities_apply_define_3e7651a4_u(a0, v_1035);
t_1037 = t_1036.f_0.clone();
t_1038 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1037)) };
t_1039 = t_1036.f_1.clone();
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_1038, f_1: t_1039 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_1040 = __f0.clone();
t_1041 = k_strata_kernel_capabilities_apply_remove_3d6bf36a_u(a0, v_1040);
t_1042 = t_1041.f_0.clone();
{ let __nm_s = t_1042;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1043 = __f0.clone();
t_1044 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1043)) };
t_1045 = t_1041.f_1.clone();
r_1049 = Tstd_Tuple2_19b4253f { f_0: t_1044, f_1: t_1045 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1046 = __f0.clone();
t_1047 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1046)) };
t_1048 = t_1041.f_1.clone();
r_1049 = Tstd_Tuple2_19b4253f { f_0: t_1047, f_1: t_1048 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1049;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_1050 = __f0.clone();
t_1051 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C28(v_1050)) };
t_1052 = k_strata_kernel_ledger_apply_change_83412a87_u(a0, t_1051);
t_1053 = t_1052.f_0.clone();
{ let __nm_s = t_1053;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1054 = __f0.clone();
t_1055 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1054)) };
t_1056 = t_1052.f_1.clone();
r_1060 = Tstd_Tuple2_19b4253f { f_0: t_1055, f_1: t_1056 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1057 = __f0.clone();
t_1058 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1057)) };
t_1059 = t_1052.f_1.clone();
r_1060 = Tstd_Tuple2_19b4253f { f_0: t_1058, f_1: t_1059 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1060;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_1061 = __f0.clone();
t_1062 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C29(v_1061)) };
t_1063 = k_strata_kernel_ledger_apply_change_83412a87_u(a0, t_1062);
t_1064 = t_1063.f_0.clone();
{ let __nm_s = t_1064;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1065 = __f0.clone();
t_1066 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1065)) };
t_1067 = t_1063.f_1.clone();
r_1071 = Tstd_Tuple2_19b4253f { f_0: t_1066, f_1: t_1067 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1068 = __f0.clone();
t_1069 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1068)) };
t_1070 = t_1063.f_1.clone();
r_1071 = Tstd_Tuple2_19b4253f { f_0: t_1069, f_1: t_1070 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1071;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_1072 = __f0.clone();
t_1073 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C30(v_1072)) };
t_1074 = k_strata_kernel_ledger_apply_change_83412a87_u(a0, t_1073);
t_1075 = t_1074.f_0.clone();
{ let __nm_s = t_1075;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1076 = __f0.clone();
t_1077 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1076)) };
t_1078 = t_1074.f_1.clone();
r_1082 = Tstd_Tuple2_19b4253f { f_0: t_1077, f_1: t_1078 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1079 = __f0.clone();
t_1080 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1079)) };
t_1081 = t_1074.f_1.clone();
r_1082 = Tstd_Tuple2_19b4253f { f_0: t_1080, f_1: t_1081 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1082;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_1083 = __f0.clone();
t_1084 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C31(v_1083)) };
t_1085 = k_strata_kernel_ledger_apply_change_83412a87_u(a0, t_1084);
t_1086 = t_1085.f_0.clone();
{ let __nm_s = t_1086;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1087 = __f0.clone();
t_1088 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1087)) };
t_1089 = t_1085.f_1.clone();
r_1093 = Tstd_Tuple2_19b4253f { f_0: t_1088, f_1: t_1089 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1090 = __f0.clone();
t_1091 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1090)) };
t_1092 = t_1085.f_1.clone();
r_1093 = Tstd_Tuple2_19b4253f { f_0: t_1091, f_1: t_1092 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1093;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_1094 = __f0.clone();
v_1095 = __f1.clone();
t_1096 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C32(v_1094, v_1095)) };
t_1097 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1096);
t_1098 = t_1097.f_0.clone();
{ let __nm_s = t_1098;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1099 = __f0.clone();
t_1100 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1099)) };
t_1101 = t_1097.f_1.clone();
r_1105 = Tstd_Tuple2_19b4253f { f_0: t_1100, f_1: t_1101 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1102 = __f0.clone();
t_1103 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1102)) };
t_1104 = t_1097.f_1.clone();
r_1105 = Tstd_Tuple2_19b4253f { f_0: t_1103, f_1: t_1104 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1105;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_1106 = __f0.clone();
t_1107 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C33(v_1106)) };
t_1108 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1107);
t_1109 = t_1108.f_0.clone();
{ let __nm_s = t_1109;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1110 = __f0.clone();
t_1111 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1110)) };
t_1112 = t_1108.f_1.clone();
r_1116 = Tstd_Tuple2_19b4253f { f_0: t_1111, f_1: t_1112 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1113 = __f0.clone();
t_1114 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1113)) };
t_1115 = t_1108.f_1.clone();
r_1116 = Tstd_Tuple2_19b4253f { f_0: t_1114, f_1: t_1115 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1116;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_1117 = __f0.clone();
v_1118 = __f1.clone();
t_1119 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C34(v_1117, v_1118)) };
t_1120 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1119);
t_1121 = t_1120.f_0.clone();
{ let __nm_s = t_1121;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1122 = __f0.clone();
t_1123 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1122)) };
t_1124 = t_1120.f_1.clone();
r_1128 = Tstd_Tuple2_19b4253f { f_0: t_1123, f_1: t_1124 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1125 = __f0.clone();
t_1126 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1125)) };
t_1127 = t_1120.f_1.clone();
r_1128 = Tstd_Tuple2_19b4253f { f_0: t_1126, f_1: t_1127 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1128;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_1129 = __f0.clone();
t_1130 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C35(v_1129)) };
t_1131 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1130);
t_1132 = t_1131.f_0.clone();
{ let __nm_s = t_1132;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1133 = __f0.clone();
t_1134 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1133)) };
t_1135 = t_1131.f_1.clone();
r_1139 = Tstd_Tuple2_19b4253f { f_0: t_1134, f_1: t_1135 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1136 = __f0.clone();
t_1137 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1136)) };
t_1138 = t_1131.f_1.clone();
r_1139 = Tstd_Tuple2_19b4253f { f_0: t_1137, f_1: t_1138 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1139;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_1140 = __f0.clone();
v_1141 = __f1.clone();
t_1142 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C36(v_1140, v_1141)) };
t_1143 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1142);
t_1144 = t_1143.f_0.clone();
{ let __nm_s = t_1144;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1145 = __f0.clone();
t_1146 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1145)) };
t_1147 = t_1143.f_1.clone();
r_1151 = Tstd_Tuple2_19b4253f { f_0: t_1146, f_1: t_1147 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1148 = __f0.clone();
t_1149 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1148)) };
t_1150 = t_1143.f_1.clone();
r_1151 = Tstd_Tuple2_19b4253f { f_0: t_1149, f_1: t_1150 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1151;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_1152 = __f0.clone();
t_1153 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C37(v_1152)) };
t_1154 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1153);
t_1155 = t_1154.f_0.clone();
{ let __nm_s = t_1155;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1156 = __f0.clone();
t_1157 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1156)) };
t_1158 = t_1154.f_1.clone();
r_1162 = Tstd_Tuple2_19b4253f { f_0: t_1157, f_1: t_1158 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1159 = __f0.clone();
t_1160 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1159)) };
t_1161 = t_1154.f_1.clone();
r_1162 = Tstd_Tuple2_19b4253f { f_0: t_1160, f_1: t_1161 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1162;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_1163 = __f0.clone();
v_1164 = __f1.clone();
t_1165 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C38(v_1163, v_1164)) };
t_1166 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1165);
t_1167 = t_1166.f_0.clone();
{ let __nm_s = t_1167;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1168 = __f0.clone();
t_1169 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1168)) };
t_1170 = t_1166.f_1.clone();
r_1174 = Tstd_Tuple2_19b4253f { f_0: t_1169, f_1: t_1170 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1171 = __f0.clone();
t_1172 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1171)) };
t_1173 = t_1166.f_1.clone();
r_1174 = Tstd_Tuple2_19b4253f { f_0: t_1172, f_1: t_1173 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1174;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_1175 = __f0.clone();
t_1176 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C39(v_1175)) };
t_1177 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1176);
t_1178 = t_1177.f_0.clone();
{ let __nm_s = t_1178;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1179 = __f0.clone();
t_1180 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1179)) };
t_1181 = t_1177.f_1.clone();
r_1185 = Tstd_Tuple2_19b4253f { f_0: t_1180, f_1: t_1181 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1182 = __f0.clone();
t_1183 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1182)) };
t_1184 = t_1177.f_1.clone();
r_1185 = Tstd_Tuple2_19b4253f { f_0: t_1183, f_1: t_1184 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1185;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_1186 = __f0.clone();
v_1187 = __f1.clone();
t_1188 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C40(v_1186, v_1187)) };
t_1189 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1188);
t_1190 = t_1189.f_0.clone();
{ let __nm_s = t_1190;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1191 = __f0.clone();
t_1192 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1191)) };
t_1193 = t_1189.f_1.clone();
r_1197 = Tstd_Tuple2_19b4253f { f_0: t_1192, f_1: t_1193 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1194 = __f0.clone();
t_1195 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1194)) };
t_1196 = t_1189.f_1.clone();
r_1197 = Tstd_Tuple2_19b4253f { f_0: t_1195, f_1: t_1196 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1197;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_1198 = __f0.clone();
t_1199 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C41(v_1198)) };
t_1200 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1199);
t_1201 = t_1200.f_0.clone();
{ let __nm_s = t_1201;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1202 = __f0.clone();
t_1203 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1202)) };
t_1204 = t_1200.f_1.clone();
r_1208 = Tstd_Tuple2_19b4253f { f_0: t_1203, f_1: t_1204 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1205 = __f0.clone();
t_1206 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1205)) };
t_1207 = t_1200.f_1.clone();
r_1208 = Tstd_Tuple2_19b4253f { f_0: t_1206, f_1: t_1207 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1208;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_1209 = __f0.clone();
t_1210 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C42(v_1209)) };
t_1211 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_1210);
t_1212 = t_1211.f_0.clone();
{ let __nm_s = t_1212;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1213 = __f0.clone();
t_1214 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1213)) };
t_1215 = t_1211.f_1.clone();
r_1219 = Tstd_Tuple2_19b4253f { f_0: t_1214, f_1: t_1215 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1216 = __f0.clone();
t_1217 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1216)) };
t_1218 = t_1211.f_1.clone();
r_1219 = Tstd_Tuple2_19b4253f { f_0: t_1217, f_1: t_1218 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1219;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_1220 = __f0.clone();
t_1221 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C43(v_1220)) };
t_1222 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_1221);
t_1223 = t_1222.f_0.clone();
{ let __nm_s = t_1223;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1224 = __f0.clone();
t_1225 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1224)) };
t_1226 = t_1222.f_1.clone();
r_1230 = Tstd_Tuple2_19b4253f { f_0: t_1225, f_1: t_1226 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1227 = __f0.clone();
t_1228 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1227)) };
t_1229 = t_1222.f_1.clone();
r_1230 = Tstd_Tuple2_19b4253f { f_0: t_1228, f_1: t_1229 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1230;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_1231 = __f0.clone();
t_1232 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C44(v_1231)) };
t_1233 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_1232);
t_1234 = t_1233.f_0.clone();
{ let __nm_s = t_1234;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1235 = __f0.clone();
t_1236 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1235)) };
t_1237 = t_1233.f_1.clone();
r_1241 = Tstd_Tuple2_19b4253f { f_0: t_1236, f_1: t_1237 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1238 = __f0.clone();
t_1239 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1238)) };
t_1240 = t_1233.f_1.clone();
r_1241 = Tstd_Tuple2_19b4253f { f_0: t_1239, f_1: t_1240 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1241;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_1242 = __f0.clone();
t_1243 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C45(v_1242)) };
t_1244 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_1243);
t_1245 = t_1244.f_0.clone();
{ let __nm_s = t_1245;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1246 = __f0.clone();
t_1247 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1246)) };
t_1248 = t_1244.f_1.clone();
r_1252 = Tstd_Tuple2_19b4253f { f_0: t_1247, f_1: t_1248 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1249 = __f0.clone();
t_1250 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1249)) };
t_1251 = t_1244.f_1.clone();
r_1252 = Tstd_Tuple2_19b4253f { f_0: t_1250, f_1: t_1251 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1252;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_1253 = __f0.clone();
t_1254 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C46(v_1253)) };
t_1255 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_1254);
t_1256 = t_1255.f_0.clone();
{ let __nm_s = t_1256;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1257 = __f0.clone();
t_1258 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1257)) };
t_1259 = t_1255.f_1.clone();
r_1263 = Tstd_Tuple2_19b4253f { f_0: t_1258, f_1: t_1259 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1260 = __f0.clone();
t_1261 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1260)) };
t_1262 = t_1255.f_1.clone();
r_1263 = Tstd_Tuple2_19b4253f { f_0: t_1261, f_1: t_1262 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1263;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_1264 = __f0.clone();
t_1265 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C47(v_1264)) };
t_1266 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_1265);
t_1267 = t_1266.f_0.clone();
{ let __nm_s = t_1267;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1268 = __f0.clone();
t_1269 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1268)) };
t_1270 = t_1266.f_1.clone();
r_1274 = Tstd_Tuple2_19b4253f { f_0: t_1269, f_1: t_1270 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1271 = __f0.clone();
t_1272 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1271)) };
t_1273 = t_1266.f_1.clone();
r_1274 = Tstd_Tuple2_19b4253f { f_0: t_1272, f_1: t_1273 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1274;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_1275 = __f0.clone();
t_1276 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_1275)) };
t_1277 = k_strata_kernel_products_apply_ae07703d_u(a0, t_1276);
t_1278 = t_1277.f_0.clone();
{ let __nm_s = t_1278;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1279 = __f0.clone();
t_1280 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1279)) };
t_1281 = t_1277.f_1.clone();
r_1285 = Tstd_Tuple2_19b4253f { f_0: t_1280, f_1: t_1281 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1282 = __f0.clone();
t_1283 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1282)) };
t_1284 = t_1277.f_1.clone();
r_1285 = Tstd_Tuple2_19b4253f { f_0: t_1283, f_1: t_1284 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1285;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_1286 = __f0.clone();
t_1287 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_1286)) };
t_1288 = k_strata_kernel_products_apply_ae07703d_u(a0, t_1287);
t_1289 = t_1288.f_0.clone();
{ let __nm_s = t_1289;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1290 = __f0.clone();
t_1291 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1290)) };
t_1292 = t_1288.f_1.clone();
r_1296 = Tstd_Tuple2_19b4253f { f_0: t_1291, f_1: t_1292 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1293 = __f0.clone();
t_1294 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1293)) };
t_1295 = t_1288.f_1.clone();
r_1296 = Tstd_Tuple2_19b4253f { f_0: t_1294, f_1: t_1295 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1296;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_1297 = __f0.clone();
v_1298 = __f1.clone();
t_1299 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C50(v_1297, v_1298)) };
t_1300 = k_strata_kernel_search_apply_95751212_u(a0, t_1299);
t_1301 = t_1300.f_0.clone();
{ let __nm_s = t_1301;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1302 = __f0.clone();
t_1303 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1302)) };
t_1304 = t_1300.f_1.clone();
r_1308 = Tstd_Tuple2_19b4253f { f_0: t_1303, f_1: t_1304 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1305 = __f0.clone();
t_1306 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1305)) };
t_1307 = t_1300.f_1.clone();
r_1308 = Tstd_Tuple2_19b4253f { f_0: t_1306, f_1: t_1307 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1308;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_1309 = __f0.clone();
t_1310 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C51(v_1309)) };
t_1311 = k_strata_kernel_search_apply_95751212_u(a0, t_1310);
t_1312 = t_1311.f_0.clone();
{ let __nm_s = t_1312;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1313 = __f0.clone();
t_1314 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1313)) };
t_1315 = t_1311.f_1.clone();
r_1319 = Tstd_Tuple2_19b4253f { f_0: t_1314, f_1: t_1315 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1316 = __f0.clone();
t_1317 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1316)) };
t_1318 = t_1311.f_1.clone();
r_1319 = Tstd_Tuple2_19b4253f { f_0: t_1317, f_1: t_1318 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1319;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_1320 = __f0.clone();
t_1321 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C52(v_1320)) };
t_1322 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1321);
t_1323 = t_1322.f_0.clone();
{ let __nm_s = t_1323;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1324 = __f0.clone();
t_1325 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1324)) };
t_1326 = t_1322.f_1.clone();
r_1330 = Tstd_Tuple2_19b4253f { f_0: t_1325, f_1: t_1326 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1327 = __f0.clone();
t_1328 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1327)) };
t_1329 = t_1322.f_1.clone();
r_1330 = Tstd_Tuple2_19b4253f { f_0: t_1328, f_1: t_1329 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1330;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_1331 = __f0.clone();
v_1332 = __f1.clone();
v_1333 = __f2.clone();
t_1334 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C53(v_1331.clone(), v_1332.clone(), v_1333.clone())) };
t_1335 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(t_1334, a0);
t_1336 = t_1335.f_0.clone();
{ let __nm_s = t_1336;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af8d8444::C0(__f0) => {
v_1337 = __f0.clone();
t_1338 = t_1335.f_1.clone();
t_1339 = k_strata_kernel_object_meta_object_e137fa90_u(t_1338, v_1331.clone());
{ let __nm_s = t_1339;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_1340 = __f0.clone();
t_1341 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1342 = v_1340.f_2.clone();
t_1343 = k_std_map_get_57f6cd71_u(t_1341, t_1342, v_1332.clone());
{ let __nm_s = t_1343;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_1344 = v_1331.f_0.clone();
t_1345 = __nm_cat(&*(Arc::<str>::from("no field ")), &*(t_1344));
t_1346 = __nm_cat(&*(t_1345), &*(Arc::<str>::from(".")));
t_1347 = v_1332.f_0.clone();
t_1348 = __nm_cat(&*(t_1346), &*(t_1347));
t_1349 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_1348)) };
t_1350 = t_1335.f_1.clone();
r_1389 = Tstd_Tuple2_19b4253f { f_0: t_1349, f_1: t_1350 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_1351 = __f0.clone();
t_1352 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1353 = v_1340.f_2.clone();
x_1354 = k_std_map_remove_d05eee02_u(t_1352, t_1353, v_1332.clone());
t_1355 = v_1351.f_1.clone();
t_1356 = v_1351.f_2.clone();
t_1357 = v_1351.f_3.clone();
t_1358 = v_1351.f_4.clone();
t_1359 = v_1351.f_5.clone();
t_1360 = v_1351.f_6.clone();
t_1361 = v_1351.f_7.clone();
t_1362 = v_1351.f_8.clone();
t_1363 = v_1351.f_9.clone();
x_1364 = Tstrata_types_FieldDef { f_0: v_1333.clone(), f_1: t_1355, f_2: t_1356, f_3: t_1357, f_4: t_1358, f_5: t_1359, f_6: t_1360, f_7: t_1361, f_8: t_1362, f_9: t_1363 };
t_1365 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_1366 = k_std_map_insert_26864234_u(t_1365, x_1354, v_1333.clone(), x_1364);
t_1367 = v_1340.f_0.clone();
t_1368 = v_1340.f_1.clone();
t_1369 = v_1340.f_3.clone();
t_1370 = v_1340.f_4.clone();
t_1371 = v_1340.f_5.clone();
t_1372 = v_1340.f_6.clone();
t_1373 = v_1340.f_7.clone();
t_1374 = v_1340.f_8.clone();
t_1375 = v_1340.f_9.clone();
t_1376 = v_1340.f_10.clone();
x_1377 = Tstrata_types_ObjectTypeDef { f_0: t_1367, f_1: t_1368, f_2: x_1366, f_3: t_1369, f_4: t_1370, f_5: t_1371, f_6: t_1372, f_7: t_1373, f_8: t_1374, f_9: t_1375, f_10: t_1376 };
t_1378 = t_1335.f_1.clone();
x_1379 = k_strata_kernel_object_meta_object_put_948b4a5b_u(t_1378, v_1331.clone(), x_1377);
t_1380 = v_1331.f_0.clone();
t_1381 = __nm_cat(&*(Arc::<str>::from("rename field ")), &*(t_1380));
t_1382 = __nm_cat(&*(t_1381), &*(Arc::<str>::from(".")));
t_1383 = v_1332.f_0.clone();
t_1384 = __nm_cat(&*(t_1382), &*(t_1383));
t_1385 = __nm_cat(&*(t_1384), &*(Arc::<str>::from(" to ")));
t_1386 = v_1333.f_0.clone();
t_1387 = __nm_cat(&*(t_1385), &*(t_1386));
t_1388 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1387)) };
r_1389 = Tstd_Tuple2_19b4253f { f_0: t_1388, f_1: x_1379 };
}
_ => {
__nm_trap();
}
}
}
r_1393 = r_1389;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_1390 = __f0.clone();
t_1391 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1390)) };
t_1392 = t_1335.f_1.clone();
r_1393 = Tstd_Tuple2_19b4253f { f_0: t_1391, f_1: t_1392 };
}
_ => {
__nm_trap();
}
}
}
r_1397 = r_1393;
}
__nm_Tstrata_types_Result_af8d8444::C1(__f0) => {
v_1394 = __f0.clone();
t_1395 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1394)) };
t_1396 = t_1335.f_1.clone();
r_1397 = Tstd_Tuple2_19b4253f { f_0: t_1395, f_1: t_1396 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1397;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_1398 = __f0.clone();
v_1399 = __f1.clone();
v_1400 = __f2.clone();
v_1401 = __f3.clone();
t_1402 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C54(v_1398.clone(), v_1399.clone(), v_1400.clone(), v_1401.clone())) };
t_1403 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(t_1402, a0);
t_1404 = t_1403.f_0.clone();
{ let __nm_s = t_1404;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af8d8444::C0(__f0) => {
v_1405 = __f0.clone();
t_1406 = t_1403.f_1.clone();
t_1407 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1408 = t_1406.f_1.clone();
t_1409 = k_std_map_get_72d7be2b_u(t_1407, t_1408, v_1398.clone());
{ let __nm_s = t_1409;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_1421 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_1410 = __f0.clone();
t_1411 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1412 = v_1410.f_2.clone();
t_1413 = k_std_map_get_57f6cd71_u(t_1411, t_1412, v_1400.clone());
{ let __nm_s = t_1413;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_1420 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_1414 = __f0.clone();
t_1415 = v_1414.f_2.clone();
t_1416 = k_strata_kernel_types_FieldType_ref_target_01044950(t_1415);
{ let __nm_s = t_1416;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_1419 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_1417 = __f0.clone();
t_1418 = v_1417.f_0.clone();
r_1419 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_1418)) };
}
_ => {
__nm_trap();
}
}
}
r_1420 = r_1419;
}
_ => {
__nm_trap();
}
}
}
r_1421 = r_1420;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1421;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_1422 = v_1398.f_0.clone();
t_1423 = __nm_cat(&*(t_1422), &*(Arc::<str>::from(".")));
t_1424 = v_1400.f_0.clone();
t_1425 = __nm_cat(&*(t_1423), &*(t_1424));
t_1426 = __nm_cat(&*(t_1425), &*(Arc::<str>::from(" is not a reference")));
t_1427 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_1426)) };
t_1428 = t_1403.f_1.clone();
r_1501 = Tstd_Tuple2_19b4253f { f_0: t_1427, f_1: t_1428 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_1429 = __f0.clone();
t_1430 = t_1403.f_1.clone();
t_1431 = k_strata_kernel_object_meta_object_e137fa90_u(t_1430, v_1398.clone());
{ let __nm_s = t_1431;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_1432 = __f0.clone();
t_1433 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1434 = v_1432.f_2.clone();
t_1435 = k_std_map_get_57f6cd71_u(t_1433, t_1434, v_1399.clone());
{ let __nm_s = t_1435;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_1436 = v_1398.f_0.clone();
t_1437 = __nm_cat(&*(Arc::<str>::from("no field ")), &*(t_1436));
t_1438 = __nm_cat(&*(t_1437), &*(Arc::<str>::from(".")));
t_1439 = v_1399.f_0.clone();
t_1440 = __nm_cat(&*(t_1438), &*(t_1439));
t_1441 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_1440)) };
t_1442 = t_1403.f_1.clone();
r_1496 = Tstd_Tuple2_19b4253f { f_0: t_1441, f_1: t_1442 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_1443 = __f0.clone();
t_1444 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1445 = v_1432.f_2.clone();
x_1446 = k_std_map_remove_d05eee02_u(t_1444, t_1445, v_1399.clone());
t_1447 = v_1432.f_0.clone();
t_1448 = v_1432.f_1.clone();
t_1449 = v_1432.f_3.clone();
t_1450 = v_1432.f_4.clone();
t_1451 = v_1432.f_5.clone();
t_1452 = v_1432.f_6.clone();
t_1453 = v_1432.f_7.clone();
t_1454 = v_1432.f_8.clone();
t_1455 = v_1432.f_9.clone();
t_1456 = v_1432.f_10.clone();
x_1457 = Tstrata_types_ObjectTypeDef { f_0: t_1447, f_1: t_1448, f_2: x_1446, f_3: t_1449, f_4: t_1450, f_5: t_1451, f_6: t_1452, f_7: t_1453, f_8: t_1454, f_9: t_1455, f_10: t_1456 };
t_1458 = t_1403.f_1.clone();
x_1459 = k_strata_kernel_object_meta_object_put_948b4a5b_u(t_1458, v_1398.clone(), x_1457);
t_1460 = k_strata_kernel_object_meta_object_e137fa90_u(x_1459.clone(), v_1429.clone());
{ let __nm_s = t_1460;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_1461 = __f0.clone();
t_1462 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1463 = v_1461.f_2.clone();
t_1464 = k_strata_kernel_rewrite_moved_def_4230bcf2_u(v_1443, v_1401.clone());
x_1465 = k_std_map_insert_26864234_u(t_1462, t_1463, v_1401.clone(), t_1464);
t_1466 = v_1461.f_0.clone();
t_1467 = v_1461.f_1.clone();
t_1468 = v_1461.f_3.clone();
t_1469 = v_1461.f_4.clone();
t_1470 = v_1461.f_5.clone();
t_1471 = v_1461.f_6.clone();
t_1472 = v_1461.f_7.clone();
t_1473 = v_1461.f_8.clone();
t_1474 = v_1461.f_9.clone();
t_1475 = v_1461.f_10.clone();
x_1476 = Tstrata_types_ObjectTypeDef { f_0: t_1466, f_1: t_1467, f_2: x_1465, f_3: t_1468, f_4: t_1469, f_5: t_1470, f_6: t_1471, f_7: t_1472, f_8: t_1473, f_9: t_1474, f_10: t_1475 };
x_1477 = k_strata_kernel_object_meta_object_put_948b4a5b_u(x_1459, v_1429.clone(), x_1476);
t_1478 = v_1398.f_0.clone();
t_1479 = __nm_cat(&*(Arc::<str>::from("move field ")), &*(t_1478));
t_1480 = __nm_cat(&*(t_1479), &*(Arc::<str>::from(".")));
t_1481 = v_1399.f_0.clone();
t_1482 = __nm_cat(&*(t_1480), &*(t_1481));
t_1483 = __nm_cat(&*(t_1482), &*(Arc::<str>::from(" to ")));
t_1484 = v_1429.f_0.clone();
t_1485 = __nm_cat(&*(t_1483), &*(t_1484));
t_1486 = __nm_cat(&*(t_1485), &*(Arc::<str>::from(".")));
t_1487 = v_1401.f_0.clone();
t_1488 = __nm_cat(&*(t_1486), &*(t_1487));
t_1489 = __nm_cat(&*(t_1488), &*(Arc::<str>::from(" along ")));
t_1490 = v_1400.f_0.clone();
t_1491 = __nm_cat(&*(t_1489), &*(t_1490));
t_1492 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1491)) };
r_1495 = Tstd_Tuple2_19b4253f { f_0: t_1492, f_1: x_1477 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_1493 = __f0.clone();
t_1494 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1493)) };
r_1495 = Tstd_Tuple2_19b4253f { f_0: t_1494, f_1: x_1459 };
}
_ => {
__nm_trap();
}
}
}
r_1496 = r_1495;
}
_ => {
__nm_trap();
}
}
}
r_1500 = r_1496;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_1497 = __f0.clone();
t_1498 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1497)) };
t_1499 = t_1403.f_1.clone();
r_1500 = Tstd_Tuple2_19b4253f { f_0: t_1498, f_1: t_1499 };
}
_ => {
__nm_trap();
}
}
}
r_1501 = r_1500;
}
_ => {
__nm_trap();
}
}
}
r_1505 = r_1501;
}
__nm_Tstrata_types_Result_af8d8444::C1(__f0) => {
v_1502 = __f0.clone();
t_1503 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1502)) };
t_1504 = t_1403.f_1.clone();
r_1505 = Tstd_Tuple2_19b4253f { f_0: t_1503, f_1: t_1504 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1505;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_1506 = __f0.clone();
v_1507 = __f1.clone();
v_1508 = __f2.clone();
v_1509 = __f3.clone();
v_1510 = __f4.clone();
v_1511 = __f5.clone();
t_1512 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_1506.clone());
{ let __nm_s = t_1512;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_1513 = __f0.clone();
t_1514 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1515 = v_1513.f_2.clone();
t_1516 = k_std_map_get_57f6cd71_u(t_1514, t_1515, v_1507.clone());
{ let __nm_s = t_1516;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_1517 = v_1506.f_0.clone();
t_1518 = __nm_cat(&*(Arc::<str>::from("no field ")), &*(t_1517));
t_1519 = __nm_cat(&*(t_1518), &*(Arc::<str>::from(".")));
t_1520 = v_1507.f_0.clone();
t_1521 = __nm_cat(&*(t_1519), &*(t_1520));
t_1522 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_1521)) };
r_1555 = Tstd_Tuple2_19b4253f { f_0: t_1522, f_1: a0 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_1523 = __f0.clone();
t_1524 = v_1523.f_0.clone();
t_1525 = v_1523.f_1.clone();
t_1526 = v_1523.f_3.clone();
t_1527 = v_1523.f_4.clone();
t_1528 = v_1523.f_5.clone();
t_1529 = v_1523.f_6.clone();
t_1530 = v_1523.f_7.clone();
t_1531 = v_1523.f_8.clone();
t_1532 = v_1523.f_9.clone();
x_1533 = Tstrata_types_FieldDef { f_0: t_1524, f_1: t_1525, f_2: v_1508, f_3: t_1526, f_4: t_1527, f_5: t_1528, f_6: t_1529, f_7: t_1530, f_8: t_1531, f_9: t_1532 };
t_1534 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1535 = v_1513.f_2.clone();
x_1536 = k_std_map_insert_26864234_u(t_1534, t_1535, v_1507.clone(), x_1533);
t_1537 = v_1513.f_0.clone();
t_1538 = v_1513.f_1.clone();
t_1539 = v_1513.f_3.clone();
t_1540 = v_1513.f_4.clone();
t_1541 = v_1513.f_5.clone();
t_1542 = v_1513.f_6.clone();
t_1543 = v_1513.f_7.clone();
t_1544 = v_1513.f_8.clone();
t_1545 = v_1513.f_9.clone();
t_1546 = v_1513.f_10.clone();
x_1547 = Tstrata_types_ObjectTypeDef { f_0: t_1537, f_1: t_1538, f_2: x_1536, f_3: t_1539, f_4: t_1540, f_5: t_1541, f_6: t_1542, f_7: t_1543, f_8: t_1544, f_9: t_1545, f_10: t_1546 };
x_1548 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_1506.clone(), x_1547);
t_1549 = v_1506.f_0.clone();
t_1550 = __nm_cat(&*(Arc::<str>::from("retype field ")), &*(t_1549));
t_1551 = __nm_cat(&*(t_1550), &*(Arc::<str>::from(".")));
t_1552 = v_1507.f_0.clone();
t_1553 = __nm_cat(&*(t_1551), &*(t_1552));
t_1554 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1553)) };
r_1555 = Tstd_Tuple2_19b4253f { f_0: t_1554, f_1: x_1548 };
}
_ => {
__nm_trap();
}
}
}
r_1558 = r_1555;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_1556 = __f0.clone();
t_1557 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1556)) };
r_1558 = Tstd_Tuple2_19b4253f { f_0: t_1557, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1558;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_1559 = __f0.clone();
v_1560 = __f1.clone();
t_1561 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C56(v_1559, v_1560)) };
t_1562 = k_strata_kernel_ui_apply_a2dce99c_u(a0, t_1561);
t_1563 = t_1562.f_0.clone();
{ let __nm_s = t_1563;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1564 = __f0.clone();
t_1565 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1564)) };
t_1566 = t_1562.f_1.clone();
r_1570 = Tstd_Tuple2_19b4253f { f_0: t_1565, f_1: t_1566 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1567 = __f0.clone();
t_1568 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1567)) };
t_1569 = t_1562.f_1.clone();
r_1570 = Tstd_Tuple2_19b4253f { f_0: t_1568, f_1: t_1569 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1570;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_1571 = __f0.clone();
t_1572 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C57(v_1571)) };
t_1573 = k_strata_kernel_ui_apply_a2dce99c_u(a0, t_1572);
t_1574 = t_1573.f_0.clone();
{ let __nm_s = t_1574;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1575 = __f0.clone();
t_1576 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1575)) };
t_1577 = t_1573.f_1.clone();
r_1581 = Tstd_Tuple2_19b4253f { f_0: t_1576, f_1: t_1577 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1578 = __f0.clone();
t_1579 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1578)) };
t_1580 = t_1573.f_1.clone();
r_1581 = Tstd_Tuple2_19b4253f { f_0: t_1579, f_1: t_1580 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1581;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_1582 = __f0.clone();
t_1583 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C58(v_1582)) };
t_1584 = k_strata_kernel_holds_apply_6e433a96_u(a0, t_1583);
t_1585 = t_1584.f_0.clone();
{ let __nm_s = t_1585;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1586 = __f0.clone();
t_1587 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1586)) };
t_1588 = t_1584.f_1.clone();
r_1592 = Tstd_Tuple2_19b4253f { f_0: t_1587, f_1: t_1588 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1589 = __f0.clone();
t_1590 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1589)) };
t_1591 = t_1584.f_1.clone();
r_1592 = Tstd_Tuple2_19b4253f { f_0: t_1590, f_1: t_1591 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1592;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_1593 = __f0.clone();
t_1594 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C59(v_1593)) };
t_1595 = k_strata_kernel_holds_apply_6e433a96_u(a0, t_1594);
t_1596 = t_1595.f_0.clone();
{ let __nm_s = t_1596;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1597 = __f0.clone();
t_1598 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1597)) };
t_1599 = t_1595.f_1.clone();
r_1603 = Tstd_Tuple2_19b4253f { f_0: t_1598, f_1: t_1599 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1600 = __f0.clone();
t_1601 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1600)) };
t_1602 = t_1595.f_1.clone();
r_1603 = Tstd_Tuple2_19b4253f { f_0: t_1601, f_1: t_1602 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1603;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_1604 = __f0.clone();
t_1605 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C60(v_1604)) };
t_1606 = k_strata_kernel_duties_apply_7a459ef0_u(a0, t_1605);
t_1607 = t_1606.f_0.clone();
{ let __nm_s = t_1607;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1608 = __f0.clone();
t_1609 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1608)) };
t_1610 = t_1606.f_1.clone();
r_1614 = Tstd_Tuple2_19b4253f { f_0: t_1609, f_1: t_1610 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1611 = __f0.clone();
t_1612 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1611)) };
t_1613 = t_1606.f_1.clone();
r_1614 = Tstd_Tuple2_19b4253f { f_0: t_1612, f_1: t_1613 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1614;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_1615 = __f0.clone();
t_1616 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C61(v_1615)) };
t_1617 = k_strata_kernel_duties_apply_7a459ef0_u(a0, t_1616);
t_1618 = t_1617.f_0.clone();
{ let __nm_s = t_1618;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1619 = __f0.clone();
t_1620 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1619)) };
t_1621 = t_1617.f_1.clone();
r_1625 = Tstd_Tuple2_19b4253f { f_0: t_1620, f_1: t_1621 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1622 = __f0.clone();
t_1623 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1622)) };
t_1624 = t_1617.f_1.clone();
r_1625 = Tstd_Tuple2_19b4253f { f_0: t_1623, f_1: t_1624 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1625;
}
_ => {
__nm_trap();
}
}
}
return r_1626;
}

pub fn k_strata_kernel_transition_assess_changes__4a28f3b6_u(mut a0: Big, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstd_Tuple3_a2a81e51) -> Arc<Vec<Tstd_Tuple5_c2e1e322>> {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut x_4: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_5: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_6: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_7: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_8: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut r_9: u8 = 0u8;
let mut x_10: u8 = 0u8;
let mut t_11: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_12: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_14: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_15: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_16: Tstd_Option_feeb1bd6 = Tstd_Option_feeb1bd6::__nm_zero();
let mut x_17: Tstd_Option_feeb1bd6 = Tstd_Option_feeb1bd6::__nm_zero();
let mut t_18: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_19: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut t_20: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut r_24: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_25: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_27: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_28: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_34: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_35: Tstd_Tuple5_c2e1e322 = Tstd_Tuple5_c2e1e322::__nm_zero();
let mut t_36: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_37: Tstd_Tuple3_a2a81e51 = Tstd_Tuple3_a2a81e51::__nm_zero();
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut r_39: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut r_40: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut tcp_a0: Big = Big::default();
let mut tcp_a1: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut tcp_a2: Tstd_Tuple3_a2a81e51 = Tstd_Tuple3_a2a81e51::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.assess_changes/loop0");
t_0 = a2.f_0.clone();
t_1 = __nm_ble(a0.clone(), t_0);
if (t_1) != 0 {
r_40 = a2.f_2.clone();
} else {
t_2 = a2.f_0.clone();
t_3 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (__nm_ble(t_3, t_2.clone())))) != 0 {
__nm_fail("strata.kernel.transition.assess_changes/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_4 = a1[__nm_ix(((__nm_btos(t_2)) as u64))].clone();
t_5 = a2.f_1.clone();
x_6 = k_strata_kernel_dependencies_classify_e5e4b57f_u(x_4.clone(), t_5);
t_7 = a2.f_1.clone();
x_8 = k_strata_kernel_dependencies_footprint_f71459f1_u(x_4.clone(), t_7);
{ let __nm_s = x_6.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_9 = 0u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_9 = 1u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_9 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
if (x_10) != 0 {
t_11 = a2.f_1.clone();
t_12 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(t_11);
t_13 = a2.f_1.clone();
t_14 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(t_13);
t_15 = k_strata_kernel_dependencies_impact_betwee_82a95028_u(x_8.clone(), t_12, t_14);
r_16 = Tstd_Option_feeb1bd6 { v: Arc::new(__nm_Tstd_Option_feeb1bd6::C1(t_15)) };
} else {
r_16 = Tstd_Option_feeb1bd6 { v: Arc::new(__nm_Tstd_Option_feeb1bd6::C0) };
}
x_17 = r_16;
if (x_10) != 0 {
t_18 = a2.f_1.clone();
t_19 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(x_4.clone(), t_18);
t_20 = t_19.f_0.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af8d8444::C0(__f0) => {
v_21 = __f0.clone();
r_23 = v_21;
}
__nm_Tstrata_types_Result_af8d8444::C1(__f0) => {
v_22 = __f0.clone();
r_23 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
}
_ => {
__nm_trap();
}
}
}
r_24 = r_23;
} else {
r_24 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
}
x_25 = r_24;
t_26 = a2.f_1.clone();
x_27 = k_strata_kernel_transition_apply_change_fec3a354_u(t_26, x_4);
t_28 = x_27.f_0.clone();
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_29 = __f0.clone();
t_30 = a2.f_0.clone();
t_31 = Big::S(1i64);
t_32 = __nm_badd(t_30, t_31);
t_33 = x_27.f_1.clone();
t_34 = a2.f_2.clone();
t_35 = Tstd_Tuple5_c2e1e322 { f_0: v_29, f_1: x_6, f_2: x_8, f_3: x_17, f_4: x_25 };
t_36 = { let mut __t = t_34; let __v = t_35; __nm_push("strata.kernel.transition.assess_changes/loop0", &mut __t, __v); __t };
t_37 = Tstd_Tuple3_a2a81e51 { f_0: t_32, f_1: t_33, f_2: t_36 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_37;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_38 = __f0.clone();
r_39 = a2.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
r_40 = r_39;
}
return r_40;
}
}

pub fn k_strata_kernel_transition_assess_changes_d7975aed_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_kernel_dependencies_Assessment>> {
let mut x_0: Big = Big::default();
let mut x_1: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut x_2: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_5: Tstd_Tuple3_a2a81e51 = Tstd_Tuple3_a2a81e51::__nm_zero();
let mut x_6: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_18: Arc<dyn Fn(Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment> = (Arc::new(|_p0: Tstd_Tuple5_c2e1e322| -> Tstrata_kernel_dependencies_Assessment { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment>);
let mut t_19: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
x_1 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a0.clone());
x_2 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a2);
t_3 = Big::S(0i64);
t_4 = Arc::new(Vec::<Tstd_Tuple5_c2e1e322>::new());
t_5 = Tstd_Tuple3_a2a81e51 { f_0: t_3, f_1: a0, f_2: t_4 };
x_6 = k_strata_kernel_transition_assess_changes__4a28f3b6_u(x_0, a1, t_5);
t_18 = { let __c0 = x_1; let __c1 = x_2; (Arc::new(move |_a0: Tstd_Tuple5_c2e1e322| -> Tstrata_kernel_dependencies_Assessment { k_strata_kernel_transition_assess_changes_d7975aed_u_l_7(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment>) };
t_19 = Arc::new(Vec::<Tstrata_kernel_dependencies_Assessment>::new());
t_20 = 0u64;
t_21 = (x_6.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.transition.assess_changes");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
{ let __v = (&*(t_18.clone()))(x_6[__nm_ix(t_20)].clone()); __nm_push("strata.kernel.transition.assess_changes", &mut t_19, __v); }
t_20 = (t_20).wrapping_add(1u64);
}
return t_19;
}

pub fn k_strata_kernel_transition_assess_changes_d7975aed_u_l_7(mut cp_14: Tstrata_kernel_dependencies_DependencyGraph, mut cp_15: Tstrata_kernel_dependencies_DependencyGraph, mut a0: Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment {
let mut t_8: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_12: Tstd_Option_feeb1bd6 = Tstd_Option_feeb1bd6::__nm_zero();
let mut t_13: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_16: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_17: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_8 = a0.f_2.clone();
t_9 = a0.f_4.clone();
t_10 = a0.f_0.clone();
t_11 = a0.f_1.clone();
t_12 = a0.f_3.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_feeb1bd6::C0 => {
t_13 = a0.f_2.clone();
r_17 = k_strata_kernel_dependencies_impact_betwee_82a95028_u(t_13, cp_14, cp_15);
}
__nm_Tstd_Option_feeb1bd6::C1(__f0) => {
v_16 = __f0.clone();
r_17 = v_16;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_dependencies_Assessment { f_0: t_8, f_1: t_9, f_2: t_10, f_3: t_11, f_4: r_17 };
}

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_UniqueDef) -> Tstrata_types_Result_6575a2b8 {
let mut t_0: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_3: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
let mut t_4: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut t_5: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut t_6: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut v_11: Tstd_Tuple2_9d87aac3 = Tstd_Tuple2_9d87aac3::__nm_zero();
let mut r_12: u8 = 0u8;
let mut t_13: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_21: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_23: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut t_24: u8 = 0u8;
let mut t_25: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
let mut t_28: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_29: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_30: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_31: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut t_32: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
let mut t_33: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_34: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_37: Tstd_Tuple2_9d87aac3 = Tstd_Tuple2_9d87aac3::__nm_zero();
let mut t_38: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_39: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
let mut r_40: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut r_41: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut r_42: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut t_43: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut v_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_45: Tstrata_types_Result_6575a2b8 = Tstrata_types_Result_6575a2b8::__nm_zero();
t_0 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0, a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_1 = __f0.clone();
t_2 = Tstd_Option_0bd44c96 { v: Arc::new(__nm_Tstd_Option_0bd44c96::C0) };
t_3 = k_std_map_empty_caf3bf6a();
t_4 = Tstd_Tuple2_aeaa66a0 { f_0: t_2, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_1.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.transition.duplicate_pair");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_0bd44c96::C0 => {
r_12 = 0u8;
}
__nm_Tstd_Option_0bd44c96::C1(__f0) => {
v_11 = __f0.clone();
r_12 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_12) != 0 {
r_42 = t_5;
} else {
t_13 = a2.f_1.clone();
t_14 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.transition.duplicate_pair");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
t_20 = k_strata_kernel_state_Record_get_4ef205d7_u(t_6.clone(), t_16);
{ let __v = t_20; __nm_push("strata.kernel.transition.duplicate_pair", &mut t_15, __v); }
t_17 = (t_17).wrapping_add(1u64);
}
x_21 = t_15;
t_23 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_transition_duplicate_pair_0bd8848e_u_l_22(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_24 = k_std_array_any_8ead2542_u(t_23, x_21.clone());
if (t_24) != 0 {
r_41 = t_5;
} else {
t_25 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_26 = k_std_cmp_array_d35884dd(t_25);
t_27 = t_5.f_1.clone();
t_28 = k_std_map_get_15a76b45_u(t_26, t_27, x_21.clone());
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
t_29 = Tstd_Option_0bd44c96 { v: Arc::new(__nm_Tstd_Option_0bd44c96::C0) };
t_30 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_31 = k_std_cmp_array_d35884dd(t_30);
t_32 = t_5.f_1.clone();
t_33 = t_6.f_0.clone();
t_34 = k_std_map_insert_6c5bc50d_u(t_31, t_32, x_21, t_33);
r_40 = Tstd_Tuple2_aeaa66a0 { f_0: t_29, f_1: t_34 };
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_35 = __f0.clone();
t_36 = t_6.f_0.clone();
t_37 = Tstd_Tuple2_9d87aac3 { f_0: v_35, f_1: t_36 };
t_38 = Tstd_Option_0bd44c96 { v: Arc::new(__nm_Tstd_Option_0bd44c96::C1(t_37)) };
t_39 = t_5.f_1.clone();
r_40 = Tstd_Tuple2_aeaa66a0 { f_0: t_38, f_1: t_39 };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_40;
}
r_42 = r_41;
}
t_5 = r_42;
t_7 = (t_7).wrapping_add(1u64);
}
t_43 = t_5.f_0.clone();
r_45 = Tstrata_types_Result_6575a2b8 { v: Arc::new(__nm_Tstrata_types_Result_6575a2b8::C0(t_43)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_44 = __f0.clone();
r_45 = Tstrata_types_Result_6575a2b8 { v: Arc::new(__nm_Tstrata_types_Result_6575a2b8::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
return r_45;
}

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_l_22(mut a0: Tstrata_types_Value) -> u8 {
return k_strata_kernel_types_Value_is_null_1f043704(a0);
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstrata_types_Timestamp) -> Tstrata_types_Result_7bb33e90 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstd_Tuple4_28195099 = Tstd_Tuple4_28195099::__nm_zero();
let mut t_6: Tstrata_types_Result_0a4d4b50 = Tstrata_types_Result_0a4d4b50::__nm_zero();
let mut v_7: Tstd_Tuple3_d6c8d38b = Tstd_Tuple3_d6c8d38b::__nm_zero();
let mut t_8: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_14: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_17: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut x_18: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_20: Big = Big::default();
let mut t_21: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_22: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut t_23: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_24: u8 = 0u8;
let mut t_25: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut x_26: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut v_28: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut t_77: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a> = (Arc::new(|_p0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>);
let mut t_78: Big = Big::default();
let mut t_79: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_80: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_81: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut t_82: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut v_83: Tstd_Tuple2_8f05bd60 = Tstd_Tuple2_8f05bd60::__nm_zero();
let mut t_84: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_85: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_86: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_87: Tstrata_kernel_transition_Migration = Tstrata_kernel_transition_Migration::__nm_zero();
let mut v_88: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_89: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut v_90: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_91: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut v_92: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_93: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut t_94: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_95: Big = Big::default();
let mut t_96: Big = Big::default();
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_99: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_101: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Check> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Check { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Check>);
let mut t_102: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_103: u64 = 0u64;
let mut t_104: u64 = 0u64;
let mut t_106: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_107: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_108: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut v_109: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_110: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = t_0.f_5.clone();
t_2 = Big::S(0i64);
t_3 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_4 = Arc::new(Vec::<Arc<str>>::new());
t_5 = Tstd_Tuple4_28195099 { f_0: t_2, f_1: x_1.clone(), f_2: t_3, f_3: t_4 };
t_6 = k_strata_kernel_transition_plan_migration__1be6636f_u(a1.clone(), t_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0a4d4b50::C0(__f0) => {
v_7 = __f0.clone();
t_8 = v_7.f_0.clone();
x_9 = k_strata_kernel_schema_TenantSchema_proble_9329b14f(t_8);
t_10 = __nm_bofu((((x_9.len() as u64)) as u128));
t_11 = Big::S(0i64);
t_12 = __nm_beq(t_10, t_11);
if (t_12) != 0 {
t_13 = v_7.f_0.clone();
t_14 = x_1.f_0.clone();
t_15 = t_14.f_0.clone();
t_16 = (t_15).wrapping_add(1u64);
t_17 = Tstrata_types_SchemaVersion { f_0: t_16 };
x_18 = Tstrata_types_TenantSchema { f_0: t_17, ..t_13 };
t_19 = v_7.f_1.clone();
t_20 = Big::S(0i64);
t_21 = k_std_set_empty_1d6acf2c();
t_22 = Tstd_Tuple2_4275d891 { f_0: t_20, f_1: t_21 };
t_23 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u(x_18.clone(), t_19, x_1.clone(), a1.clone(), a0.clone(), t_22);
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_24 = __f0.clone();
t_25 = k_strata_kernel_transition_touched_objects_1e17e29f_u(x_1.clone(), a1.clone());
x_26 = k_std_set_elements_f0e6db89(t_25);
t_27 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u(a0.clone(), a1.clone(), x_1.clone());
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstrata_types_Result_eb1aed80::C0(__f0) => {
v_28 = __f0.clone();
t_77 = { let __c0 = x_26; let __c1 = x_18.clone(); let __c2 = x_1; let __c3 = a0; let __c4 = v_28; let __c5 = a2; let __c6 = a1; (Arc::new(move |_a0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { k_strata_kernel_transition_plan_migration_8c767184_u_l_29(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>) };
t_78 = Big::S(0i64);
t_79 = Arc::new(Vec::<Tstd_Tuple2_2095af4f>::new());
t_80 = Arc::new(Vec::<Tstrata_kernel_transition_Violation>::new());
t_81 = Tstd_Tuple3_9e400f66 { f_0: t_78, f_1: t_79, f_2: t_80 };
t_82 = (&*(t_77))(t_81);
{ let __nm_s = t_82;
match &*__nm_s.v {
__nm_Tstrata_types_Result_54386b6a::C0(__f0) => {
v_83 = __f0.clone();
t_84 = v_7.f_2.clone();
t_85 = v_83.f_0.clone();
t_86 = v_83.f_1.clone();
t_87 = Tstrata_kernel_transition_Migration { f_0: x_18, f_1: t_84, f_2: t_85, f_3: t_86 };
r_89 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C0(t_87)) };
}
__nm_Tstrata_types_Result_54386b6a::C1(__f0) => {
v_88 = __f0.clone();
r_89 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(v_88)) };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_89;
}
__nm_Tstrata_types_Result_eb1aed80::C1(__f0) => {
v_90 = __f0.clone();
r_91 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(v_90)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_91;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_92 = __f0.clone();
r_93 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(v_92)) };
}
_ => {
__nm_trap();
}
}
}
r_108 = r_93;
} else {
t_94 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
t_95 = Big::S(0i64);
t_96 = __nm_bofu((((x_9.len() as u64)) as u128));
if (((__nm_blt(t_95.clone(), Big::S(0i64))) | (__nm_ble(t_96, t_95.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_97 = x_9[__nm_ix(((__nm_btos(t_95)) as u64))].clone();
t_98 = k_strata_kernel_intent_DomainError_new_996df661_u(t_94, t_97);
t_99 = v_7.f_1.clone();
t_101 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Check { k_strata_kernel_transition_plan_migration_8c767184_u_l_100(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Check>) };
t_102 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_103 = 0u64;
t_104 = (x_9.len() as u64);
'l_L_105: loop {
__nm_tick("strata.kernel.transition.plan_migration");
if ((((t_103) >= (t_104)) as u8)) != 0 {
break 'l_L_105;
} else {
}
{ let __v = (&*(t_101.clone()))(x_9[__nm_ix(t_103)].clone()); __nm_push("strata.kernel.transition.plan_migration", &mut t_102, __v); }
t_103 = (t_103).wrapping_add(1u64);
}
t_106 = k_std_array_concat_a022c4f7_u(t_99, t_102);
t_107 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_98, t_106);
r_108 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(t_107)) };
}
r_110 = r_108;
}
__nm_Tstrata_types_Result_0a4d4b50::C1(__f0) => {
v_109 = __f0.clone();
r_110 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(v_109)) };
}
_ => {
__nm_trap();
}
}
}
return r_110;
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_l_100(mut a0: Arc<str>) -> Tstrata_types_Check {
return k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("schema:consistency"), a0);
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_l_29(mut cp_30: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut cp_41: Tstrata_types_TenantSchema, mut cp_52: Tstrata_types_TenantSchema, mut cp_55: Tstrata_kernel_rules_Lookup, mut cp_59: Tstd_Map_df6a16c2, mut cp_60: Tstrata_types_Timestamp, mut cp_61: Arc<Vec<Tstrata_types_SchemaChange>>, mut a0: Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a {
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_36: Tstd_Tuple2_8f05bd60 = Tstd_Tuple2_8f05bd60::__nm_zero();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut x_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_42: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_43: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_49: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_53: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_54: u8 = 0u8;
let mut t_56: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_57: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_58: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_65: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut v_66: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_67: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_72: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_73: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut r_74: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut r_75: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut r_76: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut slf: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a> = (Arc::new(|_p0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>);
slf = { let __c0 = cp_30.clone(); let __c1 = cp_41.clone(); let __c2 = cp_52.clone(); let __c3 = cp_55.clone(); let __c4 = cp_59.clone(); let __c5 = cp_60.clone(); let __c6 = cp_61.clone(); (Arc::new(move |_a0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { k_strata_kernel_transition_plan_migration_8c767184_u_l_29(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>) };
t_31 = __nm_bofu((((cp_30.len() as u64)) as u128));
t_32 = a0.f_0.clone();
t_33 = __nm_ble(t_31, t_32);
if (t_33) != 0 {
t_34 = a0.f_1.clone();
t_35 = a0.f_2.clone();
t_36 = Tstd_Tuple2_8f05bd60 { f_0: t_34, f_1: t_35 };
r_76 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C0(t_36)) };
} else {
t_37 = a0.f_0.clone();
t_38 = __nm_bofu((((cp_30.len() as u64)) as u128));
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_37.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_39 = cp_30[__nm_ix(((__nm_btos(t_37)) as u64))].clone();
t_40 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_42 = cp_41.f_1.clone();
t_43 = k_std_map_get_72d7be2b_u(t_40, t_42, x_39.clone());
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_44 = a0.f_0.clone();
t_45 = Big::S(1i64);
t_46 = __nm_badd(t_44, t_45);
t_47 = a0.f_1.clone();
t_48 = a0.f_2.clone();
t_49 = Tstd_Tuple3_9e400f66 { f_0: t_46, f_1: t_47, f_2: t_48 };
r_75 = (&*(slf))(t_49);
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_50 = __f0.clone();
t_51 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_53 = cp_52.f_1.clone();
t_54 = k_std_map_has_603daa88_u(t_51, t_53, x_39.clone());
if (t_54) != 0 {
t_56 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(cp_55.clone(), x_39.clone());
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_57 = __f0.clone();
t_58 = a0.f_0.clone();
t_62 = Big::S(0i64);
t_63 = a0.f_1.clone();
t_64 = a0.f_2.clone();
t_65 = Tstd_Tuple3_9e400f66 { f_0: t_62, f_1: t_63, f_2: t_64 };
r_67 = k_strata_kernel_transition_plan_migration__17594677_u(v_57, v_50, x_39, t_58, slf, cp_59, cp_41, cp_60, cp_61, cp_55, t_65);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_66 = __f0.clone();
r_67 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(v_66)) };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_67;
} else {
t_68 = a0.f_0.clone();
t_69 = Big::S(1i64);
t_70 = __nm_badd(t_68, t_69);
t_71 = a0.f_1.clone();
t_72 = a0.f_2.clone();
t_73 = Tstd_Tuple3_9e400f66 { f_0: t_70, f_1: t_71, f_2: t_72 };
r_74 = (&*(slf))(t_73);
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
}
return r_76;
}

pub fn k_strata_kernel_transition_plan_migration__17594677_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_ObjectTypeId, mut a3: Big, mut a4: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>, mut a5: Tstd_Map_df6a16c2, mut a6: Tstrata_types_TenantSchema, mut a7: Tstrata_types_Timestamp, mut a8: Arc<Vec<Tstrata_types_SchemaChange>>, mut a9: Tstrata_kernel_rules_Lookup, mut a10: Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_7: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_12: u64 = 0u64;
let mut x_13: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_14: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_15: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_17: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_18: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_20: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_21: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut v_22: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_23: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_24: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_25: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_31: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_32: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_33: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_34: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_35: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_36: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_37: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_42: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_43: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_44: u8 = 0u8;
let mut t_45: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_46: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_47: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_48: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_49: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_50: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_52: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut t_53: u8 = 0u8;
let mut x_54: u8 = 0u8;
let mut t_55: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_56: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut t_57: u8 = 0u8;
let mut t_58: u64 = 0u64;
let mut r_59: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_60: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_61: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_62: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut t_63: u8 = 0u8;
let mut t_64: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_65: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut r_66: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut x_67: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_68: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_69: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_70: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_71: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_77: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_78: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut x_79: u8 = 0u8;
let mut t_80: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_81: u64 = 0u64;
let mut r_82: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_83: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut t_88: Big = Big::default();
let mut t_89: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut r_90: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut r_91: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut x_92: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_93: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_94: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_95: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_96: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_97: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
let mut t_98: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_99: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_100: Tstrata_kernel_rules_Failure = Tstrata_kernel_rules_Failure::__nm_zero();
let mut t_101: u64 = 0u64;
let mut t_102: u64 = 0u64;
let mut t_104: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_105: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_106: Tstrata_kernel_transition_Violation = Tstrata_kernel_transition_Violation::__nm_zero();
let mut x_107: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut t_110: Big = Big::default();
let mut t_111: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut v_112: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_113: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut v_114: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_115: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut v_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_118: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_119: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut r_120: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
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
t_1 = a10.f_0.clone();
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(1i64);
t_4 = __nm_badd(a3, t_3);
t_5 = a10.f_1.clone();
t_6 = a10.f_2.clone();
t_7 = Tstd_Tuple3_9e400f66 { f_0: t_4, f_1: t_5, f_2: t_6 };
r_120 = (&*(a4))(t_7);
} else {
t_8 = a10.f_0.clone();
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_9, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration/loop2", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_10 = a0[__nm_ix(((__nm_btos(t_8)) as u64))].clone();
x_11 = x_10.f_0.clone();
x_12 = x_10.f_2.clone();
x_13 = x_10.f_6.clone();
t_14 = k_strata_kernel_rewrite_carry_fields_53719a60_u(a8.clone(), a2.clone(), x_13.clone(), a7.clone());
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8ff63fca::C0(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_17 = k_std_Tuple2_cmp_5f72b2af(t_16);
t_18 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_19 = (&*(t_17))(t_18);
t_20 = Tstd_Tuple2_da862ef4 { f_0: a2.clone(), f_1: x_11.clone() };
t_21 = k_std_map_get_d6db1857_u(t_19, a5.clone(), t_20);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_d7450b5e::C0 => {
r_32 = v_15;
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_22 = __f0.clone();
t_23 = k_std_map_entries_53c3aff2(v_22);
t_24 = v_15;
t_26 = 0u64;
t_27 = (t_23.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop2");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_23[__nm_ix(t_26)].clone();
t_29 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_30 = t_25.f_0.clone();
t_31 = t_25.f_1.clone();
t_24 = k_std_map_insert_a112722b_u(t_29, t_24, t_30, t_31);
t_26 = (t_26).wrapping_add(1u64);
}
r_32 = t_24;
}
_ => {
__nm_trap();
}
}
}
x_33 = r_32;
t_34 = k_std_map_entries_53c3aff2(x_33);
t_35 = k_std_map_empty_4af37d18();
t_36 = t_35;
t_38 = 0u64;
t_39 = (t_34.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop2");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_34[__nm_ix(t_38)].clone();
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_42 = a1.f_2.clone();
t_43 = t_37.f_0.clone();
t_44 = k_std_map_has_e02d1ba1_u(t_41, t_42, t_43);
if (t_44) != 0 {
t_45 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_46 = t_37.f_0.clone();
t_47 = t_37.f_1.clone();
r_48 = k_std_map_insert_a112722b_u(t_45, t_36, t_46, t_47);
} else {
r_48 = t_36;
}
t_36 = r_48;
t_38 = (t_38).wrapping_add(1u64);
}
x_49 = t_36;
x_50 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(a1.clone(), x_49);
t_51 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_52 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_53 = k_std_Map_eq_827d1900_u(t_51, t_52, x_50.clone(), x_13.clone());
x_54 = ((t_53) ^ (1u8));
t_55 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_56 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_57 = k_std_Map_eq_827d1900_u(t_55, t_56, x_50.clone(), x_13.clone());
if (t_57) != 0 {
r_59 = x_10.clone();
} else {
t_58 = (x_12).wrapping_add(1u64);
r_59 = Tstrata_types_Record { f_2: t_58, f_5: a7.clone(), f_6: x_50.clone(), ..x_10.clone() };
}
x_60 = r_59;
t_61 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_62 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_63 = k_std_Map_eq_827d1900_u(t_61, t_62, x_50, x_13);
if (t_63) != 0 {
r_66 = a10.f_1.clone();
} else {
t_64 = a10.f_1.clone();
t_65 = Tstd_Tuple2_2095af4f { f_0: x_10.clone(), f_1: x_60.clone() };
r_66 = { let mut __t = t_64; let __v = t_65; __nm_push("strata.kernel.transition.plan_migration/loop2", &mut __t, __v); __t };
}
x_67 = r_66;
t_68 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
t_69 = k_std_set_empty_1c7e9b02();
t_70 = k_strata_kernel_computed_values_d7eb0ede_u(a9.clone(), a1.clone(), x_60.clone(), t_68, t_69, a7.clone());
{ let __nm_s = t_70;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_71 = __f0.clone();
t_77 = { let __c0 = x_60.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_transition_plan_migration__17594677_u_l_72(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_78 = k_std_map_entries_53c3aff2(v_71.clone());
x_79 = k_std_array_all_ed145705_u(t_77, t_78);
if (x_79) != 0 {
r_82 = x_60;
} else {
t_80 = k_strata_kernel_computed_store_9b29c6db_u(x_60, v_71);
t_81 = (x_12).wrapping_add(1u64);
r_82 = Tstrata_types_Record { f_2: t_81, f_5: a7.clone(), ..t_80 };
}
x_83 = r_82;
if (x_79) != 0 {
r_91 = x_67;
} else {
if (x_54) != 0 {
t_84 = __nm_bofu((((x_67.len() as u64)) as u128));
t_85 = Big::S(1i64);
t_86 = __nm_bsub(t_84, t_85);
t_87 = Tstd_Tuple2_2095af4f { f_0: x_10, f_1: x_83.clone() };
t_88 = __nm_bofu((((x_67.len() as u64)) as u128));
if (((__nm_blt(t_86.clone(), Big::S(0i64))) | (__nm_ble(t_88, t_86.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration/loop2", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_90 = { let mut __t = x_67; let __i = __nm_ix(((__nm_btos(t_86)) as u64)); let __v = t_87; __nm_set("strata.kernel.transition.plan_migration/loop2", &mut __t, __i, __v); __t };
} else {
t_89 = Tstd_Tuple2_2095af4f { f_0: x_10, f_1: x_83.clone() };
r_90 = { let mut __t = x_67; let __v = t_89; __nm_push("strata.kernel.transition.plan_migration/loop2", &mut __t, __v); __t };
}
r_91 = r_90;
}
x_92 = r_91;
t_93 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_94 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
t_95 = k_strata_kernel_rules_validate_record_0aafab07_u(a9.clone(), a6.clone(), a1.clone(), x_83, t_93, t_94, a7.clone());
{ let __nm_s = t_95;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_96 = __f0.clone();
t_97 = v_96.f_1.clone();
t_98 = a10.f_2.clone();
t_99 = t_98;
t_101 = 0u64;
t_102 = (t_97.len() as u64);
'l_L_103: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop2");
if ((((t_101) >= (t_102)) as u8)) != 0 {
break 'l_L_103;
} else {
}
t_100 = t_97[__nm_ix(t_101)].clone();
t_104 = t_100.f_0.clone();
t_105 = t_100.f_1.clone();
t_106 = Tstrata_kernel_transition_Violation { f_0: a2.clone(), f_1: x_11.clone(), f_2: t_104, f_3: t_105 };
{ let __v = t_106; __nm_push("strata.kernel.transition.plan_migration/loop2", &mut t_99, __v); }
t_101 = (t_101).wrapping_add(1u64);
}
x_107 = t_99;
t_108 = a10.f_0.clone();
t_109 = Big::S(1i64);
t_110 = __nm_badd(t_108, t_109);
t_111 = Tstd_Tuple3_9e400f66 { f_0: t_110, f_1: x_92, f_2: x_107 };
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
tcp_a10 = t_111;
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
v_112 = __f0.clone();
r_113 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(v_112)) };
}
_ => {
__nm_trap();
}
}
}
r_115 = r_113;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_114 = __f0.clone();
r_115 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(v_114)) };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_115;
}
__nm_Tstrata_types_Result_8ff63fca::C1(__f0) => {
v_116 = __f0.clone();
t_117 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_118 = k_strata_kernel_intent_DomainError_new_996df661_u(t_117, v_116);
r_119 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(t_118)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_119;
}
return r_120;
}
}

pub fn k_strata_kernel_transition_plan_migration__17594677_u_l_72(mut cp_73: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_75: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_76: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_74 = a0.f_0.clone();
t_75 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_73, t_74);
t_76 = a0.f_1.clone();
return k_strata_types_Value_eq_f48447d0_u(t_75, t_76);
}

pub fn k_strata_kernel_transition_plan_migration__1be6636f_u(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>, mut a1: Tstd_Tuple4_28195099) -> Tstrata_types_Result_0a4d4b50 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Tstd_Tuple3_d6c8d38b = Tstd_Tuple3_d6c8d38b::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut x_9: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_10: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_11: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_12: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Tstd_Tuple4_28195099 = Tstd_Tuple4_28195099::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_31: Tstrata_types_Result_0a4d4b50 = Tstrata_types_Result_0a4d4b50::__nm_zero();
let mut r_32: Tstrata_types_Result_0a4d4b50 = Tstrata_types_Result_0a4d4b50::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut tcp_a1: Tstd_Tuple4_28195099 = Tstd_Tuple4_28195099::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop0");
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = a1.f_0.clone();
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
t_3 = a1.f_1.clone();
t_4 = a1.f_2.clone();
t_5 = a1.f_3.clone();
t_6 = Tstd_Tuple3_d6c8d38b { f_0: t_3, f_1: t_4, f_2: t_5 };
r_32 = Tstrata_types_Result_0a4d4b50 { v: Arc::new(__nm_Tstrata_types_Result_0a4d4b50::C0(t_6)) };
} else {
t_7 = a1.f_0.clone();
t_8 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_9 = a0[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
t_10 = a1.f_1.clone();
x_11 = k_strata_kernel_transition_apply_change_fec3a354_u(t_10, x_9);
t_12 = x_11.f_0.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_13 = __f0.clone();
t_14 = a1.f_0.clone();
t_15 = Big::S(1i64);
t_16 = __nm_badd(t_14, t_15);
t_17 = x_11.f_1.clone();
t_18 = a1.f_2.clone();
t_19 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("schema:change"), v_13.clone());
t_20 = { let mut __t = t_18; let __v = t_19; __nm_push("strata.kernel.transition.plan_migration/loop0", &mut __t, __v); __t };
t_21 = a1.f_3.clone();
t_22 = { let mut __t = t_21; let __v = v_13; __nm_push("strata.kernel.transition.plan_migration/loop0", &mut __t, __v); __t };
t_23 = Tstd_Tuple4_28195099 { f_0: t_16, f_1: t_17, f_2: t_20, f_3: t_22 };
tcp_a0 = a0;
tcp_a1 = t_23;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_24 = __f0.clone();
t_25 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
t_26 = k_strata_kernel_intent_DomainError_new_996df661_u(t_25, v_24.clone());
t_27 = a1.f_2.clone();
t_28 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("schema:change"), v_24);
t_29 = { let mut __t = t_27; let __v = t_28; __nm_push("strata.kernel.transition.plan_migration/loop0", &mut __t, __v); __t };
t_30 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_26, t_29);
r_31 = Tstrata_types_Result_0a4d4b50 { v: Arc::new(__nm_Tstrata_types_Result_0a4d4b50::C1(t_30)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_31;
}
return r_32;
}
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_TenantSchema, mut a3: Arc<Vec<Tstrata_types_SchemaChange>>, mut a4: Tstrata_kernel_rules_Lookup, mut a5: Tstd_Tuple2_4275d891) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_12: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_19: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_30: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_37: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_44: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_51: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_52: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_57: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_58: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_59: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_64: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_65: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_66: Big = Big::default();
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut t_69: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_70: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_71: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_76: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_77: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_82: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_83: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_88: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_89: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut t_93: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_94: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_95: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_100: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_101: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_102: Big = Big::default();
let mut t_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_106: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_107: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut t_110: Big = Big::default();
let mut t_111: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_112: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_113: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_114: Big = Big::default();
let mut t_115: Big = Big::default();
let mut t_116: Big = Big::default();
let mut t_117: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_118: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_119: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_120: Big = Big::default();
let mut t_121: Big = Big::default();
let mut t_122: Big = Big::default();
let mut t_123: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_124: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_125: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_126: Big = Big::default();
let mut t_127: Big = Big::default();
let mut t_128: Big = Big::default();
let mut t_129: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_130: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_131: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_132: Big = Big::default();
let mut t_133: Big = Big::default();
let mut t_134: Big = Big::default();
let mut t_135: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_136: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_137: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_138: Big = Big::default();
let mut t_139: Big = Big::default();
let mut t_140: Big = Big::default();
let mut t_141: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_142: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_143: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_144: Big = Big::default();
let mut t_145: Big = Big::default();
let mut t_146: Big = Big::default();
let mut t_147: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_148: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_149: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_150: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_151: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_152: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_153: u8 = 0u8;
let mut t_154: u8 = 0u8;
let mut t_155: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_156: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>>);
let mut t_157: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_158: Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8e4bc183| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>);
let mut t_159: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_160: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_161: Tstd_Tuple2_8e4bc183 = Tstd_Tuple2_8e4bc183::__nm_zero();
let mut t_162: u8 = 0u8;
let mut t_163: u8 = 0u8;
let mut t_164: Big = Big::default();
let mut t_165: Big = Big::default();
let mut t_166: Big = Big::default();
let mut t_167: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_168: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut t_169: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_170: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>>);
let mut t_171: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_172: Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8e4bc183| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>);
let mut t_173: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_174: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_175: Tstd_Tuple2_8e4bc183 = Tstd_Tuple2_8e4bc183::__nm_zero();
let mut x_176: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_177: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_178: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_179: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_180: Big = Big::default();
let mut t_181: Big = Big::default();
let mut t_182: Big = Big::default();
let mut t_183: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_184: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_185: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_186: Big = Big::default();
let mut t_187: Big = Big::default();
let mut t_188: Big = Big::default();
let mut t_189: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_190: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_191: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_192: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_193: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
let mut t_194: Big = Big::default();
let mut t_195: Big = Big::default();
let mut t_196: Big = Big::default();
let mut t_197: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_198: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_199: Tstrata_types_Result_6575a2b8 = Tstrata_types_Result_6575a2b8::__nm_zero();
let mut v_200: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_201: Big = Big::default();
let mut t_202: Big = Big::default();
let mut t_203: Big = Big::default();
let mut t_204: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_205: Tstd_Tuple2_9d87aac3 = Tstd_Tuple2_9d87aac3::__nm_zero();
let mut t_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut x_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_213: u64 = 0u64;
let mut t_214: Big = Big::default();
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_219: u64 = 0u64;
let mut t_220: Big = Big::default();
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_225: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_226: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_227: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_228: u64 = 0u64;
let mut t_229: u64 = 0u64;
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut v_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut r_236: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_237: Arc<str> = Arc::<str>::from("");
let mut r_238: Arc<str> = Arc::<str>::from("");
let mut x_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_244: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_245: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_246: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_247: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_248: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_249: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_250: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_251: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_252: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_253: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_254: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_255: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_256: Big = Big::default();
let mut t_257: Big = Big::default();
let mut t_258: Big = Big::default();
let mut t_259: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_260: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_261: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_262: Big = Big::default();
let mut t_263: Big = Big::default();
let mut t_264: Big = Big::default();
let mut t_265: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_266: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_267: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_268: Big = Big::default();
let mut t_269: Big = Big::default();
let mut t_270: Big = Big::default();
let mut t_271: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_272: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_273: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_274: Big = Big::default();
let mut t_275: Big = Big::default();
let mut t_276: Big = Big::default();
let mut t_277: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_278: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_279: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_280: Big = Big::default();
let mut t_281: Big = Big::default();
let mut t_282: Big = Big::default();
let mut t_283: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_284: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_285: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_286: Big = Big::default();
let mut t_287: Big = Big::default();
let mut t_288: Big = Big::default();
let mut t_289: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_290: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_291: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_292: Big = Big::default();
let mut t_293: Big = Big::default();
let mut t_294: Big = Big::default();
let mut t_295: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_296: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_297: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_298: Big = Big::default();
let mut t_299: Big = Big::default();
let mut t_300: Big = Big::default();
let mut t_301: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_302: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_303: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_304: Big = Big::default();
let mut t_305: Big = Big::default();
let mut t_306: Big = Big::default();
let mut t_307: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_308: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_309: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_310: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_311: Big = Big::default();
let mut t_312: Big = Big::default();
let mut t_313: Big = Big::default();
let mut t_314: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_315: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_316: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_317: Big = Big::default();
let mut t_318: Big = Big::default();
let mut t_319: Big = Big::default();
let mut t_320: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_321: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_322: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_323: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_324: Big = Big::default();
let mut t_325: Big = Big::default();
let mut t_326: Big = Big::default();
let mut t_327: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_328: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_329: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_330: Big = Big::default();
let mut t_331: Big = Big::default();
let mut t_332: Big = Big::default();
let mut t_333: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_334: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_335: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_336: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_337: Big = Big::default();
let mut t_338: Big = Big::default();
let mut t_339: Big = Big::default();
let mut t_340: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_341: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_342: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_343: Big = Big::default();
let mut t_344: Big = Big::default();
let mut t_345: Big = Big::default();
let mut t_346: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_347: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_348: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_349: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_350: Big = Big::default();
let mut t_351: Big = Big::default();
let mut t_352: Big = Big::default();
let mut t_353: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_354: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_355: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_356: Big = Big::default();
let mut t_357: Big = Big::default();
let mut t_358: Big = Big::default();
let mut t_359: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_360: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_361: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_362: u8 = 0u8;
let mut t_363: Big = Big::default();
let mut t_364: Big = Big::default();
let mut t_365: Big = Big::default();
let mut t_366: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_367: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_368: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_369: Big = Big::default();
let mut t_370: Big = Big::default();
let mut t_371: Big = Big::default();
let mut t_372: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_373: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_374: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_375: Big = Big::default();
let mut t_376: Big = Big::default();
let mut t_377: Big = Big::default();
let mut t_378: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_379: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_380: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_381: Big = Big::default();
let mut t_382: Big = Big::default();
let mut t_383: Big = Big::default();
let mut t_384: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_385: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_386: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_387: Big = Big::default();
let mut t_388: Big = Big::default();
let mut t_389: Big = Big::default();
let mut t_390: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_391: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_392: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_393: Big = Big::default();
let mut t_394: Big = Big::default();
let mut t_395: Big = Big::default();
let mut t_396: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_397: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_398: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_399: Big = Big::default();
let mut t_400: Big = Big::default();
let mut t_401: Big = Big::default();
let mut t_402: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_403: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_404: Arc<str> = Arc::<str>::from("");
let mut t_405: Big = Big::default();
let mut t_406: Big = Big::default();
let mut t_407: Big = Big::default();
let mut t_408: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_409: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_410: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_411: Big = Big::default();
let mut t_412: Big = Big::default();
let mut t_413: Big = Big::default();
let mut t_414: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_415: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_416: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_417: Big = Big::default();
let mut t_418: Big = Big::default();
let mut t_419: Big = Big::default();
let mut t_420: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_421: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_422: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_423: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_424: Big = Big::default();
let mut t_425: Big = Big::default();
let mut t_426: Big = Big::default();
let mut t_427: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_428: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_429: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_430: Big = Big::default();
let mut t_431: Big = Big::default();
let mut t_432: Big = Big::default();
let mut t_433: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_434: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_435: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_436: Big = Big::default();
let mut t_437: Big = Big::default();
let mut t_438: Big = Big::default();
let mut t_439: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_440: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_441: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_442: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_443: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_444: Big = Big::default();
let mut t_445: Big = Big::default();
let mut t_446: Big = Big::default();
let mut t_447: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_448: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_449: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_450: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_451: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_452: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_453: Big = Big::default();
let mut t_454: Big = Big::default();
let mut t_455: Big = Big::default();
let mut t_456: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_457: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_458: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_459: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_460: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_461: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_462: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_463: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_464: Big = Big::default();
let mut t_465: Big = Big::default();
let mut t_466: Big = Big::default();
let mut t_467: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_468: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_469: Arc<str> = Arc::<str>::from("");
let mut v_470: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_471: Big = Big::default();
let mut t_472: Big = Big::default();
let mut t_473: Big = Big::default();
let mut t_474: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_475: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_476: Arc<str> = Arc::<str>::from("");
let mut t_477: Big = Big::default();
let mut t_478: Big = Big::default();
let mut t_479: Big = Big::default();
let mut t_480: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_481: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_482: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_483: Big = Big::default();
let mut t_484: Big = Big::default();
let mut t_485: Big = Big::default();
let mut t_486: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_487: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_488: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_489: Big = Big::default();
let mut t_490: Big = Big::default();
let mut t_491: Big = Big::default();
let mut t_492: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_493: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_494: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_495: Big = Big::default();
let mut t_496: Big = Big::default();
let mut t_497: Big = Big::default();
let mut t_498: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_499: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_500: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_501: Big = Big::default();
let mut t_502: Big = Big::default();
let mut t_503: Big = Big::default();
let mut t_504: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_505: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut r_506: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_507: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut tcp_a0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut tcp_a1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut tcp_a2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut tcp_a3: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut tcp_a4: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut tcp_a5: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop1");
t_0 = __nm_bofu((((a3.len() as u64)) as u128));
t_1 = a5.f_0.clone();
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
r_507 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
} else {
t_3 = a5.f_0.clone();
t_4 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (__nm_ble(t_4, t_3.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration/loop1", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_5 = a3[__nm_ix(((__nm_btos(t_3)) as u64))].clone();
{ let __nm_s = x_5;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
t_8 = a5.f_0.clone();
t_9 = Big::S(1i64);
t_10 = __nm_badd(t_8, t_9);
t_11 = a5.f_1.clone();
t_12 = Tstd_Tuple2_4275d891 { f_0: t_10, f_1: t_11 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_12;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
t_15 = a5.f_0.clone();
t_16 = Big::S(1i64);
t_17 = __nm_badd(t_15, t_16);
t_18 = a5.f_1.clone();
t_19 = Tstd_Tuple2_4275d891 { f_0: t_17, f_1: t_18 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_19;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
v_22 = __f2.clone();
v_23 = __f3.clone();
v_24 = __f4.clone();
v_25 = __f5.clone();
t_26 = a5.f_0.clone();
t_27 = Big::S(1i64);
t_28 = __nm_badd(t_26, t_27);
t_29 = a5.f_1.clone();
t_30 = Tstd_Tuple2_4275d891 { f_0: t_28, f_1: t_29 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_30;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
t_33 = a5.f_0.clone();
t_34 = Big::S(1i64);
t_35 = __nm_badd(t_33, t_34);
t_36 = a5.f_1.clone();
t_37 = Tstd_Tuple2_4275d891 { f_0: t_35, f_1: t_36 };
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
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_40 = a5.f_0.clone();
t_41 = Big::S(1i64);
t_42 = __nm_badd(t_40, t_41);
t_43 = a5.f_1.clone();
t_44 = Tstd_Tuple2_4275d891 { f_0: t_42, f_1: t_43 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_44;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = a5.f_0.clone();
t_48 = Big::S(1i64);
t_49 = __nm_badd(t_47, t_48);
t_50 = a5.f_1.clone();
t_51 = Tstd_Tuple2_4275d891 { f_0: t_49, f_1: t_50 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_51;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_52 = __f0.clone();
t_53 = a5.f_0.clone();
t_54 = Big::S(1i64);
t_55 = __nm_badd(t_53, t_54);
t_56 = a5.f_1.clone();
t_57 = Tstd_Tuple2_4275d891 { f_0: t_55, f_1: t_56 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_57;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = a5.f_0.clone();
t_61 = Big::S(1i64);
t_62 = __nm_badd(t_60, t_61);
t_63 = a5.f_1.clone();
t_64 = Tstd_Tuple2_4275d891 { f_0: t_62, f_1: t_63 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_64;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_65 = __f0.clone();
t_66 = a5.f_0.clone();
t_67 = Big::S(1i64);
t_68 = __nm_badd(t_66, t_67);
t_69 = a5.f_1.clone();
t_70 = Tstd_Tuple2_4275d891 { f_0: t_68, f_1: t_69 };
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
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_71 = __f0.clone();
t_72 = a5.f_0.clone();
t_73 = Big::S(1i64);
t_74 = __nm_badd(t_72, t_73);
t_75 = a5.f_1.clone();
t_76 = Tstd_Tuple2_4275d891 { f_0: t_74, f_1: t_75 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_76;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_77 = __f0.clone();
t_78 = a5.f_0.clone();
t_79 = Big::S(1i64);
t_80 = __nm_badd(t_78, t_79);
t_81 = a5.f_1.clone();
t_82 = Tstd_Tuple2_4275d891 { f_0: t_80, f_1: t_81 };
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
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_83 = __f0.clone();
t_84 = a5.f_0.clone();
t_85 = Big::S(1i64);
t_86 = __nm_badd(t_84, t_85);
t_87 = a5.f_1.clone();
t_88 = Tstd_Tuple2_4275d891 { f_0: t_86, f_1: t_87 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_88;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_89 = __f0.clone();
t_90 = a5.f_0.clone();
t_91 = Big::S(1i64);
t_92 = __nm_badd(t_90, t_91);
t_93 = a5.f_1.clone();
t_94 = Tstd_Tuple2_4275d891 { f_0: t_92, f_1: t_93 };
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
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_95 = __f0.clone();
t_96 = a5.f_0.clone();
t_97 = Big::S(1i64);
t_98 = __nm_badd(t_96, t_97);
t_99 = a5.f_1.clone();
t_100 = Tstd_Tuple2_4275d891 { f_0: t_98, f_1: t_99 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_100;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_101 = __f0.clone();
t_102 = a5.f_0.clone();
t_103 = Big::S(1i64);
t_104 = __nm_badd(t_102, t_103);
t_105 = a5.f_1.clone();
t_106 = Tstd_Tuple2_4275d891 { f_0: t_104, f_1: t_105 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_106;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_107 = __f0.clone();
t_108 = a5.f_0.clone();
t_109 = Big::S(1i64);
t_110 = __nm_badd(t_108, t_109);
t_111 = a5.f_1.clone();
t_112 = Tstd_Tuple2_4275d891 { f_0: t_110, f_1: t_111 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_112;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_113 = __f0.clone();
t_114 = a5.f_0.clone();
t_115 = Big::S(1i64);
t_116 = __nm_badd(t_114, t_115);
t_117 = a5.f_1.clone();
t_118 = Tstd_Tuple2_4275d891 { f_0: t_116, f_1: t_117 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_118;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_119 = __f0.clone();
t_120 = a5.f_0.clone();
t_121 = Big::S(1i64);
t_122 = __nm_badd(t_120, t_121);
t_123 = a5.f_1.clone();
t_124 = Tstd_Tuple2_4275d891 { f_0: t_122, f_1: t_123 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_124;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_125 = __f0.clone();
t_126 = a5.f_0.clone();
t_127 = Big::S(1i64);
t_128 = __nm_badd(t_126, t_127);
t_129 = a5.f_1.clone();
t_130 = Tstd_Tuple2_4275d891 { f_0: t_128, f_1: t_129 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_130;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_131 = __f0.clone();
t_132 = a5.f_0.clone();
t_133 = Big::S(1i64);
t_134 = __nm_badd(t_132, t_133);
t_135 = a5.f_1.clone();
t_136 = Tstd_Tuple2_4275d891 { f_0: t_134, f_1: t_135 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_136;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_137 = __f0.clone();
t_138 = a5.f_0.clone();
t_139 = Big::S(1i64);
t_140 = __nm_badd(t_138, t_139);
t_141 = a5.f_1.clone();
t_142 = Tstd_Tuple2_4275d891 { f_0: t_140, f_1: t_141 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_142;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_143 = __f0.clone();
t_144 = a5.f_0.clone();
t_145 = Big::S(1i64);
t_146 = __nm_badd(t_144, t_145);
t_147 = a5.f_1.clone();
t_148 = Tstd_Tuple2_4275d891 { f_0: t_146, f_1: t_147 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_148;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_149 = __f0.clone();
v_150 = __f1.clone();
t_151 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_152 = a2.f_1.clone();
t_153 = k_std_map_has_603daa88_u(t_151, t_152, v_149.clone());
t_154 = ((t_153) ^ (1u8));
t_155 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_156 = k_std_Tuple2_cmp_f1d7ef96(t_155);
t_157 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_158 = (&*(t_156))(t_157);
t_159 = a5.f_1.clone();
t_160 = v_150.f_0.clone();
t_161 = Tstd_Tuple2_8e4bc183 { f_0: v_149.clone(), f_1: t_160 };
t_162 = k_std_set_has_4a22a819_u(t_158, t_159, t_161);
t_163 = ((t_154) | (t_162));
if (t_163) != 0 {
t_164 = a5.f_0.clone();
t_165 = Big::S(1i64);
t_166 = __nm_badd(t_164, t_165);
t_167 = a5.f_1.clone();
t_168 = Tstd_Tuple2_4275d891 { f_0: t_166, f_1: t_167 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_168;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
} else {
t_169 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_170 = k_std_Tuple2_cmp_f1d7ef96(t_169);
t_171 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_172 = (&*(t_170))(t_171);
t_173 = a5.f_1.clone();
t_174 = v_150.f_0.clone();
t_175 = Tstd_Tuple2_8e4bc183 { f_0: v_149.clone(), f_1: t_174 };
x_176 = k_std_set_insert_9f66e4b5_u(t_172, t_173, t_175);
t_177 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_178 = a0.f_1.clone();
t_179 = k_std_map_get_72d7be2b_u(t_177, t_178, v_149.clone());
{ let __nm_s = t_179;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_180 = a5.f_0.clone();
t_181 = Big::S(1i64);
t_182 = __nm_badd(t_180, t_181);
t_183 = Tstd_Tuple2_4275d891 { f_0: t_182, f_1: x_176 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_183;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_184 = __f0.clone();
t_185 = v_184.f_8.clone();
{ let __nm_s = t_185;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
t_186 = a5.f_0.clone();
t_187 = Big::S(1i64);
t_188 = __nm_badd(t_186, t_187);
t_189 = Tstd_Tuple2_4275d891 { f_0: t_188, f_1: x_176 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_189;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_190 = __f0.clone();
t_191 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_192 = v_150.f_0.clone();
t_193 = k_std_map_get_ef65bc55_u(t_191, v_190, t_192);
{ let __nm_s = t_193;
match &*__nm_s.v {
__nm_Tstd_Option_6ec737ea::C0 => {
t_194 = a5.f_0.clone();
t_195 = Big::S(1i64);
t_196 = __nm_badd(t_194, t_195);
t_197 = Tstd_Tuple2_4275d891 { f_0: t_196, f_1: x_176 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_197;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Option_6ec737ea::C1(__f0) => {
v_198 = __f0.clone();
t_199 = k_strata_kernel_transition_duplicate_pair_0bd8848e_u(a4.clone(), v_149.clone(), v_198.clone());
{ let __nm_s = t_199;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6575a2b8::C0(__f0) => {
v_200 = __f0.clone();
{ let __nm_s = v_200;
match &*__nm_s.v {
__nm_Tstd_Option_0bd44c96::C0 => {
t_201 = a5.f_0.clone();
t_202 = Big::S(1i64);
t_203 = __nm_badd(t_201, t_202);
t_204 = Tstd_Tuple2_4275d891 { f_0: t_203, f_1: x_176 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_204;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Option_0bd44c96::C1(__f0) => {
v_205 = __f0.clone();
t_206 = v_149.f_0.clone();
t_207 = __nm_cat(&*(Arc::<str>::from("unique:")), &*(t_206));
t_208 = __nm_cat(&*(t_207), &*(Arc::<str>::from(".")));
t_209 = v_198.f_0.clone();
t_210 = t_209.f_0.clone();
x_211 = __nm_cat(&*(t_208), &*(t_210));
t_212 = v_205.f_0.clone();
t_213 = t_212.f_0.clone();
t_214 = __nm_bofu(((t_213) as u128));
t_215 = __nm_bdec(t_214);
t_216 = __nm_cat(&*(Arc::<str>::from("records ")), &*(t_215));
t_217 = __nm_cat(&*(t_216), &*(Arc::<str>::from(" and ")));
t_218 = v_205.f_1.clone();
t_219 = t_218.f_0.clone();
t_220 = __nm_bofu(((t_219) as u128));
t_221 = __nm_bdec(t_220);
t_222 = __nm_cat(&*(t_217), &*(t_221));
t_223 = __nm_cat(&*(t_222), &*(Arc::<str>::from(" have the same values in ")));
t_224 = v_198.f_1.clone();
t_225 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_226 = t_225;
t_228 = 0u64;
t_229 = (t_224.len() as u64);
'l_L_230: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop1");
if ((((t_228) >= (t_229)) as u8)) != 0 {
break 'l_L_230;
} else {
}
t_227 = t_224[__nm_ix(t_228)].clone();
{ let __nm_s = t_226;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_231 = t_227.f_0.clone();
r_236 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_231)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_232 = __f0.clone();
t_233 = t_227.f_0.clone();
t_234 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_233));
t_235 = __nm_cat(&*(v_232), &*(t_234));
r_236 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_235)) };
}
_ => {
__nm_trap();
}
}
}
t_226 = r_236;
t_228 = (t_228).wrapping_add(1u64);
}
{ let __nm_s = t_226;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_238 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_237 = __f0.clone();
r_238 = v_237;
}
_ => {
__nm_trap();
}
}
}
x_239 = __nm_cat(&*(t_223), &*(r_238));
t_240 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C12) };
t_241 = __nm_cat(&*(x_211.clone()), &*(Arc::<str>::from(": ")));
t_242 = __nm_cat(&*(t_241), &*(x_239.clone()));
t_243 = k_strata_kernel_intent_DomainError_new_996df661_u(t_240, t_242);
t_244 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_211, x_239);
t_245 = { let mut __t = a1; let __v = t_244; __nm_push("strata.kernel.transition.plan_migration/loop1", &mut __t, __v); __t };
t_246 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_243, t_245);
r_247 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_246)) };
}
_ => {
__nm_trap();
}
}
}
r_249 = r_247;
}
__nm_Tstrata_types_Result_6575a2b8::C1(__f0) => {
v_248 = __f0.clone();
r_249 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_248)) };
}
_ => {
__nm_trap();
}
}
}
r_250 = r_249;
}
_ => {
__nm_trap();
}
}
}
r_251 = r_250;
}
_ => {
__nm_trap();
}
}
}
r_252 = r_251;
}
_ => {
__nm_trap();
}
}
}
r_253 = r_252;
}
r_506 = r_253;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_254 = __f0.clone();
v_255 = __f1.clone();
t_256 = a5.f_0.clone();
t_257 = Big::S(1i64);
t_258 = __nm_badd(t_256, t_257);
t_259 = a5.f_1.clone();
t_260 = Tstd_Tuple2_4275d891 { f_0: t_258, f_1: t_259 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_260;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_261 = __f0.clone();
t_262 = a5.f_0.clone();
t_263 = Big::S(1i64);
t_264 = __nm_badd(t_262, t_263);
t_265 = a5.f_1.clone();
t_266 = Tstd_Tuple2_4275d891 { f_0: t_264, f_1: t_265 };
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
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_267 = __f0.clone();
t_268 = a5.f_0.clone();
t_269 = Big::S(1i64);
t_270 = __nm_badd(t_268, t_269);
t_271 = a5.f_1.clone();
t_272 = Tstd_Tuple2_4275d891 { f_0: t_270, f_1: t_271 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_272;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_273 = __f0.clone();
t_274 = a5.f_0.clone();
t_275 = Big::S(1i64);
t_276 = __nm_badd(t_274, t_275);
t_277 = a5.f_1.clone();
t_278 = Tstd_Tuple2_4275d891 { f_0: t_276, f_1: t_277 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_278;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_279 = __f0.clone();
t_280 = a5.f_0.clone();
t_281 = Big::S(1i64);
t_282 = __nm_badd(t_280, t_281);
t_283 = a5.f_1.clone();
t_284 = Tstd_Tuple2_4275d891 { f_0: t_282, f_1: t_283 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_284;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_285 = __f0.clone();
t_286 = a5.f_0.clone();
t_287 = Big::S(1i64);
t_288 = __nm_badd(t_286, t_287);
t_289 = a5.f_1.clone();
t_290 = Tstd_Tuple2_4275d891 { f_0: t_288, f_1: t_289 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_290;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_291 = __f0.clone();
t_292 = a5.f_0.clone();
t_293 = Big::S(1i64);
t_294 = __nm_badd(t_292, t_293);
t_295 = a5.f_1.clone();
t_296 = Tstd_Tuple2_4275d891 { f_0: t_294, f_1: t_295 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_296;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_297 = __f0.clone();
t_298 = a5.f_0.clone();
t_299 = Big::S(1i64);
t_300 = __nm_badd(t_298, t_299);
t_301 = a5.f_1.clone();
t_302 = Tstd_Tuple2_4275d891 { f_0: t_300, f_1: t_301 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_302;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_303 = __f0.clone();
t_304 = a5.f_0.clone();
t_305 = Big::S(1i64);
t_306 = __nm_badd(t_304, t_305);
t_307 = a5.f_1.clone();
t_308 = Tstd_Tuple2_4275d891 { f_0: t_306, f_1: t_307 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_308;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_309 = __f0.clone();
v_310 = __f1.clone();
t_311 = a5.f_0.clone();
t_312 = Big::S(1i64);
t_313 = __nm_badd(t_311, t_312);
t_314 = a5.f_1.clone();
t_315 = Tstd_Tuple2_4275d891 { f_0: t_313, f_1: t_314 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_315;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_316 = __f0.clone();
t_317 = a5.f_0.clone();
t_318 = Big::S(1i64);
t_319 = __nm_badd(t_317, t_318);
t_320 = a5.f_1.clone();
t_321 = Tstd_Tuple2_4275d891 { f_0: t_319, f_1: t_320 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_321;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_322 = __f0.clone();
v_323 = __f1.clone();
t_324 = a5.f_0.clone();
t_325 = Big::S(1i64);
t_326 = __nm_badd(t_324, t_325);
t_327 = a5.f_1.clone();
t_328 = Tstd_Tuple2_4275d891 { f_0: t_326, f_1: t_327 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_328;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_329 = __f0.clone();
t_330 = a5.f_0.clone();
t_331 = Big::S(1i64);
t_332 = __nm_badd(t_330, t_331);
t_333 = a5.f_1.clone();
t_334 = Tstd_Tuple2_4275d891 { f_0: t_332, f_1: t_333 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_334;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_335 = __f0.clone();
v_336 = __f1.clone();
t_337 = a5.f_0.clone();
t_338 = Big::S(1i64);
t_339 = __nm_badd(t_337, t_338);
t_340 = a5.f_1.clone();
t_341 = Tstd_Tuple2_4275d891 { f_0: t_339, f_1: t_340 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_341;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_342 = __f0.clone();
t_343 = a5.f_0.clone();
t_344 = Big::S(1i64);
t_345 = __nm_badd(t_343, t_344);
t_346 = a5.f_1.clone();
t_347 = Tstd_Tuple2_4275d891 { f_0: t_345, f_1: t_346 };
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
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_348 = __f0.clone();
v_349 = __f1.clone();
t_350 = a5.f_0.clone();
t_351 = Big::S(1i64);
t_352 = __nm_badd(t_350, t_351);
t_353 = a5.f_1.clone();
t_354 = Tstd_Tuple2_4275d891 { f_0: t_352, f_1: t_353 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_354;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_355 = __f0.clone();
t_356 = a5.f_0.clone();
t_357 = Big::S(1i64);
t_358 = __nm_badd(t_356, t_357);
t_359 = a5.f_1.clone();
t_360 = Tstd_Tuple2_4275d891 { f_0: t_358, f_1: t_359 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_360;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_361 = __f0.clone();
v_362 = __f1.clone();
t_363 = a5.f_0.clone();
t_364 = Big::S(1i64);
t_365 = __nm_badd(t_363, t_364);
t_366 = a5.f_1.clone();
t_367 = Tstd_Tuple2_4275d891 { f_0: t_365, f_1: t_366 };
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
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_368 = __f0.clone();
t_369 = a5.f_0.clone();
t_370 = Big::S(1i64);
t_371 = __nm_badd(t_369, t_370);
t_372 = a5.f_1.clone();
t_373 = Tstd_Tuple2_4275d891 { f_0: t_371, f_1: t_372 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_373;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_374 = __f0.clone();
t_375 = a5.f_0.clone();
t_376 = Big::S(1i64);
t_377 = __nm_badd(t_375, t_376);
t_378 = a5.f_1.clone();
t_379 = Tstd_Tuple2_4275d891 { f_0: t_377, f_1: t_378 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_379;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_380 = __f0.clone();
t_381 = a5.f_0.clone();
t_382 = Big::S(1i64);
t_383 = __nm_badd(t_381, t_382);
t_384 = a5.f_1.clone();
t_385 = Tstd_Tuple2_4275d891 { f_0: t_383, f_1: t_384 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_385;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_386 = __f0.clone();
t_387 = a5.f_0.clone();
t_388 = Big::S(1i64);
t_389 = __nm_badd(t_387, t_388);
t_390 = a5.f_1.clone();
t_391 = Tstd_Tuple2_4275d891 { f_0: t_389, f_1: t_390 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_391;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_392 = __f0.clone();
t_393 = a5.f_0.clone();
t_394 = Big::S(1i64);
t_395 = __nm_badd(t_393, t_394);
t_396 = a5.f_1.clone();
t_397 = Tstd_Tuple2_4275d891 { f_0: t_395, f_1: t_396 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_397;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_398 = __f0.clone();
t_399 = a5.f_0.clone();
t_400 = Big::S(1i64);
t_401 = __nm_badd(t_399, t_400);
t_402 = a5.f_1.clone();
t_403 = Tstd_Tuple2_4275d891 { f_0: t_401, f_1: t_402 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_403;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_404 = __f0.clone();
t_405 = a5.f_0.clone();
t_406 = Big::S(1i64);
t_407 = __nm_badd(t_405, t_406);
t_408 = a5.f_1.clone();
t_409 = Tstd_Tuple2_4275d891 { f_0: t_407, f_1: t_408 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_409;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_410 = __f0.clone();
t_411 = a5.f_0.clone();
t_412 = Big::S(1i64);
t_413 = __nm_badd(t_411, t_412);
t_414 = a5.f_1.clone();
t_415 = Tstd_Tuple2_4275d891 { f_0: t_413, f_1: t_414 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_415;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_416 = __f0.clone();
t_417 = a5.f_0.clone();
t_418 = Big::S(1i64);
t_419 = __nm_badd(t_417, t_418);
t_420 = a5.f_1.clone();
t_421 = Tstd_Tuple2_4275d891 { f_0: t_419, f_1: t_420 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_421;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_422 = __f0.clone();
v_423 = __f1.clone();
t_424 = a5.f_0.clone();
t_425 = Big::S(1i64);
t_426 = __nm_badd(t_424, t_425);
t_427 = a5.f_1.clone();
t_428 = Tstd_Tuple2_4275d891 { f_0: t_426, f_1: t_427 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_428;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_429 = __f0.clone();
t_430 = a5.f_0.clone();
t_431 = Big::S(1i64);
t_432 = __nm_badd(t_430, t_431);
t_433 = a5.f_1.clone();
t_434 = Tstd_Tuple2_4275d891 { f_0: t_432, f_1: t_433 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_434;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_435 = __f0.clone();
t_436 = a5.f_0.clone();
t_437 = Big::S(1i64);
t_438 = __nm_badd(t_436, t_437);
t_439 = a5.f_1.clone();
t_440 = Tstd_Tuple2_4275d891 { f_0: t_438, f_1: t_439 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_440;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_441 = __f0.clone();
v_442 = __f1.clone();
v_443 = __f2.clone();
t_444 = a5.f_0.clone();
t_445 = Big::S(1i64);
t_446 = __nm_badd(t_444, t_445);
t_447 = a5.f_1.clone();
t_448 = Tstd_Tuple2_4275d891 { f_0: t_446, f_1: t_447 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_448;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_449 = __f0.clone();
v_450 = __f1.clone();
v_451 = __f2.clone();
v_452 = __f3.clone();
t_453 = a5.f_0.clone();
t_454 = Big::S(1i64);
t_455 = __nm_badd(t_453, t_454);
t_456 = a5.f_1.clone();
t_457 = Tstd_Tuple2_4275d891 { f_0: t_455, f_1: t_456 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_457;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_458 = __f0.clone();
v_459 = __f1.clone();
v_460 = __f2.clone();
v_461 = __f3.clone();
v_462 = __f4.clone();
v_463 = __f5.clone();
t_464 = a5.f_0.clone();
t_465 = Big::S(1i64);
t_466 = __nm_badd(t_464, t_465);
t_467 = a5.f_1.clone();
t_468 = Tstd_Tuple2_4275d891 { f_0: t_466, f_1: t_467 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_468;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_469 = __f0.clone();
v_470 = __f1.clone();
t_471 = a5.f_0.clone();
t_472 = Big::S(1i64);
t_473 = __nm_badd(t_471, t_472);
t_474 = a5.f_1.clone();
t_475 = Tstd_Tuple2_4275d891 { f_0: t_473, f_1: t_474 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_475;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_476 = __f0.clone();
t_477 = a5.f_0.clone();
t_478 = Big::S(1i64);
t_479 = __nm_badd(t_477, t_478);
t_480 = a5.f_1.clone();
t_481 = Tstd_Tuple2_4275d891 { f_0: t_479, f_1: t_480 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_481;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_482 = __f0.clone();
t_483 = a5.f_0.clone();
t_484 = Big::S(1i64);
t_485 = __nm_badd(t_483, t_484);
t_486 = a5.f_1.clone();
t_487 = Tstd_Tuple2_4275d891 { f_0: t_485, f_1: t_486 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_487;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_488 = __f0.clone();
t_489 = a5.f_0.clone();
t_490 = Big::S(1i64);
t_491 = __nm_badd(t_489, t_490);
t_492 = a5.f_1.clone();
t_493 = Tstd_Tuple2_4275d891 { f_0: t_491, f_1: t_492 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_493;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_494 = __f0.clone();
t_495 = a5.f_0.clone();
t_496 = Big::S(1i64);
t_497 = __nm_badd(t_495, t_496);
t_498 = a5.f_1.clone();
t_499 = Tstd_Tuple2_4275d891 { f_0: t_497, f_1: t_498 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_499;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_500 = __f0.clone();
t_501 = a5.f_0.clone();
t_502 = Big::S(1i64);
t_503 = __nm_badd(t_501, t_502);
t_504 = a5.f_1.clone();
t_505 = Tstd_Tuple2_4275d891 { f_0: t_503, f_1: t_504 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_505;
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
r_507 = r_506;
}
return r_507;
}
}

pub fn k_strata_kernel_transition_touched_objects_1e17e29f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Set_ea0251ef {
let mut t_0: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_1: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_11: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_12: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_13: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_14: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_17: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_23: u8 = 0u8;
let mut t_24: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_29: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_32: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_36: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_37: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_38: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_40: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_41: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_42: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_43: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_44: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_45: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_46: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_47: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_48: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_49: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_50: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_51: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_52: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_53: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_54: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_57: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_61: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_62: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_63: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_64: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_65: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_66: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_67: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_68: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: u8 = 0u8;
let mut v_83: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_84: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_85: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_86: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_87: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_88: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_89: Arc<str> = Arc::<str>::from("");
let mut v_90: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_91: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_99: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_100: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_101: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_103: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_104: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_105: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_106: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_107: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_108: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_109: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_110: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_111: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_112: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_113: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_114: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_115: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut r_116: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut x_117: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_118: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_119: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_120: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_121: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_124: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_127: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_128: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_129: Arc<str> = Arc::<str>::from("");
let mut v_130: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_131: Arc<str> = Arc::<str>::from("");
let mut v_132: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_133: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_134: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_135: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_136: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
t_0 = k_std_set_empty_a40026b3();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.transition.touched_objects");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_11 = k_std_set_insert_05310601_u(t_10, t_1, v_8);
t_12 = v_9.f_2.clone();
t_13 = k_strata_kernel_types_FieldType_ref_target_01044950(t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_17 = x_11;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_16 = v_14.f_0.clone();
r_17 = k_std_set_insert_05310601_u(t_15, x_11, t_16);
}
_ => {
__nm_trap();
}
}
}
r_136 = r_17;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
v_20 = __f2.clone();
v_21 = __f3.clone();
v_22 = __f4.clone();
v_23 = __f5.clone();
t_24 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = k_std_set_insert_05310601_u(t_25, t_1, v_18);
r_136 = k_std_set_insert_05310601_u(t_24, t_26, v_21);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
t_29 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_29, t_1, v_27);
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_32, t_1, v_30);
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
t_35 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_35, t_1, v_33);
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_36 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_39 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_40 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_41 = __f0.clone();
t_42 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_43 = v_41.f_1.clone();
r_136 = k_std_set_insert_05310601_u(t_42, t_1, t_43);
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_44 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_45 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_46 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_47 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_48 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_49 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_50 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_51 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_52 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_53 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_54 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_57 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_57, t_1, v_55);
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_60, t_1, v_58);
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_61 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_62 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_63 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_64 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_65 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_66 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_67 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_68 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_71 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_74 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_77 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_80 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_83 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_84 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_85 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_86 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_87 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_88 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_89 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_90 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_91 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_94 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_95 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_96 = __f0.clone();
v_97 = __f1.clone();
v_98 = __f2.clone();
t_99 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_99, t_1, v_96);
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
v_102 = __f2.clone();
v_103 = __f3.clone();
t_104 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_105 = k_std_set_insert_05310601_u(t_104, t_1, v_100.clone());
t_106 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_107 = a0.f_1.clone();
x_108 = k_std_map_get_72d7be2b_u(t_106, t_107, v_100);
{ let __nm_s = x_108;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_116 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_109 = __f0.clone();
t_110 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_111 = v_109.f_2.clone();
x_112 = k_std_map_get_57f6cd71_u(t_110, t_111, v_102);
{ let __nm_s = x_112;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_115 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_113 = __f0.clone();
t_114 = v_113.f_2.clone();
r_115 = k_strata_kernel_types_FieldType_ref_target_01044950(t_114);
}
_ => {
__nm_trap();
}
}
}
r_116 = r_115;
}
_ => {
__nm_trap();
}
}
}
x_117 = r_116;
{ let __nm_s = x_117;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_121 = x_105;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_118 = __f0.clone();
t_119 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_120 = v_118.f_0.clone();
r_121 = k_std_set_insert_05310601_u(t_119, x_105, t_120);
}
_ => {
__nm_trap();
}
}
}
r_136 = r_121;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
v_124 = __f2.clone();
v_125 = __f3.clone();
v_126 = __f4.clone();
v_127 = __f5.clone();
t_128 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_128, t_1, v_122);
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_129 = __f0.clone();
v_130 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_131 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_132 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_133 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_134 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_135 = __f0.clone();
r_136 = t_1;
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

